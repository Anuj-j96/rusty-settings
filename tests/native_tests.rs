use rusty_settings::catalog::Catalog;
use rusty_settings::model::SettingKind;
use rusty_settings::native::*;
use rusty_settings::wlan::*;

fn network(ssid: &[u8], profile: &str, signal: u32, auth: u32, flags: u32) -> AvailableNetwork {
    let mut bytes = [0; 32];
    bytes[..ssid.len()].copy_from_slice(ssid);
    let mut name = [0; 256];
    for (to, from) in name.iter_mut().zip(profile.encode_utf16()) {
        *to = from;
    }
    AvailableNetwork {
        profile: name,
        ssid: Ssid {
            len: ssid.len() as u32,
            bytes,
        },
        bss_type: 1,
        bssid_count: 1,
        connectable: 1,
        not_connectable_reason: 0,
        phy_type_count: 0,
        phy_types: [0; 8],
        more_phy_types: 0,
        signal,
        security_enabled: 1,
        auth,
        cipher: 4,
        flags,
        reserved: 0,
    }
}

#[test]
fn wifi_scan_marks_connected_and_profile() {
    let nets = networks_from_scan(&[
        network(b"Neighbour", "", 41, 9, 0),
        network(b"HomeNet-5G", "HomeNet-5G 2", 92, 7, 3),
        network(b"Cafe", "Cafe", 60, 1, 2),
    ]);
    let ssids: Vec<_> = nets.iter().map(|n| n.ssid.as_str()).collect();
    assert_eq!(ssids, ["HomeNet-5G", "Cafe", "Neighbour"]);
    assert_eq!(nets[0].profile.as_deref(), Some("HomeNet-5G 2"));
    assert_eq!(nets[0].signal, Some(92));
    assert_eq!(nets[0].security, "WPA2-Personal");
    assert!(nets[0].connected);
    assert_eq!(nets[1].profile.as_deref(), Some("Cafe"));
    assert!(!nets[1].connected);
    assert!(nets[2].profile.is_none() && !nets[2].connected);
}

#[test]
fn wifi_scan_merges_duplicate_ssids() {
    let nets = networks_from_scan(&[
        network(b"Guest", "", 30, 1, 0),
        network(b"Guest", "", 70, 1, 0),
        network(b"Guest", "", 50, 1, 0),
        network(b"Home", "", 90, 7, 0),
        network(b"Home", "Home", 40, 7, 2),
        network(b"Office", "Office old", 80, 6, 2),
        network(b"Office", "Office", 20, 6, 3),
    ]);
    assert_eq!(nets.len(), 3);
    assert_eq!((nets[0].ssid.as_str(), nets[0].signal), ("Guest", Some(70)));
    assert_eq!(nets[1].profile.as_deref(), Some("Home"));
    assert_eq!(nets[2].profile.as_deref(), Some("Office"));
    assert!(nets[2].connected);
}

#[test]
fn wifi_ssid_bytes() {
    assert!(networks_from_scan(&[network(b"", "", 80, 7, 0)]).is_empty());
    let text = |bytes: &[u8]| ssid_text(&network(bytes, "", 0, 1, 0).ssid);
    assert_eq!(text(b""), None);
    assert_eq!(text("Caf\u{e9}".as_bytes()).as_deref(), Some("Caf\u{e9}"));
    assert_eq!(text(b"Caf\xe9").as_deref(), Some("Caf\u{fffd}"));
    assert_eq!(text(&[b'a'; 32]), Some("a".repeat(32)));
}

#[test]
fn wifi_labels() {
    for (auth, label) in [
        (1, "Open"),
        (4, "WPA-Personal"),
        (6, "WPA2-Enterprise"),
        (7, "WPA2-Personal"),
        (9, "WPA3-Personal"),
        (10, "Enhanced Open"),
        (0x8000_0000, "Unknown security"),
    ] {
        assert_eq!(auth_label(auth), label);
    }
    assert_eq!(state_label(STATE_CONNECTED), "connected");
    assert_eq!(state_label(4), "disconnected");
}

#[test]
fn wifi_saved_profiles_without_scan() {
    let nets = networks_from_profiles(vec!["Home".into(), "Cafe".into()]);
    assert_eq!(nets.len(), 2);
    assert_eq!(nets[1].profile.as_deref(), Some("Cafe"));
    assert!(nets[1].signal.is_none() && !nets[1].connected);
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
    assert_eq!(catalog.settings.len(), 237);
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
