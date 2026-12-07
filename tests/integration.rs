use ram_ds4n::crypto;
use ram_ds4n::models::{
    build_roblox_launch_arg, parse_bulk_credentials, parse_place_and_job, Account, AccountStore,
    AppSettings,
};
use ram_ds4n::multi_instance::MultiInstanceGuard;
use ram_ds4n::roblox::{discover_player_exe, CookieSwapGuard};
use ram_ds4n::theme::ThemeConfig;

#[test]
fn end_to_end_account_lifecycle_and_orphan_cookie_recovery() {
    let dir = std::env::temp_dir().join(format!("ram_ds4n_e2e_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();

    // 1. Bulk import user:pass accounts
    let pairs = parse_bulk_credentials("ds4n_farm1:pass_1\r\nds4n_farm2:pass:2:extra\n");
    assert_eq!(pairs.len(), 2);

    let mut store = AccountStore::default();
    for (u, p) in pairs {
        let mut a = Account::new_credentials(&u, &p);
        a.group = "001 Farm Group".into();
        store.accounts.push(a);
    }

    // 2. Simulate first-time login session capture on account 0
    let captured_dat =
        crypto::build_cookies_dat_from_roblosecurity("e2e_captured_session_01").unwrap();
    store.accounts[0].cookies_dat_json = Some(captured_dat);
    store.accounts[0].roblosecurity = Some("e2e_captured_session_01".into());

    // 3. Persist encrypted store, settings, and custom theme
    let store_file = dir.join("accounts.dat");
    let settings_file = dir.join("settings.json");
    let theme_file = dir.join("theme.json");

    store.save_encrypted(&store_file).unwrap();
    let settings = AppSettings {
        launch_delay_secs: 5,
        ..Default::default()
    };
    settings.save_to(&settings_file).unwrap();

    let mut theme = ThemeConfig::ram_classic_dark_orange();
    theme.corner_radius = 4;
    theme.save_to(&theme_file).unwrap();

    // 4. Reload everything fresh
    let loaded_store = AccountStore::load_encrypted(&store_file).unwrap();
    assert_eq!(loaded_store.accounts.len(), 2);
    assert!(loaded_store.accounts[0].has_session());
    assert!(!loaded_store.accounts[1].has_session());
    assert_eq!(
        loaded_store.accounts[0].display_group_title(),
        "Farm Group"
    );

    let loaded_settings = AppSettings::load_from(&settings_file);
    assert_eq!(loaded_settings.launch_delay_secs, 5);
    let loaded_theme = ThemeConfig::load_from(&theme_file);
    assert_eq!(loaded_theme.preset_name, "RAM Classic Dark Orange");

    // 5. Simulate orphan `.ds4nhold` left behind by a hard power-off, verify next CookieSwapGuard recovers original!
    let cookie_file = dir.join("RobloxCookies.dat");
    let hold_file = dir.join("RobloxCookies.dat.ds4nhold");
    let true_orig = crypto::build_cookies_dat_from_roblosecurity("true_pc_owner_session").unwrap();
    let stale_temp = crypto::build_cookies_dat_from_roblosecurity("stale_mid_crash").unwrap();
    std::fs::write(&hold_file, &true_orig).unwrap();
    std::fs::write(&cookie_file, &stale_temp).unwrap();

    {
        let eff = loaded_store.accounts[0]
            .effective_cookies_dat()
            .unwrap()
            .unwrap();
        let _guard = CookieSwapGuard::prepare(&cookie_file, Some(&eff)).unwrap();
        let active = crypto::extract_roblosecurity_from_cookies_dat(
            &std::fs::read_to_string(&cookie_file).unwrap(),
        )
        .unwrap();
        assert_eq!(active, "e2e_captured_session_01");
    }

    // After drop, true original from `.ds4nhold` must be restored and `.ds4nhold` cleaned up!
    assert!(!hold_file.exists());
    let final_restored = crypto::extract_roblosecurity_from_cookies_dat(
        &std::fs::read_to_string(&cookie_file).unwrap(),
    )
    .unwrap();
    assert_eq!(final_restored, "true_pc_owner_session");

    // 6. Verify PlaceID deep link generation
    let target = parse_place_and_job("https://www.roblox.com/games/2753915549/Blox-Fruits", "");
    assert_eq!(
        build_roblox_launch_arg(Some(&target)),
        "roblox://experiences/start?placeId=2753915549"
    );

    // 7. Verify isolated MultiInstanceGuard lifecycle
    let g = MultiInstanceGuard::acquire_named(
        &format!("DS4N_E2E_M_{}", std::process::id()),
        &format!("DS4N_E2E_E_{}", std::process::id()),
    )
    .unwrap();
    assert!(g.is_active());
    drop(g);

    // 8. Verify player discovery runs cleanly without panicking
    let _discovered = discover_player_exe(None);

    let _ = std::fs::remove_dir_all(&dir);
}
