use crate::crypto;
use crate::dialogs::{AddTab, ServerState};
use crate::models::{
    now_unix_secs, parse_place_and_job, Account, AccountStore, AppSettings, PlaceTarget,
};
use crate::multi_instance::{self, MultiInstanceGuard, RobloxProcessInfo};
use crate::roblox::{self, PublicServer};
use crate::theme::{to_c32, ThemeConfig};
use crate::{APP_CREDIT, APP_NAME, APP_VERSION};
use eframe::egui::{self, Color32, RichText, Sense, Stroke};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

pub enum WorkerEvent {
    Log(String),
    Banner(String),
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

/// Ensures `WorkerEvent::Finished` is always delivered even if a worker returns early or panics.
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

    // Selection & filtering
    pub selected_ids: HashSet<String>,
    pub active_id: Option<String>,
    pub search_query: String,
    pub group_filter: String,

    // Right-panel inspector buffers
    pub edit_username: String,
    pub edit_password: String,
    pub show_edit_password: bool,
    pub edit_alias: String,
    pub edit_group: String,
    pub edit_description: String,
    pub move_group_modal: Option<(Vec<String>, String)>,
    pub confirm_remove_modal: Option<Vec<String>>,

    // Dialog states
    pub show_add_modal: bool,
    pub add_tab: AddTab,
    pub add_user: String,
    pub add_pass: String,
    pub add_alias: String,
    pub add_group: String,
    pub add_desc: String,
    pub add_bulk_text: String,
    pub add_cookie_text: String,

    pub show_theme_editor: bool,
    pub hex_inputs: [String; 12],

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
            selected_ids: HashSet::new(),
            active_id: None,
            search_query: String::new(),
            group_filter: "ALL".into(),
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
            "Khởi động {APP_NAME} v{APP_VERSION} • Credit: {APP_CREDIT} (0% Web Login - Tối ưu IP Việt Nam)."
        ));
        if restored_orphan {
            app.append_log("Đã tự động khôi phục phiên RobloxCookies.dat gốc từ lần thoát trước.");
        }
        app.try_enable_guard(false);
        if let Some(p) = &app.player_path {
            app.append_log(&format!("Đã tìm thấy Roblox client: {}", p.display()));
        } else {
            app.append_log("Chưa tìm thấy RobloxPlayerBeta.exe. Hãy bấm chọn đường dẫn ở thanh dưới cùng.");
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
                    "Đã đóng {closed} cửa sổ Roblox mở sẵn để giải phóng khóa đơn nhiệm."
                ));
            }
        }
        match MultiInstanceGuard::acquire() {
            Ok(g) => {
                self.guard = Some(g);
                self.append_log("Multi-Instance Lock: BẬT (Mở không giới hạn cửa sổ Roblox).");
            }
            Err(e) => {
                self.append_log(&format!("Chưa bật được khóa Multi-Instance: {e}"));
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
                self.append_log("Cảnh báo: Khóa Multi-Instance bị nhả. Bấm 'Bật Khóa' trên thanh trạng thái.");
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
            self.settings.saved_place_id = acc.saved_place_id.clone();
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

    /// Deduplicates an imported account by `user_id` or case-insensitive `username`, persists, and selects the real stored record.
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

    pub fn visible_accounts(&self) -> Vec<Account> {
        let q = self.search_query.trim().to_lowercase();
        let mut list: Vec<Account> = self
            .store
            .accounts
            .iter()
            .filter(|a| {
                if self.group_filter != "ALL" && a.group != self.group_filter {
                    return false;
                }
                if q.is_empty() {
                    return true;
                }
                a.username.to_lowercase().contains(&q)
                    || a.alias.to_lowercase().contains(&q)
                    || a.description.to_lowercase().contains(&q)
                    || a.group.to_lowercase().contains(&q)
            })
            .cloned()
            .collect();

        if self.settings.show_groups {
            list.sort_by(|a, b| a.group.cmp(&b.group));
        }
        list
    }

    pub fn all_groups(&self) -> Vec<String> {
        let mut groups: Vec<String> = self
            .store
            .accounts
            .iter()
            .map(|a| {
                if a.group.trim().is_empty() {
                    "Default".to_string()
                } else {
                    a.group.clone()
                }
            })
            .collect();
        groups.sort();
        groups.dedup();
        groups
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

    fn ensure_ready_for_launch(&mut self) -> Option<PathBuf> {
        if self.worker_busy {
            self.append_log("Đang có tiến trình chạy. Hãy đợi hoặc bấm Dừng.");
            return None;
        }
        self.try_enable_guard(self.running_procs.is_empty());
        if self.guard.is_none() {
            self.append_log("Chưa giữ được khóa Multi-Instance! Hãy bấm 'Đóng Roblox & Bật Khóa' trước.");
            return None;
        }
        if self.player_path.is_none() {
            let custom_p = self.settings.custom_player_path.as_deref().map(PathBuf::from);
            self.player_path = roblox::discover_player_exe(custom_p.as_deref());
        }
        let Some(exe) = self.player_path.clone() else {
            self.append_log("Không tìm thấy RobloxPlayerBeta.exe! Hãy chọn đường dẫn thủ công.");
            self.browse_player_exe();
            return self.player_path.clone();
        };
        Some(exe)
    }

    pub fn launch_accounts(&mut self, accounts: Vec<Account>, join_place: bool) {
        if accounts.is_empty() {
            self.append_log("Chưa có tài khoản nào được chọn để mở.");
            return;
        }
        let Some(exe) = self.ensure_ready_for_launch() else {
            return;
        };

        let global_target = if join_place {
            let t = parse_place_and_job(&self.settings.saved_place_id, &self.settings.saved_job_id);
            if t.place_id.is_none() {
                self.append_log("Place ID không hợp lệ! Vui lòng nhập số Place ID hoặc link game.");
                return;
            }
            self.save_settings();
            Some(t)
        } else {
            None
        };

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
                WorkerFinishGuard::new(tx.clone(), ctx.clone(), "Đã kết thúc tiến trình mở Roblox.");
            let mut opened = 0usize;

            for (idx, acc) in accounts.into_iter().enumerate() {
                if cancel.load(Ordering::Relaxed) {
                    let _ = tx.send(WorkerEvent::Log("Đã hủy chuỗi mở tài khoản theo yêu cầu.".into()));
                    ctx.request_repaint();
                    break;
                }

                let per_acc_target: Option<PlaceTarget> = if join_place {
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

                let label = if acc.username.is_empty() {
                    acc.alias.clone()
                } else {
                    acc.username.clone()
                };
                let prefix = format!("[{}/{}] {}", idx + 1, total, label);
                let _ = tx.send(WorkerEvent::Banner(format!("{prefix}: Đang khởi chạy Roblox...")));
                ctx.request_repaint();

                let capture_wait = if acc.has_session() { 0 } else { 150 };
                let tx_prog = tx.clone();
                let ctx_prog = ctx.clone();
                let prefix_cl = prefix.clone();

                match roblox::launch_account_instance(
                    &exe,
                    Some(&acc),
                    per_acc_target.as_ref(),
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
                            "Đã mở {}/{} acc — chờ {sec_left}s trước khi mở acc tiếp theo...",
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
                "Đã kết thúc chế độ mở cửa sổ Roblox trắng.",
            );
            let _ = tx.send(WorkerEvent::Banner(
                "Đang mở cửa sổ Roblox trắng để bạn đăng nhập...".into(),
            ));
            ctx.request_repaint();

            let tx_p = tx.clone();
            let ctx_p = ctx.clone();
            match roblox::launch_account_instance(
                &exe,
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
                            "Đã bắt và lưu phiên tài khoản từ cửa sổ Roblox thành công!".into(),
                        );
                    } else {
                        finish_guard.finish_with(
                            "Đã mở cửa sổ Roblox trắng (chưa ghi nhận đăng nhập mới).".into(),
                        );
                    }
                }
                Err(e) => {
                    finish_guard.finish_with(format!("Không mở được cửa sổ Roblox: {e}"));
                }
            }
        });
        self.set_new_worker(handle);
    }

    pub fn request_local_account_import(&mut self) {
        if self.worker_busy {
            self.append_log("Hãy đợi tác vụ hiện tại hoàn tất trước khi hút tài khoản từ máy.");
            return;
        }
        self.worker_busy = true;
        self.worker_banner = "Đang đọc phiên tài khoản Roblox trên máy...".into();
        let tx = self.tx.clone();
        let ctx = self.egui_ctx.clone();

        let handle = std::thread::spawn(move || {
            let finish_guard =
                WorkerFinishGuard::new(tx.clone(), ctx.clone(), "Đã hoàn tất kiểm tra phiên trên máy.");
            match roblox::import_current_local_account() {
                Ok(acc) => {
                    let uname = acc.username.clone();
                    let _ = tx.send(WorkerEvent::AccountImported(acc));
                    ctx.request_repaint();
                    finish_guard.finish_with(format!(
                        "Đã hút tài khoản '{uname}' đang đăng nhập sẵn trên máy!"
                    ));
                }
                Err(e) => {
                    finish_guard.finish_with(e);
                }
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
                    "Đang xác thực cookie [{}/{}]...",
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
            finish_guard.finish_with(format!("Đã nhập thành công {ok_count}/{total} cookie."));
        });
        self.set_new_worker(handle);
    }

    pub fn trigger_manual_autofill_on_running(&mut self, acc: &Account) {
        if self.worker_busy {
            self.append_log("Đang có tác vụ tự động chạy, vui lòng đợi hoặc bấm Dừng trước.");
            return;
        }
        if acc.username.is_empty() {
            self.append_log("Tài khoản này chưa có Username để tự động gõ.");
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
            self.append_log("Không tìm thấy cửa sổ Roblox nào đang mở để điền User:Pass.");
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
                    let _ = tx.send(WorkerEvent::Log(format!(
                        "Đã gõ User:Pass của '{u}' vào cửa sổ Roblox."
                    )));
                }
                Err(e) => {
                    let _ = tx.send(WorkerEvent::Log(format!("Gõ User:Pass: {e}")));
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
                            .insert(p, (account_id.clone(), username.clone()));
                        if let Some(h) = hwnd {
                            self.pid_to_hwnd.insert(p, h);
                        }
                        self.append_log(&format!("Đã mở Roblox cho '{username}' (PID {p})."));
                    } else {
                        self.append_log(&format!("Đã phát lệnh mở Roblox cho '{username}'."));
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
                        // Only overwrite an existing username when verified directly by users.roblox.com API or previously empty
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
                        "Đã lưu phiên đăng nhập cho '{}' — từ lần sau mở thẳng không cần gõ mật khẩu!",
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

        if self.theme_dirty {
            self.theme.apply_to_ctx(ctx);
            let _ = self.theme.save_to(&self.paths.theme_file);
            self.theme_dirty = false;
        }

        // Suspend AlwaysOnTop while a launch/autofill worker is running so our window never covers the Roblox login screen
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
        if self.worker_busy {
            ctx.request_repaint_after(Duration::from_millis(120));
        } else {
            ctx.request_repaint_after(Duration::from_millis(1500));
        }

        let accent = to_c32(self.theme.accent);
        let muted = to_c32(self.theme.text_muted);
        let panel_bg = to_c32(self.theme.panel_bg);
        let border = to_c32(self.theme.border_color);

        // 1. TOP HEADER BAR
        egui::TopBottomPanel::top("top_header")
            .frame(
                egui::Frame::NONE
                    .fill(panel_bg)
                    .inner_margin(egui::Margin::symmetric(14, 10))
                    .stroke(Stroke::new(1.0_f32, border)),
            )
            .show(ctx, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.label(
                        RichText::new(APP_NAME)
                            .size(19.0)
                            .strong()
                            .color(to_c32(self.theme.text_primary)),
                    );
                    egui::Frame::NONE
                        .fill(Color32::from_rgba_unmultiplied(
                            self.theme.accent[0],
                            self.theme.accent[1],
                            self.theme.accent[2],
                            45,
                        ))
                        .stroke(Stroke::new(1.0_f32, accent))
                        .corner_radius(egui::CornerRadius::same(12))
                        .inner_margin(egui::Margin::symmetric(9, 3))
                        .show(ui, |ui| {
                            ui.label(
                                RichText::new(format!("by {APP_CREDIT} • v{APP_VERSION}"))
                                    .size(12.0)
                                    .strong()
                                    .color(accent),
                            );
                        });

                    ui.separator();

                    let lock_on = self.guard.as_ref().is_some_and(|g| g.is_active());
                    let lock_color = if lock_on {
                        Color32::from_rgb(64, 212, 136)
                    } else {
                        Color32::from_rgb(245, 98, 108)
                    };
                    ui.label(
                        RichText::new(if lock_on {
                            "● Multi-Instance: BẬT"
                        } else {
                            "● Multi-Instance: TẮT"
                        })
                        .strong()
                        .color(lock_color),
                    );
                    if !lock_on
                        && ui
                            .button("🔓 Đóng Roblox & Bật Khóa")
                            .on_hover_text(
                                "Đóng cửa sổ Roblox mở trước đó để chiếm khóa mở đa cửa sổ",
                            )
                            .clicked()
                    {
                        self.try_enable_guard(true);
                        self.refresh_processes();
                    }

                    ui.label(
                        RichText::new(format!(
                            "| Đang chạy: {} cửa sổ",
                            self.running_procs.len()
                        ))
                        .color(muted),
                    );

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button("ℹ Ds4n").clicked() {
                            self.show_about = true;
                        }
                        if ui.button("⚙ Cài đặt").clicked() {
                            self.show_settings = !self.show_settings;
                        }
                        if ui.button("🎨 Custom Theme").clicked() {
                            self.show_theme_editor = !self.show_theme_editor;
                        }
                        if ui.button("🌐 Server List").clicked() {
                            self.show_server_list = true;
                            if matches!(self.server_state, ServerState::Idle) {
                                self.request_public_servers();
                            }
                        }
                    });
                });

                if self.worker_busy {
                    ui.add_space(6.0);
                    egui::Frame::NONE
                        .fill(Color32::from_rgba_unmultiplied(
                            self.theme.accent[0],
                            self.theme.accent[1],
                            self.theme.accent[2],
                            30,
                        ))
                        .stroke(Stroke::new(1.0_f32, accent))
                        .corner_radius(egui::CornerRadius::same(6))
                        .inner_margin(egui::Margin::symmetric(10, 6))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.spinner();
                                ui.label(RichText::new(&self.worker_banner).strong());
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        if ui
                                            .button(
                                                RichText::new("⏹ Dừng")
                                                    .color(Color32::from_rgb(255, 110, 110))
                                                    .strong(),
                                            )
                                            .clicked()
                                        {
                                            self.cancel_flag.store(true, Ordering::SeqCst);
                                        }
                                    },
                                );
                            });
                        });
                }
            });

        // 2. BOTTOM FOOTER BAR
        egui::TopBottomPanel::bottom("bottom_footer")
            .frame(
                egui::Frame::NONE
                    .fill(panel_bg)
                    .inner_margin(egui::Margin::symmetric(14, 6))
                    .stroke(Stroke::new(1.0_f32, border)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    let path_txt = match &self.player_path {
                        Some(p) => format!("📂 Roblox Client: {}", p.display()),
                        None => "⚠ Chưa tìm thấy RobloxPlayerBeta.exe (Bấm để chọn)".into(),
                    };
                    if ui
                        .link(RichText::new(path_txt).size(11.5).color(muted))
                        .on_hover_text("Bấm để chọn file RobloxPlayerBeta.exe khác")
                        .clicked()
                    {
                        self.browse_player_exe();
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(
                            RichText::new(format!(
                                "Roblox Account Manager Edition • Developed by {APP_CREDIT} • VN Direct Client Login"
                            ))
                            .size(11.5)
                            .color(muted),
                        );
                    });
                });
            });

        // 3. RIGHT COLUMN
        egui::SidePanel::right("right_controls_panel")
            .default_width(420.0)
            .min_width(360.0)
            .max_width(540.0)
            .frame(
                egui::Frame::NONE
                    .fill(to_c32(self.theme.window_bg))
                    .inner_margin(egui::Margin::same(12)),
            )
            .show(ctx, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    self.render_right_panel(ui);
                });
            });

        // 4. LEFT / CENTRAL COLUMN
        egui::CentralPanel::default()
            .frame(
                egui::Frame::NONE
                    .fill(to_c32(self.theme.window_bg))
                    .inner_margin(egui::Margin::same(12)),
            )
            .show(ctx, |ui| {
                self.render_left_accounts_panel(ui);
            });

        // 5. FLOATING DIALOGS
        super::dialogs::render_all_dialogs(self, ctx);
    }
}

impl RamDs4nApp {
    fn render_left_accounts_panel(&mut self, ui: &mut egui::Ui) {
        let accent = to_c32(self.theme.accent);
        let muted = to_c32(self.theme.text_muted);
        let acc_bg = to_c32(self.theme.account_bg);
        let acc_fg = to_c32(self.theme.account_fg);
        let inp_fg = to_c32(self.theme.input_fg);
        let border = to_c32(self.theme.border_color);

        ui.horizontal(|ui| {
            ui.add(
                egui::TextEdit::singleline(&mut self.search_query)
                    .text_color(inp_fg)
                    .hint_text("🔍 Tìm tài khoản, alias, ghi chú...")
                    .desired_width(210.0),
            );

            let groups = self.all_groups();
            egui::ComboBox::from_id_salt("group_filter_combo")
                .selected_text(if self.group_filter == "ALL" {
                    "📁 Tất cả nhóm".to_string()
                } else {
                    format!("📁 {}", self.group_filter)
                })
                .width(135.0)
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut self.group_filter, "ALL".into(), "Tất cả nhóm");
                    for g in groups {
                        ui.selectable_value(&mut self.group_filter, g.clone(), g);
                    }
                });

            let visible = self.visible_accounts();
            if ui.small_button("Chọn hết").clicked() {
                for a in &visible {
                    self.selected_ids.insert(a.id.clone());
                }
            }
            if ui.small_button("Bỏ chọn").clicked() {
                self.selected_ids.clear();
            }
            ui.label(
                RichText::new(format!(
                    "({}/{} acc)",
                    self.selected_ids.len(),
                    self.store.accounts.len()
                ))
                .size(12.0)
                .color(muted),
            );
        });

        ui.add_space(6.0);

        let table_height = (ui.available_height() - 98.0).max(160.0);
        let visible_accounts = self.visible_accounts();

        let mut acc_running_pid: HashMap<String, u32> = HashMap::new();
        for (pid, (aid, _)) in &self.pid_to_account {
            acc_running_pid.insert(aid.clone(), *pid);
        }

        let mut action_to_launch: Option<(Vec<Account>, bool)> = None;
        let mut action_relogin_id: Option<String> = None;
        let mut action_autofill_acc: Option<Account> = None;

        egui::Frame::NONE
            .fill(acc_bg)
            .stroke(Stroke::new(1.0_f32, border))
            .corner_radius(egui::CornerRadius::same(self.theme.corner_radius))
            .inner_margin(egui::Margin::same(6))
            .show(ui, |ui| {
                ui.set_min_height(table_height);
                ui.set_max_height(table_height);

                ui.horizontal(|ui| {
                    ui.add_space(26.0);
                    ui.label(RichText::new("Tên tài khoản").strong().size(12.0).color(muted));
                    ui.add_space(65.0);
                    ui.label(RichText::new("Alias").strong().size(12.0).color(muted));
                    ui.add_space(65.0);
                    ui.label(RichText::new("Trạng thái").strong().size(12.0).color(muted));
                    ui.add_space(45.0);
                    ui.label(RichText::new("Mô tả / Ghi chú").strong().size(12.0).color(muted));
                });
                ui.separator();

                egui::ScrollArea::vertical()
                    .id_salt("accounts_scroll")
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        if visible_accounts.is_empty() {
                            ui.add_space(36.0);
                            ui.vertical_centered(|ui| {
                                ui.label(
                                    RichText::new("Chưa có tài khoản nào trong danh sách.")
                                        .size(14.5)
                                        .color(muted),
                                );
                                ui.add_space(4.0);
                                ui.label(
                                    RichText::new(
                                        "Bấm '➕ Thêm Acc' bên dưới để nhập User:Pass, hút Acc đang mở trên máy hoặc mở Roblox trắng đăng nhập (Không dùng Web!).",
                                    )
                                    .size(12.0)
                                    .color(muted),
                                );
                            });
                            return;
                        }

                        if self.settings.show_groups {
                            let mut grouped: BTreeMap<String, Vec<Account>> = BTreeMap::new();
                            for acc in visible_accounts {
                                grouped.entry(acc.group.clone()).or_default().push(acc);
                            }
                            for (_raw_key, items) in grouped {
                                let title = items
                                    .first()
                                    .map(|a| a.display_group_title().to_string())
                                    .unwrap_or_else(|| "Default".into());
                                ui.add_space(4.0);
                                ui.horizontal(|ui| {
                                    ui.label(
                                        RichText::new(format!("▾ {title} ({})", items.len()))
                                            .strong()
                                            .size(12.0)
                                            .color(accent),
                                    );
                                    if ui
                                        .add_enabled(
                                            !self.worker_busy,
                                            egui::Button::new("Mở nhóm này").small(),
                                        )
                                        .clicked()
                                    {
                                        action_to_launch = Some((items.clone(), false));
                                    }
                                });
                                for acc in items {
                                    self.render_account_row(
                                        ui,
                                        &acc,
                                        acc_fg,
                                        accent,
                                        muted,
                                        acc_running_pid.get(&acc.id).copied(),
                                        &mut action_to_launch,
                                        &mut action_relogin_id,
                                        &mut action_autofill_acc,
                                    );
                                }
                            }
                        } else {
                            for acc in visible_accounts {
                                self.render_account_row(
                                    ui,
                                    &acc,
                                    acc_fg,
                                    accent,
                                    muted,
                                    acc_running_pid.get(&acc.id).copied(),
                                    &mut action_to_launch,
                                    &mut action_relogin_id,
                                    &mut action_autofill_acc,
                                );
                            }
                        }
                    });
            });

        if let Some((accs, join_place)) = action_to_launch {
            self.launch_accounts(accs, join_place);
        }
        if let Some(relogin_id) = action_relogin_id {
            self.launch_blank_and_capture(Some(relogin_id));
        }
        if let Some(af_acc) = action_autofill_acc {
            self.trigger_manual_autofill_on_running(&af_acc);
        }

        ui.add_space(8.0);

        ui.horizontal(|ui| {
            if ui
                .button(RichText::new("➕ Thêm Acc").strong())
                .on_hover_text(
                    "Thêm tài khoản bằng User:Pass, hàng loạt, hoặc mở App Roblox (Không qua Web)",
                )
                .clicked()
            {
                self.show_add_modal = true;
            }

            if ui
                .add_enabled(!self.selected_ids.is_empty(), egui::Button::new("🗑 Xóa"))
                .clicked()
            {
                let ids: Vec<String> = self.selected_ids.iter().cloned().collect();
                self.confirm_remove_modal = Some(ids);
            }

            if ui
                .add_enabled(
                    !self.worker_busy,
                    egui::Button::new("⚡ Hút Acc Trên Máy"),
                )
                .on_hover_text(
                    "Lấy ngay phiên tài khoản đang đăng nhập sẵn trong App Roblox trên máy bạn",
                )
                .clicked()
            {
                self.request_local_account_import();
            }

            if ui
                .checkbox(&mut self.settings.hide_usernames, "Ẩn tên")
                .changed()
            {
                self.save_settings();
            }
            if ui
                .checkbox(&mut self.settings.show_groups, "Chia nhóm")
                .changed()
            {
                self.save_settings();
            }
        });

        ui.add_space(6.0);

        ui.horizontal(|ui| {
            let selected_accs: Vec<Account> = self
                .store
                .accounts
                .iter()
                .filter(|a| self.selected_ids.contains(&a.id))
                .cloned()
                .collect();
            let all_visible = self.visible_accounts();

            if ui
                .add_enabled(
                    !self.worker_busy && !selected_accs.is_empty(),
                    egui::Button::new(
                        RichText::new(format!("▶ Mở Acc Đã Chọn ({})", selected_accs.len()))
                            .strong()
                            .size(13.5),
                    )
                    .min_size(egui::vec2(165.0, 34.0)),
                )
                .on_hover_text("Mở cửa sổ Roblox cho các tài khoản đã tích chọn")
                .clicked()
            {
                self.launch_accounts(selected_accs, false);
            }

            let launch_all_btn = egui::Button::new(
                RichText::new(format!("🚀 MỞ TẤT CẢ ACC ({})", all_visible.len()))
                    .strong()
                    .size(14.0)
                    .color(Color32::WHITE),
            )
            .fill(accent)
            .min_size(egui::vec2(195.0, 34.0));

            if ui
                .add_enabled(!self.worker_busy && !all_visible.is_empty(), launch_all_btn)
                .on_hover_text(
                    "Tự động mở lần lượt TẤT CẢ tài khoản trong danh sách sang từng cửa sổ Roblox riêng!",
                )
                .clicked()
            {
                self.launch_accounts(all_visible, false);
            }

            if ui
                .add_enabled(
                    !self.worker_busy,
                    egui::Button::new(RichText::new("🪟 Mở Roblox Trắng").size(13.0))
                        .min_size(egui::vec2(130.0, 34.0)),
                )
                .on_hover_text(
                    "Mở 1 cửa sổ Roblox mới ở màn hình Login và tự bắt tài khoản khi đăng nhập xong",
                )
                .clicked()
            {
                self.launch_blank_and_capture(None);
            }
        });
    }

    #[allow(clippy::too_many_arguments)]
    fn render_account_row(
        &mut self,
        ui: &mut egui::Ui,
        acc: &Account,
        acc_fg: Color32,
        accent: Color32,
        muted: Color32,
        running_pid: Option<u32>,
        action_to_launch: &mut Option<(Vec<Account>, bool)>,
        action_relogin_id: &mut Option<String>,
        action_autofill_acc: &mut Option<Account>,
    ) {
        let is_selected = self.selected_ids.contains(&acc.id);
        let is_active = self.active_id.as_deref() == Some(acc.id.as_str());

        let row_bg = if is_active || is_selected {
            Color32::from_rgba_unmultiplied(
                self.theme.accent[0],
                self.theme.accent[1],
                self.theme.accent[2],
                if is_active { 58 } else { 32 },
            )
        } else {
            Color32::TRANSPARENT
        };

        let frame = egui::Frame::NONE
            .fill(row_bg)
            .corner_radius(egui::CornerRadius::same(4))
            .inner_margin(egui::Margin::symmetric(6, 4));

        let resp = frame
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    let mut checked = is_selected;
                    if ui.checkbox(&mut checked, "").changed() {
                        if checked {
                            self.selected_ids.insert(acc.id.clone());
                            self.load_inspector_from(acc);
                        } else {
                            self.selected_ids.remove(&acc.id);
                        }
                    }

                    let name_text = acc.masked_username(self.settings.hide_usernames);
                    ui.add_sized(
                        [135.0, 18.0],
                        egui::Label::new(RichText::new(name_text).color(acc_fg).strong())
                            .truncate(),
                    );

                    let alias_txt = if acc.alias.is_empty() {
                        "—"
                    } else {
                        acc.alias.as_str()
                    };
                    ui.add_sized(
                        [100.0, 18.0],
                        egui::Label::new(RichText::new(alias_txt).color(accent)).truncate(),
                    );

                    let (badge_txt, badge_col) = if let Some(pid) = running_pid {
                        (format!("🟢 PID {pid}"), Color32::from_rgb(72, 222, 142))
                    } else if acc.has_session() {
                        ("🔑 Sẵn phiên".to_string(), Color32::from_rgb(88, 182, 255))
                    } else {
                        ("⌨ User:Pass".to_string(), Color32::from_rgb(245, 184, 75))
                    };
                    ui.add_sized(
                        [95.0, 18.0],
                        egui::Label::new(RichText::new(badge_txt).size(11.5).color(badge_col))
                            .truncate(),
                    );

                    let desc_line = acc.description.lines().next().unwrap_or("");
                    ui.add(
                        egui::Label::new(RichText::new(desc_line).size(12.0).color(muted))
                            .truncate(),
                    );
                });
            })
            .response
            .interact(Sense::click());

        if resp.clicked() {
            if ui.input(|i| i.modifiers.ctrl) {
                if is_selected {
                    self.selected_ids.remove(&acc.id);
                } else {
                    self.selected_ids.insert(acc.id.clone());
                    self.load_inspector_from(acc);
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
            ui.label(RichText::new(&acc.username).strong());
            ui.separator();
            if ui
                .add_enabled(!self.worker_busy, egui::Button::new("▶ Mở Roblox (Home)"))
                .clicked()
            {
                *action_to_launch = Some((vec![acc.clone()], false));
                ui.close_menu();
            }
            if ui
                .add_enabled(
                    !self.worker_busy,
                    egui::Button::new("🎮 Vào Place ID / Server hiện tại"),
                )
                .clicked()
            {
                *action_to_launch = Some((vec![acc.clone()], true));
                ui.close_menu();
            }
            if !acc.username.is_empty()
                && ui
                    .add_enabled(
                        !self.worker_busy,
                        egui::Button::new("⌨ Gõ User:Pass vào cửa sổ đang mở"),
                    )
                    .clicked()
            {
                *action_autofill_acc = Some(acc.clone());
                ui.close_menu();
            }
            if ui
                .add_enabled(
                    !self.worker_busy,
                    egui::Button::new("🔄 Mở Roblox đăng nhập lại (Làm mới phiên)"),
                )
                .clicked()
            {
                *action_relogin_id = Some(acc.id.clone());
                ui.close_menu();
            }
            ui.separator();
            if ui.button("📋 Sao chép Username").clicked() {
                ui.ctx().copy_text(acc.username.clone());
                ui.close_menu();
            }
            if !acc.password.is_empty() && ui.button("📋 Sao chép Password").clicked() {
                ui.ctx().copy_text(acc.password.clone());
                ui.close_menu();
            }
            if !acc.password.is_empty() && ui.button("📋 Sao chép User:Pass").clicked() {
                ui.ctx()
                    .copy_text(format!("{}:{}", acc.username, acc.password));
                ui.close_menu();
            }
            if let Some(uid) = acc.user_id {
                if ui.button("📋 Sao chép UserID").clicked() {
                    ui.ctx().copy_text(uid.to_string());
                    ui.close_menu();
                }
            }
            ui.separator();
            if ui.button("📁 Chuyển sang nhóm khác...").clicked() {
                self.move_group_modal = Some((vec![acc.id.clone()], acc.group.clone()));
                ui.close_menu();
            }
            if ui
                .button(RichText::new("🗑 Xóa tài khoản").color(Color32::from_rgb(245, 100, 100)))
                .clicked()
            {
                self.confirm_remove_modal = Some(vec![acc.id.clone()]);
                ui.close_menu();
            }
        });
    }

    fn render_right_panel(&mut self, ui: &mut egui::Ui) {
        let panel_bg = to_c32(self.theme.panel_bg);
        let border = to_c32(self.theme.border_color);
        let accent = to_c32(self.theme.accent);
        let muted = to_c32(self.theme.text_muted);
        let inp_fg = to_c32(self.theme.input_fg);
        let radius = egui::CornerRadius::same(self.theme.corner_radius);

        egui::Frame::NONE
            .fill(panel_bg)
            .stroke(Stroke::new(1.0_f32, border))
            .corner_radius(radius)
            .inner_margin(egui::Margin::same(10))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("🎮 VÀO GAME / SERVER (TRỰC TIẾP)")
                            .strong()
                            .color(accent),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui
                            .small_button("💾 Lưu vào Acc")
                            .on_hover_text(
                                "Gán riêng Place ID & Job ID này cho các tài khoản đang chọn",
                            )
                            .clicked()
                        {
                            let pid = self.settings.saved_place_id.trim().to_string();
                            let jid = self.settings.saved_job_id.trim().to_string();
                            let mut count = 0usize;
                            for a in &mut self.store.accounts {
                                if self.selected_ids.contains(&a.id) {
                                    a.saved_place_id = pid.clone();
                                    a.saved_job_id = jid.clone();
                                    count += 1;
                                }
                            }
                            self.save_accounts();
                            self.append_log(&format!(
                                "Đã lưu PlaceID/JobID riêng cho {count} tài khoản."
                            ));
                        }
                    });
                });
                ui.add_space(4.0);

                egui::Grid::new("place_job_grid")
                    .num_columns(2)
                    .spacing([8.0, 6.0])
                    .show(ui, |ui| {
                        ui.label("Place ID / Link:");
                        ui.add(
                            egui::TextEdit::singleline(&mut self.settings.saved_place_id)
                                .text_color(inp_fg)
                                .hint_text("VD: 2753915549 hoặc dán link game / VIP")
                                .desired_width(f32::INFINITY),
                        );
                        ui.end_row();

                        ui.label("Job ID / VIP:");
                        ui.add(
                            egui::TextEdit::singleline(&mut self.settings.saved_job_id)
                                .text_color(inp_fg)
                                .hint_text("Để trống = Server ngẫu nhiên, hoặc VIP:code")
                                .desired_width(f32::INFINITY),
                        );
                        ui.end_row();
                    });

                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    let selected_accs: Vec<Account> = self
                        .store
                        .accounts
                        .iter()
                        .filter(|a| self.selected_ids.contains(&a.id))
                        .cloned()
                        .collect();
                    let all_accs = self.visible_accounts();

                    if ui
                        .add_enabled(
                            !self.worker_busy && !selected_accs.is_empty(),
                            egui::Button::new(RichText::new("▶ Join Server (Đã chọn)").strong()),
                        )
                        .clicked()
                    {
                        self.launch_accounts(selected_accs, true);
                    }
                    if ui
                        .add_enabled(
                            !self.worker_busy && !all_accs.is_empty(),
                            egui::Button::new(
                                RichText::new("🚀 Join Server (TẤT CẢ)")
                                    .strong()
                                    .color(Color32::WHITE),
                            )
                            .fill(accent),
                        )
                        .clicked()
                    {
                        self.launch_accounts(all_accs, true);
                    }
                    if ui.button("🌐 Server").clicked() {
                        self.show_server_list = true;
                        self.request_public_servers();
                    }
                });
            });

        ui.add_space(8.0);

        egui::Frame::NONE
            .fill(panel_bg)
            .stroke(Stroke::new(1.0_f32, border))
            .corner_radius(radius)
            .inner_margin(egui::Margin::same(10))
            .show(ui, |ui| {
                ui.label(
                    RichText::new("👤 QUẢN LÝ TÀI KHOẢN ĐANG CHỌN")
                        .strong()
                        .color(accent),
                );
                ui.add_space(4.0);

                let has_selection = !self.selected_ids.is_empty() || self.active_id.is_some();
                ui.add_enabled_ui(has_selection, |ui| {
                    ui.horizontal(|ui| {
                        ui.label("Alias:");
                        ui.add(
                            egui::TextEdit::singleline(&mut self.edit_alias)
                                .text_color(inp_fg)
                                .hint_text("Biệt danh (VD: Farm Chính)")
                                .desired_width(185.0),
                        );
                        if ui.button("Lưu Alias").clicked() {
                            let val = self.edit_alias.trim().to_string();
                            for a in &mut self.store.accounts {
                                if self.selected_ids.contains(&a.id)
                                    || self.active_id.as_deref() == Some(a.id.as_str())
                                {
                                    a.alias = val.clone();
                                }
                            }
                            self.save_accounts();
                            self.append_log("Đã cập nhật Alias.");
                        }
                    });

                    ui.horizontal(|ui| {
                        ui.label("Nhóm:");
                        ui.add(
                            egui::TextEdit::singleline(&mut self.edit_group)
                                .text_color(inp_fg)
                                .hint_text("VD: 001 Blox Fruits")
                                .desired_width(180.0),
                        );
                        if ui.button("Đặt Nhóm").clicked() {
                            let val = if self.edit_group.trim().is_empty() {
                                "Default".to_string()
                            } else {
                                self.edit_group.trim().to_string()
                            };
                            for a in &mut self.store.accounts {
                                if self.selected_ids.contains(&a.id)
                                    || self.active_id.as_deref() == Some(a.id.as_str())
                                {
                                    a.group = val.clone();
                                }
                            }
                            self.save_accounts();
                            self.append_log(&format!("Đã chuyển tài khoản vào nhóm '{val}'."));
                        }
                    });

                    if let Some(aid) = self.active_id.clone() {
                        ui.horizontal(|ui| {
                            ui.label("User:");
                            ui.add(
                                egui::TextEdit::singleline(&mut self.edit_username)
                                    .text_color(inp_fg)
                                    .desired_width(98.0),
                            );
                            ui.label("Pass:");
                            ui.add(
                                egui::TextEdit::singleline(&mut self.edit_password)
                                    .text_color(inp_fg)
                                    .password(!self.show_edit_password)
                                    .desired_width(92.0),
                            );
                            if ui
                                .small_button(if self.show_edit_password { "🙈" } else { "👁" })
                                .clicked()
                            {
                                self.show_edit_password = !self.show_edit_password;
                            }
                            if ui.small_button("Lưu").clicked() {
                                if let Some(a) =
                                    self.store.accounts.iter_mut().find(|x| x.id == aid)
                                {
                                    a.username = self.edit_username.trim().to_string();
                                    a.password = self.edit_password.clone();
                                    self.save_accounts();
                                    self.append_log("Đã lưu Username / Password.");
                                }
                            }
                        });
                    }

                    ui.add(
                        egui::TextEdit::multiline(&mut self.edit_description)
                            .text_color(inp_fg)
                            .hint_text(
                                "Ghi chú tài khoản (Level, vật phẩm, trái ác quỷ, ghi chú farm...)",
                            )
                            .desired_rows(3)
                            .desired_width(f32::INFINITY),
                    );
                    if ui.button("💾 Lưu Ghi chú (Set Description)").clicked() {
                        let desc = self.edit_description.clone();
                        for a in &mut self.store.accounts {
                            if self.selected_ids.contains(&a.id)
                                || self.active_id.as_deref() == Some(a.id.as_str())
                            {
                                a.description = desc.clone();
                            }
                        }
                        self.save_accounts();
                        self.append_log("Đã lưu ghi chú tài khoản.");
                    }
                });
            });

        ui.add_space(8.0);

        egui::Frame::NONE
            .fill(panel_bg)
            .stroke(Stroke::new(1.0_f32, border))
            .corner_radius(radius)
            .inner_margin(egui::Margin::same(10))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(format!(
                            "🖥 CỬA SỔ ROBLOX ĐANG CHẠY ({})",
                            self.running_procs.len()
                        ))
                        .strong()
                        .color(accent),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui
                            .add_enabled(
                                !self.running_procs.is_empty(),
                                egui::Button::new(
                                    RichText::new("🛑 Đóng Tất Cả (Stop All)")
                                        .color(Color32::from_rgb(255, 115, 115))
                                        .strong(),
                                ),
                            )
                            .clicked()
                        {
                            self.cancel_flag.store(true, Ordering::SeqCst);
                            let killed = multi_instance::stop_all_roblox();
                            self.append_log(&format!("Đã đóng {killed} cửa sổ Roblox."));
                            self.refresh_processes();
                        }
                    });
                });
                ui.add_space(4.0);

                let mut kill_pid: Option<u32> = None;
                egui::ScrollArea::vertical()
                    .id_salt("running_instances_scroll")
                    .max_height(105.0)
                    .show(ui, |ui| {
                        if self.running_procs.is_empty() {
                            ui.label(
                                RichText::new("Chưa có cửa sổ Roblox nào đang mở.")
                                    .size(12.0)
                                    .color(muted),
                            );
                        } else {
                            for (i, proc) in self.running_procs.iter().enumerate() {
                                let owner = self
                                    .pid_to_account
                                    .get(&proc.pid)
                                    .map(|(_, u)| u.as_str())
                                    .unwrap_or("Cửa sổ ngoài / Trắng");
                                let mins = proc.uptime_secs / 60;
                                let secs = proc.uptime_secs % 60;
                                ui.horizontal(|ui| {
                                    ui.label(
                                        RichText::new(format!("#{}", i + 1))
                                            .strong()
                                            .color(accent),
                                    );
                                    ui.label(format!("PID {}", proc.pid));
                                    ui.label(RichText::new(owner).strong());
                                    ui.label(
                                        RichText::new(format!("{mins}m {secs:02}s")).color(muted),
                                    );
                                    ui.with_layout(
                                        egui::Layout::right_to_left(egui::Align::Center),
                                        |ui| {
                                            if ui.small_button("✖ Đóng").clicked() {
                                                kill_pid = Some(proc.pid);
                                            }
                                        },
                                    );
                                });
                            }
                        }
                    });

                if let Some(pid) = kill_pid {
                    if multi_instance::kill_process(pid) {
                        self.append_log(&format!("Đã đóng cửa sổ Roblox PID {pid}."));
                        self.refresh_processes();
                    }
                }

                ui.separator();
                ui.label(
                    RichText::new("📜 NHẬT KÝ HOẠT ĐỘNG")
                        .size(11.5)
                        .strong()
                        .color(muted),
                );
                egui::ScrollArea::vertical()
                    .id_salt("activity_log_scroll")
                    .stick_to_bottom(true)
                    .max_height(105.0)
                    .show(ui, |ui| {
                        for line in &self.logs {
                            ui.label(
                                RichText::new(line)
                                    .monospace()
                                    .size(11.2)
                                    .color(Color32::from_rgb(130, 214, 172)),
                            );
                        }
                    });
            });
    }
}
