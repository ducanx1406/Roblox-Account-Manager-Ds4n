# Changelog

All notable changes to **Roblox Account Manager • by Ds4n** will be documented in this file.

## [1.0.0] - 2026-12-07

### Added
- **100% Pure Rust Native Windows Application (`eframe`/`egui` + `windows-sys`):** Single lightweight `.exe` with zero WebView2, Chromium, or CefSharp bloat, full Vietnamese Segoe UI typography, and prominent **Ds4n** credit.
- **Zero-Web Direct Roblox Client Login (Vietnam IP Ready):**
  - Eliminated all calls to blocked `www.roblox.com` and `assetgame.roblox.com`.
  - **Hybrid First-Time Auto-Fill + `RobloxCookies.dat` Session Capture:** Add single or bulk `username:password` accounts directly in the GUI; first launch opens `RobloxPlayerBeta.exe -app`, automatically types credentials via Unicode `SendInput`, and captures the resulting DPAPI-encrypted `RobloxCookies.dat` session so every subsequent launch logs straight into the account without re-typing or solving Captchas.
  - **Blank MultiRoblox Login Capture:** Open a clean logged-out Roblox window in 1 click and automatically import the account upon sign-in (supports 2FA, Quick Login, Passkey).
  - **1-Click Import Current PC Account:** Instantly import the account currently signed into the local Roblox desktop app.
- **Multi-Instance Kernel Lock & Batch Launcher:**
  - Holds both `ROBLOX_singletonMutex` and `ROBLOX_singletonEvent` (as Everyone-accessible Mutexes) to allow unlimited simultaneous Roblox windows without closing existing sessions.
  - **`Launch Selected`** and **`🚀 MỞ TẤT CẢ ACC (Launch All Accounts)`** sequential non-blocking launcher with live progress banner, configurable delay, and instant cancellation.
  - Direct **`Place ID` / `Job ID` / `VIP Link`** server joining via `roblox://experiences/start` deep-links and a built-in **Public Server Browser** (`games.roblox.com`).
  - Live **Running Instances Monitor** with PID-to-Account mapping, uptime counter, individual window close, and **Stop All**.
- **Custom Theme Editor:**
  - 6 built-in presets (*Ds4n Cyber Dark*, *RAM Classic Dark Orange*, *MultiRoblox Midnight*, *Catppuccin Mocha*, *Emerald Matrix*, *Clean Light*).
  - Live RGB color wheel pickers + `#RRGGBB` hex inputs for 12 UI color tokens and corner radius slider, persisted automatically to `theme.json`.
- **Security & Reliability:**
  - Local `accounts.dat` encrypted at rest with Windows DPAPI (`CryptProtectData`) and automatic `.dat.bak` corruption recovery.
  - Crash-safe RAII `CookieSwapGuard` ensuring the user's primary `RobloxCookies.dat` is always restored.
