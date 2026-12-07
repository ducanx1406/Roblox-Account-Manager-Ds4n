use crate::app::RamDs4nApp;
use crate::models::{parse_bulk_credentials, Account};
use crate::roblox::PublicServer;
use crate::theme::{parse_hex_rgb, rgb_to_hex, to_c32, ThemeConfig};
use crate::{APP_CREDIT, APP_NAME, APP_VERSION};
use eframe::egui::{self, Color32, RichText};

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

pub fn build_hex_inputs(theme: &ThemeConfig) -> [String; 12] {
    [
        rgb_to_hex(theme.window_bg),
        rgb_to_hex(theme.panel_bg),
        rgb_to_hex(theme.account_bg),
        rgb_to_hex(theme.account_fg),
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

fn render_add_account_window(app: &mut RamDs4nApp, ctx: &egui::Context) {
    let mut open = app.show_add_modal;
    let accent = to_c32(app.theme.accent);

    egui::Window::new("➕ Thêm Tài Khoản Roblox (100% Không Qua Web)")
        .open(&mut open)
        .collapsible(false)
        .resizable(false)
        .default_width(480.0)
        .show(ctx, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.selectable_value(
                    &mut app.add_tab,
                    AddTab::SingleUserPass,
                    "1. Nhập User:Pass",
                );
                ui.selectable_value(
                    &mut app.add_tab,
                    AddTab::BulkUserPass,
                    "2. Hàng loạt User:Pass",
                );
                ui.selectable_value(
                    &mut app.add_tab,
                    AddTab::OpenRobloxLogin,
                    "3. Mở Roblox Trắng Đăng Nhập",
                );
                ui.selectable_value(
                    &mut app.add_tab,
                    AddTab::LocalOrCookie,
                    "4. Hút Từ Máy / Cookie",
                );
            });
            ui.separator();

            match app.add_tab {
                AddTab::SingleUserPass => {
                    ui.label(
                        "Thêm tài khoản trực tiếp. Lần mở đầu tiên app sẽ bật RobloxPlayerBeta.exe, tự điền User:Pass và tự lưu phiên để những lần sau vào thẳng!",
                    );
                    ui.add_space(6.0);
                    egui::Grid::new("add_single_grid")
                        .num_columns(2)
                        .spacing([10.0, 6.0])
                        .show(ui, |ui| {
                            ui.label("Username:");
                            ui.add(
                                egui::TextEdit::singleline(&mut app.add_user)
                                    .desired_width(320.0),
                            );
                            ui.end_row();

                            ui.label("Password:");
                            ui.add(
                                egui::TextEdit::singleline(&mut app.add_pass)
                                    .password(true)
                                    .desired_width(320.0),
                            );
                            ui.end_row();

                            ui.label("Alias (Biệt danh):");
                            ui.add(
                                egui::TextEdit::singleline(&mut app.add_alias)
                                    .hint_text("Tùy chọn (VD: Acc Chính, Farm 01)")
                                    .desired_width(320.0),
                            );
                            ui.end_row();

                            ui.label("Nhóm (Group):");
                            ui.add(
                                egui::TextEdit::singleline(&mut app.add_group)
                                    .desired_width(320.0),
                            );
                            ui.end_row();

                            ui.label("Ghi chú:");
                            ui.add(
                                egui::TextEdit::singleline(&mut app.add_desc)
                                    .desired_width(320.0),
                            );
                            ui.end_row();
                        });

                    ui.add_space(10.0);
                    ui.horizontal(|ui| {
                        let valid = !app.add_user.trim().is_empty();
                        if ui
                            .add_enabled(valid, egui::Button::new("💾 Lưu vào danh sách"))
                            .clicked()
                        {
                            let acc = build_new_cred_acc(app);
                            app.store.accounts.push(acc.clone());
                            app.save_accounts();
                            app.select_single_account(&acc);
                            app.append_log(&format!(
                                "Đã thêm tài khoản '{}' vào danh sách.",
                                acc.username
                            ));
                            clear_single_add_fields(app);
                            app.show_add_modal = false;
                        }
                        if ui
                            .add_enabled(
                                valid && !app.worker_busy,
                                egui::Button::new(
                                    RichText::new("🚀 Lưu & Mở Roblox Đăng Nhập Ngay")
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
                    ui.label("Dán danh sách tài khoản theo định dạng `username:password` hoặc `username|password` (mỗi dòng 1 acc):");
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        ui.label("Nhóm gán chung:");
                        ui.add(
                            egui::TextEdit::singleline(&mut app.add_group).desired_width(200.0),
                        );
                    });
                    ui.add(
                        egui::TextEdit::multiline(&mut app.add_bulk_text)
                            .hint_text("acc_bloxfruit_01:matkhau123\nacc_bloxfruit_02:matkhau456")
                            .desired_rows(7)
                            .desired_width(f32::INFINITY),
                    );
                    let preview_count = parse_bulk_credentials(&app.add_bulk_text).len();
                    ui.horizontal(|ui| {
                        ui.label(format!("Nhận diện hợp lệ: {preview_count} tài khoản"));
                        if ui
                            .add_enabled(
                                preview_count > 0,
                                egui::Button::new(
                                    RichText::new(format!("➕ Nhập {preview_count} Tài Khoản"))
                                        .color(Color32::WHITE)
                                        .strong(),
                                )
                                .fill(accent),
                            )
                            .clicked()
                        {
                            let pairs = parse_bulk_credentials(&app.add_bulk_text);
                            let grp = if app.add_group.trim().is_empty() {
                                "Default".into()
                            } else {
                                app.add_group.trim().to_string()
                            };
                            let mut added = 0usize;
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
                                added += 1;
                            }
                            app.save_accounts();
                            app.append_log(&format!(
                                "Đã nhập thành công {added} tài khoản vào nhóm '{grp}'."
                            ));
                            app.add_bulk_text.clear();
                            app.show_add_modal = false;
                        }
                    });
                }

                AddTab::OpenRobloxLogin => {
                    ui.label(
                        "Phương pháp chuẩn MultiRoblox kết hợp RAM (Tốt nhất khi tài khoản có 2FA / Quick Login / Captcha):",
                    );
                    ui.add_space(4.0);
                    ui.label("• App sẽ mở 1 cửa sổ RobloxPlayerBeta.exe mới tinh ở màn hình Login (không ảnh hưởng các acc đang treo).");
                    ui.label("• Ngay khi bạn đăng nhập xong trên cửa sổ đó, app tự động bắt Username + phiên đăng nhập và lưu thẳng vào bảng!");
                    ui.add_space(10.0);
                    if ui
                        .add_enabled(
                            !app.worker_busy,
                            egui::Button::new(
                                RichText::new("🪟 Mở Cửa Sổ Roblox Trắng & Tự Bắt Tài Khoản")
                                    .size(14.0)
                                    .color(Color32::WHITE)
                                    .strong(),
                            )
                            .fill(accent)
                            .min_size(egui::vec2(380.0, 38.0)),
                        )
                        .clicked()
                    {
                        app.show_add_modal = false;
                        app.launch_blank_and_capture(None);
                    }
                }

                AddTab::LocalOrCookie => {
                    ui.label("Cách A — Lấy ngay tài khoản đang đăng nhập sẵn trong App Roblox trên máy:");
                    if ui
                        .add_enabled(
                            !app.worker_busy,
                            egui::Button::new(
                                RichText::new("⚡ Hút Ngay Tài Khoản Đang Có Sẵn Trên Máy").strong(),
                            ),
                        )
                        .clicked()
                    {
                        app.show_add_modal = false;
                        app.request_local_account_import();
                    }
                    ui.separator();
                    ui.label("Cách B — Dán phiên `.ROBLOSECURITY` (nếu bạn xuất từ máy khác, mỗi dòng 1 cookie):");
                    ui.add(
                        egui::TextEdit::multiline(&mut app.add_cookie_text)
                            .desired_rows(4)
                            .desired_width(f32::INFINITY),
                    );
                    if ui
                        .add_enabled(
                            !app.worker_busy && !app.add_cookie_text.trim().is_empty(),
                            egui::Button::new("➕ Nhập Cookie"),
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
    egui::Window::new("🎨 Custom Theme Editor — Đổi Màu Giao Diện (Ds4n)")
        .open(&mut open)
        .resizable(true)
        .default_width(430.0)
        .show(ctx, |ui| {
            ui.label(RichText::new("Bộ Theme mẫu có sẵn (1-Click):").strong());
            ui.horizontal_wrapped(|ui| {
                for preset in ThemeConfig::presets() {
                    let selected = app.theme.preset_name == preset.preset_name;
                    if ui
                        .selectable_label(selected, &preset.preset_name)
                        .clicked()
                    {
                        app.hex_inputs = build_hex_inputs(&preset);
                        app.theme = preset;
                        app.theme_dirty = true;
                    }
                }
            });

            ui.separator();
            ui.horizontal(|ui| {
                if ui
                    .checkbox(&mut app.theme.dark_mode, "Chế độ nền tối (Dark Mode)")
                    .changed()
                {
                    app.theme.preset_name = "Custom".into();
                    app.theme_dirty = true;
                }
                ui.label("Bo góc:");
                if ui
                    .add(egui::Slider::new(&mut app.theme.corner_radius, 0..=16).suffix("px"))
                    .changed()
                {
                    app.theme.preset_name = "Custom".into();
                    app.theme_dirty = true;
                }
            });

            ui.separator();
            ui.label(RichText::new("Tùy chỉnh từng vùng màu (Chọn bảng màu hoặc gõ mã #HEX):").strong());

            let mut changed = false;
            egui::Grid::new("theme_colors_grid")
                .num_columns(3)
                .spacing([12.0, 6.0])
                .show(ui, |ui| {
                    changed |= color_row(
                        ui,
                        "Nền cửa sổ (Forms BG)",
                        &mut app.theme.window_bg,
                        &mut app.hex_inputs[0],
                    );
                    changed |= color_row(
                        ui,
                        "Nền khung (Panel BG)",
                        &mut app.theme.panel_bg,
                        &mut app.hex_inputs[1],
                    );
                    changed |= color_row(
                        ui,
                        "Bảng Acc (Accounts BG)",
                        &mut app.theme.account_bg,
                        &mut app.hex_inputs[2],
                    );
                    changed |= color_row(
                        ui,
                        "Chữ Bảng Acc (Accounts FG)",
                        &mut app.theme.account_fg,
                        &mut app.hex_inputs[3],
                    );
                    changed |= color_row(
                        ui,
                        "Chữ chính (Forms FG)",
                        &mut app.theme.text_primary,
                        &mut app.hex_inputs[4],
                    );
                    changed |= color_row(
                        ui,
                        "Chữ phụ (Muted Text)",
                        &mut app.theme.text_muted,
                        &mut app.hex_inputs[5],
                    );
                    changed |= color_row(
                        ui,
                        "Màu nhấn chủ đạo (Accent)",
                        &mut app.theme.accent,
                        &mut app.hex_inputs[6],
                    );
                    changed |= color_row(
                        ui,
                        "Nền nút bấm (Buttons BG)",
                        &mut app.theme.button_bg,
                        &mut app.hex_inputs[7],
                    );
                    changed |= color_row(
                        ui,
                        "Chữ nút bấm (Buttons FG)",
                        &mut app.theme.button_fg,
                        &mut app.hex_inputs[8],
                    );
                    changed |= color_row(
                        ui,
                        "Ô nhập liệu (TextBoxes BG)",
                        &mut app.theme.input_bg,
                        &mut app.hex_inputs[9],
                    );
                    changed |= color_row(
                        ui,
                        "Chữ ô nhập (TextBoxes FG)",
                        &mut app.theme.input_fg,
                        &mut app.hex_inputs[10],
                    );
                    changed |= color_row(
                        ui,
                        "Đường viền (Border Color)",
                        &mut app.theme.border_color,
                        &mut app.hex_inputs[11],
                    );
                });

            if changed {
                app.theme.preset_name = "Custom".into();
                app.theme_dirty = true;
            }
        });
    app.show_theme_editor = open;
}

fn color_row(ui: &mut egui::Ui, label: &str, rgb: &mut [u8; 3], hex_buf: &mut String) -> bool {
    let mut changed = false;
    ui.label(label);
    if ui.color_edit_button_srgb(rgb).changed() {
        *hex_buf = rgb_to_hex(*rgb);
        changed = true;
    }
    let te = ui.add(egui::TextEdit::singleline(hex_buf).desired_width(78.0));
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
    egui::Window::new("🌐 Danh Sách Server Công Khai (Server List)")
        .open(&mut open)
        .default_width(520.0)
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(format!("Place ID: {}", app.settings.saved_place_id));
                if ui.button("🔄 Làm mới (Refresh)").clicked() {
                    app.request_public_servers();
                }
            });
            ui.separator();

            match app.server_state.clone() {
                ServerState::Idle => {
                    ui.label("Bấm Làm mới để tải danh sách server.");
                }
                ServerState::Loading => {
                    ui.horizontal(|ui| {
                        ui.spinner();
                        ui.label("Đang tải danh sách server từ games.roblox.com...");
                    });
                }
                ServerState::Error(err) => {
                    ui.label(RichText::new(err).color(Color32::from_rgb(245, 105, 105)));
                }
                ServerState::Ready(servers) => {
                    if servers.is_empty() {
                        ui.label("Không tìm thấy server công khai nào đang mở.");
                    } else {
                        egui::ScrollArea::vertical().max_height(300.0).show(ui, |ui| {
                            egui::Grid::new("servers_table_grid")
                                .striped(true)
                                .num_columns(5)
                                .spacing([12.0, 6.0])
                                .show(ui, |ui| {
                                    ui.strong("Job ID");
                                    ui.strong("Người chơi");
                                    ui.strong("Ping");
                                    ui.strong("FPS");
                                    ui.strong("Thao tác");
                                    ui.end_row();

                                    for s in servers {
                                        let char_count = s.id.chars().count();
                                        let short = if char_count > 18 {
                                            let head: String = s.id.chars().take(18).collect();
                                            format!("{head}…")
                                        } else {
                                            s.id.clone()
                                        };
                                        ui.label(short).on_hover_text(&s.id);
                                        ui.label(format!("{}/{}", s.playing, s.max_players));
                                        ui.label(format!("{} ms", s.ping));
                                        ui.label(format!("{:.0}", s.fps));
                                        ui.horizontal(|ui| {
                                            if ui.small_button("Chọn").clicked() {
                                                app.settings.saved_job_id = s.id.clone();
                                                app.save_settings();
                                            }
                                            if ui.small_button("▶ Vào").clicked() {
                                                app.settings.saved_job_id = s.id.clone();
                                                app.save_settings();
                                                let accs: Vec<Account> = app
                                                    .store
                                                    .accounts
                                                    .iter()
                                                    .filter(|a| app.selected_ids.contains(&a.id))
                                                    .cloned()
                                                    .collect();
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
    egui::Window::new("⚙ Cài Đặt Hệ Thống & Auto-Fill")
        .open(&mut open)
        .resizable(false)
        .default_width(450.0)
        .show(ctx, |ui| {
            let mut dirty = false;

            ui.label(RichText::new("Đường dẫn Roblox Client:").strong());
            let cur = app
                .player_path
                .as_ref()
                .map(|p| p.display().to_string())
                .unwrap_or_else(|| "Chưa tìm thấy".into());
            ui.label(RichText::new(cur).monospace().size(11.5));
            ui.horizontal(|ui| {
                if ui.button("📂 Chọn file RobloxPlayerBeta.exe...").clicked() {
                    app.browse_player_exe();
                }
                if ui.button("🔍 Tự động dò lại").clicked() {
                    app.settings.custom_player_path = None;
                    app.player_path = crate::roblox::discover_player_exe(None);
                    dirty = true;
                }
            });

            ui.separator();
            dirty |= ui
                .checkbox(
                    &mut app.settings.keep_on_top,
                    "Luôn giữ cửa sổ nổi trên cùng (Keep on top)",
                )
                .changed();

            ui.horizontal(|ui| {
                ui.label("Khoảng trễ giữa mỗi acc khi Mở Tất Cả:");
                dirty |= ui
                    .add(egui::Slider::new(&mut app.settings.launch_delay_secs, 2..=20).suffix("s"))
                    .changed();
            });

            ui.separator();
            ui.label(RichText::new("Cấu hình Auto-Fill lần đầu (cho Acc chỉ có User:Pass):").strong());
            dirty |= ui
                .checkbox(
                    &mut app.settings.auto_fill_enabled,
                    "Tự động click & gõ User:Pass khi mở acc chưa có phiên",
                )
                .changed();

            ui.horizontal(|ui| {
                ui.label("Chờ màn hình Login tải xong:");
                dirty |= ui
                    .add(
                        egui::Slider::new(&mut app.settings.auto_fill_delay_ms, 1500..=9000)
                            .suffix(" ms"),
                    )
                    .changed();
            });
            ui.horizontal(|ui| {
                ui.label("Tọa độ ô Username X:");
                dirty |= ui
                    .add(egui::Slider::new(&mut app.settings.login_box_rel_x, 0.20..=0.80))
                    .changed();
            });
            ui.horizontal(|ui| {
                ui.label("Tọa độ ô Username Y:");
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
    egui::Window::new("ℹ Giới Thiệu & Bản Quyền")
        .open(&mut open)
        .collapsible(false)
        .resizable(false)
        .default_width(400.0)
        .show(ctx, |ui| {
            ui.vertical_centered(|ui| {
                ui.label(RichText::new(APP_NAME).size(20.0).strong());
                ui.label(
                    RichText::new(format!("Version {APP_VERSION} • Created by {APP_CREDIT}"))
                        .size(14.0)
                        .strong()
                        .color(accent),
                );
            });
            ui.separator();
            ui.label("• Ngôn ngữ: 100% Pure Rust (eframe/egui + Win32 Native API)");
            ui.label("• Tác giả / Credit: Ds4n (Cao Duc An)");
            ui.label("• Thiết kế đặc biệt cho người dùng Việt Nam: Mở không giới hạn cửa sổ Roblox và quản lý / đăng nhập hàng loạt trực tiếp qua RobloxPlayerBeta.exe (Không cần mở web roblox.com).");
            ui.label("• Bảo mật: Toàn bộ mật khẩu & phiên đăng nhập được mã hóa cục bộ bằng Windows DPAPI.");
            ui.label("• Giấy phép mã nguồn mở: MIT License.");
        });
    app.show_about = open;
}

fn render_small_modals(app: &mut RamDs4nApp, ctx: &egui::Context) {
    if let Some((ids, mut target_group)) = app.move_group_modal.clone() {
        let mut keep_open = true;
        egui::Window::new("📁 Chuyển Nhóm Tài Khoản")
            .collapsible(false)
            .resizable(false)
            .show(ctx, |ui| {
                ui.label(format!("Nhập tên nhóm mới cho {} tài khoản:", ids.len()));
                ui.text_edit_singleline(&mut target_group);
                ui.horizontal(|ui| {
                    if ui.button("Xác nhận").clicked() {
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
                    if ui.button("Hủy").clicked() {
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
        egui::Window::new("🗑 Xác Nhận Xóa Tài Khoản")
            .collapsible(false)
            .resizable(false)
            .show(ctx, |ui| {
                ui.label(format!(
                    "Bạn có chắc chắn muốn xóa {} tài khoản đã chọn khỏi danh sách?",
                    ids.len()
                ));
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    if ui
                        .button(
                            RichText::new("Xóa Vĩnh Viễn")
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
                        app.append_log(&format!("Đã xóa {} tài khoản.", ids.len()));
                        close = true;
                    }
                    if ui.button("Hủy").clicked() {
                        close = true;
                    }
                });
            });
        if close {
            app.confirm_remove_modal = None;
        }
    }
}
