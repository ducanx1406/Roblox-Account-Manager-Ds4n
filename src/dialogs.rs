use crate::app::RamDs4nApp;
use crate::models::{parse_bulk_credentials, Account};
use crate::multi_instance;
use crate::roblox::PublicServer;
use crate::theme::{parse_hex_rgb, rgb_to_hex, to_c32, ThemeConfig};
use crate::{APP_CREDIT, APP_NAME, APP_VERSION};
use eframe::egui::{self, Color32, RichText};
use std::sync::atomic::Ordering;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AddTab {
    SingleUserPass,
    BulkUserPass,
    OpenRobloxLogin,
    LocalOrCookie,
}

#[derive(Debug, Clone)]
pub enum ServerState {
    Idle,
    Loading,
    Ready(Vec<PublicServer>),
    Error(String),
}

pub fn build_hex_inputs(theme: &ThemeConfig) -> [String; 15] {
    [
        rgb_to_hex(theme.window_bg),
        rgb_to_hex(theme.panel_bg),
        rgb_to_hex(theme.account_bg),
        rgb_to_hex(theme.account_fg),
        rgb_to_hex(theme.header_bg),
        rgb_to_hex(theme.header_fg),
        rgb_to_hex(theme.group_header_color),
        rgb_to_hex(theme.text_primary),
        rgb_to_hex(theme.text_muted),
        rgb_to_hex(theme.accent),
        rgb_to_hex(theme.button_bg),
        rgb_to_hex(theme.button_fg),
        rgb_to_hex(theme.input_bg),
        rgb_to_hex(theme.input_fg),
        rgb_to_hex(theme.border_color),
    ]
}

pub fn render_all_dialogs(app: &mut RamDs4nApp, ctx: &egui::Context) {
    if app.show_add_modal {
        render_add_account_window(app, ctx);
    }
    if app.show_account_utilities {
        render_account_utilities_window(app, ctx);
    }
    if app.show_account_control {
        render_account_control_window(app, ctx);
    }
    if app.show_theme_editor {
        render_theme_editor_window(app, ctx);
    }
    if app.show_server_list {
        render_server_list_window(app, ctx);
    }
    if app.show_settings {
        render_settings_window(app, ctx);
    }
    if app.show_about {
        render_about_window(app, ctx);
    }
    render_small_modals(app, ctx);
}

fn render_account_utilities_window(app: &mut RamDs4nApp, ctx: &egui::Context) {
    let mut open = app.show_account_utilities;
    let inp_fg = to_c32(app.theme.input_fg);
    let accent = to_c32(app.theme.accent);

    egui::Window::new("Account Utilities")
        .open(&mut open)
        .resizable(false)
        .default_width(370.0)
        .show(ctx, |ui| {
            let active_acc = app
                .active_id
                .as_ref()
                .and_then(|id| app.store.accounts.iter().find(|a| &a.id == id).cloned());

            let Some(acc) = active_acc else {
                ui.label("Hãy chọn 1 tài khoản ở bảng bên trái để chỉnh sửa.");
                return;
            };

            ui.horizontal(|ui| {
                ui.label("Đang chọn:");
                ui.label(RichText::new(&acc.username).strong().color(accent));
                ui.label(if acc.has_session() {
                    "(Đã lưu phiên)"
                } else {
                    "(Chưa có phiên - User:Pass)"
                });
            });
            ui.separator();

            egui::Grid::new("acc_utils_grid")
                .num_columns(3)
                .spacing([6.0, 6.0])
                .show(ui, |ui| {
                    ui.label("Username:");
                    ui.add(
                        egui::TextEdit::singleline(&mut app.edit_username)
                            .text_color(inp_fg)
                            .desired_width(185.0),
                    );
                    ui.label("");
                    ui.end_row();

                    ui.label("Password:");
                    ui.add(
                        egui::TextEdit::singleline(&mut app.edit_password)
                            .text_color(inp_fg)
                            .password(!app.show_edit_password)
                            .desired_width(185.0),
                    );
                    if ui
                        .small_button(if app.show_edit_password { "Hide" } else { "Show" })
                        .clicked()
                    {
                        app.show_edit_password = !app.show_edit_password;
                    }
                    ui.end_row();

                    ui.label("Group:");
                    ui.add(
                        egui::TextEdit::singleline(&mut app.edit_group)
                            .text_color(inp_fg)
                            .desired_width(185.0),
                    );
                    if ui.button("Set Group").clicked() {
                        let g = if app.edit_group.trim().is_empty() {
                            "Default".to_string()
                        } else {
                            app.edit_group.trim().to_string()
                        };
                        for a in &mut app.store.accounts {
                            if app.selected_ids.contains(&a.id) {
                                a.group = g.clone();
                            }
                        }
                        app.save_accounts();
                    }
                    ui.end_row();
                });

            ui.add_space(6.0);
            ui.horizontal(|ui| {
                if ui.button("Save User / Pass").clicked() {
                    if let Some(a) = app.store.accounts.iter_mut().find(|x| x.id == acc.id) {
                        a.username = app.edit_username.trim().to_string();
                        a.password = app.edit_password.clone();
                        app.save_accounts();
                        app.append_log("Updated account credentials.");
                    }
                }
                if ui
                    .add_enabled(
                        !app.worker_busy && !acc.username.is_empty(),
                        egui::Button::new("Auto-Fill Open Roblox"),
                    )
                    .clicked()
                {
                    app.trigger_manual_autofill_on_running(&acc);
                }
                if ui
                    .add_enabled(
                        !app.worker_busy,
                        egui::Button::new("Re-login via Roblox"),
                    )
                    .clicked()
                {
                    app.launch_blank_and_capture(Some(acc.id.clone()));
                }
            });
        });
    app.show_account_utilities = open;
}

fn render_account_control_window(app: &mut RamDs4nApp, ctx: &egui::Context) {
    let mut open = app.show_account_control;
    let accent = to_c32(app.theme.accent);
    let muted = to_c32(app.theme.text_muted);

    egui::Window::new(format!("Account & MultiRoblox Control • cre: {APP_CREDIT}"))
        .open(&mut open)
        .default_width(480.0)
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                let all_accs = app.ordered_accounts();
                if ui
                    .add_enabled(
                        !app.worker_busy,
                        egui::Button::new("Launch Blank Instance"),
                    )
                    .clicked()
                {
                    app.launch_blank_and_capture(None);
                }
                if ui
                    .add_enabled(
                        !app.worker_busy && !all_accs.is_empty(),
                        egui::Button::new(
                            RichText::new(format!("Launch All Accounts ({})", all_accs.len()))
                                .strong()
                                .color(Color32::WHITE),
                        )
                        .fill(accent),
                    )
                    .clicked()
                {
                    app.launch_accounts(all_accs, false);
                }
                if ui
                    .add_enabled(
                        !app.running_procs.is_empty() || app.worker_busy,
                        egui::Button::new(
                            RichText::new("Stop All").color(Color32::from_rgb(255, 110, 110)),
                        ),
                    )
                    .clicked()
                {
                    app.cancel_flag.store(true, Ordering::SeqCst);
                    let killed = multi_instance::stop_all_roblox();
                    app.append_log(&format!("Stopped {killed} Roblox client(s)."));
                    app.refresh_processes();
                }
            });

            if app.worker_busy {
                ui.separator();
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label(RichText::new(&app.worker_banner).strong());
                });
            }

            ui.separator();
            ui.label(
                RichText::new(format!(
                    "RUNNING INSTANCES ({})",
                    app.running_procs.len()
                ))
                .size(11.5)
                .strong()
                .color(muted),
            );

            let mut kill_pid: Option<u32> = None;
            egui::ScrollArea::vertical()
                .id_salt("ctrl_instances_scroll")
                .max_height(110.0)
                .show(ui, |ui| {
                    if app.running_procs.is_empty() {
                        ui.label(RichText::new("No Roblox windows running.").color(muted));
                    } else {
                        for (i, proc) in app.running_procs.iter().enumerate() {
                            let owner = app
                                .pid_to_account
                                .get(&proc.pid)
                                .map(|(_, u)| u.as_str())
                                .unwrap_or("External / Blank");
                            let mins = proc.uptime_secs / 60;
                            let secs = proc.uptime_secs % 60;
                            ui.horizontal(|ui| {
                                ui.label(RichText::new(format!("#{}", i + 1)).color(accent));
                                ui.label(format!("PID {}", proc.pid));
                                ui.label(RichText::new(owner).strong());
                                ui.label(
                                    RichText::new(format!("{mins}m {secs:02}s")).color(muted),
                                );
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        if ui.small_button("Kill").clicked() {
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
                    app.append_log(&format!("Closed PID {pid}."));
                    app.refresh_processes();
                }
            }

            ui.separator();
            ui.label(RichText::new("ACTIVITY LOG").size(11.5).strong().color(muted));
            egui::ScrollArea::vertical()
                .id_salt("ctrl_log_scroll")
                .stick_to_bottom(true)
                .max_height(110.0)
                .show(ui, |ui| {
                    for line in &app.logs {
                        ui.label(
                            RichText::new(line)
                                .monospace()
                                .size(11.0)
                                .color(Color32::from_rgb(130, 214, 172)),
                        );
                    }
                });
        });
    app.show_account_control = open;
}

fn render_add_account_window(app: &mut RamDs4nApp, ctx: &egui::Context) {
    let mut open = app.show_add_modal;
    let accent = to_c32(app.theme.accent);
    let inp_fg = to_c32(app.theme.input_fg);

    egui::Window::new("Add Account (Direct Roblox Client - No Web)")
        .open(&mut open)
        .collapsible(false)
        .resizable(false)
        .default_width(460.0)
        .show(ctx, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.selectable_value(&mut app.add_tab, AddTab::SingleUserPass, "User:Pass");
                ui.selectable_value(&mut app.add_tab, AddTab::BulkUserPass, "Bulk User:Pass");
                ui.selectable_value(
                    &mut app.add_tab,
                    AddTab::OpenRobloxLogin,
                    "Open Roblox Login",
                );
                ui.selectable_value(&mut app.add_tab, AddTab::LocalOrCookie, "PC Session / Cookie");
            });
            ui.separator();

            match app.add_tab {
                AddTab::SingleUserPass => {
                    ui.label(
                        "Thêm tài khoản trực tiếp. Lần mở đầu tiên sẽ mở RobloxPlayerBeta.exe, tự điền User:Pass và tự lưu phiên để các lần sau vào thẳng!",
                    );
                    ui.add_space(6.0);
                    egui::Grid::new("add_single_grid")
                        .num_columns(2)
                        .spacing([10.0, 6.0])
                        .show(ui, |ui| {
                            ui.label("Username:");
                            ui.add(
                                egui::TextEdit::singleline(&mut app.add_user)
                                    .text_color(inp_fg)
                                    .desired_width(310.0),
                            );
                            ui.end_row();

                            ui.label("Password:");
                            ui.add(
                                egui::TextEdit::singleline(&mut app.add_pass)
                                    .text_color(inp_fg)
                                    .password(true)
                                    .desired_width(310.0),
                            );
                            ui.end_row();

                            ui.label("Alias:");
                            ui.add(
                                egui::TextEdit::singleline(&mut app.add_alias)
                                    .text_color(inp_fg)
                                    .desired_width(310.0),
                            );
                            ui.end_row();

                            ui.label("Group:");
                            ui.add(
                                egui::TextEdit::singleline(&mut app.add_group)
                                    .text_color(inp_fg)
                                    .desired_width(310.0),
                            );
                            ui.end_row();

                            ui.label("Description:");
                            ui.add(
                                egui::TextEdit::singleline(&mut app.add_desc)
                                    .text_color(inp_fg)
                                    .desired_width(310.0),
                            );
                            ui.end_row();
                        });

                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        let valid = !app.add_user.trim().is_empty();
                        if ui
                            .add_enabled(valid, egui::Button::new("Save to List"))
                            .clicked()
                        {
                            let acc = build_new_cred_acc(app);
                            app.store.accounts.push(acc.clone());
                            app.save_accounts();
                            app.select_single_account(&acc);
                            clear_single_add_fields(app);
                            app.show_add_modal = false;
                        }
                        if ui
                            .add_enabled(
                                valid && !app.worker_busy,
                                egui::Button::new(
                                    RichText::new("Save & Launch Roblox Now")
                                        .color(Color32::WHITE)
                                        .strong(),
                                )
                                .fill(accent),
                            )
                            .clicked()
                        {
                            let acc = build_new_cred_acc(app);
                            app.store.accounts.push(acc.clone());
                            app.save_accounts();
                            app.select_single_account(&acc);
                            clear_single_add_fields(app);
                            app.show_add_modal = false;
                            app.launch_accounts(vec![acc], false);
                        }
                    });
                }

                AddTab::BulkUserPass => {
                    ui.label("Nhập danh sách `username:password` hoặc `username|password` (mỗi dòng 1 acc):");
                    ui.horizontal(|ui| {
                        ui.label("Group:");
                        ui.add(
                            egui::TextEdit::singleline(&mut app.add_group)
                                .text_color(inp_fg)
                                .desired_width(180.0),
                        );
                    });
                    ui.add(
                        egui::TextEdit::multiline(&mut app.add_bulk_text)
                            .text_color(inp_fg)
                            .hint_text("user1:pass1\nuser2:pass2")
                            .desired_rows(6)
                            .desired_width(f32::INFINITY),
                    );
                    let preview_count = parse_bulk_credentials(&app.add_bulk_text).len();
                    ui.horizontal(|ui| {
                        ui.label(format!("Hợp lệ: {preview_count} tài khoản"));
                        if ui
                            .add_enabled(
                                preview_count > 0,
                                egui::Button::new(format!("Import {preview_count} Accounts")),
                            )
                            .clicked()
                        {
                            let pairs = parse_bulk_credentials(&app.add_bulk_text);
                            let grp = if app.add_group.trim().is_empty() {
                                "Default".into()
                            } else {
                                app.add_group.trim().to_string()
                            };
                            for (u, p) in pairs {
                                if let Some(ex) = app
                                    .store
                                    .accounts
                                    .iter_mut()
                                    .find(|a| a.username.eq_ignore_ascii_case(&u))
                                {
                                    ex.password = p;
                                    ex.group = grp.clone();
                                } else {
                                    let mut a = Account::new_credentials(&u, &p);
                                    a.group = grp.clone();
                                    app.store.accounts.push(a);
                                }
                            }
                            app.save_accounts();
                            app.add_bulk_text.clear();
                            app.show_add_modal = false;
                        }
                    });
                }

                AddTab::OpenRobloxLogin => {
                    ui.label(
                        "Mở 1 cửa sổ RobloxPlayerBeta.exe trắng ở màn hình Login (chuẩn MultiRoblox). Ngay khi bạn đăng nhập xong, app tự động lưu tài khoản vào bảng!",
                    );
                    ui.add_space(8.0);
                    if ui
                        .add_enabled(
                            !app.worker_busy,
                            egui::Button::new(
                                RichText::new("Open Clean Roblox Window & Capture Login")
                                    .color(Color32::WHITE)
                                    .strong(),
                            )
                            .fill(accent)
                            .min_size(egui::vec2(340.0, 32.0)),
                        )
                        .clicked()
                    {
                        app.show_add_modal = false;
                        app.launch_blank_and_capture(None);
                    }
                }

                AddTab::LocalOrCookie => {
                    if ui
                        .add_enabled(
                            !app.worker_busy,
                            egui::Button::new("Import Current Logged-In PC Roblox Session"),
                        )
                        .clicked()
                    {
                        app.show_add_modal = false;
                        app.request_local_account_import();
                    }
                    ui.separator();
                    ui.label("Hoặc dán `.ROBLOSECURITY` cookie (mỗi dòng 1 cookie):");
                    ui.add(
                        egui::TextEdit::multiline(&mut app.add_cookie_text)
                            .text_color(inp_fg)
                            .desired_rows(4)
                            .desired_width(f32::INFINITY),
                    );
                    if ui
                        .add_enabled(
                            !app.worker_busy && !app.add_cookie_text.trim().is_empty(),
                            egui::Button::new("Import Cookie(s)"),
                        )
                        .clicked()
                    {
                        let lines: Vec<String> = app
                            .add_cookie_text
                            .lines()
                            .map(|l| l.trim().to_string())
                            .filter(|l| !l.is_empty())
                            .collect();
                        let grp = app.add_group.clone();
                        app.add_cookie_text.clear();
                        app.show_add_modal = false;
                        app.request_cookie_batch_import(lines, grp);
                    }
                }
            }
        });
    if !open {
        app.show_add_modal = false;
    }
}

fn build_new_cred_acc(app: &RamDs4nApp) -> Account {
    let mut acc = Account::new_credentials(&app.add_user, &app.add_pass);
    acc.alias = app.add_alias.trim().to_string();
    acc.group = if app.add_group.trim().is_empty() {
        "Default".into()
    } else {
        app.add_group.trim().into()
    };
    acc.description = app.add_desc.trim().to_string();
    acc
}

fn clear_single_add_fields(app: &mut RamDs4nApp) {
    app.add_user.clear();
    app.add_pass.clear();
    app.add_alias.clear();
    app.add_desc.clear();
}

fn render_theme_editor_window(app: &mut RamDs4nApp, ctx: &egui::Context) {
    let mut open = app.show_theme_editor;
    let inp_fg = to_c32(app.theme.input_fg);

    egui::Window::new("Theme Editor")
        .open(&mut open)
        .resizable(true)
        .default_width(420.0)
        .show(ctx, |ui| {
            ui.label(RichText::new("Presets:").strong());
            ui.horizontal_wrapped(|ui| {
                for preset in ThemeConfig::presets() {
                    let selected = app.theme.preset_name == preset.preset_name;
                    if ui.selectable_label(selected, &preset.preset_name).clicked() {
                        app.hex_inputs = build_hex_inputs(&preset);
                        app.theme = preset;
                        app.theme_dirty = true;
                    }
                }
            });

            ui.separator();
            ui.horizontal_wrapped(|ui| {
                if ui
                    .checkbox(&mut app.theme.dark_mode, "Dark Base")
                    .changed()
                {
                    app.theme.preset_name = "Custom".into();
                    app.theme_dirty = true;
                }
                if ui
                    .checkbox(&mut app.theme.dark_top_bar, "Dark Top Bar")
                    .changed()
                {
                    app.theme.preset_name = "Custom".into();
                    app.theme_dirty = true;
                }
                if ui
                    .checkbox(&mut app.theme.show_headers, "Show Headers")
                    .changed()
                {
                    app.theme.preset_name = "Custom".into();
                    app.theme_dirty = true;
                }
                ui.label("Radius:");
                if ui
                    .add(egui::Slider::new(&mut app.theme.corner_radius, 0..=14).suffix("px"))
                    .changed()
                {
                    app.theme.preset_name = "Custom".into();
                    app.theme_dirty = true;
                }
            });

            ui.separator();
            let mut changed = false;
            egui::ScrollArea::vertical().max_height(260.0).show(ui, |ui| {
                egui::Grid::new("theme_colors_grid")
                    .num_columns(3)
                    .spacing([10.0, 5.0])
                    .show(ui, |ui| {
                        changed |= color_row(
                            ui,
                            "Forms Background",
                            &mut app.theme.window_bg,
                            &mut app.hex_inputs[0],
                            inp_fg,
                        );
                        changed |= color_row(
                            ui,
                            "Panel Background",
                            &mut app.theme.panel_bg,
                            &mut app.hex_inputs[1],
                            inp_fg,
                        );
                        changed |= color_row(
                            ui,
                            "Accounts Background",
                            &mut app.theme.account_bg,
                            &mut app.hex_inputs[2],
                            inp_fg,
                        );
                        changed |= color_row(
                            ui,
                            "Accounts Foreground",
                            &mut app.theme.account_fg,
                            &mut app.hex_inputs[3],
                            inp_fg,
                        );
                        changed |= color_row(
                            ui,
                            "Table Header BG",
                            &mut app.theme.header_bg,
                            &mut app.hex_inputs[4],
                            inp_fg,
                        );
                        changed |= color_row(
                            ui,
                            "Table Header FG",
                            &mut app.theme.header_fg,
                            &mut app.hex_inputs[5],
                            inp_fg,
                        );
                        changed |= color_row(
                            ui,
                            "Group Title Color",
                            &mut app.theme.group_header_color,
                            &mut app.hex_inputs[6],
                            inp_fg,
                        );
                        changed |= color_row(
                            ui,
                            "Labels / Forms FG",
                            &mut app.theme.text_primary,
                            &mut app.hex_inputs[7],
                            inp_fg,
                        );
                        changed |= color_row(
                            ui,
                            "Muted Text",
                            &mut app.theme.text_muted,
                            &mut app.hex_inputs[8],
                            inp_fg,
                        );
                        changed |= color_row(
                            ui,
                            "Selection / Accent",
                            &mut app.theme.accent,
                            &mut app.hex_inputs[9],
                            inp_fg,
                        );
                        changed |= color_row(
                            ui,
                            "Buttons Background",
                            &mut app.theme.button_bg,
                            &mut app.hex_inputs[10],
                            inp_fg,
                        );
                        changed |= color_row(
                            ui,
                            "Buttons Foreground",
                            &mut app.theme.button_fg,
                            &mut app.hex_inputs[11],
                            inp_fg,
                        );
                        changed |= color_row(
                            ui,
                            "TextBoxes Background",
                            &mut app.theme.input_bg,
                            &mut app.hex_inputs[12],
                            inp_fg,
                        );
                        changed |= color_row(
                            ui,
                            "TextBoxes Foreground",
                            &mut app.theme.input_fg,
                            &mut app.hex_inputs[13],
                            inp_fg,
                        );
                        changed |= color_row(
                            ui,
                            "Borders",
                            &mut app.theme.border_color,
                            &mut app.hex_inputs[14],
                            inp_fg,
                        );
                    });
            });

            if changed {
                app.theme.preset_name = "Custom".into();
                app.theme_dirty = true;
            }
        });
    app.show_theme_editor = open;
}

fn color_row(
    ui: &mut egui::Ui,
    label: &str,
    rgb: &mut [u8; 3],
    hex_buf: &mut String,
    inp_fg: Color32,
) -> bool {
    let mut changed = false;
    ui.label(label);
    if ui.color_edit_button_srgb(rgb).changed() {
        *hex_buf = rgb_to_hex(*rgb);
        changed = true;
    }
    let te = ui.add(
        egui::TextEdit::singleline(hex_buf)
            .text_color(inp_fg)
            .desired_width(76.0),
    );
    if te.changed() {
        if let Some(parsed) = parse_hex_rgb(hex_buf) {
            *rgb = parsed;
            changed = true;
        }
    }
    ui.end_row();
    changed
}

fn render_server_list_window(app: &mut RamDs4nApp, ctx: &egui::Context) {
    let mut open = app.show_server_list;
    egui::Window::new("Server List")
        .open(&mut open)
        .default_width(500.0)
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(format!(
                    "{} ({})",
                    app.current_place_name, app.settings.saved_place_id
                ));
                if ui.button("Refresh").clicked() {
                    app.request_public_servers();
                }
            });
            ui.separator();

            match app.server_state.clone() {
                ServerState::Idle => {
                    ui.label("Click Refresh to load servers.");
                }
                ServerState::Loading => {
                    ui.horizontal(|ui| {
                        ui.spinner();
                        ui.label("Loading public servers...");
                    });
                }
                ServerState::Error(err) => {
                    ui.label(RichText::new(err).color(Color32::from_rgb(245, 105, 105)));
                }
                ServerState::Ready(servers) => {
                    if servers.is_empty() {
                        ui.label("No public servers found.");
                    } else {
                        egui::ScrollArea::vertical().max_height(260.0).show(ui, |ui| {
                            egui::Grid::new("servers_table_grid")
                                .striped(true)
                                .num_columns(5)
                                .spacing([12.0, 5.0])
                                .show(ui, |ui| {
                                    ui.strong("Job ID");
                                    ui.strong("Playing");
                                    ui.strong("Ping");
                                    ui.strong("FPS");
                                    ui.strong("");
                                    ui.end_row();

                                    for s in servers {
                                        let char_count = s.id.chars().count();
                                        let short = if char_count > 22 {
                                            let head: String = s.id.chars().take(22).collect();
                                            format!("{head}…")
                                        } else {
                                            s.id.clone()
                                        };
                                        ui.label(short).on_hover_text(&s.id);
                                        ui.label(format!("{}/{}", s.playing, s.max_players));
                                        ui.label(format!("{} ms", s.ping));
                                        ui.label(format!("{:.0}", s.fps));
                                        ui.horizontal(|ui| {
                                            if ui.small_button("Copy").clicked() {
                                                app.settings.saved_job_id = s.id.clone();
                                                app.save_settings();
                                            }
                                            if ui
                                                .add_enabled(
                                                    !app.worker_busy,
                                                    egui::Button::new("Join").small(),
                                                )
                                                .clicked()
                                            {
                                                app.settings.saved_job_id = s.id.clone();
                                                app.save_settings();
                                                let accs = app.selected_accounts_list();
                                                app.launch_accounts(accs, true);
                                            }
                                        });
                                        ui.end_row();
                                    }
                                });
                        });
                    }
                }
            }
        });
    app.show_server_list = open;
}

fn render_settings_window(app: &mut RamDs4nApp, ctx: &egui::Context) {
    let mut open = app.show_settings;
    egui::Window::new("Settings")
        .open(&mut open)
        .resizable(false)
        .default_width(430.0)
        .show(ctx, |ui| {
            let mut dirty = false;

            ui.label(RichText::new("RobloxPlayerBeta.exe Path:").strong());
            let cur = app
                .player_path
                .as_ref()
                .map(|p| p.display().to_string())
                .unwrap_or_else(|| "Not found".into());
            ui.label(RichText::new(cur).monospace().size(11.0));
            ui.horizontal(|ui| {
                if ui.button("Choose RobloxPlayerBeta.exe...").clicked() {
                    app.browse_player_exe();
                }
                if ui.button("Auto-Detect").clicked() {
                    app.settings.custom_player_path = None;
                    app.player_path = crate::roblox::discover_player_exe(None);
                    dirty = true;
                }
            });

            ui.separator();
            dirty |= ui
                .checkbox(&mut app.settings.keep_on_top, "Always On Top")
                .changed();
            dirty |= ui
                .checkbox(&mut app.settings.show_groups, "Group Accounts")
                .changed();

            ui.horizontal(|ui| {
                ui.label("Account Join / Launch All Delay:");
                dirty |= ui
                    .add(egui::Slider::new(&mut app.settings.launch_delay_secs, 2..=20).suffix("s"))
                    .changed();
            });

            ui.separator();
            ui.label(RichText::new("First-Time Login Auto-Fill (User:Pass):").strong());
            dirty |= ui
                .checkbox(
                    &mut app.settings.auto_fill_enabled,
                    "Auto-type User:Pass on first launch",
                )
                .changed();
            ui.horizontal(|ui| {
                ui.label("Login UI Load Delay:");
                dirty |= ui
                    .add(
                        egui::Slider::new(&mut app.settings.auto_fill_delay_ms, 1500..=9000)
                            .suffix(" ms"),
                    )
                    .changed();
            });
            ui.horizontal(|ui| {
                ui.label("Username Box X / Y:");
                dirty |= ui
                    .add(egui::Slider::new(&mut app.settings.login_box_rel_x, 0.20..=0.80))
                    .changed();
                dirty |= ui
                    .add(egui::Slider::new(&mut app.settings.login_box_rel_y, 0.20..=0.75))
                    .changed();
            });

            if dirty {
                app.save_settings();
            }
        });
    app.show_settings = open;
}

fn render_about_window(app: &mut RamDs4nApp, ctx: &egui::Context) {
    let mut open = app.show_about;
    let accent = to_c32(app.theme.accent);
    egui::Window::new("Info & Credits")
        .open(&mut open)
        .collapsible(false)
        .resizable(false)
        .default_width(380.0)
        .show(ctx, |ui| {
            ui.vertical_centered(|ui| {
                ui.label(RichText::new(APP_NAME).size(18.0).strong());
                ui.label(
                    RichText::new(format!("v{APP_VERSION} • cre: {APP_CREDIT}"))
                        .size(13.5)
                        .strong()
                        .color(accent),
                );
            });
            ui.separator();
            ui.label("• Written in 100% Pure Rust (eframe/egui + Win32 Native API).");
            ui.label("• Author / Credit: Ds4n (Cao Duc An).");
            ui.label("• Classic RAM interface + MultiRoblox direct client login & Launch All for Vietnam IPs (0% web login).");
            ui.label("• Open-source MIT License.");
        });
    app.show_about = open;
}

fn render_small_modals(app: &mut RamDs4nApp, ctx: &egui::Context) {
    let inp_fg = to_c32(app.theme.input_fg);
    if let Some((ids, mut target_group)) = app.move_group_modal.clone() {
        let mut keep_open = true;
        egui::Window::new("Move Account To Group")
            .collapsible(false)
            .resizable(false)
            .show(ctx, |ui| {
                ui.label(format!("Group Name ({} selected):", ids.len()));
                ui.add(egui::TextEdit::singleline(&mut target_group).text_color(inp_fg));
                ui.horizontal(|ui| {
                    if ui.button("OK").clicked() {
                        let g = if target_group.trim().is_empty() {
                            "Default".into()
                        } else {
                            target_group.trim().to_string()
                        };
                        for a in &mut app.store.accounts {
                            if ids.contains(&a.id) {
                                a.group = g.clone();
                            }
                        }
                        app.save_accounts();
                        keep_open = false;
                    }
                    if ui.button("Cancel").clicked() {
                        keep_open = false;
                    }
                });
            });
        if keep_open {
            app.move_group_modal = Some((ids, target_group));
        } else {
            app.move_group_modal = None;
        }
    }

    if let Some(ids) = app.confirm_remove_modal.clone() {
        let mut close = false;
        egui::Window::new("Remove Account")
            .collapsible(false)
            .resizable(false)
            .show(ctx, |ui| {
                ui.label(format!(
                    "Are you sure you want to remove {} account(s)?",
                    ids.len()
                ));
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    if ui
                        .button(
                            RichText::new("Yes, Remove")
                                .color(Color32::from_rgb(255, 100, 100))
                                .strong(),
                        )
                        .clicked()
                    {
                        app.store.accounts.retain(|a| !ids.contains(&a.id));
                        for id in &ids {
                            app.selected_ids.remove(id);
                            if app.active_id.as_deref() == Some(id.as_str()) {
                                app.clear_inspector();
                            }
                        }
                        if app.active_id.is_none() {
                            if let Some(first) = app.store.accounts.first().cloned() {
                                app.select_single_account(&first);
                            }
                        }
                        app.save_accounts();
                        close = true;
                    }
                    if ui.button("No").clicked() {
                        close = true;
                    }
                });
            });
        if close {
            app.confirm_remove_modal = None;
        }
    }
}
