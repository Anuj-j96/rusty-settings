use rusty_settings::app_settings::AppSettings;
use rusty_settings::update::*;

const MOCK: &str = r#"{
  "tag_name": "v4.1.0",
  "assets": [
    {"name":"RustySettings-Setup.exe"},
    {"name":"RustySettings-Windows-Portable.zip"},
    {"name":"RustySettings-Linux-x86_64.AppImage"},
    {"name":"RustySettings-macOS.zip"}
  ]
}"#;

#[test]
fn version_compare() {
    assert!(is_newer("v4.1.0", "4.0.1"));
    assert!(is_newer("4.0.2", "4.0.1"));
    assert!(is_newer("5.0.0", "4.9.9"));
    assert!(!is_newer("4.0.1", "4.0.1"));
    assert!(!is_newer("4.0.0", "4.0.1"));
    assert!(!is_newer("garbage", "4.0.1"));
    assert_eq!(parse_version("v4.1"), Some((4, 1, 0)));
}

#[test]
fn release_needs_a_file_for_this_os() {
    // The macOS .dmg is optional in the release job, the .zip is enough.
    for os in ["windows", "linux", "macos"] {
        assert_eq!(parse_release(MOCK, os).unwrap().version, "4.1.0", "{os}");
    }
    let no_mac = MOCK.replace("macOS", "other");
    assert!(parse_release(&no_mac, "macos").is_none());
    assert!(parse_release(MOCK, "freebsd").is_none());
    assert!(parse_release("not json", "windows").is_none());
    assert!(parse_release(r#"{"tag_name":"v9.9.9","assets":[]}"#, "windows").is_none());
}

#[test]
fn skip_and_every_open() {
    let info = parse_release(MOCK, "windows").unwrap();
    let today = "2026-12-26";
    // Every open: newer + no skips -> show, repeatedly.
    assert!(should_show(&info, "4.0.1", "", "", today));
    assert!(should_show(&info, "4.0.1", "", "", today));
    // Skip this version: never for that version.
    assert!(!should_show(&info, "4.0.1", "4.1.0", "", today));
    // Skip for today: hidden today, returns tomorrow.
    assert!(!should_show(&info, "4.0.1", "", today, today));
    assert!(should_show(&info, "4.0.1", "", "2026-12-25", today));
    // Already current: never.
    assert!(!should_show(&info, "4.1.0", "", "", today));
    assert_eq!(date_from_days(0), "1970-01-01");
    assert_eq!(date_from_days(20_813), "2026-12-26");
    assert_eq!(today_local().len(), 10);
}

#[test]
fn update_check_is_on_until_the_user_turns_it_off() {
    let check = |text: &str| toml::from_str::<AppSettings>(text).unwrap().check_updates;
    assert!(check(""), "a settings file from an older version");
    assert!(!check("check_updates = false"));
}
