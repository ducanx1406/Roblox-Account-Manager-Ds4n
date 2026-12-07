# Roblox Account Manager Ds4n v1.0.0 Implementation Plan

> **For agentic workers:** Executing inline via `superpowers:executing-plans` + `superpowers:test-driven-development` + `ponytail`.

**Goal:** Build, test, review, graph, and release `Roblox-Account-Manager-Ds4n` v1.0.0 in pure Rust for Vietnam Roblox users without any web login dependency.

**Architecture:** Single-binary pure Rust Windows app (`eframe`/`egui` + `windows-sys`). Core Win32 modules handle DPAPI encryption, `RobloxCookies.dat` synthesis/swapping, `ROBLOX_singletonMutex`/`ROBLOX_singletonEvent` multi-instance locking, `RobloxPlayerBeta.exe` auto-discovery, and Unicode `SendInput` first-time auto-fill. Background worker threads run sequential launches (`Launch Selected` / `Launch All`) and live session capture (`RobloxCookies.dat` + `appStorage.json` + `users.roblox.com`) communicating with the 2-column RAM-inspired GUI over `std::sync::mpsc`.

**Tech Stack:** Rust (`eframe 0.31`, `windows-sys 0.59`, `serde 1`, `serde_json 1`, `base64 0.22`, `ureq 2`, `rfd 0.15`).

**Spec:** `docs/specs/2026-12-07-ram-ds4n-design.md`

## Global Constraints
- Zero calls to `www.roblox.com` or `assetgame.roblox.com`; zero browser/WebView dependencies.
- All credentials & cookies stored in `accounts.dat` encrypted via Windows DPAPI (`CryptProtectData`).
- Original `%LOCALAPPDATA%\Roblox\LocalStorage\RobloxCookies.dat` must always be restored after temporary session swap or capture.
- Prominent **`Ds4n`** credit in window title, header, about dialog, `Cargo.toml`, `LICENSE`, and `README.md`.
- Full Vietnamese font rendering via Windows `segoeui.ttf`.

## Review Focus
1. **Interrupted / failed launch leaves `RobloxCookies.dat` missing or overwritten:** Pin with RAII `CookieSwapGuard` test proving `Drop` restores original `RobloxCookies.dat` bytes even on early return/error.
2. **Malformed or messy `user:pass` bulk input (blank lines, Windows `\r\n`, colons inside passwords, `user|pass` separator):** Pin with `parse_bulk_credentials` test covering passwords containing `:` and `\r\n` lines.
3. **Full Roblox game URL or Private Server URL pasted into `Place ID` / `Job ID` box:** Pin with `parse_place_and_job` test extracting `place_id`, `job_id`, and `link_code` from raw IDs and URLs.
4. **Roblox already running before app startup holds `ROBLOX_singletonEvent` as an Event:** Pin with `MultiInstanceGuard` detection (`is_event_held_by_roblox`) so the app warns/offers 1-click close & re-lock instead of silently failing multi-instance.
5. **Corrupted or invalid hex strings in Custom Theme Editor:** Pin with `parse_hex_color` fallback/validation test so invalid input never panics.

---

### Task 1: Project Scaffold & Git Initialization
- **Files:** `Cargo.toml`, `build.rs` (optional icon/metadata), `src/lib.rs`, `src/main.rs`
- **Verify:** `cargo test` compiles and runs 0 tests cleanly.

### Task 2: DPAPI Crypto, `RobloxCookies.dat` Codec & Account Store (`src/crypto.rs`, `src/models.rs`)
- **Produces:**
  - `crypto::dpapi_encrypt(plain: &[u8]) -> Result<Vec<u8>, String>`
  - `crypto::dpapi_decrypt(cipher: &[u8]) -> Result<Vec<u8>, String>`
  - `crypto::extract_roblosecurity_from_cookies_dat(json_text: &str) -> Result<String, String>`
  - `crypto::build_cookies_dat_from_roblosecurity(token: &str) -> Result<String, String>`
  - `models::Account`, `models::AppSettings`, `models::AccountStore` (`load_from_path`, `save_to_path` with `.bak`), `models::parse_bulk_credentials`, `models::parse_place_and_job`, `models::build_roblox_launch_arg`
- **Verify:** RED -> GREEN `cargo test crypto` & `cargo test models`.

### Task 3: MultiRoblox Kernel Lock, Player Discovery & Process Manager (`src/multi_instance.rs`, `src/roblox.rs`)
- **Produces:**
  - `multi_instance::MultiInstanceGuard` (`acquire`, `is_active`, `is_event_held_by_roblox`, `list_roblox_processes`, `kill_process`, `stop_all_roblox`)
  - `roblox::validate_player_exe(path: &Path) -> Result<(), String>`
  - `roblox::discover_player_exe(custom_path: Option<&Path>) -> Option<PathBuf>`
- **Verify:** RED -> GREEN `cargo test multi_instance` & `cargo test roblox`.

### Task 4: Session Swapper, `SendInput` Auto-Fill, Session Capture & Server List (`src/roblox.rs`)
- **Produces:**
  - `roblox::CookieSwapGuard` (backs up `RobloxCookies.dat` to `.ds4nhold`, writes target session or hides file for fresh login, restores original on `Drop`)
  - `roblox::auto_fill_credentials(hwnd: isize, username: &str, password: &str, rel_x: f32, rel_y: f32) -> Result<(), String>`
  - `roblox::read_local_app_storage_user(path: &Path) -> Option<(u64, String, String)>`
  - `roblox::fetch_authenticated_user(roblosecurity: &str) -> Option<(u64, String, String)>`
  - `roblox::fetch_public_servers(place_id: u64) -> Result<Vec<PublicServer>, String>`
  - `roblox::launch_account_blocking(...)` & sequential batch runner
- **Verify:** RED -> GREEN `cargo test` covering `CookieSwapGuard`, `appStorage.json` parser, and deep-link builder.

### Task 5: Custom Theme Engine & 2-Column RAM GUI with `Ds4n` Branding (`src/theme.rs`, `src/app.rs`, `src/main.rs`)
- **Produces:**
  - `theme::ThemeConfig` (6 presets + custom RGB/Hex pickers for Window BG, Panel BG, Account List BG/FG, Accent, Button BG/FG, Input BG/FG, Border, Corner Radius + `apply_to_ctx(&egui::Context)` + `load`/`save` JSON)
  - `app::RamDs4nApp` implementing `eframe::App` with complete 2-column RAM layout, `Launch Selected`, **`Launch All Accounts`**, `Add Account` (User:Pass, Bulk Import, Blank Roblox Capture, Import Current PC Session, Import Cookie), `Server List` window, `Theme Editor` window, `Settings` window, Running Instances & Activity Log, and `Ds4n` credits.
- **Verify:** RED -> GREEN `cargo test theme`, `cargo build --release`, runtime smoke test.

### Task 6: Verification, Fresh Subagent Code Review & `graphify`
- **Verify:** `cargo test`, `cargo clippy --all-targets -- -D warnings`, runtime launch check, subagent review, and `graphify` output in `graphify-out/`.

### Task 7: Open-Source Docs, `v1.0.0` Release Workflow & GitHub Push
- **Files:** `README.md`, `CHANGELOG.md`, `docs/HUONG_DAN_CHI_TIET.md`, `.github/workflows/release.yml`
- **Verify:** `git tag -a v1.0.0`, `git push origin main --tags`, verify remote state on `https://github.com/ducanx1406/Roblox-Account-Manager-Ds4n.git`.
