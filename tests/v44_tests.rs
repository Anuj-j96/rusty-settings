//! v4.4: sidebar data is in the bin tests; here: search synonyms,
//! request-a-setting, force-stop, Defender/Firewall, extras, catalog.
use rusty_settings::catalog::Catalog;
use rusty_settings::model::SettingKind;
use rusty_settings::{extras, force, request, search, security};

fn ids(settings: Vec<&rusty_settings::model::Setting>) -> Vec<&str> {
    settings.iter().map(|s| s.id.as_str()).collect()
}

#[test]
fn search_speaks_user_not_windows() {
    let catalog = Catalog::embedded().unwrap();
    // The example that started it: name differs, user words find it.
    let lid = ids(search::search(&catalog, "close lid"));
    assert!(lid.contains(&"power.lid_close_battery"), "{lid:?}");
    assert!(lid.contains(&"power.lid_close_plugged"), "{lid:?}");
    // Synonyms + stopwords + natural language.
    assert!(ids(search::search(&catalog, "shut laptop cover")).contains(&"power.lid_close_battery"));
    assert!(ids(search::search(&catalog, "stop apps tracking me"))
        .iter()
        .any(|id| id.starts_with("privacy.")));
    assert!(ids(search::search(&catalog, "night mode")).contains(&"appearance.dark_mode"));
    assert!(ids(search::search(&catalog, "disable copilot")).contains(&"force.copilot"));
    assert!(ids(search::search(&catalog, "antivirus")).contains(&"admin.defender_realtime"));
    assert!(ids(search::search(&catalog, "firewall public")).contains(&"admin.firewall_public"));
    // Typos still land.
    assert!(
        ids(search::search(&catalog, "brightnes"))
            .iter()
            .any(|id| id.contains("brightness") || id.contains("display"))
            || !search::related(&catalog, "brightnes", 6).is_empty()
    );
    // Related never dead-ends on a partial query.
    assert!(!search::related(&catalog, "lid sleep external", 6).is_empty());
    assert!(search::related(&catalog, "", 6).is_empty());
}

#[test]
fn request_a_setting_prefills_github_issue() {
    let url = request::issue_url("Auto dark mode at sunset & sunrise", "4.4.0", "Windows");
    assert!(url.starts_with("https://github.com/Anuj-j96/rustysettings/issues/new?"));
    assert!(url.contains("title=Setting%20request%3A%20Auto%20dark%20mode"));
    assert!(url.contains("%26"), "ampersand must be encoded: {url}");
    assert!(url.contains("labels=enhancement"));
    let text = request::request_text("  close lid awake  ", "4.4.0", "Windows");
    assert!(text.contains("close lid awake"));
    assert!(text.contains("v4.4.0"));
    // Empty description still produces a usable template.
    assert!(request::issue_url("", "4.4.0", "Windows").contains("Request%20a%20setting"));
    // Long first line is truncated for the title.
    let long = "x".repeat(200);
    assert!(request::issue_url(&long, "4.4.0", "Windows").len() < 900);
}

#[test]
fn force_stop_list_is_honest_about_admin() {
    for item in force::STUBBORN {
        if let Some(setting) = item.disable_setting {
            assert!(
                Catalog::embedded().unwrap().get(setting).is_some(),
                "{} disable setting {setting} missing",
                item.id
            );
        }
    }
    // ADMIN entries refuse instead of attempting silently.
    assert!(force::force_stop("diagtrack")
        .unwrap_err()
        .contains("ADMIN"));
    assert!(force::force_stop("nope").is_err());
    assert!(force::set_efficiency("explorer.exe", true).is_err());
    let parsed = force::parse_tasklist(
        "\"Widgets.exe\",\"1234\",\"Console\"\r\n\"OneDrive.exe\",\"55\",\"Console\"\r\n",
    );
    assert_eq!(parsed, vec!["Widgets.exe", "OneDrive.exe"]);
    let pids = force::parse_tasklist_pids("\"chrome.exe\",\"42\",\"Console\"\r\n");
    assert_eq!(pids, vec![("chrome.exe".to_string(), 42)]);
}

#[test]
fn defender_and_firewall_status_parsers() {
    let status = security::parse_defender(
        "AntivirusEnabled=True\nRealTimeProtectionEnabled=False\nIsTamperProtected=True\nAntivirusSignatureLastUpdated=01/01/2027\n",
    );
    assert_eq!(status.antivirus_enabled, Some(true));
    assert_eq!(status.realtime_enabled, Some(false));
    assert_eq!(status.tamper_protected, Some(true));
    assert!(status.note.unwrap().contains("Tamper Protection"));
    let profiles = security::parse_firewall("Domain|True\nPrivate|True\nPublic|False\n");
    assert_eq!(profiles.len(), 3);
    assert!(!profiles[2].enabled);
    assert!(security::parse_defender("").note.is_some());
}

#[test]
fn extras_pure_logic() {
    // Dark 19:00 -> 07:00 wraps midnight.
    assert!(extras::should_be_dark(20 * 60, 19 * 60, 7 * 60));
    assert!(extras::should_be_dark(2 * 60, 19 * 60, 7 * 60));
    assert!(!extras::should_be_dark(12 * 60, 19 * 60, 7 * 60));
    assert!(!extras::should_be_dark(7 * 60, 19 * 60, 7 * 60));
    assert_eq!(
        extras::corner_at(0, 0, 1920, 1080),
        Some(extras::Corner::TopLeft)
    );
    assert_eq!(
        extras::corner_at(1919, 1079, 1920, 1080),
        Some(extras::Corner::BottomRight)
    );
    assert_eq!(extras::corner_at(960, 540, 1920, 1080), None);
}

#[test]
fn v44_catalog_entries_and_presets() {
    let catalog = Catalog::embedded().unwrap();
    assert_eq!(catalog.settings.len(), 237);
    // Live HKCU force-disable toggles (no admin, undoable).
    for id in ["force.copilot", "force.recall"] {
        let s = catalog.get(id).unwrap();
        assert!(!s.admin, "{id} must be live");
        assert_eq!(s.kind, SettingKind::Toggle);
    }
    // Defender + Firewall: ADMIN labelled, warning in description.
    for id in [
        "admin.defender_realtime",
        "admin.defender_behavior",
        "admin.defender_cloud",
        "admin.firewall_domain",
        "admin.firewall_private",
        "admin.firewall_public",
    ] {
        let s = catalog.get(id).unwrap();
        assert!(s.admin, "{id} must be ADMIN");
        assert!(
            s.description.contains("WARNING") || s.description.contains("Tamper"),
            "{id} needs a warning: {}",
            s.description
        );
    }
    // Tray seconds works on Windows 10: not build-gated away.
    assert!(catalog
        .get("taskbar.clock_seconds")
        .unwrap()
        .min_build
        .is_none());
    // Classic right-click already exists and is findable.
    assert!(catalog.get("explorer.classic_context_menu").is_some());
    for preset in ["ads-copilot-off", "policy-pack-home"] {
        let p = catalog.preset(preset).unwrap();
        assert!(!p.actions.is_empty());
        for action in &p.actions {
            assert!(catalog.get(&action.setting).is_some());
        }
    }
    // Ads preset is fully live (no admin steps silently skipped).
    let ads = catalog.preset("ads-copilot-off").unwrap();
    assert!(ads
        .actions
        .iter()
        .all(|a| !catalog.get(&a.setting).unwrap().admin));
}

#[test]
fn addons_coming_soon_placeholder_is_honest() {
    use rusty_settings::addons::{self, AddonStatus};
    let titles: Vec<&str> = addons::ADDONS.iter().map(|a| a.title).collect();
    assert!(titles.contains(&"Rusty Taskbar"));
    assert!(titles.contains(&"Dynamic Island"));
    assert!(addons::ADDONS
        .iter()
        .all(|a| a.status == AddonStatus::ComingSoon));
    let mut enabled: Vec<String> = Vec::new();
    let msg = addons::set_enabled(&mut enabled, "dynamic-island", true).unwrap();
    assert!(msg.contains("coming soon"), "{msg}");
    assert!(msg.contains("nothing is running yet"), "{msg}");
    assert!(addons::is_enabled(&enabled, "dynamic-island"));
    addons::set_enabled(&mut enabled, "dynamic-island", false).unwrap();
    assert!(!addons::is_enabled(&enabled, "dynamic-island"));
    assert!(addons::set_enabled(&mut enabled, "nope", true).is_err());
}
