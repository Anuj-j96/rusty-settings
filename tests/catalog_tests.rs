//! Catalog entries that were wrong once: these tests keep the corrections.
use rusty_settings::catalog::Catalog;
use rusty_settings::model::SettingKind;

#[test]
fn camera_microphone_location_smartscreen_are_links() {
    // Windows does not use a registry value of the app for these four, so a
    // switch would promise protection that is not there.
    let catalog = Catalog::embedded().unwrap();
    for (id, uri) in [
        ("privacy.camera", "ms-settings:privacy-webcam"),
        ("privacy.microphone", "ms-settings:privacy-microphone"),
        ("privacy.location", "ms-settings:privacy-location"),
        ("security.smart_screen_apps", "ms-settings:windowsdefender"),
    ] {
        let setting = catalog.get(id).unwrap();
        assert_eq!(setting.kind, SettingKind::Link, "{id}");
        assert_eq!(setting.uri.as_deref(), Some(uri), "{id}");
    }
}
