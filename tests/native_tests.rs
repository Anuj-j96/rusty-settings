use rusty_settings::catalog::Catalog;
use rusty_settings::model::SettingKind;
use rusty_settings::native::*;

const INTERFACES: &str = "\
There is 1 interface on the system:\n\n    Name                   : Wi-Fi\n    Description            : Intel Wireless\n    State                  : connected\n    SSID                   : HomeNet-5G\n    BSSID                  : aa:bb:cc:dd:ee:ff\n    Signal                 : 92%\n";

const NETWORKS: &str = "\
SSID 1 : HomeNet-5G\n    Network type            : Infrastructure\n    Authentication          : WPA2-Personal\n    BSSID 1                 : aa:bb\n         Signal             : 92%\nSSID 2 : Neighbour\n    Authentication          : WPA3-Personal\n    BSSID 1                 : cc:dd\n         Signal             : 41%\nSSID 3 : HomeNet-5G\n    Authentication          : WPA2-Personal\n    BSSID 1                 : ee:ff\n         Signal             : 60%\n";

const PROFILES: &str = "\
Profiles on interface Wi-Fi:\n\nUser profiles\n-------------\n    All User Profile     : HomeNet-5G\n    All User Profile     : Cafe\n";

#[test]
fn parse_wifi_interfaces() {
    let (name, state, ssid) = parse_interfaces(INTERFACES);
    assert_eq!(name.as_deref(), Some("Wi-Fi"));
    assert_eq!(state, "connected");
    assert_eq!(ssid.as_deref(), Some("HomeNet-5G"));
}

#[test]
fn parse_wifi_networks_dedupes_and_sorts() {
    let nets = parse_networks(NETWORKS);
    assert_eq!(nets.len(), 2);
    assert_eq!(nets[0].0, "HomeNet-5G");
    assert_eq!(nets[0].1, Some(92));
    assert_eq!(nets[1].0, "Neighbour");
}

#[test]
fn wifi_snapshot_marks_saved_and_connected() {
    let snap = wifi_snapshot_with(&|args| match args[2] {
        "interfaces" => Ok(INTERFACES.to_string()),
        "profiles" => Ok(PROFILES.to_string()),
        _ => Ok(NETWORKS.to_string()),
    });
    let home = snap
        .networks
        .iter()
        .find(|n| n.ssid == "HomeNet-5G")
        .unwrap();
    assert!(home.connected && home.saved);
    let neighbour = snap
        .networks
        .iter()
        .find(|n| n.ssid == "Neighbour")
        .unwrap();
    assert!(!neighbour.saved && !neighbour.connected);
}

#[test]
fn parse_bluetooth_devices() {
    let devs = parse_bt_devices("ZEB-THUNDER PRO|OK\nRadio|OK\nbad line\n");
    assert_eq!(devs.len(), 2);
    assert_eq!(devs[0].name, "ZEB-THUNDER PRO");
}

#[test]
fn native_search_pages() {
    assert_eq!(query_native_page("wifi"), Some("Wi-Fi"));
    assert_eq!(query_native_page("bluetooth"), Some("Bluetooth"));
    assert_eq!(query_native_page("brightness"), Some("Display & sound"));
    assert_eq!(query_native_page("dark mode"), None);
}

#[test]
fn catalog_native_phase1_counts() {
    let catalog = Catalog::embedded().unwrap();
    let links = catalog
        .settings
        .iter()
        .filter(|s| s.kind == SettingKind::Link)
        .count();
    assert_eq!(catalog.settings.len(), 224);
    assert_eq!(links, 40, "remaining honest links");
    // Implemented/duplicated redirects are gone.
    for gone in [
        "link.wifi",
        "link.bluetooth",
        "link.display",
        "link.sound",
        "link.notifications",
        "link.privacy_microphone",
    ] {
        assert!(catalog.get(gone).is_none(), "{gone} still redirects");
    }
    for native in ["lockscreen.spotlight", "input.typing_autocorrect"] {
        assert!(catalog.get(native).is_some(), "{native} missing");
    }
}
