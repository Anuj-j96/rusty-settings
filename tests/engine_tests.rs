use rusty_settings::backend::{Backend, MockBackend};
use rusty_settings::catalog::Catalog;
use rusty_settings::engine::Engine;
use rusty_settings::model::{SettingKind, State, Value};
use rusty_settings::search::search;
use std::path::PathBuf;

fn temp_history(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "rusty-settings-test-{}-{}",
        name,
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    dir.join("history.json")
}

fn engine(name: &str, build: u32) -> Engine<MockBackend> {
    Engine::new(
        Catalog::embedded().expect("embedded catalog parses"),
        MockBackend::new(),
        temp_history(name),
        build,
    )
    .expect("engine")
}

#[test]
fn catalog_is_valid_and_sized() {
    let catalog = Catalog::embedded().expect("catalog");
    assert_eq!(catalog.settings.len(), 237, "v4.1 catalog incl. lid-close");
    let links = catalog
        .settings
        .iter()
        .filter(|s| s.kind == SettingKind::Link)
        .count();
    assert_eq!(links, 40);
    assert_eq!(catalog.presets.len(), 10);
    assert_eq!(
        catalog.settings.iter().filter(|s| s.admin).count(),
        76,
        "ADMIN entries badged until helper"
    );
    // Unique ids enforced by validate(); spot-check key entries exist.
    for id in [
        "appearance.dark_mode",
        "taskbar.align_left",
        "explorer.classic_context_menu",
        "privacy.advertising_id",
        "privacy.microphone",
    ] {
        assert!(catalog.get(id).is_some(), "missing {id}");
    }
}

#[test]
fn catalog_rejects_hklm_and_duplicates() {
    let bad = r#"
[[setting]]
id = "x.y"
title = "Bad"
category = "System"
risk = "safe"
kind = "toggle"
[[setting.targets]]
key = 'HKLM\Software\Bad'
value_name = "V"
value_kind = "dword"
on_value = 1
off_value = 0
"#;
    assert!(Catalog::parse(bad).is_err());
}

#[test]
fn search_ranks_title_and_keywords() {
    let catalog = Catalog::embedded().unwrap();
    let results = search(&catalog, "dark mode");
    assert_eq!(results[0].id, "appearance.dark_mode");
    let results = search(&catalog, "wifi");
    assert_eq!(results[0].id, "network.metered_wifi");
    let results = search(&catalog, "right click menu");
    assert!(
        results
            .iter()
            .any(|s| s.id == "explorer.classic_context_menu"),
        "classic menu should be findable"
    );
    assert!(search(&catalog, "zzzqqq").is_empty());
    // Windows Settings search: native page findable by exact keyword.
    let results = search(&catalog, "bluetooth");
    assert!(results.iter().all(|s| s.id != "link.bluetooth")); // native Bluetooth page, no redirect
}

#[test]
fn toggle_apply_verify_undo_restores_absent() {
    let mut e = engine("absent", 26100);
    let setting = e.catalog.get("taskbar.align_left").unwrap().clone();
    // Absent + default_when_absent=1 => OFF (centred).
    assert_eq!(e.state(&setting).unwrap(), State::Off);
    e.apply_setting("taskbar.align_left", "on", false).unwrap();
    assert_eq!(e.state(&setting).unwrap(), State::On);
    let stored = e
        .backend
        .read(
            r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced",
            "TaskbarAl",
        )
        .unwrap();
    assert_eq!(stored, Some(Value::Dword(0)));
    e.undo_last().unwrap();
    // Undo of an originally-absent value DELETES it, not writes the default.
    let stored = e
        .backend
        .read(
            r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced",
            "TaskbarAl",
        )
        .unwrap();
    assert_eq!(stored, None);
    assert_eq!(e.state(&setting).unwrap(), State::Off);
}

#[test]
fn undo_restores_previous_value() {
    let mut e = engine("prev", 26100);
    e.backend.seed(
        r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced",
        "HideFileExt",
        Value::Dword(1),
    );
    e.apply_setting("explorer.show_extensions", "on", false)
        .unwrap();
    e.undo_last().unwrap();
    assert_eq!(
        e.backend
            .read(
                r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced",
                "HideFileExt"
            )
            .unwrap(),
        Some(Value::Dword(1))
    );
}

#[test]
fn classic_context_menu_off_deletes_value() {
    let mut e = engine("classic", 26100);
    let setting = e
        .catalog
        .get("explorer.classic_context_menu")
        .unwrap()
        .clone();
    assert_eq!(e.state(&setting).unwrap(), State::Off);
    e.apply_setting("explorer.classic_context_menu", "on", false)
        .unwrap();
    assert_eq!(e.state(&setting).unwrap(), State::On);
    assert_eq!(
        e.backend
            .read(
                r"Software\Classes\CLSID\{86ca1aa0-34aa-4e8b-a509-50c905bae2a2}\InprocServer32",
                ""
            )
            .unwrap(),
        Some(Value::Text(String::new()))
    );
    e.apply_setting("explorer.classic_context_menu", "off", false)
        .unwrap();
    assert_eq!(
        e.backend
            .read(
                r"Software\Classes\CLSID\{86ca1aa0-34aa-4e8b-a509-50c905bae2a2}\InprocServer32",
                ""
            )
            .unwrap(),
        None,
        "off must delete the override value"
    );
}

#[test]
fn enum_apply_and_state() {
    let mut e = engine("enum", 26100);
    let setting = e.catalog.get("taskbar.search_mode").unwrap().clone();
    assert_eq!(e.state(&setting).unwrap(), State::Unknown);
    e.apply_setting("taskbar.search_mode", "icon", false)
        .unwrap();
    assert_eq!(e.state(&setting).unwrap(), State::Enum("icon".to_string()));
    assert!(e
        .apply_setting("taskbar.search_mode", "bogus", false)
        .is_err());
    e.undo_last().unwrap();
    assert_eq!(e.state(&setting).unwrap(), State::Unknown);
}

#[test]
fn preset_batch_undo() {
    let mut e = engine("preset", 26100);
    let preset = e.catalog.preset("privacy-basic").unwrap().clone();
    let preview = e.preset_preview(&preset).unwrap();
    assert_eq!(preview.len(), 5);
    let (outcome, skipped) = e.apply_preset("privacy-basic", false).unwrap();
    assert!(skipped.is_empty());
    // 1 + 1 + 3 (suggested content) + 1 + 1 = 7 registry values.
    assert_eq!(outcome.changed_values, 7);
    let ad = e.catalog.get("privacy.advertising_id").unwrap().clone();
    assert_eq!(e.state(&ad).unwrap(), State::Off);
    e.undo_last().unwrap();
    // Everything was absent before; everything absent again.
    assert!(e.backend.values.is_empty());
}

#[test]
fn preset_names_the_steps_it_skips() {
    let mut e = engine("preset_skipped", 26100);
    let preset = e.catalog.preset("privacy-max").unwrap().clone();
    let admin: Vec<String> = preset
        .actions
        .iter()
        .map(|a| e.catalog.get(&a.setting).unwrap())
        .filter(|s| s.admin)
        .map(|s| s.title.clone())
        .collect();
    assert!(!admin.is_empty());
    let marked = e
        .preset_preview(&preset)
        .unwrap()
        .iter()
        .filter(|l| l.ends_with("[skipped: needs admin]"))
        .count();
    assert_eq!(marked, admin.len());
    let (_, skipped) = e.apply_preset("privacy-max", false).unwrap();
    assert_eq!(skipped.len(), admin.len());
    assert!(skipped[0].starts_with(&admin[0]), "{skipped:?}");
}

#[test]
fn version_gating_blocks_old_build() {
    let mut e = engine("gating", 19045); // Windows 10 22H2
    assert!(e.apply_setting("taskbar.align_left", "on", false).is_err());
    // --force overrides.
    assert!(e.apply_setting("taskbar.align_left", "on", true).is_ok());
    // Non-gated setting works on Windows 10.
    assert!(e
        .apply_setting("explorer.show_extensions", "on", false)
        .is_ok());
}

#[test]
fn failed_apply_rolls_back() {
    let mut e = engine("rollback", 26100);
    // Privacy Basic writes advertising/tracking first, then suggested
    // content under ContentDeliveryManager; failing there must roll back
    // the earlier writes.
    e.backend.fail_write_containing = Some("ContentDeliveryManager".to_string());
    let result = e.apply_preset("privacy-basic", false);
    assert!(result.is_err());
    assert!(
        e.backend.values.is_empty(),
        "rollback must leave backend untouched, got {:?}",
        e.backend.values
    );
    assert!(e.history.batches.is_empty());
}

#[test]
fn multi_target_toggle_state() {
    let mut e = engine("multi", 26100);
    let setting = e.catalog.get("appearance.dark_mode").unwrap().clone();
    assert_eq!(e.state(&setting).unwrap(), State::Off);
    e.apply_setting("appearance.dark_mode", "on", false)
        .unwrap();
    assert_eq!(e.state(&setting).unwrap(), State::On);
    // Corrupt one target -> MIXED, honestly reported.
    e.backend.seed(
        r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize",
        "AppsUseLightTheme",
        Value::Dword(1),
    );
    assert_eq!(e.state(&setting).unwrap(), State::Mixed);
}

#[test]
fn history_persists_across_engines() {
    let path = temp_history("persist");
    {
        let mut e = Engine::new(
            Catalog::embedded().unwrap(),
            MockBackend::new(),
            path.clone(),
            26100,
        )
        .unwrap();
        e.apply_setting("explorer.show_hidden", "on", false)
            .unwrap();
    }
    let e2 = Engine::new(
        Catalog::embedded().unwrap(),
        MockBackend::new(),
        path,
        26100,
    )
    .unwrap();
    assert_eq!(e2.history.batches.len(), 1);
    assert!(e2.history.last_undoable().is_some());
}

#[test]
fn only_theme_settings_trigger_broadcast() {
    // v1.1: WM_SETTINGCHANGE broadcast is reserved for theme settings;
    // ordinary toggles must never trigger a system-wide refresh.
    assert!(rusty_settings::is_theme_setting("appearance.dark_mode"));
    assert!(rusty_settings::is_theme_setting("appearance.transparency"));
    assert!(!rusty_settings::is_theme_setting("taskbar.align_left"));
    assert!(!rusty_settings::is_theme_setting("privacy.advertising_id"));
    assert!(!rusty_settings::is_theme_setting("explorer.show_hidden"));
}

#[test]
fn favourites_toggle_and_recent_from_history() {
    use rusty_settings::prefs::{recent_ids, Favourites};
    let mut f = Favourites::default();
    assert!(f.toggle("appearance.dark_mode"));
    assert!(f.contains("appearance.dark_mode"));
    assert!(!f.toggle("appearance.dark_mode"));
    let mut e = engine("recent", 26100);
    e.apply_setting("appearance.dark_mode", "on", false)
        .unwrap();
    e.apply_setting("desktop.show_icons", "off", false).unwrap();
    let recent = recent_ids(&e.history, 20);
    assert_eq!(recent[0], "desktop.show_icons");
    assert!(recent.contains(&"appearance.dark_mode".to_string()));
    // New categories exist.
    for cat in [
        "Gaming",
        "Accessibility",
        "Input",
        "Start",
        "Notifications",
        "Clipboard",
        "Multitasking",
    ] {
        assert!(
            e.catalog.categories().iter().any(|c| c == cat),
            "missing {cat}"
        );
    }
}

#[test]
fn profile_export_import_and_individual_undo() {
    let mut e = engine("profile", 26100);
    e.apply_setting("appearance.dark_mode", "on", false)
        .unwrap();
    let prof = rusty_settings::profile::export(&e);
    assert!(prof
        .settings
        .iter()
        .any(|s| s.id == "appearance.dark_mode" && s.value == "on"));
    let mut e2 = engine("profile2", 26100);
    let (outcome, _skipped) = rusty_settings::profile::import(&mut e2, &prof).unwrap();
    let s = e2.catalog.get("appearance.dark_mode").unwrap().clone();
    assert_eq!(e2.state(&s).unwrap(), State::On);
    // Individual batch undo.
    e2.undo_batch(outcome.batch_id).unwrap();
    assert_ne!(e2.state(&s).unwrap(), State::On);
    assert!(e2.undo_batch(outcome.batch_id).is_err());
    assert!(e2.catalog.preset("gaming-mode").is_some());
    assert!(e2.catalog.preset("privacy-deep").is_some());
}

#[test]
fn admin_settings_are_blocked_not_silent() {
    let mut e = engine("admin", 26100);
    let err = match e.apply_setting("admin.telemetry_level", "basic", false) {
        Ok(_) => panic!("admin apply must be blocked"),
        Err(e) => e,
    };
    assert!(err.contains("ADMIN"), "{err}");
    // Preset with admin actions still applies the HKCU part.
    let (outcome, skipped) = e
        .apply_actions(
            &[
                ("privacy.advertising_id".into(), "off".into()),
                ("admin.cortana".into(), "off".into()),
            ],
            "mixed",
        )
        .unwrap();
    assert!(outcome.changed_values >= 1);
    assert!(skipped.iter().any(|s| s.contains("ADMIN")));
}
