# Graph Report - Roblox Manager  (2026-12-08)

## Corpus Check
- Corpus is ~19,205 words - fits in a single context window. You may not need a graph.

## Summary
- 341 nodes · 715 edges · 10 communities (9 shown, 1 thin omitted)
- Extraction: 96% EXTRACTED · 4% INFERRED · 0% AMBIGUOUS · INFERRED: 31 edges (avg confidence: 0.85)
- Token cost: 0 input · 0 output

## Community Hubs (Navigation)
- BOOL & bringwindowtotop
- App & CreationContext
- closehandle & convertstringsecurityd
- color32 & cornerradius
- account & AtomicU64
- crypt_integer_blob & cryptprotect_ui
- arc & btreemap
- release & REF_NAME
- AddTab & BulkUserPass
- roblox-account-manager-ds4n

## God Nodes (most connected - your core abstractions)
1. `RamDs4nApp` - 55 edges
2. `Account` - 21 edges
3. `launch_account_instance()` - 19 edges
4. `ThemeConfig` - 16 edges
5. `WorkerEvent` - 13 edges
6. `parse_place_and_job()` - 11 edges
7. `render_all_dialogs()` - 10 edges
8. `to_c32()` - 10 edges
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

## Communities (10 total, 1 thin omitted)

### Community 0 - "BOOL & bringwindowtotop"
Cohesion: 0.05
Nodes (26): AuthenticatedUserResp, clear_active_field(), default_app_storage_path(), default_cookies_dat_path(), discover_player_exe(), enum_windows_cb(), fill_login_fields(), import_current_local_account() (+18 more)

### Community 1 - "App & CreationContext"
Cohesion: 0.09
Nodes (16): DataPaths, RamDs4nApp, WorkerEvent, AccountImported, AccountLaunched, AccountSessionCaptured, Banner, Finished (+8 more)

### Community 2 - "closehandle & convertstringsecurityd"
Cohesion: 0.07
Nodes (13): create_world_mutex(), current_filetime_100ns(), filetime_to_u64(), guard_acquires_both_mutexes_and_blocks_event_with_same_name(), guard_detects_when_roblox_already_holds_singleton_event(), inspect_process_details(), is_event_held_by_roblox(), is_named_event_held() (+5 more)

### Community 3 - "color32 & cornerradius"
Cohesion: 0.09
Nodes (19): build_hex_inputs(), build_new_cred_acc(), clear_single_add_fields(), color_row(), render_about_window(), render_add_account_window(), render_all_dialogs(), render_server_list_window() (+11 more)

### Community 4 - "account & AtomicU64"
Cohesion: 0.09
Nodes (18): account_group_title_strips_numeric_sort_prefix_like_ram(), account_store_encrypts_at_rest_and_recovers_from_backup(), AccountStore, AppSettings, backup_path(), build_roblox_launch_arg(), build_roblox_launch_arg_handles_app_public_job_and_vip(), extract_place_id_from_text() (+10 more)

### Community 5 - "crypt_integer_blob & cryptprotect_ui"
Cohesion: 0.10
Nodes (18): build_cookies_dat_from_roblosecurity(), clean_roblosecurity_rejects_empty_or_control_chars(), clean_roblosecurity_token(), cookies_dat_roundtrip_synthesizes_and_extracts_roblosecurity(), dpapi_decrypt(), dpapi_encrypt(), dpapi_handles_empty_slice(), dpapi_rejects_corrupted_ciphertext() (+10 more)

### Community 6 - "arc & btreemap"
Cohesion: 0.08
Nodes (14): ServerState, Error, Idle, Loading, Ready, APP_CREDIT, APP_NAME, APP_VERSION (+6 more)

### Community 7 - "release & REF_NAME"
Cohesion: 0.07
Nodes (26): REF_NAME, jobs, release-windows, name, on, push, workflow_dispatch, permissions (+18 more)

### Community 8 - "AddTab & BulkUserPass"
Cohesion: 0.40
Nodes (5): AddTab, BulkUserPass, LocalOrCookie, OpenRobloxLogin, SingleUserPass

## Knowledge Gaps
- **11 isolated node(s):** `roblox-account-manager-ds4n`, `AccountSessionCaptured`, `AccountLaunched`, `SingleUserPass`, `BulkUserPass` (+6 more)
  These have ≤1 connection - possible missing edges. (Counts symbols only; 125 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **1 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `RamDs4nApp` connect `App & CreationContext` to `closehandle & convertstringsecurityd`, `color32 & cornerradius`, `account & AtomicU64`, `crypt_integer_blob & cryptprotect_ui`, `arc & btreemap`, `AddTab & BulkUserPass`?**
  _High betweenness centrality (0.158) - this node is a cross-community bridge._
- **What connects `roblox-account-manager-ds4n`, `AccountSessionCaptured`, `AccountLaunched` to the rest of the system?**
  _11 weakly-connected nodes found - possible missing edges._
- **Should `BOOL & bringwindowtotop` be split into smaller, more focused modules?**
  _Cohesion score 0.05136612021857923 - nodes in this community are weakly interconnected._
- **Why does `ThemeConfig` connect `color32 & cornerradius` to `App & CreationContext`, `arc & btreemap`?**
  _High betweenness centrality (0.065) - this node is a cross-community bridge._
- **Should `App & CreationContext` be split into smaller, more focused modules?**
  _Cohesion score 0.08832425892316999 - nodes in this community are weakly interconnected._
- **Why does `Account` connect `App & CreationContext` to `BOOL & bringwindowtotop`, `color32 & cornerradius`, `account & AtomicU64`, `arc & btreemap`?**
  _High betweenness centrality (0.065) - this node is a cross-community bridge._
- **Should `closehandle & convertstringsecurityd` be split into smaller, more focused modules?**
  _Cohesion score 0.07087486157253599 - nodes in this community are weakly interconnected._