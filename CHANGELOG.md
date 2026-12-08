# Changelog

All notable changes to **Roblox Account Manager • by Ds4n** will be documented in this file.

## [2.0.0] - 2026-12-08

### Changed
- **Classic RAM Compact GUI Foundation (`792x310`):** Rebuilt the main window interface to match the authentic classic **Roblox Account Manager** dark layout pixel-for-pixel:
  - Native Windows 10/11 dark titlebar (`DwmSetWindowAttribute`), classic white-circle two-person badge icon, and `Roblox Account Manager • cre: Ds4n` branding.
  - White `Username | Alias | Description` table header strip, dark `#191B20` accounts surface, collapsible steel-blue `Default` group dividers (`^`/`v`), and full multi-select (`Click`, `Ctrl+Click`, `Shift+Click`, `Ctrl+A`) without row checkbox clutter.
  - Exact right-hand control grid (`Place ID` with live `Blox Fruits` game title lookup via `economy.roblox.com`, `🕒` Recent Games popup, `🔀` Shuffle Server toggle, `Job ID`, `💾` Save to Account, `Join Server`, `Utilities` / Server List, `Username` + `Follow`, `Alias` + `Set Alias`, `Description` + `Set Description`, `Account Utilities`, `Edit Theme`, and `Account Control`).
- **Integrated Vietnam Direct-Client Controls into Classic RAM Slots:**
  - Replaced legacy web `Open Browser ▾` with **`[ Launch Roblox ▾ ]`** + **`[ Launch All ]`** on the bottom-left bar.
  - Placed **`[ Multi: ON / OFF ]`** MultiRoblox kernel lock button directly in the top-right header row beside `⚙` (Settings) and `♥` (`cre: Ds4n` Info).
- **Expanded Custom Theme Editor (15 Color Tokens & 7 Presets):**
  - Added **`RAM Dark (Default)`** preset (`0px` sharp flat corners, `#222222` forms, `#333333` inputs, `#FFFFFF` table header, `#0078D7` highlight) alongside 6 additional presets, `Dark Top Bar` toggle, and `Show Headers` toggle.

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
