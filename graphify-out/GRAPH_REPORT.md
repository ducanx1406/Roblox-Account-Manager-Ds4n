# Graph Report - Roblox Manager  (2026-12-08)

## Corpus Check
- Corpus is ~21,757 words - fits in a single context window. You may not need a graph.

## Summary
- 366 nodes · 803 edges · 18 communities (13 shown, 5 thin omitted)
- Extraction: 95% EXTRACTED · 5% INFERRED · 0% AMBIGUOUS · INFERRED: 41 edges (avg confidence: 0.85)
- Token cost: 0 input · 0 output

## Community Hubs (Navigation)
- MultiRoblox Singleton Mutex Guard
- RAM Dark & Custom Theme Engine
- Core UI Types & App Entry
- Win32 Window & DWM Titlebar
- Classic RAM Dialogs & Inspector
- Windows DPAPI Session Crypto
- Classic RAM Main Table & Controls
- GitHub Actions Release Pipeline
- Async Launch & Follow Workers
- RAM Dark & Custom Theme Engine
- Roblox Client Session Launcher
- Roblox Window Discovery
- Roblox Binary Discovery
- Direct Client Auto-Fill Input
- Input Serialization Lock
- Roblox Presence Lookup
- Roblox Username Resolution
- Package Metadata

## God Nodes (most connected - your core abstractions)
1. `RamDs4nApp` - 59 edges
2. `Account` - 23 edges
3. `launch_account_instance()` - 20 edges
4. `ThemeConfig` - 17 edges
5. `WorkerEvent` - 14 edges
6. `parse_place_and_job()` - 14 edges
7. `to_c32()` - 14 edges
8. `render_all_dialogs()` - 12 edges
9. `steps` - 9 edges
10. `extract_roblosecurity_from_cookies_dat()` - 9 edges

## Surprising Connections (you probably didn't know these)
- `end_to_end_account_lifecycle_and_orphan_cookie_recovery()` --calls--> `discover_player_exe()`  [INFERRED]
  tests/integration.rs → src/roblox.rs
- `end_to_end_account_lifecycle_and_orphan_cookie_recovery()` --calls--> `parse_bulk_credentials()`  [INFERRED]
  tests/integration.rs → src/models.rs
- `end_to_end_account_lifecycle_and_orphan_cookie_recovery()` --calls--> `parse_place_and_job()`  [INFERRED]
  tests/integration.rs → src/models.rs
- `end_to_end_account_lifecycle_and_orphan_cookie_recovery()` --calls--> `build_roblox_launch_arg()`  [INFERRED]
  tests/integration.rs → src/models.rs
- `render_add_account_window()` --calls--> `parse_bulk_credentials()`  [INFERRED]
  src/dialogs.rs → src/models.rs

## Import Cycles
- 2-file cycle: `src/app.rs -> src/dialogs.rs -> src/app.rs`

## Communities (18 total, 5 thin omitted)

### Community 0 - "MultiRoblox Singleton Mutex Guard"
Cohesion: 0.07
Nodes (15): create_world_mutex(), current_filetime_100ns(), filetime_to_u64(), guard_acquires_both_mutexes_and_blocks_event_with_same_name(), guard_detects_when_roblox_already_holds_singleton_event(), inspect_process_details(), is_event_held_by_roblox(), is_named_event_held() (+7 more)

### Community 1 - "RAM Dark & Custom Theme Engine"
Cohesion: 0.07
Nodes (24): PlaceNameResolved, account_group_title_strips_numeric_sort_prefix_like_ram(), account_store_encrypts_at_rest_and_recovers_from_backup(), AccountStore, AppSettings, backup_path(), build_follow_launch_arg(), build_follow_launch_arg_prefers_exact_presence_and_falls_back_to_userid() (+16 more)

### Community 2 - "Core UI Types & App Entry"
Cohesion: 0.07
Nodes (11): DataPaths, APP_CREDIT, APP_NAME, APP_VERSION, configure_windows_vietnamese_fonts(), generate_app_icon(), main(), run_self_test() (+3 more)

### Community 3 - "Win32 Window & DWM Titlebar"
Cohesion: 0.06
Nodes (6): AuthenticatedUserResp, EconomyAssetResp, MIN_PLAYER_BYTES, resolve_username_to_id(), ServerEntry, ServerListResp

### Community 4 - "Classic RAM Dialogs & Inspector"
Cohesion: 0.13
Nodes (26): RamDs4nApp, AddTab, BulkUserPass, LocalOrCookie, OpenRobloxLogin, SingleUserPass, build_hex_inputs(), build_new_cred_acc() (+18 more)

### Community 5 - "Windows DPAPI Session Crypto"
Cohesion: 0.09
Nodes (19): build_cookies_dat_from_roblosecurity(), clean_roblosecurity_rejects_empty_or_control_chars(), clean_roblosecurity_token(), cookies_dat_roundtrip_synthesizes_and_extracts_roblosecurity(), dpapi_decrypt(), dpapi_encrypt(), dpapi_handles_empty_slice(), dpapi_rejects_corrupted_ciphertext() (+11 more)

### Community 6 - "Classic RAM Main Table & Controls"
Cohesion: 0.15
Nodes (7): draw_header_divider(), open_dropdown_menu(), render_split_button(), Account, now_unix_secs(), apply_process_dark_titlebar(), find_window_for_pid()

### Community 7 - "GitHub Actions Release Pipeline"
Cohesion: 0.07
Nodes (26): REF_NAME, jobs, release-windows, name, on, push, workflow_dispatch, permissions (+18 more)

### Community 8 - "Async Launch & Follow Workers"
Cohesion: 0.17
Nodes (11): WorkerEvent, AccountImported, AccountLaunched, AccountSessionCaptured, Banner, Finished, Log, ServersLoaded (+3 more)

### Community 9 - "RAM Dark & Custom Theme Engine"
Cohesion: 0.15
Nodes (3): brighten(), theme_presets_and_persistence_roundtrip(), ThemeConfig

### Community 10 - "Roblox Client Session Launcher"
Cohesion: 0.29
Nodes (10): default_app_storage_path(), default_cookies_dat_path(), import_current_local_account(), launch_account_instance(), LaunchOutcome, local_roblox_storage_dir(), read_local_app_storage_parses_string_or_numeric_userid(), read_local_app_storage_user() (+2 more)

### Community 12 - "Roblox Binary Discovery"
Cohesion: 0.50
Nodes (4): discover_player_exe(), scan_versions_dir(), validate_player_exe(), validate_player_exe_rejects_wrong_name_or_tiny_stub()

### Community 13 - "Direct Client Auto-Fill Input"
Cohesion: 0.60
Nodes (5): clear_active_field(), fill_login_fields(), send_unicode_text(), send_vk(), tap_vk()

## Knowledge Gaps
- **11 isolated node(s):** `roblox-account-manager-ds4n`, `AccountSessionCaptured`, `AccountLaunched`, `SingleUserPass`, `BulkUserPass` (+6 more)
  These have ≤1 connection - possible missing edges. (Counts symbols only; 125 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **5 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `RamDs4nApp` connect `Classic RAM Dialogs & Inspector` to `MultiRoblox Singleton Mutex Guard`, `RAM Dark & Custom Theme Engine`, `Core UI Types & App Entry`, `Classic RAM Main Table & Controls`, `Async Launch & Follow Workers`, `RAM Dark & Custom Theme Engine`, `Roblox Binary Discovery`?**
  _High betweenness centrality (0.142) - this node is a cross-community bridge._
- **What connects `roblox-account-manager-ds4n`, `AccountSessionCaptured`, `AccountLaunched` to the rest of the system?**
  _11 weakly-connected nodes found - possible missing edges._
- **Should `MultiRoblox Singleton Mutex Guard` be split into smaller, more focused modules?**
  _Cohesion score 0.06868686868686869 - nodes in this community are weakly interconnected._
- **Why does `ThemeConfig` connect `RAM Dark & Custom Theme Engine` to `Core UI Types & App Entry`, `Classic RAM Dialogs & Inspector`?**
  _High betweenness centrality (0.064) - this node is a cross-community bridge._
- **Should `RAM Dark & Custom Theme Engine` be split into smaller, more focused modules?**
  _Cohesion score 0.07399577167019028 - nodes in this community are weakly interconnected._
- **Why does `Account` connect `Classic RAM Main Table & Controls` to `RAM Dark & Custom Theme Engine`, `Core UI Types & App Entry`, `Win32 Window & DWM Titlebar`, `Classic RAM Dialogs & Inspector`, `Async Launch & Follow Workers`, `Roblox Client Session Launcher`?**
  _High betweenness centrality (0.061) - this node is a cross-community bridge._
- **Should `Core UI Types & App Entry` be split into smaller, more focused modules?**
  _Cohesion score 0.07017543859649122 - nodes in this community are weakly interconnected._