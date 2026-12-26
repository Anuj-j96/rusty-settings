use rusty_settings::update::*;

const MOCK: &str = r#"{
  "tag_name": "v4.1.0",
  "assets": [
    {"name":"RustySettings-Setup.exe","browser_download_url":"https://example.test/Setup.exe","size":6267670},
    {"name":"RustySettings-Windows-Portable.zip","browser_download_url":"https://example.test/p.zip","size":6540813},
    {"name":"RustySettings-Linux-x86_64.AppImage","browser_download_url":"https://example.test/a.AppImage","size":9906680},
    {"name":"RustySettings-macOS.dmg","browser_download_url":"https://example.test/m.dmg","size":5834108}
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
fn asset_selection_per_os() {
    let win = parse_release(MOCK, "windows").unwrap();
    assert_eq!(win.version, "4.1.0");
    assert_eq!(win.asset_name, "RustySettings-Setup.exe");
    assert_eq!(win.size, 6267670);
    assert_eq!(
        parse_release(MOCK, "linux").unwrap().asset_name,
        "RustySettings-Linux-x86_64.AppImage"
    );
    assert_eq!(
        parse_release(MOCK, "macos").unwrap().asset_name,
        "RustySettings-macOS.dmg"
    );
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
