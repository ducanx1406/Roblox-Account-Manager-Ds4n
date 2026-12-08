# Spec Delta: Classic RAM Compact GUI Layout — V2 (`v2.0.0`)

Status: approved

## Objective
Restructure the GUI to match the exact classic compact **Roblox Account Manager** dark layout (`~792x310`, dark Win32 titlebar, flat dark charcoal buttons, white `Username | Alias | Description` table header, collapsible blue group divider, and exact right-hand control grid), integrating ONLY the new Vietnam-ready features (`MultiRoblox` multi-instance lock, Zero-Web direct Roblox App login + auto-fill + session capture, `Launch All` button, and `Ds4n` credit) into existing RAM control slots without altering the classic RAM silhouette.

## Exact Control Mapping (vs Classic RAM Screenshot)
- **Window:** `792x310` default inner size (resizable), native dark Windows titlebar (`DwmSetWindowAttribute` attr 20), 2-person white badge icon, title `Roblox Account Manager v2.0.0 • cre: Ds4n`.
- **Left (`AccountsView` + Bottom Row):**
  - White header bar (`Username` | `Alias` | `Description`), `#181A1F` list surface, collapsible steel-blue group header (`Default ──────── ^`), clean account rows.
  - Bottom bar: `[Add Account ▾]` (Zero-Web dropdown + dialog), `[Remove]`, `[ ] Hide Usernames`, `[Launch Roblox ▾]` (replaces `Open Browser ▾`: opens selected accounts in Roblox App, dropdown for Blank Roblox / Auto-Fill / Stop All), and `[Launch All]` (1-click launch all accounts).
- **Right (`270px` fixed-width control grid):**
  - Top row: Live `<Place Name>` (resolved via reachable `economy.roblox.com/v2/assets/{id}/details`), `[Multi: ON]` lock toggle (in `[UWP]`'s exact slot), `⚙` (Settings), `♥` (`cre: Ds4n` / About).
  - Row 2–3: `Place ID` + `🕒` (Recent Games popup) + `Job ID`; `[PlaceID]` + `🔀` (Shuffle random server toggle) + `[JobID]` + `💾` (Save Place/Job to Account).
  - Row 4: `[Join Server]` + `[Utilities]` (Public Server List).
  - Row 5: `Username` + `[FollowUser]` + `[Follow]` (via `users.roblox.com` + `presence.roblox.com`).
  - Row 6: `[Alias]` + `[Set Alias]`.
  - Row 7: `[Description]` multiline box.
  - Row 8: `[Set Description]` + `[Account Utilities]` (edit User:Pass, Re-login via Roblox, Auto-Fill, Copy info).
  - Row 9: `[Edit Theme]` (Custom Theme Editor) + `[Account Control]` (MultiRoblox Running Instances PIDs, Launch Instance, Launch All, Stop All, Activity Log).
