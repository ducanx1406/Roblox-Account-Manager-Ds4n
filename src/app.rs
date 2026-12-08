use crate::crypto;
use crate::dialogs::{AddTab, ServerState};
use crate::models::{
    build_follow_launch_arg, now_unix_secs, parse_place_and_job, Account, AccountStore,
    AppSettings, PlaceTarget,
};
use crate::multi_instance::{self, MultiInstanceGuard, RobloxProcessInfo};
use crate::roblox::{self, PublicServer};
use crate::theme::{to_c32, ThemeConfig};
use crate::{APP_CREDIT, APP_NAME, APP_VERSION};
use eframe::egui::{self, Color32, CornerRadius, RichText, Sense, Stroke};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

pub enum WorkerEvent {
    Log(String),
    Banner(String),
    PlaceNameResolved(u64, String),
    AccountSessionCaptured {
        account_id: Option<String>,
        cookies_dat_json: String,
        roblosecurity: String,
        resolved_user: Option<(Option<u64>, String, String)>,
        resolved_from_api: bool,
        pid: Option<u32>,
    },
    AccountLaunched {
        account_id: String,
        username: String,
        pid: Option<u32>,
        hwnd: Option<isize>,
    },
    AccountImported(Account),
    ServersLoaded(Result<Vec<PublicServer>, String>),
    Finished(String),
}

struct WorkerFinishGuard {
    tx: mpsc::Sender<WorkerEvent>,
    ctx: egui::Context,
    message: Option<String>,
}

impl WorkerFinishGuard {
    fn new(tx: mpsc::Sender<WorkerEvent>, ctx: egui::Context, default_msg: &str) -> Self {
        Self {
            tx,
            ctx,
            message: Some(default_msg.to_string()),
        }
    }

    fn finish_with(mut self, msg: String) {
        self.message = Some(msg);
    }
}

impl Drop for WorkerFinishGuard {
    fn drop(&mut self) {
        if let Some(msg) = self.message.take() {
            let _ = self.tx.send(WorkerEvent::Finished(msg));
            self.ctx.request_repaint();
        }
    }
}

pub struct DataPaths {
    pub accounts_file: PathBuf,
    pub settings_file: PathBuf,
    pub theme_file: PathBuf,
}

impl DataPaths {
    pub fn resolve() -> Self {
        let dir = std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(|d| d.to_path_buf()))
            .unwrap_or_else(|| std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")));
        Self {
            accounts_file: dir.join("accounts.dat"),
            settings_file: dir.join("settings.json"),
            theme_file: dir.join("theme.json"),
        }
    }
}

pub struct RamDs4nApp {
    pub egui_ctx: egui::Context,
    pub paths: DataPaths,
    pub store: AccountStore,
    pub settings: AppSettings,
    pub theme: ThemeConfig,
    pub theme_dirty: bool,

    pub guard: Option<MultiInstanceGuard>,
    pub player_path: Option<PathBuf>,
    pub running_procs: Vec<RobloxProcessInfo>,
    pub pid_to_account: HashMap<u32, (String, String)>,
    pub pid_to_hwnd: HashMap<u32, isize>,
    last_proc_refresh: Instant,
    last_topmost_applied: Option<bool>,
    last_dark_bar_applied: Option<bool>,
    last_window_title: String,

    // Place name resolution
    pub current_place_name: String,
    last_queried_place_id: Option<u64>,
    place_edit_changed_at: Option<Instant>,

    // Selection & groups
    pub selected_ids: HashSet<String>,
    pub active_id: Option<String>,
    pub collapsed_groups: HashSet<String>,

    // Right-panel buffers & Account Utilities buffers
    pub edit_username: String,
    pub edit_password: String,
    pub show_edit_password: bool,
    pub edit_alias: String,
    pub edit_group: String,
    pub edit_description: String,
    pub move_group_modal: Option<(Vec<String>, String)>,
    pub confirm_remove_modal: Option<Vec<String>>,

    // Floating windows
    pub show_add_modal: bool,
    pub add_tab: AddTab,
    pub add_user: String,
    pub add_pass: String,
    pub add_alias: String,
    pub add_group: String,
    pub add_desc: String,
    pub add_bulk_text: String,
    pub add_cookie_text: String,

    pub show_account_utilities: bool,
    pub show_account_control: bool,
    pub show_theme_editor: bool,
    pub hex_inputs: [String; 15],

    pub show_server_list: bool,
    pub server_state: ServerState,

    pub show_settings: bool,
    pub show_about: bool,

    // Worker & logs
    pub tx: mpsc::Sender<WorkerEvent>,
    pub rx: mpsc::Receiver<WorkerEvent>,
    pub worker_busy: bool,
    pub worker_banner: String,
    pub cancel_flag: Arc<AtomicBool>,
    pub worker_handle: Option<JoinHandle<()>>,
    pub logs: Vec<String>,
}

impl Drop for RamDs4nApp {
    fn drop(&mut self) {
        self.cancel_flag.store(true, Ordering::SeqCst);
        if let Some(handle) = self.worker_handle.take() {
            let _ = handle.join();
        }
    }
}

impl RamDs4nApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let paths = DataPaths::resolve();
        let store = AccountStore::load_encrypted(&paths.accounts_file).unwrap_or_default();
        let settings = AppSettings::load_from(&paths.settings_file);
        let theme = ThemeConfig::load_from(&paths.theme_file);
        theme.apply_to_ctx(&cc.egui_ctx);

        let restored_orphan = roblox::default_cookies_dat_path()
            .is_some_and(|p| roblox::restore_orphan_hold_file(&p));

        let custom_p = settings.custom_player_path.as_deref().map(PathBuf::from);
        let player_path = roblox::discover_player_exe(custom_p.as_deref());
        let (tx, rx) = mpsc::channel();

        let initial_place_name = parse_place_and_job(&settings.saved_place_id, "")
            .place_id
            .and_then(|pid| {
                settings
                    .recent_games
                    .iter()
                    .find(|g| g.place_id == pid)
                    .map(|g| g.name.clone())
            })
            .unwrap_or_else(|| "Current Place".into());

        let mut app = Self {
            egui_ctx: cc.egui_ctx.clone(),
            paths,
            store,
            settings,
            hex_inputs: super::dialogs::build_hex_inputs(&theme),
            theme,
            theme_dirty: false,
            guard: None,
            player_path,
            running_procs: Vec::new(),
            pid_to_account: HashMap::new(),
            pid_to_hwnd: HashMap::new(),
            last_proc_refresh: Instant::now() - Duration::from_secs(10),
            last_topmost_applied: None,
            last_dark_bar_applied: None,
            last_window_title: String::new(),
            current_place_name: initial_place_name,
            last_queried_place_id: None,
            place_edit_changed_at: Some(Instant::now() - Duration::from_secs(1)),
            selected_ids: HashSet::new(),
            active_id: None,
            collapsed_groups: HashSet::new(),
            edit_username: String::new(),
            edit_password: String::new(),
            show_edit_password: false,
            edit_alias: String::new(),
            edit_group: "Default".into(),
            edit_description: String::new(),
            move_group_modal: None,
            confirm_remove_modal: None,
            show_add_modal: false,
            add_tab: AddTab::SingleUserPass,
            add_user: String::new(),
            add_pass: String::new(),
            add_alias: String::new(),
            add_group: "Default".into(),
            add_desc: String::new(),
            add_bulk_text: String::new(),
            add_cookie_text: String::new(),
            show_account_utilities: false,
            show_account_control: false,
            show_theme_editor: false,
            show_server_list: false,
            server_state: ServerState::Idle,
            show_settings: false,
            show_about: false,
            tx,
            rx,
            worker_busy: false,
            worker_banner: String::new(),
            cancel_flag: Arc::new(AtomicBool::new(false)),
            worker_handle: None,
            logs: Vec::new(),
        };

        app.append_log(&format!(
            "{APP_NAME} v{APP_VERSION} • cre: {APP_CREDIT} (Direct Roblox Client Edition)."
        ));
        if restored_orphan {
            app.append_log("Đã khôi phục phiên RobloxCookies.dat gốc từ lần chạy trước.");
        }
        app.try_enable_guard(false);
        if let Some(p) = &app.player_path {
            app.append_log(&format!("Roblox client: {}", p.display()));
        } else {
            app.append_log("Chưa tìm thấy RobloxPlayerBeta.exe. Hãy chọn trong Cài đặt (⚙).");
        }
        if let Some(first) = app.store.accounts.first().cloned() {
            app.select_single_account(&first);
        }
        app.refresh_processes();
        app
    }

    pub fn append_log(&mut self, msg: &str) {
        let secs_today = now_unix_secs().wrapping_add(7 * 3600) % 86_400;
        let h = secs_today / 3600;
        let m = (secs_today % 3600) / 60;
        let s = secs_today % 60;
        self.logs.push(format!("{h:02}:{m:02}:{s:02}  {msg}"));
        if self.logs.len() > 250 {
            self.logs.drain(0..(self.logs.len() - 250));
        }
    }

    pub fn save_accounts(&mut self) {
        if let Err(e) = self.store.save_encrypted(&self.paths.accounts_file) {
            self.append_log(&format!("Lỗi lưu accounts.dat: {e}"));
        }
    }

    pub fn save_settings(&mut self) {
        if let Err(e) = self.settings.save_to(&self.paths.settings_file) {
            self.append_log(&format!("Lỗi lưu settings.json: {e}"));
        }
    }

    pub fn try_enable_guard(&mut self, force_close_roblox: bool) {
        if let Some(g) = &self.guard {
            if g.is_active() {
                return;
            }
        }
        self.guard = None;
        if force_close_roblox && multi_instance::is_event_held_by_roblox() {
            let closed = multi_instance::stop_all_roblox();
            if closed > 0 {
                self.append_log(&format!(
                    "Đã đóng {closed} cửa sổ Roblox mở trước để kích hoạt Multi-Instance."
                ));
            }
        }
        match MultiInstanceGuard::acquire() {
            Ok(g) => {
                self.guard = Some(g);
                self.append_log("Multi-Instance Lock: ON.");
            }
            Err(e) => {
                self.append_log(&format!("Multi-Instance Lock OFF: {e}"));
            }
        }
    }

    pub fn refresh_processes(&mut self) {
        self.running_procs = multi_instance::list_roblox_processes();
        let alive: HashSet<u32> = self.running_procs.iter().map(|p| p.pid).collect();
        self.pid_to_account.retain(|pid, _| alive.contains(pid));
        self.pid_to_hwnd.retain(|pid, _| alive.contains(pid));

        if let Some(g) = &self.guard {
            if !g.is_active() {
                self.guard = None;
                self.append_log("Khóa Multi-Instance bị nhả — bấm [Multi: OFF] để bật lại.");
            }
        }
    }

    pub fn select_single_account(&mut self, acc: &Account) {
        self.selected_ids.clear();
        self.selected_ids.insert(acc.id.clone());
        self.load_inspector_from(acc);
    }

    pub fn load_inspector_from(&mut self, acc: &Account) {
        self.active_id = Some(acc.id.clone());
        self.edit_username = acc.username.clone();
        self.edit_password = acc.password.clone();
        self.edit_alias = acc.alias.clone();
        self.edit_group = acc.group.clone();
        self.edit_description = acc.description.clone();
        if !acc.saved_place_id.is_empty() {
            if self.settings.saved_place_id != acc.saved_place_id {
                self.settings.saved_place_id = acc.saved_place_id.clone();
                self.place_edit_changed_at = Some(Instant::now());
            }
            self.settings.saved_job_id = acc.saved_job_id.clone();
        } else if !acc.saved_job_id.is_empty() {
            self.settings.saved_job_id = acc.saved_job_id.clone();
        }
    }

    pub fn clear_inspector(&mut self) {
        self.active_id = None;
        self.edit_username.clear();
        self.edit_password.clear();
        self.edit_alias.clear();
        self.edit_group = "Default".into();
        self.edit_description.clear();
    }

    pub fn upsert_imported_account(&mut self, imported: Account) -> Account {
        let existing_idx = imported
            .user_id
            .and_then(|u| self.store.accounts.iter().position(|a| a.user_id == Some(u)))
            .or_else(|| {
                if imported.username.is_empty() {
                    None
                } else {
                    self.store
                        .accounts
                        .iter()
                        .position(|a| a.username.eq_ignore_ascii_case(&imported.username))
                }
            });

        let saved = if let Some(idx) = existing_idx {
            let existing = &mut self.store.accounts[idx];
            if !imported.username.is_empty() {
                existing.username = imported.username;
            }
            if !imported.display_name.is_empty() {
                existing.display_name = imported.display_name;
            }
            if imported.user_id.is_some() {
                existing.user_id = imported.user_id;
            }
            if imported.cookies_dat_json.is_some() {
                existing.cookies_dat_json = imported.cookies_dat_json;
            }
            if imported.roblosecurity.is_some() {
                existing.roblosecurity = imported.roblosecurity;
            }
            existing.last_used_unix = now_unix_secs();
            existing.clone()
        } else {
            self.store.accounts.push(imported.clone());
            imported
        };

        self.save_accounts();
        self.select_single_account(&saved);
        saved
    }

    pub fn browse_player_exe(&mut self) {
        let mut dlg = rfd::FileDialog::new()
            .set_title("Chọn file RobloxPlayerBeta.exe")
            .add_filter("Roblox Player", &["exe"]);
        if let Some(cur) = &self.player_path {
            if let Some(parent) = cur.parent() {
                dlg = dlg.set_directory(parent);
            }
        }
        if let Some(picked) = dlg.pick_file() {
            match roblox::validate_player_exe(&picked) {
                Ok(()) => {
                    self.settings.custom_player_path = Some(picked.to_string_lossy().to_string());
                    self.player_path = Some(picked.clone());
                    self.save_settings();
                    self.append_log(&format!("Đã lưu đường dẫn Roblox: {}", picked.display()));
                }
                Err(reason) => {
                    self.append_log(&format!("File không hợp lệ: {reason}"));
                }
            }
        }
    }

    pub fn ordered_accounts(&self) -> Vec<Account> {
        let mut list = self.store.accounts.clone();
        if self.settings.show_groups {
            list.sort_by(|a, b| a.group.cmp(&b.group));
        }
        list
    }

    pub fn selected_accounts_list(&self) -> Vec<Account> {
        self.ordered_accounts()
            .into_iter()
            .filter(|a| self.selected_ids.contains(&a.id))
            .collect()
    }

    fn known_session_tokens(&self) -> HashSet<String> {
        self.store
            .accounts
            .iter()
            .filter_map(|a| a.roblosecurity.clone())
            .filter(|s| !s.is_empty())
            .collect()
    }

    fn set_new_worker(&mut self, handle: JoinHandle<()>) {
        if let Some(prev) = self.worker_handle.take() {
            if prev.is_finished() {
                let _ = prev.join();
            }
        }
        self.worker_handle = Some(handle);
    }

    fn maybe_query_place_name(&mut self) {
        let Some(changed_at) = self.place_edit_changed_at else {
            return;
        };
        if changed_at.elapsed() < Duration::from_millis(400) {
            return;
        }
        self.place_edit_changed_at = None;
        let Some(pid) = parse_place_and_job(&self.settings.saved_place_id, "").place_id else {
            return;
        };
        if self.last_queried_place_id == Some(pid) {
            return;
        }
        self.last_queried_place_id = Some(pid);
        let tx = self.tx.clone();
        let ctx = self.egui_ctx.clone();
        std::thread::spawn(move || {
            if let Some(name) = roblox::fetch_place_name(pid) {
                let _ = tx.send(WorkerEvent::PlaceNameResolved(pid, name));
                ctx.request_repaint();
            }
        });
    }

    fn ensure_ready_for_launch(&mut self) -> Option<PathBuf> {
        if self.worker_busy {
            self.append_log("Đang có tiến trình chạy. Hãy đợi hoặc bấm Stop.");
            return None;
        }
        self.try_enable_guard(self.running_procs.is_empty());
        if self.guard.is_none() {
            self.append_log("Khóa Multi-Instance đang TẮT! Bấm nút [Multi: OFF] ở góc trên để bật khóa trước.");
            return None;
        }
        if self.player_path.is_none() {
            let custom_p = self.settings.custom_player_path.as_deref().map(PathBuf::from);
            self.player_path = roblox::discover_player_exe(custom_p.as_deref());
        }
        let Some(exe) = self.player_path.clone() else {
            self.append_log("Không tìm thấy RobloxPlayerBeta.exe! Vui lòng chọn đường dẫn.");
            self.browse_player_exe();
            return self.player_path.clone();
        };
        Some(exe)
    }

    pub fn launch_accounts(&mut self, accounts: Vec<Account>, join_place: bool) {
        if accounts.is_empty() {
            self.append_log("Chưa chọn tài khoản nào!");
            return;
        }
        let Some(exe) = self.ensure_ready_for_launch() else {
            return;
        };

        let global_target = if join_place {
            let t = parse_place_and_job(&self.settings.saved_place_id, &self.settings.saved_job_id);
            let Some(pid) = t.place_id else {
                self.append_log("Place ID không hợp lệ!");
                return;
            };
            let pname = self.current_place_name.clone();
            self.settings.record_recent_game(pid, &pname);
            self.save_settings();
            Some(t)
        } else {
            None
        };

        let shuffle = self.settings.shuffle_job_id;
        self.worker_busy = true;
        self.cancel_flag = Arc::new(AtomicBool::new(false));
        let cancel = self.cancel_flag.clone();
        let tx = self.tx.clone();
        let ctx = self.egui_ctx.clone();
        let mut known_tokens = self.known_session_tokens();
        let auto_fill = self.settings.auto_fill_enabled;
        let auto_fill_delay = self.settings.auto_fill_delay_ms;
        let rel_x = self.settings.login_box_rel_x;
        let rel_y = self.settings.login_box_rel_y;
        let between_delay = self.settings.launch_delay_secs;
        let total = accounts.len();

        let handle = std::thread::spawn(move || {
            let finish_guard =
                WorkerFinishGuard::new(tx.clone(), ctx.clone(), "Đã hoàn tất tiến trình mở Roblox.");
            let mut opened = 0usize;

            for (idx, acc) in accounts.into_iter().enumerate() {
                if cancel.load(Ordering::Relaxed) {
                    let _ = tx.send(WorkerEvent::Log("Đã hủy mở hàng loạt.".into()));
                    ctx.request_repaint();
                    break;
                }

                let mut per_acc_target: Option<PlaceTarget> = if join_place {
                    if !acc.saved_place_id.trim().is_empty() {
                        let custom_t = parse_place_and_job(&acc.saved_place_id, &acc.saved_job_id);
                        if custom_t.place_id.is_some() {
                            Some(custom_t)
                        } else {
                            global_target.clone()
                        }
                    } else {
                        global_target.clone()
                    }
                } else {
                    None
                };

                // Shuffle random server when enabled and no explicit Job ID / VIP code is set
                if shuffle {
                    if let Some(ref mut t) = per_acc_target {
                        if t.job_id.is_none() && t.private_server_link_code.is_none() {
                            if let Some(pid) = t.place_id {
                                if let Ok(servers) = roblox::fetch_public_servers(pid) {
                                    if !servers.is_empty() {
                                        let pick =
                                            (now_unix_secs() as usize + idx) % servers.len();
                                        t.job_id = Some(servers[pick].id.clone());
                                    }
                                }
                            }
                        }
                    }
                }

                let label = if acc.username.is_empty() {
                    acc.alias.clone()
                } else {
                    acc.username.clone()
                };
                let prefix = format!("[{}/{}] {}", idx + 1, total, label);
                let _ = tx.send(WorkerEvent::Banner(format!("{prefix}: Đang mở Roblox...")));
                ctx.request_repaint();

                let capture_wait = if acc.has_session() { 0 } else { 150 };
                let tx_prog = tx.clone();
                let ctx_prog = ctx.clone();
                let prefix_cl = prefix.clone();

                match roblox::launch_account_instance(
                    &exe,
                    Some(&acc),
                    per_acc_target.as_ref(),
                    None,
                    &known_tokens,
                    auto_fill,
                    auto_fill_delay,
                    rel_x,
                    rel_y,
                    capture_wait,
                    &cancel,
                    |step| {
                        let _ = tx_prog.send(WorkerEvent::Banner(format!("{prefix_cl}: {step}")));
                        ctx_prog.request_repaint();
                    },
                ) {
                    Ok(outcome) => {
                        if outcome.pid.is_some() {
                            opened += 1;
                        }
                        let _ = tx.send(WorkerEvent::AccountLaunched {
                            account_id: acc.id.clone(),
                            username: label.clone(),
                            pid: outcome.pid,
                            hwnd: outcome.hwnd,
                        });
                        if let Some((cookies_dat_json, roblosecurity)) = outcome.captured_session {
                            known_tokens.insert(roblosecurity.clone());
                            let _ = tx.send(WorkerEvent::AccountSessionCaptured {
                                account_id: Some(acc.id.clone()),
                                cookies_dat_json,
                                roblosecurity,
                                resolved_user: outcome.resolved_user,
                                resolved_from_api: outcome.resolved_from_api,
                                pid: outcome.pid,
                            });
                        }
                        ctx.request_repaint();
                    }
                    Err(err) => {
                        let _ = tx.send(WorkerEvent::Log(format!("{prefix}: {err}")));
                        ctx.request_repaint();
                    }
                }

                if idx + 1 < total && !cancel.load(Ordering::Relaxed) {
                    for sec_left in (1..=between_delay).rev() {
                        if cancel.load(Ordering::Relaxed) {
                            break;
                        }
                        let _ = tx.send(WorkerEvent::Banner(format!(
                            "Đã mở {}/{} — chờ {sec_left}s...",
                            idx + 1,
                            total
                        )));
                        ctx.request_repaint();
                        for _ in 0..8 {
                            if cancel.load(Ordering::Relaxed) {
                                break;
                            }
                            std::thread::sleep(Duration::from_millis(125));
                        }
                    }
                }
            }
            finish_guard.finish_with(format!("Hoàn tất mở {opened}/{total} cửa sổ Roblox."));
        });
        self.set_new_worker(handle);
    }

    pub fn follow_target_user(&mut self, accounts: Vec<Account>) {
        let target_username = self.settings.saved_follow_user.trim().to_string();
        if target_username.is_empty() {
            self.append_log("Chưa nhập Username người chơi cần Follow!");
            return;
        }
        if accounts.is_empty() {
            self.append_log("Hãy chọn ít nhất 1 tài khoản để Follow!");
            return;
        }
        let Some(exe) = self.ensure_ready_for_launch() else {
            return;
        };
        self.save_settings();

        self.worker_busy = true;
        self.cancel_flag = Arc::new(AtomicBool::new(false));
        let cancel = self.cancel_flag.clone();
        let tx = self.tx.clone();
        let ctx = self.egui_ctx.clone();
        let mut known_tokens = self.known_session_tokens();
        let auth_cookie = accounts
            .iter()
            .find_map(|a| a.roblosecurity.clone())
            .or_else(|| {
                self.store
                    .accounts
                    .iter()
                    .find_map(|a| a.roblosecurity.clone())
            });
        let auto_fill = self.settings.auto_fill_enabled;
        let auto_fill_delay = self.settings.auto_fill_delay_ms;
        let rel_x = self.settings.login_box_rel_x;
        let rel_y = self.settings.login_box_rel_y;
        let between_delay = self.settings.launch_delay_secs;

        let handle = std::thread::spawn(move || {
            let finish_guard =
                WorkerFinishGuard::new(tx.clone(), ctx.clone(), "Đã kết thúc lệnh Follow.");
            let _ = tx.send(WorkerEvent::Banner(format!(
                "Đang tìm người chơi '{target_username}'..."
            )));
            ctx.request_repaint();

            let target_uid = match roblox::resolve_username_to_id(&target_username) {
                Ok(id) => id,
                Err(e) => {
                    finish_guard.finish_with(e);
                    return;
                }
            };

            let (p_place, p_job) =
                roblox::fetch_user_presence(target_uid, auth_cookie.as_deref())
                    .unwrap_or((None, None));
            let follow_arg = build_follow_launch_arg(target_uid, p_place, p_job.as_deref());

            let total = accounts.len();
            let mut opened = 0usize;
            for (idx, acc) in accounts.into_iter().enumerate() {
                if cancel.load(Ordering::Relaxed) {
                    break;
                }
                let tx_p = tx.clone();
                let ctx_p = ctx.clone();
                let label = acc.username.clone();
                match roblox::launch_account_instance(
                    &exe,
                    Some(&acc),
                    None,
                    Some(&follow_arg),
                    &known_tokens,
                    auto_fill,
                    auto_fill_delay,
                    rel_x,
                    rel_y,
                    if acc.has_session() { 0 } else { 150 },
                    &cancel,
                    |step| {
                        let _ = tx_p.send(WorkerEvent::Banner(format!(
                            "[{}/{}] Follow -> {step}",
                            idx + 1,
                            total
                        )));
                        ctx_p.request_repaint();
                    },
                ) {
                    Ok(outcome) => {
                        if outcome.pid.is_some() {
                            opened += 1;
                        }
                        let _ = tx.send(WorkerEvent::AccountLaunched {
                            account_id: acc.id.clone(),
                            username: label,
                            pid: outcome.pid,
                            hwnd: outcome.hwnd,
                        });
                        if let Some((cdat, tok)) = outcome.captured_session {
                            known_tokens.insert(tok.clone());
                            let _ = tx.send(WorkerEvent::AccountSessionCaptured {
                                account_id: Some(acc.id.clone()),
                                cookies_dat_json: cdat,
                                roblosecurity: tok,
                                resolved_user: outcome.resolved_user,
                                resolved_from_api: outcome.resolved_from_api,
                                pid: outcome.pid,
                            });
                        }
                        ctx.request_repaint();
                    }
                    Err(e) => {
                        let _ = tx.send(WorkerEvent::Log(format!("Follow lỗi: {e}")));
                        ctx.request_repaint();
                    }
                }
                if idx + 1 < total && !cancel.load(Ordering::Relaxed) {
                    std::thread::sleep(Duration::from_secs(between_delay));
                }
            }
            finish_guard.finish_with(format!(
                "Đã mở {opened}/{total} acc Follow '{target_username}'."
            ));
        });
        self.set_new_worker(handle);
    }

    pub fn launch_blank_and_capture(&mut self, capture_into_account_id: Option<String>) {
        let Some(exe) = self.ensure_ready_for_launch() else {
            return;
        };
        self.worker_busy = true;
        self.cancel_flag = Arc::new(AtomicBool::new(false));
        let cancel = self.cancel_flag.clone();
        let tx = self.tx.clone();
        let ctx = self.egui_ctx.clone();
        let known_tokens = self.known_session_tokens();

        let handle = std::thread::spawn(move || {
            let finish_guard = WorkerFinishGuard::new(
                tx.clone(),
                ctx.clone(),
                "Đã kết thúc mở cửa sổ Roblox trắng.",
            );
            let _ = tx.send(WorkerEvent::Banner(
                "Đang mở Roblox trắng để đăng nhập...".into(),
            ));
            ctx.request_repaint();

            let tx_p = tx.clone();
            let ctx_p = ctx.clone();
            match roblox::launch_account_instance(
                &exe,
                None,
                None,
                None,
                &known_tokens,
                false,
                0,
                0.5,
                0.41,
                180,
                &cancel,
                |msg| {
                    let _ = tx_p.send(WorkerEvent::Banner(msg.to_string()));
                    ctx_p.request_repaint();
                },
            ) {
                Ok(outcome) => {
                    if let Some((cookies_dat_json, roblosecurity)) = outcome.captured_session {
                        let _ = tx.send(WorkerEvent::AccountSessionCaptured {
                            account_id: capture_into_account_id,
                            cookies_dat_json,
                            roblosecurity,
                            resolved_user: outcome.resolved_user,
                            resolved_from_api: outcome.resolved_from_api,
                            pid: outcome.pid,
                        });
                        ctx.request_repaint();
                        finish_guard.finish_with(
                            "Đã bắt và lưu phiên tài khoản từ cửa sổ Roblox!".into(),
                        );
                    } else {
                        finish_guard
                            .finish_with("Đã mở cửa sổ Roblox trắng.".into());
                    }
                }
                Err(e) => {
                    finish_guard.finish_with(format!("Lỗi mở Roblox: {e}"));
                }
            }
        });
        self.set_new_worker(handle);
    }

    pub fn request_local_account_import(&mut self) {
        if self.worker_busy {
            self.append_log("Đang có tác vụ chạy, vui lòng đợi.");
            return;
        }
        self.worker_busy = true;
        self.worker_banner = "Đang đọc phiên Roblox trên máy...".into();
        let tx = self.tx.clone();
        let ctx = self.egui_ctx.clone();

        let handle = std::thread::spawn(move || {
            let finish_guard =
                WorkerFinishGuard::new(tx.clone(), ctx.clone(), "Đã kiểm tra phiên trên máy.");
            match roblox::import_current_local_account() {
                Ok(acc) => {
                    let uname = acc.username.clone();
                    let _ = tx.send(WorkerEvent::AccountImported(acc));
                    ctx.request_repaint();
                    finish_guard.finish_with(format!(
                        "Đã hút tài khoản '{uname}' đang đăng nhập sẵn trên máy!"
                    ));
                }
                Err(e) => finish_guard.finish_with(e),
            }
        });
        self.set_new_worker(handle);
    }

    pub fn request_cookie_batch_import(&mut self, lines: Vec<String>, group: String) {
        if self.worker_busy || lines.is_empty() {
            return;
        }
        self.worker_busy = true;
        self.cancel_flag = Arc::new(AtomicBool::new(false));
        let cancel = self.cancel_flag.clone();
        let tx = self.tx.clone();
        let ctx = self.egui_ctx.clone();
        let grp = if group.trim().is_empty() {
            "Default".to_string()
        } else {
            group.trim().to_string()
        };

        let handle = std::thread::spawn(move || {
            let finish_guard =
                WorkerFinishGuard::new(tx.clone(), ctx.clone(), "Đã hoàn tất nhập cookie.");
            let total = lines.len();
            let mut ok_count = 0usize;

            for (i, raw) in lines.into_iter().enumerate() {
                if cancel.load(Ordering::Relaxed) {
                    break;
                }
                let _ = tx.send(WorkerEvent::Banner(format!(
                    "Đang kiểm tra cookie [{}/{}]...",
                    i + 1,
                    total
                )));
                ctx.request_repaint();

                let Ok(clean) = crypto::clean_roblosecurity_token(&raw) else {
                    continue;
                };
                let Ok(cookies_dat) = crypto::build_cookies_dat_from_roblosecurity(&clean) else {
                    continue;
                };
                let (uid, uname, dname) = roblox::fetch_authenticated_user(&clean)
                    .map(|(id, n, d)| (Some(id), n, d))
                    .unwrap_or_else(|| (None, format!("CookieAcc_{}", i + 1), String::new()));

                let mut acc = Account::new_credentials(&uname, "");
                acc.display_name = dname;
                acc.user_id = uid;
                acc.group = grp.clone();
                acc.cookies_dat_json = Some(cookies_dat);
                acc.roblosecurity = Some(clean);

                let _ = tx.send(WorkerEvent::AccountImported(acc));
                ctx.request_repaint();
                ok_count += 1;
            }
            finish_guard.finish_with(format!("Đã nhập {ok_count}/{total} cookie."));
        });
        self.set_new_worker(handle);
    }

    pub fn trigger_manual_autofill_on_running(&mut self, acc: &Account) {
        if self.worker_busy {
            self.append_log("Đang có tiến trình chạy, vui lòng đợi.");
            return;
        }
        if acc.username.is_empty() {
            self.append_log("Tài khoản chưa có Username.");
            return;
        }
        let target_hwnd = self
            .pid_to_account
            .iter()
            .find(|(_, (id, _))| id == &acc.id)
            .and_then(|(pid, _)| {
                self.pid_to_hwnd
                    .get(pid)
                    .copied()
                    .or_else(|| roblox::find_window_for_pid(*pid))
            })
            .or_else(|| {
                self.running_procs
                    .last()
                    .and_then(|p| roblox::find_window_for_pid(p.pid))
            });

        let Some(hwnd) = target_hwnd else {
            self.append_log("Không tìm thấy cửa sổ Roblox đang mở.");
            return;
        };

        let u = acc.username.clone();
        let p = acc.password.clone();
        let rx = self.settings.login_box_rel_x;
        let ry = self.settings.login_box_rel_y;
        let tx = self.tx.clone();
        let ctx = self.egui_ctx.clone();
        std::thread::spawn(move || {
            match roblox::fill_login_fields(hwnd, &u, &p, rx, ry) {
                Ok(()) => {
                    let _ = tx.send(WorkerEvent::Log(format!("Đã điền User:Pass cho '{u}'.")));
                }
                Err(e) => {
                    let _ = tx.send(WorkerEvent::Log(format!("Auto-Fill: {e}")));
                }
            }
            ctx.request_repaint();
        });
    }

    pub fn request_public_servers(&mut self) {
        let target = parse_place_and_job(&self.settings.saved_place_id, "");
        let Some(place_id) = target.place_id else {
            self.server_state = ServerState::Error("Place ID không hợp lệ.".into());
            return;
        };
        self.server_state = ServerState::Loading;
        let tx = self.tx.clone();
        let ctx = self.egui_ctx.clone();
        std::thread::spawn(move || {
            let res = roblox::fetch_public_servers(place_id);
            let _ = tx.send(WorkerEvent::ServersLoaded(res));
            ctx.request_repaint();
        });
    }

    fn drain_worker_events(&mut self) {
        while let Ok(ev) = self.rx.try_recv() {
            match ev {
                WorkerEvent::Log(m) => self.append_log(&m),
                WorkerEvent::Banner(b) => self.worker_banner = b,
                WorkerEvent::PlaceNameResolved(pid, name) => {
                    if parse_place_and_job(&self.settings.saved_place_id, "").place_id == Some(pid)
                    {
                        self.current_place_name = name;
                    }
                }
                WorkerEvent::AccountImported(acc) => {
                    self.upsert_imported_account(acc);
                }
                WorkerEvent::AccountLaunched {
                    account_id,
                    username,
                    pid,
                    hwnd,
                } => {
                    if let Some(acc) = self
                        .store
                        .accounts
                        .iter_mut()
                        .find(|a| a.id == account_id)
                    {
                        acc.last_used_unix = now_unix_secs();
                    }
                    if let Some(p) = pid {
                        self.pid_to_account
                            .insert(p, (account_id, username.clone()));
                        if let Some(h) = hwnd {
                            self.pid_to_hwnd.insert(p, h);
                        }
                        self.append_log(&format!("Đã mở '{username}' (PID {p})."));
                    }
                    self.save_accounts();
                    self.refresh_processes();
                }
                WorkerEvent::AccountSessionCaptured {
                    account_id,
                    cookies_dat_json,
                    roblosecurity,
                    resolved_user,
                    resolved_from_api,
                    pid,
                } => {
                    let (uid, uname, dname) =
                        resolved_user.unwrap_or((None, String::new(), String::new()));

                    let target_idx = if let Some(id) = &account_id {
                        self.store.accounts.iter().position(|a| &a.id == id)
                    } else if let Some(u) = uid {
                        self.store.accounts.iter().position(|a| a.user_id == Some(u))
                    } else if !uname.is_empty() {
                        self.store
                            .accounts
                            .iter()
                            .position(|a| a.username.eq_ignore_ascii_case(&uname))
                    } else {
                        None
                    };

                    let final_acc = if let Some(idx) = target_idx {
                        let a = &mut self.store.accounts[idx];
                        if !uname.is_empty() && (resolved_from_api || a.username.is_empty()) {
                            a.username = uname;
                        }
                        if !dname.is_empty() && (resolved_from_api || a.display_name.is_empty()) {
                            a.display_name = dname;
                        }
                        if uid.is_some() && (resolved_from_api || a.user_id.is_none()) {
                            a.user_id = uid;
                        }
                        a.cookies_dat_json = Some(cookies_dat_json);
                        a.roblosecurity = Some(roblosecurity);
                        a.last_used_unix = now_unix_secs();
                        a.clone()
                    } else {
                        let name = if !uname.is_empty() {
                            uname
                        } else if let Some(u) = uid {
                            format!("RobloxUser_{u}")
                        } else {
                            format!("Account_{}", self.store.accounts.len() + 1)
                        };
                        let mut a = Account::new_credentials(&name, "");
                        a.display_name = if dname.is_empty() {
                            name.clone()
                        } else {
                            dname
                        };
                        a.user_id = uid;
                        a.cookies_dat_json = Some(cookies_dat_json);
                        a.roblosecurity = Some(roblosecurity);
                        self.store.accounts.push(a.clone());
                        a
                    };

                    if let Some(p) = pid {
                        self.pid_to_account
                            .insert(p, (final_acc.id.clone(), final_acc.username.clone()));
                    }
                    self.save_accounts();
                    self.select_single_account(&final_acc);
                    self.append_log(&format!(
                        "Đã lưu phiên cho '{}' — từ lần sau mở thẳng không cần gõ mật khẩu!",
                        final_acc.username
                    ));
                }
                WorkerEvent::ServersLoaded(res) => match res {
                    Ok(list) => self.server_state = ServerState::Ready(list),
                    Err(e) => self.server_state = ServerState::Error(e),
                },
                WorkerEvent::Finished(summary) => {
                    self.worker_busy = false;
                    self.worker_banner.clear();
                    self.append_log(&summary);
                    self.refresh_processes();
                }
            }
        }
    }
}

impl eframe::App for RamDs4nApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.drain_worker_events();
        self.maybe_query_place_name();

        if self.theme_dirty {
            self.theme.apply_to_ctx(ctx);
            let _ = self.theme.save_to(&self.paths.theme_file);
            self.last_dark_bar_applied = None;
            self.theme_dirty = false;
        }

        if self.last_dark_bar_applied != Some(self.theme.dark_top_bar) {
            roblox::apply_process_dark_titlebar(self.theme.dark_top_bar);
            self.last_dark_bar_applied = Some(self.theme.dark_top_bar);
        }

        // Keep window title clean & show live worker status without deforming the compact RAM form!
        let desired_title = if self.worker_busy && !self.worker_banner.is_empty() {
            format!("{APP_NAME} • cre: {APP_CREDIT} — {}", self.worker_banner)
        } else {
            format!("{APP_NAME} • cre: {APP_CREDIT}")
        };
        if self.last_window_title != desired_title {
            ctx.send_viewport_cmd(egui::ViewportCommand::Title(desired_title.clone()));
            self.last_window_title = desired_title;
        }

        let desired_topmost = self.settings.keep_on_top && !self.worker_busy;
        if self.last_topmost_applied != Some(desired_topmost) {
            ctx.send_viewport_cmd(egui::ViewportCommand::WindowLevel(if desired_topmost {
                egui::WindowLevel::AlwaysOnTop
            } else {
                egui::WindowLevel::Normal
            }));
            self.last_topmost_applied = Some(desired_topmost);
        }

        if self.last_proc_refresh.elapsed() >= Duration::from_millis(1500) {
            self.refresh_processes();
            self.last_proc_refresh = Instant::now();
        }
        if self.worker_busy || self.place_edit_changed_at.is_some() {
            ctx.request_repaint_after(Duration::from_millis(120));
        } else {
            ctx.request_repaint_after(Duration::from_millis(1500));
        }

        // RIGHT FIXED COLUMN (274px — exact classic RAM right-side control grid)
        egui::SidePanel::right("ram_classic_right_panel")
            .resizable(false)
            .exact_width(284.0)
            .frame(
                egui::Frame::NONE
                    .fill(to_c32(self.theme.window_bg))
                    .inner_margin(egui::Margin {
                        left: 4,
                        right: 10,
                        top: 8,
                        bottom: 8,
                    }),
            )
            .show(ctx, |ui| {
                self.render_classic_right_column(ui);
            });

        // LEFT CENTRAL PANEL (AccountsView + Bottom Bar — exact classic RAM left side)
        egui::CentralPanel::default()
            .frame(
                egui::Frame::NONE
                    .fill(to_c32(self.theme.window_bg))
                    .inner_margin(egui::Margin {
                        left: 10,
                        right: 4,
                        top: 10,
                        bottom: 8,
                    }),
            )
            .show(ctx, |ui| {
                self.render_classic_left_column(ui);
            });

        super::dialogs::render_all_dialogs(self, ctx);
    }
}

impl RamDs4nApp {
    fn render_classic_left_column(&mut self, ui: &mut egui::Ui) {
        let acc_bg = to_c32(self.theme.account_bg);
        let acc_fg = to_c32(self.theme.account_fg);
        let hdr_bg = to_c32(self.theme.header_bg);
        let hdr_fg = to_c32(self.theme.header_fg);
        let grp_col = to_c32(self.theme.group_header_color);
        let accent = to_c32(self.theme.accent);
        let border = to_c32(self.theme.border_color);
        let radius = CornerRadius::same(self.theme.corner_radius);

        // Reserve 29px at bottom for `[Add Account ▾] [Remove] [ ] Hide Usernames [Launch Roblox ▾] [Launch All]`
        let list_height = (ui.available_height() - 31.0).max(120.0);
        let ordered = self.ordered_accounts();

        let mut acc_running_pid: HashMap<String, u32> = HashMap::new();
        for (pid, (aid, _)) in &self.pid_to_account {
            acc_running_pid.insert(aid.clone(), *pid);
        }

        let mut action_to_launch: Option<(Vec<Account>, bool)> = None;
        let mut action_relogin_id: Option<String> = None;
        let mut action_autofill_acc: Option<Account> = None;
        let mut action_sort_alpha = false;

        // Keyboard Ctrl+A inside list selects all accounts
        if ui.input(|i| i.modifiers.ctrl && i.key_pressed(egui::Key::A))
            && !ui.ctx().wants_keyboard_input()
        {
            for a in &ordered {
                self.selected_ids.insert(a.id.clone());
            }
        }

        // ACCOUNTS LIST BOX (exact look of screenshot!)
        egui::Frame::NONE
            .fill(acc_bg)
            .stroke(Stroke::new(1.0_f32, Color32::from_rgb(105, 105, 105)))
            .corner_radius(radius)
            .inner_margin(egui::Margin::ZERO)
            .show(ui, |ui| {
                ui.set_min_height(list_height);
                ui.set_max_height(list_height);
                ui.set_width(ui.available_width());

                // White Header Strip: `Username | Alias | Description`
                if self.theme.show_headers {
                    let col_u = if self.settings.hide_usernames { 80.0 } else { 130.0 };
                    let col_a = 115.0;

                    egui::Frame::NONE
                        .fill(hdr_bg)
                        .inner_margin(egui::Margin::symmetric(6, 3))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 0.0;
                                ui.add_sized(
                                    [col_u, 16.0],
                                    egui::Label::new(
                                        RichText::new("Username").size(12.0).color(hdr_fg),
                                    )
                                    .truncate(),
                                );
                                draw_header_divider(ui);
                                ui.add_space(6.0);
                                ui.add_sized(
                                    [col_a - 6.0, 16.0],
                                    egui::Label::new(
                                        RichText::new("Alias").size(12.0).color(hdr_fg),
                                    )
                                    .truncate(),
                                );
                                draw_header_divider(ui);
                                ui.add_space(6.0);
                                ui.add(
                                    egui::Label::new(
                                        RichText::new("Description").size(12.0).color(hdr_fg),
                                    )
                                    .truncate(),
                                );
                            });
                        });
                }

                // Scrollable Account Rows + Group Dividers
                egui::ScrollArea::vertical()
                    .id_salt("classic_accounts_scroll")
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.add_space(2.0);
                        if self.settings.show_groups {
                            let mut grouped: BTreeMap<String, Vec<Account>> = BTreeMap::new();
                            if ordered.is_empty() {
                                // Show empty `Default ──────── ^` group header just like fresh RAM!
                                grouped.insert("Default".into(), Vec::new());
                            } else {
                                for acc in &ordered {
                                    grouped.entry(acc.group.clone()).or_default().push(acc.clone());
                                }
                            }

                            for (raw_group, items) in grouped {
                                let title = items
                                    .first()
                                    .map(|a| a.display_group_title().to_string())
                                    .unwrap_or_else(|| raw_group.clone());
                                let collapsed = self.collapsed_groups.contains(&raw_group);

                                // Classic RAM collapsible blue group header: `Default ────────── ^`
                                let grp_resp = egui::Frame::NONE
                                    .inner_margin(egui::Margin::symmetric(8, 3))
                                    .show(ui, |ui| {
                                        ui.horizontal(|ui| {
                                            ui.label(
                                                RichText::new(&title).size(12.5).color(grp_col),
                                            );
                                            let avail = (ui.available_width() - 18.0).max(10.0);
                                            let (line_rect, _) = ui.allocate_exact_size(
                                                egui::vec2(avail, 12.0),
                                                Sense::hover(),
                                            );
                                            let y = line_rect.center().y;
                                            ui.painter().line_segment(
                                                [
                                                    egui::pos2(line_rect.left() + 4.0, y),
                                                    egui::pos2(line_rect.right() - 4.0, y),
                                                ],
                                                Stroke::new(
                                                    1.0_f32,
                                                    Color32::from_rgba_unmultiplied(
                                                        grp_col.r(),
                                                        grp_col.g(),
                                                        grp_col.b(),
                                                        90,
                                                    ),
                                                ),
                                            );
                                            ui.label(
                                                RichText::new(if collapsed { "v" } else { "^" })
                                                    .size(11.0)
                                                    .strong()
                                                    .color(grp_col),
                                            );
                                        });
                                    })
                                    .response
                                    .interact(Sense::click());

                                if grp_resp.clicked() {
                                    if collapsed {
                                        self.collapsed_groups.remove(&raw_group);
                                    } else {
                                        self.collapsed_groups.insert(raw_group.clone());
                                    }
                                }
                                grp_resp.context_menu(|ui| {
                                    if ui
                                        .add_enabled(
                                            !self.worker_busy && !items.is_empty(),
                                            egui::Button::new(format!(
                                                "Launch Group '{title}' ({})",
                                                items.len()
                                            )),
                                        )
                                        .clicked()
                                    {
                                        action_to_launch = Some((items.clone(), false));
                                        ui.close_menu();
                                    }
                                });

                                if !collapsed {
                                    for acc in items {
                                        self.render_classic_account_row(
                                            ui,
                                            &acc,
                                            &ordered,
                                            acc_fg,
                                            accent,
                                            acc_running_pid.get(&acc.id).copied(),
                                            &mut action_to_launch,
                                            &mut action_relogin_id,
                                            &mut action_autofill_acc,
                                            &mut action_sort_alpha,
                                        );
                                    }
                                }
                            }
                        } else {
                            for acc in &ordered {
                                self.render_classic_account_row(
                                    ui,
                                    acc,
                                    &ordered,
                                    acc_fg,
                                    accent,
                                    acc_running_pid.get(&acc.id).copied(),
                                    &mut action_to_launch,
                                    &mut action_relogin_id,
                                    &mut action_autofill_acc,
                                    &mut action_sort_alpha,
                                );
                            }
                        }

                        // Empty background right-click menu
                        let rem = ui.available_height().max(24.0);
                        let (_, bg_resp) = ui.allocate_exact_size(
                            egui::vec2(ui.available_width(), rem),
                            Sense::click(),
                        );
                        bg_resp.context_menu(|ui| {
                            if ui.button("Add Account...").clicked() {
                                self.show_add_modal = true;
                                ui.close_menu();
                            }
                            if ui.button("Import Current PC Roblox Session").clicked() {
                                self.request_local_account_import();
                                ui.close_menu();
                            }
                            if ui.button("Toggle Groups").clicked() {
                                self.settings.show_groups = !self.settings.show_groups;
                                self.save_settings();
                                ui.close_menu();
                            }
                        });
                    });
            });

        if action_sort_alpha {
            self.store
                .accounts
                .sort_by_key(|a| a.username.to_lowercase());
            self.save_accounts();
        }
        if let Some((accs, join_place)) = action_to_launch {
            self.launch_accounts(accs, join_place);
        }
        if let Some(relogin_id) = action_relogin_id {
            self.launch_blank_and_capture(Some(relogin_id));
        }
        if let Some(af_acc) = action_autofill_acc {
            self.trigger_manual_autofill_on_running(&af_acc);
        }

        ui.add_space(6.0);

        // BOTTOM-LEFT ACTION BAR (exact match to `[Add Account ▾] [Remove] [ ] Hide Usernames [Launch Roblox ▾] [Launch All]`)
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 5.0;

            // 1. Split button: `[ Add Account | ▾ ]`
            let add_split = render_split_button(ui, "Add Account", 76.0, 18.0, 23.0, border);
            if add_split.0.clicked() {
                self.show_add_modal = true;
            }
            open_dropdown_menu(ui, "add_acc_dropdown", &add_split.1, |ui| {
                if ui.button("Manual Login (Open Roblox App)").clicked() {
                    self.launch_blank_and_capture(None);
                }
                if ui.button("User:Pass").clicked() {
                    self.add_tab = AddTab::SingleUserPass;
                    self.show_add_modal = true;
                }
                if ui.button("Bulk User:Pass").clicked() {
                    self.add_tab = AddTab::BulkUserPass;
                    self.show_add_modal = true;
                }
                if ui.button("Import Current PC Session").clicked() {
                    self.request_local_account_import();
                }
                if ui.button("Cookie(s)").clicked() {
                    self.add_tab = AddTab::LocalOrCookie;
                    self.show_add_modal = true;
                }
            });

            // 2. `[ Remove ]`
            if ui
                .add_sized(
                    [82.0, 23.0],
                    egui::Button::new("Remove"),
                )
                .clicked()
                && !self.selected_ids.is_empty()
            {
                let ids: Vec<String> = self.selected_ids.iter().cloned().collect();
                self.confirm_remove_modal = Some(ids);
            }

            // 3. `[ ] Hide Usernames`
            if ui
                .checkbox(&mut self.settings.hide_usernames, "Hide Usernames")
                .changed()
            {
                self.save_settings();
            }

            // Right-align `[ Launch Roblox ▾ ]` + `[ Launch All ]` to the right edge of AccountsView!
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 5.0;

                // 5. `[ Launch All ]` (or `[ Stop ]` in red when worker is actively running!)
                if self.worker_busy {
                    if ui
                        .add_sized(
                            [74.0, 23.0],
                            egui::Button::new(
                                RichText::new("Stop")
                                    .color(Color32::from_rgb(255, 110, 110))
                                    .strong(),
                            ),
                        )
                        .on_hover_text(&self.worker_banner)
                        .clicked()
                    {
                        self.cancel_flag.store(true, Ordering::SeqCst);
                    }
                } else {
                    let all_accs = self.ordered_accounts();
                    if ui
                        .add_enabled(
                            !all_accs.is_empty(),
                            egui::Button::new("Launch All").min_size(egui::vec2(74.0, 23.0)),
                        )
                        .on_hover_text(
                            "Mở đồng loạt TẤT CẢ tài khoản trong danh sách qua MultiRoblox (Không dùng Web)",
                        )
                        .clicked()
                    {
                        self.launch_accounts(all_accs, false);
                    }
                }

                // 4. Split button `[ Launch Roblox | ▾ ]` (replaces `Open Browser ▾`!)
                let launch_split =
                    render_split_button(ui, "Launch Roblox", 92.0, 18.0, 23.0, border);
                if launch_split.0.clicked() && !self.worker_busy {
                    let sel = self.selected_accounts_list();
                    if sel.is_empty() {
                        self.launch_blank_and_capture(None);
                    } else {
                        self.launch_accounts(sel, false);
                    }
                }
                open_dropdown_menu(ui, "launch_rbx_dropdown", &launch_split.1, |ui| {
                    let sel = self.selected_accounts_list();
                    let all = self.ordered_accounts();
                    if ui
                        .add_enabled(
                            !self.worker_busy && !sel.is_empty(),
                            egui::Button::new(format!("Launch Selected ({})", sel.len())),
                        )
                        .clicked()
                    {
                        self.launch_accounts(sel, false);
                    }
                    if ui
                        .add_enabled(
                            !self.worker_busy && !all.is_empty(),
                            egui::Button::new(format!("Launch All Accounts ({})", all.len())),
                        )
                        .clicked()
                    {
                        self.launch_accounts(all.clone(), false);
                    }
                    if ui
                        .add_enabled(
                            !self.worker_busy && !all.is_empty(),
                            egui::Button::new("Join Server (All Accounts)"),
                        )
                        .clicked()
                    {
                        self.launch_accounts(all, true);
                    }
                    if ui
                        .add_enabled(
                            !self.worker_busy,
                            egui::Button::new("Launch Blank Instance (MultiRoblox)"),
                        )
                        .clicked()
                    {
                        self.launch_blank_and_capture(None);
                    }
                    ui.separator();
                    if ui
                        .add_enabled(
                            !self.running_procs.is_empty(),
                            egui::Button::new(format!(
                                "Stop All Roblox ({})",
                                self.running_procs.len()
                            )),
                        )
                        .clicked()
                    {
                        self.cancel_flag.store(true, Ordering::SeqCst);
                        let killed = multi_instance::stop_all_roblox();
                        self.append_log(&format!("Stopped {killed} Roblox client(s)."));
                        self.refresh_processes();
                    }
                });
            });
        });
    }

    #[allow(clippy::too_many_arguments)]
    fn render_classic_account_row(
        &mut self,
        ui: &mut egui::Ui,
        acc: &Account,
        all_ordered: &[Account],
        acc_fg: Color32,
        accent: Color32,
        running_pid: Option<u32>,
        action_to_launch: &mut Option<(Vec<Account>, bool)>,
        action_relogin_id: &mut Option<String>,
        action_autofill_acc: &mut Option<Account>,
        action_sort_alpha: &mut bool,
    ) {
        let is_selected = self.selected_ids.contains(&acc.id);
        let row_bg = if is_selected {
            Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 205)
        } else {
            Color32::TRANSPARENT
        };
        let text_col = if is_selected { Color32::WHITE } else { acc_fg };

        let col_u = if self.settings.hide_usernames { 80.0 } else { 130.0 };
        let col_a = 115.0;

        let resp = egui::Frame::NONE
            .fill(row_bg)
            .inner_margin(egui::Margin::symmetric(8, 2))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    let mut uname = acc.masked_username(self.settings.hide_usernames);
                    if running_pid.is_some() {
                        uname = format!("● {uname}");
                    }
                    ui.add_sized(
                        [col_u - 4.0, 16.0],
                        egui::Label::new(RichText::new(uname).size(12.5).color(text_col))
                            .truncate(),
                    );
                    ui.add_sized(
                        [col_a - 6.0, 16.0],
                        egui::Label::new(RichText::new(&acc.alias).size(12.5).color(text_col))
                            .truncate(),
                    );
                    let desc_line = acc.description.lines().next().unwrap_or("");
                    ui.add(
                        egui::Label::new(RichText::new(desc_line).size(12.5).color(text_col))
                            .truncate(),
                    );
                });
            })
            .response
            .interact(Sense::click());

        let tip = match running_pid {
            Some(pid) => format!("{} — Đang mở (PID {pid})", acc.username),
            None if acc.has_session() => {
                format!("{} — Đã lưu phiên (Mở thẳng không cần mật khẩu)", acc.username)
            }
            None => format!("{} — User:Pass (Lần đầu mở tự động điền & lưu phiên)", acc.username),
        };
        let resp = resp.on_hover_text(tip);

        if resp.clicked() {
            let modifiers = ui.input(|i| i.modifiers);
            if modifiers.ctrl {
                if is_selected {
                    self.selected_ids.remove(&acc.id);
                } else {
                    self.selected_ids.insert(acc.id.clone());
                    self.load_inspector_from(acc);
                }
            } else if modifiers.shift {
                if let Some(anchor_id) = self.active_id.clone() {
                    let pos_a = all_ordered.iter().position(|x| x.id == anchor_id);
                    let pos_b = all_ordered.iter().position(|x| x.id == acc.id);
                    if let (Some(a), Some(b)) = (pos_a, pos_b) {
                        let (lo, hi) = if a <= b { (a, b) } else { (b, a) };
                        self.selected_ids.clear();
                        for item in &all_ordered[lo..=hi] {
                            self.selected_ids.insert(item.id.clone());
                        }
                    }
                } else {
                    self.select_single_account(acc);
                }
            } else {
                self.select_single_account(acc);
            }
        }

        if resp.double_clicked() && !self.worker_busy {
            self.select_single_account(acc);
            *action_to_launch = Some((vec![acc.clone()], false));
        }

        resp.context_menu(|ui| {
            if !is_selected {
                self.select_single_account(acc);
            }
            let targets = self.selected_accounts_list();
            if ui
                .add_enabled(!self.worker_busy, egui::Button::new("Launch Roblox (App)"))
                .clicked()
            {
                *action_to_launch = Some((targets.clone(), false));
                ui.close_menu();
            }
            if ui
                .add_enabled(!self.worker_busy, egui::Button::new("Join Server"))
                .clicked()
            {
                *action_to_launch = Some((targets.clone(), true));
                ui.close_menu();
            }
            if !acc.username.is_empty()
                && ui
                    .add_enabled(
                        !self.worker_busy,
                        egui::Button::new("Auto-Fill User:Pass into Open Roblox"),
                    )
                    .clicked()
            {
                *action_autofill_acc = Some(acc.clone());
                ui.close_menu();
            }
            if ui
                .add_enabled(
                    !self.worker_busy,
                    egui::Button::new("Re-login via Roblox (Refresh Session)"),
                )
                .clicked()
            {
                *action_relogin_id = Some(acc.id.clone());
                ui.close_menu();
            }
            ui.separator();
            if ui.button("Add Account").clicked() {
                self.show_add_modal = true;
                ui.close_menu();
            }
            if ui.button("Remove Account").clicked() {
                let ids: Vec<String> = self.selected_ids.iter().cloned().collect();
                self.confirm_remove_modal = Some(ids);
                ui.close_menu();
            }
            ui.menu_button("Copy", |ui| {
                if ui.button("Copy Username").clicked() {
                    let s = targets
                        .iter()
                        .map(|a| a.username.as_str())
                        .collect::<Vec<_>>()
                        .join("\n");
                    ui.ctx().copy_text(s);
                    ui.close_menu();
                }
                if ui.button("Copy Password").clicked() {
                    let s = targets
                        .iter()
                        .map(|a| a.password.as_str())
                        .collect::<Vec<_>>()
                        .join("\n");
                    ui.ctx().copy_text(s);
                    ui.close_menu();
                }
                if ui.button("Copy User:Pass Combo").clicked() {
                    let s = targets
                        .iter()
                        .map(|a| format!("{}:{}", a.username, a.password))
                        .collect::<Vec<_>>()
                        .join("\n");
                    ui.ctx().copy_text(s);
                    ui.close_menu();
                }
                if ui.button("Copy UserId").clicked() {
                    let s = targets
                        .iter()
                        .filter_map(|a| a.user_id.map(|u| u.to_string()))
                        .collect::<Vec<_>>()
                        .join("\n");
                    ui.ctx().copy_text(s);
                    ui.close_menu();
                }
            });
            if ui.button("Sort Alphabetically").clicked() {
                *action_sort_alpha = true;
                ui.close_menu();
            }
            ui.menu_button("Groups", |ui| {
                if ui.button("Toggle Groups").clicked() {
                    self.settings.show_groups = !self.settings.show_groups;
                    self.save_settings();
                    ui.close_menu();
                }
                if ui.button("Move Account To...").clicked() {
                    let ids: Vec<String> = self.selected_ids.iter().cloned().collect();
                    self.move_group_modal = Some((ids, acc.group.clone()));
                    ui.close_menu();
                }
            });
            ui.menu_button("Help", |ui| {
                if ui.button("Info (cre: Ds4n)").clicked() {
                    self.show_about = true;
                    ui.close_menu();
                }
            });
        });
    }

    fn render_classic_right_column(&mut self, ui: &mut egui::Ui) {
        let inp_fg = to_c32(self.theme.input_fg);
        let text_col = to_c32(self.theme.text_primary);
        let muted = to_c32(self.theme.text_muted);

        ui.spacing_mut().item_spacing = egui::vec2(5.0, 4.0);

        // ROW 1: `<Place Name (Blox Fruits)>` | `[Multi: ON]` (in UWP's slot!) | `⚙` | `♥ (cre: Ds4n)`
        ui.horizontal(|ui| {
            ui.add_sized(
                [132.0, 22.0],
                egui::Label::new(
                    RichText::new(&self.current_place_name)
                        .size(12.5)
                        .color(text_col),
                )
                .truncate(),
            );

            let lock_on = self.guard.as_ref().is_some_and(|g| g.is_active());
            let multi_txt = if lock_on {
                RichText::new("Multi: ON")
                    .size(11.5)
                    .color(Color32::from_rgb(88, 228, 138))
            } else {
                RichText::new("Multi: OFF")
                    .size(11.5)
                    .color(Color32::from_rgb(250, 108, 108))
            };
            if ui
                .add_sized([74.0, 22.0], egui::Button::new(multi_txt))
                .on_hover_text(if lock_on {
                    "MultiRoblox Lock đang BẬT (Mở không giới hạn cửa sổ Roblox)"
                } else {
                    "Bấm để đóng Roblox đơn nhiệm cũ & kích hoạt khóa MultiRoblox"
                })
                .clicked()
            {
                self.try_enable_guard(!lock_on);
                self.refresh_processes();
            }

            if ui
                .add_sized(
                    [24.0, 22.0],
                    egui::Button::new(RichText::new("⚙").size(14.5)).frame(false),
                )
                .on_hover_text("Settings (Cài đặt Roblox Path & Auto-Fill)")
                .clicked()
            {
                self.show_settings = !self.show_settings;
            }

            if ui
                .add_sized(
                    [24.0, 22.0],
                    egui::Button::new(RichText::new("♥").size(14.0)).frame(false),
                )
                .on_hover_text(format!("{APP_NAME} v{APP_VERSION} • cre: {APP_CREDIT}"))
                .clicked()
            {
                self.show_about = !self.show_about;
            }
        });

        // ROW 2: `Place ID`   `🕒` `Job ID`
        ui.horizontal(|ui| {
            ui.add_sized(
                [76.0, 14.0],
                egui::Label::new(RichText::new("Place ID").size(11.5).color(text_col)),
            );
            let hist_btn = ui
                .add_sized(
                    [18.0, 14.0],
                    egui::Button::new(RichText::new("🕒").size(11.5)).frame(false),
                )
                .on_hover_text("Recent Games (Lịch sử game gần đây)");
            open_dropdown_menu(ui, "recent_games_dropdown", &hist_btn, |ui| {
                ui.label(RichText::new("Recent Games").strong().size(11.5));
                ui.separator();
                if self.settings.recent_games.is_empty() {
                    ui.label(RichText::new("Chưa có lịch sử").size(11.5).color(muted));
                } else {
                    let recents = self.settings.recent_games.clone();
                    for g in recents {
                        if ui
                            .button(format!("{} ({})", g.name, g.place_id))
                            .clicked()
                        {
                            self.settings.saved_place_id = g.place_id.to_string();
                            self.current_place_name = g.name;
                            self.save_settings();
                        }
                    }
                }
            });
            ui.label(RichText::new("Job ID").size(11.5).color(text_col));
        });

        // ROW 3: `[2753915549]` `🔀` `[Job ID]` `💾`
        ui.horizontal(|ui| {
            let pid_resp = ui.add_sized(
                [76.0, 20.0],
                egui::TextEdit::singleline(&mut self.settings.saved_place_id).text_color(inp_fg),
            );
            if pid_resp.changed() {
                self.place_edit_changed_at = Some(Instant::now());
            }

            let shuf_col = if self.settings.shuffle_job_id {
                Color32::from_rgb(87, 245, 102)
            } else {
                text_col
            };
            if ui
                .add_sized(
                    [20.0, 20.0],
                    egui::Button::new(RichText::new("🔀").size(12.0).color(shuf_col)).frame(false),
                )
                .on_hover_text("Shuffle Job ID (Tự chọn server ngẫu nhiên khi Join Server)")
                .clicked()
            {
                self.settings.shuffle_job_id = !self.settings.shuffle_job_id;
                self.save_settings();
            }

            ui.add_sized(
                [138.0, 20.0],
                egui::TextEdit::singleline(&mut self.settings.saved_job_id).text_color(inp_fg),
            );

            if ui
                .add_sized(
                    [22.0, 20.0],
                    egui::Button::new(RichText::new("💾").size(12.5)).frame(false),
                )
                .on_hover_text("Saves PlaceId + JobId to selected account(s)")
                .clicked()
            {
                let pid = self.settings.saved_place_id.trim().to_string();
                let jid = self.settings.saved_job_id.trim().to_string();
                for a in &mut self.store.accounts {
                    if self.selected_ids.contains(&a.id) {
                        a.saved_place_id = pid.clone();
                        a.saved_job_id = jid.clone();
                    }
                }
                self.save_accounts();
                self.append_log("Saved PlaceID/JobID to selected account(s).");
            }
        });

        // ROW 4: `[ Join Server ]` (198px) | `[ Utilities ]` (65px)
        ui.horizontal(|ui| {
            let sel = self.selected_accounts_list();
            if ui
                .add_enabled(
                    !self.worker_busy && !sel.is_empty(),
                    egui::Button::new("Join Server").min_size(egui::vec2(196.0, 23.0)),
                )
                .on_hover_text("Vào thẳng Place ID / Job ID cho tài khoản đang chọn (Giữ Shift để vào TẤT CẢ acc)")
                .clicked()
            {
                if ui.input(|i| i.modifiers.shift) {
                    let all = self.ordered_accounts();
                    self.launch_accounts(all, true);
                } else {
                    self.launch_accounts(sel, true);
                }
            }
            if ui
                .add_sized([66.0, 23.0], egui::Button::new("Utilities"))
                .on_hover_text("Server List (Danh sách Server công khai)")
                .clicked()
            {
                self.show_server_list = !self.show_server_list;
                if self.show_server_list {
                    self.request_public_servers();
                }
            }
        });

        // ROW 5: `Username` `[          ]` `[ Follow ]`
        ui.horizontal(|ui| {
            ui.add_sized(
                [58.0, 20.0],
                egui::Label::new(RichText::new("Username").size(12.0).color(text_col)),
            );
            ui.add_sized(
                [133.0, 20.0],
                egui::TextEdit::singleline(&mut self.settings.saved_follow_user).text_color(inp_fg),
            );
            let sel = self.selected_accounts_list();
            if ui
                .add_enabled(
                    !self.worker_busy && !sel.is_empty(),
                    egui::Button::new("Follow").min_size(egui::vec2(66.0, 23.0)),
                )
                .on_hover_text("Follow người chơi vào game của họ")
                .clicked()
            {
                self.follow_target_user(sel);
            }
        });

        // ROW 6: `[ Alias               ]` `[ Set Alias ]`
        ui.horizontal(|ui| {
            ui.add_sized(
                [196.0, 20.0],
                egui::TextEdit::singleline(&mut self.edit_alias)
                    .text_color(inp_fg)
                    .hint_text("Alias"),
            );
            if ui
                .add_sized([66.0, 23.0], egui::Button::new("Set Alias"))
                .clicked()
            {
                let val = self.edit_alias.trim().to_string();
                for a in &mut self.store.accounts {
                    if self.selected_ids.contains(&a.id) {
                        a.alias = val.clone();
                    }
                }
                self.save_accounts();
            }
        });

        // ROW 7: `[ Description (multiline) ]` — expands smoothly if user resizes window vertically!
        let desc_height = (ui.available_height() - 56.0).max(74.0);
        egui::ScrollArea::vertical()
            .id_salt("desc_box_scroll")
            .max_height(desc_height)
            .show(ui, |ui| {
                ui.add_sized(
                    [267.0, desc_height],
                    egui::TextEdit::multiline(&mut self.edit_description)
                        .text_color(inp_fg)
                        .hint_text("Description"),
                );
            });

        // ROW 8: `[ Set Description ]` (131px) | `[ Account Utilities ]` (131px)
        ui.horizontal(|ui| {
            if ui
                .add_sized([131.0, 23.0], egui::Button::new("Set Description"))
                .clicked()
            {
                let val = self.edit_description.clone();
                for a in &mut self.store.accounts {
                    if self.selected_ids.contains(&a.id) {
                        a.description = val.clone();
                    }
                }
                self.save_accounts();
            }
            if ui
                .add_sized([131.0, 23.0], egui::Button::new("Account Utilities"))
                .on_hover_text("Sửa User/Pass, Nhóm, Auto-Fill hoặc Làm mới phiên cho tài khoản")
                .clicked()
            {
                self.show_account_utilities = !self.show_account_utilities;
            }
        });

        // ROW 9: `[ Edit Theme ]` (131px) | `[ Account Control ]` (131px)
        ui.horizontal(|ui| {
            if ui
                .add_sized([131.0, 23.0], egui::Button::new("Edit Theme"))
                .clicked()
            {
                self.show_theme_editor = !self.show_theme_editor;
            }
            let ctrl_label = if self.running_procs.is_empty() {
                "Account Control".to_string()
            } else {
                format!("Account Control ({})", self.running_procs.len())
            };
            if ui
                .add_sized([131.0, 23.0], egui::Button::new(ctrl_label))
                .on_hover_text(
                    "Quản lý các cửa sổ MultiRoblox đang chạy, Mở Tất Cả Acc, Stop All & Nhật ký",
                )
                .clicked()
            {
                self.show_account_control = !self.show_account_control;
            }
        });
    }
}

fn draw_header_divider(ui: &mut egui::Ui) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(1.0, 16.0), Sense::hover());
    ui.painter().line_segment(
        [rect.center_top(), rect.center_bottom()],
        Stroke::new(1.0_f32, Color32::from_rgb(208, 208, 208)),
    );
}

fn open_dropdown_menu(
    ui: &mut egui::Ui,
    id_salt: &str,
    trigger: &egui::Response,
    add_contents: impl FnOnce(&mut egui::Ui),
) {
    let popup_id = ui.make_persistent_id(id_salt);
    if trigger.clicked() {
        ui.memory_mut(|mem| mem.toggle_popup(popup_id));
    }
    egui::popup::popup_below_widget(
        ui,
        popup_id,
        trigger,
        egui::PopupCloseBehavior::CloseOnClick,
        |ui| {
            ui.set_min_width(195.0);
            add_contents(ui);
        },
    );
}

fn render_split_button(
    ui: &mut egui::Ui,
    label: &str,
    main_w: f32,
    arrow_w: f32,
    h: f32,
    _border: Color32,
) -> (egui::Response, egui::Response) {
    ui.allocate_ui_with_layout(
        egui::vec2(main_w + arrow_w, h),
        egui::Layout::left_to_right(egui::Align::Center),
        |ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            let r_main = ui.add_sized([main_w, h], egui::Button::new(label));
            let r_arrow =
                ui.add_sized([arrow_w, h], egui::Button::new(RichText::new("▾").size(10.0)));
            (r_main, r_arrow)
        },
    )
    .inner
}
