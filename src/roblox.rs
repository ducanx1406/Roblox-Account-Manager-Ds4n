use crate::crypto;
use crate::models::{now_unix_secs, Account, PlaceTarget};
use crate::multi_instance;
use serde::Deserialize;
use std::collections::HashSet;
use std::mem::size_of;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant, SystemTime};
use windows_sys::Win32::Foundation::{BOOL, HWND, LPARAM, RECT};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, INPUT_MOUSE, KEYBDINPUT, KEYEVENTF_KEYUP,
    KEYEVENTF_UNICODE, MOUSEEVENTF_LEFTDOWN, MOUSEEVENTF_LEFTUP, MOUSEINPUT, VK_A, VK_BACK,
    VK_CONTROL, VK_RETURN, VK_TAB,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    BringWindowToTop, EnumWindows, GetWindowRect, GetWindowTextLengthW, GetWindowThreadProcessId,
    IsWindowVisible, SetCursorPos, SetForegroundWindow, ShowWindow, SW_RESTORE,
};

const MIN_PLAYER_BYTES: u64 = 5 * 1024 * 1024;

#[derive(Debug, Clone)]
pub struct PublicServer {
    pub id: String,
    pub playing: u32,
    pub max_players: u32,
    pub ping: u32,
    pub fps: f32,
}

#[derive(Debug, Clone)]
pub struct LaunchOutcome {
    pub pid: Option<u32>,
    pub hwnd: Option<isize>,
    pub captured_session: Option<(String, String)>,
    pub resolved_user: Option<(Option<u64>, String, String)>,
}

/// RAII guard that backs up `RobloxCookies.dat` before swapping or clearing it,
/// and restores the original file when dropped.
pub struct CookieSwapGuard {
    cookie_path: PathBuf,
    hold_path: PathBuf,
    had_original: bool,
}

impl CookieSwapGuard {
    pub fn prepare(cookie_path: &Path, desired_json: Option<&str>) -> Result<Self, String> {
        if let Some(parent) = cookie_path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let mut hold_os = cookie_path.as_os_str().to_os_string();
        hold_os.push(".ds4nhold");
        let hold_path = PathBuf::from(hold_os);

        // If a previous crash left `.ds4nhold`, preserve it as the true backup.
        let had_original = if hold_path.exists() {
            true
        } else if cookie_path.exists() {
            std::fs::copy(cookie_path, &hold_path)
                .map_err(|e| format!("Không thể sao lưu RobloxCookies.dat: {e}"))?;
            true
        } else {
            false
        };

        match desired_json {
            Some(json) => {
                std::fs::write(cookie_path, json)
                    .map_err(|e| format!("Không thể nạp phiên tài khoản: {e}"))?;
            }
            None => {
                if cookie_path.exists() {
                    std::fs::remove_file(cookie_path)
                        .map_err(|e| format!("Không thể tạo phiên đăng nhập mới: {e}"))?;
                }
            }
        }

        Ok(Self {
            cookie_path: cookie_path.to_path_buf(),
            hold_path,
            had_original,
        })
    }

    pub fn capture_current(&self) -> Option<(String, String)> {
        let raw = std::fs::read_to_string(&self.cookie_path).ok()?;
        let token = crypto::extract_roblosecurity_from_cookies_dat(&raw).ok()?;
        Some((raw, token))
    }
}

impl Drop for CookieSwapGuard {
    fn drop(&mut self) {
        if self.had_original && self.hold_path.exists() {
            let _ = std::fs::copy(&self.hold_path, &self.cookie_path);
            let _ = std::fs::remove_file(&self.hold_path);
        } else if !self.had_original && self.cookie_path.exists() {
            let _ = std::fs::remove_file(&self.cookie_path);
        }
    }
}

pub fn local_roblox_storage_dir() -> Option<PathBuf> {
    let local = std::env::var_os("LOCALAPPDATA")?;
    Some(PathBuf::from(local).join("Roblox").join("LocalStorage"))
}

pub fn default_cookies_dat_path() -> Option<PathBuf> {
    Some(local_roblox_storage_dir()?.join("RobloxCookies.dat"))
}

pub fn default_app_storage_path() -> Option<PathBuf> {
    Some(local_roblox_storage_dir()?.join("appStorage.json"))
}

pub fn validate_player_exe(path: &Path) -> Result<(), String> {
    if !path.is_file() {
        return Err(format!("Không tìm thấy file: {}", path.display()));
    }
    let name = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or_default();
    if !name.eq_ignore_ascii_case("RobloxPlayerBeta.exe") {
        return Err("Vui lòng chọn đúng file RobloxPlayerBeta.exe (không chọn Studio hoặc Installer).".into());
    }
    let len = std::fs::metadata(path)
        .map(|m| m.len())
        .map_err(|e| e.to_string())?;
    if len < MIN_PLAYER_BYTES {
        return Err(format!(
            "File quá nhỏ ({len} bytes), không phải RobloxPlayerBeta.exe đầy đủ."
        ));
    }
    Ok(())
}

fn scan_versions_dir(root: &Path, out: &mut Vec<(SystemTime, PathBuf)>) {
    let Ok(entries) = std::fs::read_dir(root) else {
        return;
    };
    for entry in entries.flatten() {
        let p = entry.path();
        if p.is_dir() {
            let candidate = p.join("RobloxPlayerBeta.exe");
            if validate_player_exe(&candidate).is_ok() {
                let mtime = std::fs::metadata(&candidate)
                    .and_then(|m| m.modified())
                    .unwrap_or(SystemTime::UNIX_EPOCH);
                out.push((mtime, candidate));
            }
        }
    }
}

/// Resolves `RobloxPlayerBeta.exe` from custom path, active process, or standard install folders.
pub fn discover_player_exe(custom_path: Option<&Path>) -> Option<PathBuf> {
    if let Some(custom) = custom_path {
        if validate_player_exe(custom).is_ok() {
            return Some(custom.to_path_buf());
        }
    }

    for proc in multi_instance::list_roblox_processes() {
        if let Some(exe) = proc.exe_path {
            let p = PathBuf::from(exe);
            if validate_player_exe(&p).is_ok() {
                return Some(p);
            }
        }
    }

    let mut candidates = Vec::new();
    if let Some(local) = std::env::var_os("LOCALAPPDATA").map(PathBuf::from) {
        for sub in [
            local.join("Roblox").join("Versions"),
            local.join("Bloxstrap").join("Versions"),
            local.join("Bloxstrap").join("Roblox").join("Versions"),
            local.join("Fishstrap").join("Versions"),
            local.join("Fishstrap").join("Roblox").join("Versions"),
            local.join("Voidstrap").join("Versions"),
            local.join("Voidstrap").join("Roblox").join("Versions"),
        ] {
            scan_versions_dir(&sub, &mut candidates);
        }
    }
    for env_key in ["ProgramFiles(x86)", "ProgramFiles"] {
        if let Some(pf) = std::env::var_os(env_key).map(PathBuf::from) {
            scan_versions_dir(&pf.join("Roblox").join("Versions"), &mut candidates);
        }
    }

    candidates.sort_by(|a, b| b.0.cmp(&a.0));
    candidates.into_iter().map(|(_, p)| p).next()
}

pub fn read_local_app_storage_user(path: &Path) -> Option<(Option<u64>, String, String)> {
    let raw = std::fs::read_to_string(path).ok()?;
    let val: serde_json::Value = serde_json::from_str(&raw).ok()?;
    let obj = val.as_object()?;

    let user_id = match obj.get("UserId") {
        Some(serde_json::Value::Number(n)) => n.as_u64(),
        Some(serde_json::Value::String(s)) => s.trim().parse::<u64>().ok(),
        _ => None,
    };
    let username = obj
        .get("Username")
        .and_then(|v| v.as_str())
        .unwrap_or_default()
        .trim()
        .to_string();
    let display_name = obj
        .get("DisplayName")
        .and_then(|v| v.as_str())
        .unwrap_or_default()
        .trim()
        .to_string();

    if user_id.is_none() && username.is_empty() {
        return None;
    }
    Some((user_id, username, display_name))
}

#[derive(Deserialize)]
struct AuthenticatedUserResp {
    id: u64,
    name: String,
    #[serde(rename = "displayName", default)]
    display_name: String,
}

/// Queries `https://users.roblox.com/v1/users/authenticated` (reachable directly on Vietnam IPs).
pub fn fetch_authenticated_user(session_token: &str) -> Option<(u64, String, String)> {
    let clean = crypto::clean_roblosecurity_token(session_token).ok()?;
    let agent = ureq::AgentBuilder::new()
        .timeout(Duration::from_secs(5))
        .build();
    let resp = agent
        .get("https://users.roblox.com/v1/users/authenticated")
        .set("Cookie", &format!(".ROBLOSECURITY={clean}"))
        .set("Accept", "application/json")
        .call()
        .ok()?;
    let user: AuthenticatedUserResp = resp.into_json().ok()?;
    Some((user.id, user.name, user.display_name))
}

#[derive(Deserialize)]
struct ServerListResp {
    #[serde(default)]
    data: Vec<ServerEntry>,
}

#[derive(Deserialize)]
struct ServerEntry {
    id: String,
    #[serde(default)]
    playing: u32,
    #[serde(rename = "maxPlayers", default)]
    max_players: u32,
    #[serde(default)]
    ping: u32,
    #[serde(default)]
    fps: f32,
}

/// Fetches public servers for `place_id` from `games.roblox.com` (reachable on Vietnam IPs).
pub fn fetch_public_servers(place_id: u64) -> Result<Vec<PublicServer>, String> {
    let url = format!(
        "https://games.roblox.com/v1/games/{place_id}/servers/Public?sortOrder=Desc&limit=25"
    );
    let agent = ureq::AgentBuilder::new()
        .timeout(Duration::from_secs(6))
        .build();
    let resp = agent
        .get(&url)
        .set("Accept", "application/json")
        .call()
        .map_err(|e| format!("Không tải được danh sách server: {e}"))?;
    let parsed: ServerListResp = resp
        .into_json()
        .map_err(|e| format!("Dữ liệu server không hợp lệ: {e}"))?;
    Ok(parsed
        .data
        .into_iter()
        .map(|s| PublicServer {
            id: s.id,
            playing: s.playing,
            max_players: s.max_players,
            ping: s.ping,
            fps: s.fps,
        })
        .collect())
}

/// Imports the account currently signed into the local Roblox Desktop client.
pub fn import_current_local_account() -> Result<Account, String> {
    let cookie_path =
        default_cookies_dat_path().ok_or("Không tìm thấy thư mục %LOCALAPPDATA%\\Roblox")?;
    if !cookie_path.exists() {
        return Err("Chưa có tài khoản nào đang đăng nhập sẵn trong ứng dụng Roblox trên máy.".into());
    }
    let raw_json = std::fs::read_to_string(&cookie_path)
        .map_err(|e| format!("Không đọc được RobloxCookies.dat: {e}"))?;
    let token = crypto::extract_roblosecurity_from_cookies_dat(&raw_json)?;

    let (user_id, mut username, mut display_name) =
        if let Some((uid, name, disp)) = fetch_authenticated_user(&token) {
            (Some(uid), name, disp)
        } else if let Some(app_path) = default_app_storage_path() {
            read_local_app_storage_user(&app_path).unwrap_or((None, String::new(), String::new()))
        } else {
            (None, String::new(), String::new())
        };

    if username.is_empty() {
        username = match user_id {
            Some(uid) => format!("RobloxUser_{uid}"),
            None => "RobloxAccount".to_string(),
        };
    }
    if display_name.is_empty() {
        display_name = username.clone();
    }

    let mut acc = Account::new_credentials(&username, "");
    acc.display_name = display_name;
    acc.user_id = user_id;
    acc.cookies_dat_json = Some(raw_json);
    acc.roblosecurity = Some(token);
    acc.last_used_unix = now_unix_secs();
    Ok(acc)
}

struct WindowSearchCtx {
    target_pid: u32,
    found_hwnd: HWND,
}

unsafe extern "system" fn enum_windows_cb(hwnd: HWND, lparam: LPARAM) -> BOOL {
    let ctx = &mut *(lparam as *mut WindowSearchCtx);
    let mut pid: u32 = 0;
    GetWindowThreadProcessId(hwnd, &mut pid);
    if pid == ctx.target_pid && IsWindowVisible(hwnd) != 0 && GetWindowTextLengthW(hwnd) > 0 {
        ctx.found_hwnd = hwnd;
        return 0;
    }
    1
}

pub fn find_window_for_pid(pid: u32) -> Option<isize> {
    let mut ctx = WindowSearchCtx {
        target_pid: pid,
        found_hwnd: std::ptr::null_mut(),
    };
    // SAFETY: `ctx` lives on the stack for the synchronous duration of `EnumWindows`.
    unsafe {
        EnumWindows(Some(enum_windows_cb), &mut ctx as *mut _ as LPARAM);
    }
    if ctx.found_hwnd.is_null() {
        None
    } else {
        Some(ctx.found_hwnd as isize)
    }
}

pub fn wait_for_new_roblox_window(
    existing_pids: &HashSet<u32>,
    timeout: Duration,
    cancel: &AtomicBool,
) -> Option<(u32, isize)> {
    let deadline = Instant::now() + timeout;
    while Instant::now() < deadline {
        if cancel.load(Ordering::Relaxed) {
            return None;
        }
        for p in multi_instance::list_roblox_processes() {
            if existing_pids.contains(&p.pid) {
                continue;
            }
            if let Some(hwnd) = find_window_for_pid(p.pid) {
                return Some((p.pid, hwnd));
            }
        }
        std::thread::sleep(Duration::from_millis(500));
    }
    None
}

fn send_vk(vk: u16, key_up: bool) {
    let input = INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: vk,
                wScan: 0,
                dwFlags: if key_up { KEYEVENTF_KEYUP } else { 0 },
                time: 0,
                dwExtraInfo: 0,
            },
        },
    };
    // SAFETY: Single valid `INPUT` struct passed to Win32 `SendInput`.
    unsafe {
        SendInput(1, &input, size_of::<INPUT>() as i32);
    }
}

fn tap_vk(vk: u16) {
    send_vk(vk, false);
    std::thread::sleep(Duration::from_millis(20));
    send_vk(vk, true);
}

fn clear_active_field() {
    send_vk(VK_CONTROL, false);
    tap_vk(VK_A);
    send_vk(VK_CONTROL, true);
    std::thread::sleep(Duration::from_millis(30));
    tap_vk(VK_BACK);
}

fn send_unicode_text(text: &str) {
    for unit in text.encode_utf16() {
        let down = INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT {
                    wVk: 0,
                    wScan: unit,
                    dwFlags: KEYEVENTF_UNICODE,
                    time: 0,
                    dwExtraInfo: 0,
                },
            },
        };
        let up = INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT {
                    wVk: 0,
                    wScan: unit,
                    dwFlags: KEYEVENTF_UNICODE | KEYEVENTF_KEYUP,
                    time: 0,
                    dwExtraInfo: 0,
                },
            },
        };
        let pair = [down, up];
        // SAFETY: Valid 2-element `INPUT` array passed to Win32 `SendInput`.
        unsafe {
            SendInput(2, pair.as_ptr(), size_of::<INPUT>() as i32);
        }
        std::thread::sleep(Duration::from_millis(12));
    }
}

/// Focuses the newly opened Roblox desktop window and fills the user's configured Username + Password.
pub fn fill_login_fields(
    hwnd_val: isize,
    username: &str,
    password: &str,
    rel_x: f32,
    rel_y: f32,
) -> Result<(), String> {
    let hwnd = hwnd_val as HWND;
    if hwnd.is_null() {
        return Err("Không tìm thấy cửa sổ Roblox để điền tài khoản.".into());
    }

    let mut rect = RECT {
        left: 0,
        top: 0,
        right: 0,
        bottom: 0,
    };
    // SAFETY: Standard Win32 window focus & bounds calls on a live HWND.
    unsafe {
        ShowWindow(hwnd, SW_RESTORE);
        BringWindowToTop(hwnd);
        SetForegroundWindow(hwnd);
        std::thread::sleep(Duration::from_millis(220));
        if GetWindowRect(hwnd, &mut rect) == 0 {
            return Err("Không đọc được tọa độ cửa sổ Roblox.".into());
        }
    }

    let width = (rect.right - rect.left).max(100);
    let height = (rect.bottom - rect.top).max(100);
    let rx = rel_x.clamp(0.05, 0.95);
    let ry = rel_y.clamp(0.05, 0.95);
    let target_x = rect.left + ((width as f32) * rx) as i32;
    let target_y = rect.top + ((height as f32) * ry) as i32;

    // SAFETY: Moves cursor to the username field of the user's Roblox window and clicks once.
    unsafe {
        SetCursorPos(target_x, target_y);
        std::thread::sleep(Duration::from_millis(80));
        let click = [
            INPUT {
                r#type: INPUT_MOUSE,
                Anonymous: INPUT_0 {
                    mi: MOUSEINPUT {
                        dx: 0,
                        dy: 0,
                        mouseData: 0,
                        dwFlags: MOUSEEVENTF_LEFTDOWN,
                        time: 0,
                        dwExtraInfo: 0,
                    },
                },
            },
            INPUT {
                r#type: INPUT_MOUSE,
                Anonymous: INPUT_0 {
                    mi: MOUSEINPUT {
                        dx: 0,
                        dy: 0,
                        mouseData: 0,
                        dwFlags: MOUSEEVENTF_LEFTUP,
                        time: 0,
                        dwExtraInfo: 0,
                    },
                },
            },
        ];
        SendInput(2, click.as_ptr(), size_of::<INPUT>() as i32);
    }

    std::thread::sleep(Duration::from_millis(180));
    clear_active_field();
    std::thread::sleep(Duration::from_millis(60));
    send_unicode_text(username);

    std::thread::sleep(Duration::from_millis(150));
    tap_vk(VK_TAB);
    std::thread::sleep(Duration::from_millis(150));

    if !password.is_empty() {
        clear_active_field();
        std::thread::sleep(Duration::from_millis(60));
        send_unicode_text(password);
        std::thread::sleep(Duration::from_millis(150));
        tap_vk(VK_RETURN);
    }
    Ok(())
}

/// Launches a single Roblox desktop instance for `account` (or blank login capture when `account` is `None`),
/// handling session swap, optional first-time auto-fill, and live session capture.
#[allow(clippy::too_many_arguments)]
pub fn launch_account_instance(
    player_exe: &Path,
    account: Option<&Account>,
    place_target: Option<&PlaceTarget>,
    auto_fill: bool,
    auto_fill_delay_ms: u64,
    rel_x: f32,
    rel_y: f32,
    wait_capture_secs: u64,
    cancel: &AtomicBool,
    mut on_progress: impl FnMut(&str),
) -> Result<LaunchOutcome, String> {
    validate_player_exe(player_exe)?;
    let cookie_path =
        default_cookies_dat_path().ok_or("Không tìm thấy thư mục LocalStorage của Roblox")?;

    let desired_session = match account {
        Some(acc) => acc.effective_cookies_dat()?,
        None => None,
    };
    let has_saved_session = desired_session.is_some();

    let existing_pids: HashSet<u32> = multi_instance::list_roblox_processes()
        .into_iter()
        .map(|p| p.pid)
        .collect();

    let guard = CookieSwapGuard::prepare(&cookie_path, desired_session.as_deref())?;

    // If launching without a saved session, always open `-app` so the user reaches the Login screen first.
    let arg = if has_saved_session {
        crate::models::build_roblox_launch_arg(place_target)
    } else {
        "-app".to_string()
    };

    let work_dir = player_exe.parent().unwrap_or_else(|| Path::new("."));
    Command::new(player_exe)
        .arg(&arg)
        .current_dir(work_dir)
        .spawn()
        .map_err(|e| format!("Không thể khởi chạy RobloxPlayerBeta.exe: {e}"))?;

    on_progress(if has_saved_session {
        "Đang mở cửa sổ Roblox với phiên đã lưu..."
    } else {
        "Đang mở cửa sổ Roblox mới ở màn hình đăng nhập..."
    });

    let found = wait_for_new_roblox_window(&existing_pids, Duration::from_secs(55), cancel);
    let (pid, hwnd) = match found {
        Some((p, h)) => (Some(p), Some(h)),
        None => (None, None),
    };

    if has_saved_session {
        // Give the new client time to finish reading RobloxCookies.dat into memory before restoring/next swap.
        for _ in 0..7 {
            if cancel.load(Ordering::Relaxed) {
                break;
            }
            std::thread::sleep(Duration::from_millis(500));
        }
        return Ok(LaunchOutcome {
            pid,
            hwnd,
            captured_session: None,
            resolved_user: None,
        });
    }

    // Fresh login path: optional auto-fill + watch for newly written session in RobloxCookies.dat
    if auto_fill {
        if let (Some(h), Some(acc)) = (hwnd, account) {
            if !acc.username.is_empty() {
                on_progress("Đang chờ giao diện đăng nhập Roblox tải xong để tự điền...");
                let steps = (auto_fill_delay_ms / 250).max(1);
                for _ in 0..steps {
                    if cancel.load(Ordering::Relaxed) {
                        break;
                    }
                    std::thread::sleep(Duration::from_millis(250));
                }
                if !cancel.load(Ordering::Relaxed) {
                    let _ = fill_login_fields(h, &acc.username, &acc.password, rel_x, rel_y);
                    on_progress("Đã điền thông tin vào cửa sổ Roblox. Đang chờ hoàn tất đăng nhập để lưu phiên...");
                }
            }
        }
    } else {
        on_progress("Cửa sổ đăng nhập Roblox đã sẵn sàng. Hãy đăng nhập để ứng dụng tự lưu phiên...");
    }

    let mut captured_session = None;
    let mut resolved_user = None;
    if wait_capture_secs > 0 {
        let deadline = Instant::now() + Duration::from_secs(wait_capture_secs);
        while Instant::now() < deadline && !cancel.load(Ordering::Relaxed) {
            // Stop waiting early if the user closed that new Roblox window
            if let Some(new_pid) = pid {
                let still_alive = multi_instance::list_roblox_processes()
                    .iter()
                    .any(|p| p.pid == new_pid);
                if !still_alive {
                    break;
                }
            }
            if let Some((raw_json, token)) = guard.capture_current() {
                let info = fetch_authenticated_user(&token)
                    .map(|(uid, name, disp)| (Some(uid), name, disp))
                    .or_else(|| {
                        default_app_storage_path()
                            .and_then(|p| read_local_app_storage_user(&p))
                    });
                captured_session = Some((raw_json, token));
                resolved_user = info;
                std::thread::sleep(Duration::from_millis(1200));
                break;
            }
            std::thread::sleep(Duration::from_millis(800));
        }
    }

    Ok(LaunchOutcome {
        pid,
        hwnd,
        captured_session,
        resolved_user,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::crypto;

    #[test]
    fn validate_player_exe_rejects_wrong_name_or_tiny_stub() {
        let dir = std::env::temp_dir().join(format!("ram_ds4n_exe_test_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();

        let wrong_name = dir.join("RobloxStudioBeta.exe");
        std::fs::write(&wrong_name, vec![0u8; 1024]).unwrap();
        assert!(validate_player_exe(&wrong_name).is_err());

        let tiny_player = dir.join("RobloxPlayerBeta.exe");
        std::fs::write(&tiny_player, vec![0u8; 1024]).unwrap();
        assert!(validate_player_exe(&tiny_player).is_err());

        std::fs::write(&tiny_player, vec![0x4Du8; 5 * 1024 * 1024 + 16]).unwrap();
        assert!(validate_player_exe(&tiny_player).is_ok());

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn cookie_swap_guard_swaps_hides_captures_and_restores_original_on_drop() {
        let dir = std::env::temp_dir().join(format!("ram_ds4n_swap_test_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let cookie_file = dir.join("RobloxCookies.dat");

        let original_json =
            crypto::build_cookies_dat_from_roblosecurity("sample_session_main").unwrap();
        let alt_json =
            crypto::build_cookies_dat_from_roblosecurity("sample_session_alt_1").unwrap();
        std::fs::write(&cookie_file, &original_json).unwrap();

        {
            let _guard = CookieSwapGuard::prepare(&cookie_file, Some(&alt_json)).unwrap();
            let active_tok = crypto::extract_roblosecurity_from_cookies_dat(
                &std::fs::read_to_string(&cookie_file).unwrap(),
            )
            .unwrap();
            assert_eq!(active_tok, "sample_session_alt_1");
        }
        let restored_tok = crypto::extract_roblosecurity_from_cookies_dat(
            &std::fs::read_to_string(&cookie_file).unwrap(),
        )
        .unwrap();
        assert_eq!(restored_tok, "sample_session_main");

        {
            let guard = CookieSwapGuard::prepare(&cookie_file, None).unwrap();
            assert!(!cookie_file.exists());
            assert!(guard.capture_current().is_none());

            let new_login =
                crypto::build_cookies_dat_from_roblosecurity("sample_session_captured").unwrap();
            std::fs::write(&cookie_file, &new_login).unwrap();

            let (captured_json, captured_tok) = guard.capture_current().expect("must capture");
            assert_eq!(captured_tok, "sample_session_captured");
            assert_eq!(captured_json, new_login);
        }
        let restored_again = crypto::extract_roblosecurity_from_cookies_dat(
            &std::fs::read_to_string(&cookie_file).unwrap(),
        )
        .unwrap();
        assert_eq!(restored_again, "sample_session_main");

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn read_local_app_storage_parses_string_or_numeric_userid() {
        let dir = std::env::temp_dir().join(format!("ram_ds4n_appstorage_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("appStorage.json");

        std::fs::write(
            &file,
            r#"{"UserId":"55443322","Username":"ds4n_vn","DisplayName":"Ds4n"}"#,
        )
        .unwrap();
        let (uid, uname, dname) = read_local_app_storage_user(&file).expect("parse string uid");
        assert_eq!(uid, Some(55443322));
        assert_eq!(uname, "ds4n_vn");
        assert_eq!(dname, "Ds4n");

        let _ = std::fs::remove_dir_all(&dir);
    }
}
