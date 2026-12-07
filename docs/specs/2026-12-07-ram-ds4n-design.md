# Spec: Roblox Account Manager Ds4n — V1 (`v1.0.0`)

## Objective
Build a lightweight, single-binary native Windows desktop application in **Rust** (`Roblox-Account-Manager-Ds4n.exe`, created by **Ds4n**) that combines:
1. **Roblox Account Manager's** 2-column account control interface (account table, groups, alias, description, `Hide Usernames`, `Place ID` / `Job ID` / Private Server join, public server browser, and live **Custom Theme Editor**)
2. **MultiRoblox's** native multi-instance kernel lock (`ROBLOX_singletonMutex` + `ROBLOX_singletonEvent`) and direct `RobloxPlayerBeta.exe` client launching
3. **Zero Web Login (`roblox.com` bypass for Vietnam IP):** Because `www.roblox.com` and `assetgame.roblox.com` are blocked by Vietnamese ISPs while `RobloxPlayerBeta.exe -app`, `users.roblox.com`, `games.roblox.com`, `auth.roblox.com`, and `gamejoin.roblox.com` remain reachable, accounts are added and launched exclusively via the native Roblox desktop client (`RobloxPlayerBeta.exe`):
   - **First-time login:** Add `User:Pass` (single or bulk) in GUI or open a clean Roblox login window -> `SendInput` Unicode auto-fills `User` + `Tab` + `Pass` + `Enter` -> background watcher automatically captures the DPAPI-encrypted `RobloxCookies.dat` session + `Username` / `UserId` (`appStorage.json` + `users.roblox.com`). Also supports 1-click import of the PC's currently logged-in Roblox session or `.ROBLOSECURITY` token (synthesized into a valid DPAPI `RobloxCookies.dat`).
   - **Subsequent launches & "Launch All Accounts":** Injects each account's DPAPI `RobloxCookies.dat` snapshot before launching `RobloxPlayerBeta.exe -app` (or `roblox://experiences/start?placeId=...`), waits for the new window to load its session into memory, then moves to the next account and restores the original `RobloxCookies.dat` at the end.

## Tech Stack
- **Language:** Rust 2021 (`v1.0.0`), `#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]`
- **GUI & Theme Engine:** `eframe` / `egui` (`0.31`, OpenGL `glow` backend, native Windows `segoeui.ttf` font for full Vietnamese diacritics)
- **Win32 Integration:** `windows-sys` (`0.59`) — DPAPI (`CryptProtectData`/`CryptUnprotectData`), Named Mutexes with SDDL `D:(A;;GA;;;WD)`, Toolhelp32 process scan, Win32 window detection, Unicode `SendInput`
- **Serialization & HTTP:** `serde`, `serde_json`, `base64`, `ureq` (only for reachable API subdomains `users.roblox.com` and `games.roblox.com`), `rfd` (native file picker)

## Commands
- **Build (Dev):** `cargo build`
- **Build (Release):** `cargo build --release`
- **Test:** `cargo test`
- **Lint:** `cargo clippy --all-targets -- -D warnings`

## Project Structure
```text
src/
  lib.rs          -> Public module exports for unit & integration tests
  main.rs         -> Entrypoint, Windows font & icon setup, eframe launch
  crypto.rs       -> Windows DPAPI encrypt/decrypt & RobloxCookies.dat parser/synthesizer
  models.rs       -> Account, AppSettings, LaunchMode, URL/User:Pass parsers, DPAPI store
  theme.rs        -> Custom Theme struct, hex colors, 6 presets, live egui Visuals builder
  multi_instance.rs -> ROBLOX_singletonMutex & ROBLOX_singletonEvent guard + process manager
  roblox.rs       -> RobloxPlayerBeta.exe discovery, session swap RAII guard, SendInput auto-fill, session capture watcher, games.roblox.com server list
  app.rs          -> 2-column RAM-style GUI, Theme Editor window, Bulk Import, Launch All queue, Ds4n credits
tests/
  integration.rs  -> End-to-end tests for store encryption, cookie synthesis, RAII session swap recovery, parsers, and multi-instance guard
```

## Boundaries
- **Always:** Encrypt `accounts.dat` at rest using Windows DPAPI; restore user's original `RobloxCookies.dat` via RAII guard even on error/cancellation; never freeze UI thread during launches; display `Ds4n` credit prominently.
- **Never:** Open `www.roblox.com`, `assetgame.roblox.com`, Chromium, CefSharp, or WebView2; commit `accounts.dat` or any real `.ROBLOSECURITY` token to git.

## Out of Scope (Deferred per `ponytail`)
- Embedded Chromium/CefSharp browser (blocked in VN & bloated)
- Nexus Lua WebSocket bot server & Local HTTP API server (unrequested bloat from old RAM)
- Avatar JSON editor (unrequested)
