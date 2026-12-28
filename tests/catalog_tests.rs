//! Catalog entries that were wrong once: these tests keep the corrections.
use rusty_settings::backend::MockBackend;
use rusty_settings::catalog::{Catalog, MACOS_CATALOG};
use rusty_settings::engine::Engine;
use rusty_settings::model::{SettingKind, State, Value};
use std::path::PathBuf;

/// Setting id, chosen value, and every (key, name, value) it must write.
type Row = (
    &'static str,
    &'static str,
    &'static [(&'static str, &'static str, u32)],
);

const AUDIO: &str = r"Software\Microsoft\Multimedia\Audio";
const CONTENT: &str = r"Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager";
const DESKTOP: &str = r"Control Panel\Desktop";
const EXPLORER: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer";
const INK: &str = r"Software\Microsoft\InputPersonalization";
const TOUCHPAD: &str = r"Software\Microsoft\Windows\CurrentVersion\PrecisionTouchPad";

const WINDOWS: &[Row] = &[
    (
        "appearance.accent_auto",
        "on",
        &[(DESKTOP, "AutoColorization", 1)],
    ),
    (
        "appearance.wallpaper_quality",
        "85",
        &[(DESKTOP, "JPEGImportQuality", 85)],
    ),
    (
        "explorer.cloud_files_home",
        "off",
        &[(EXPLORER, "ShowCloudFilesInQuickAccess", 0)],
    ),
    (
        "explorer.drive_letters",
        "default",
        &[(EXPLORER, "ShowDriveLettersFirst", 0)],
    ),
    (
        "explorer.drive_letters",
        "network_first",
        &[(EXPLORER, "ShowDriveLettersFirst", 1)],
    ),
    (
        "explorer.drive_letters",
        "hidden",
        &[(EXPLORER, "ShowDriveLettersFirst", 2)],
    ),
    (
        "explorer.drive_letters",
        "all_first",
        &[(EXPLORER, "ShowDriveLettersFirst", 4)],
    ),
    (
        "explorer.frequent_folders",
        "off",
        &[(EXPLORER, "ShowFrequent", 0)],
    ),
    (
        "explorer.recent_files_home",
        "off",
        &[(EXPLORER, "ShowRecent", 0)],
    ),
    (
        "gaming.game_mode",
        "on",
        &[(r"Software\Microsoft\GameBar", "AutoGameModeEnabled", 1)],
    ),
    (
        "input.touchpad_scroll",
        "natural",
        &[(TOUCHPAD, "ScrollDirection", 0)],
    ),
    (
        "input.touchpad_scroll",
        "traditional",
        &[(TOUCHPAD, "ScrollDirection", u32::MAX)],
    ),
    (
        "input.touchpad_tap_drag",
        "on",
        &[(TOUCHPAD, "TapAndDrag", 1)],
    ),
    (
        "notify.lock_screen_tips",
        "off",
        &[
            (CONTENT, "RotatingLockScreenOverlayEnabled", 0),
            (CONTENT, "SubscribedContent-338387Enabled", 0),
        ],
    ),
    (
        "notify.tips",
        "off",
        &[(CONTENT, "SubscribedContent-338389Enabled", 0)],
    ),
    (
        "privacy.inking_typing",
        "off",
        &[
            (INK, "RestrictImplicitTextCollection", 1),
            (INK, "RestrictImplicitInkCollection", 1),
            (
                r"Software\Microsoft\InputPersonalization\TrainedDataStore",
                "HarvestContacts",
                0,
            ),
            (
                r"Software\Microsoft\Personalization\Settings",
                "AcceptedPrivacyPolicy",
                0,
            ),
        ],
    ),
    (
        "privacy.suggested_content",
        "off",
        &[
            (CONTENT, "SubscribedContent-338393Enabled", 0),
            (CONTENT, "SubscribedContent-353694Enabled", 0),
            (CONTENT, "SubscribedContent-353696Enabled", 0),
        ],
    ),
    (
        "privacy.tailored_experiences",
        "off",
        &[(
            r"Software\Microsoft\Windows\CurrentVersion\Privacy",
            "TailoredExperiencesWithDiagnosticDataEnabled",
            0,
        )],
    ),
    (
        "sound.communications_ducking",
        "nothing",
        &[(AUDIO, "UserDuckingPreference", 3)],
    ),
    (
        "sound.communications_ducking",
        "reduce80",
        &[(AUDIO, "UserDuckingPreference", 1)],
    ),
    (
        "sound.communications_ducking",
        "reduce50",
        &[(AUDIO, "UserDuckingPreference", 2)],
    ),
    (
        "sound.communications_ducking",
        "mute",
        &[(AUDIO, "UserDuckingPreference", 0)],
    ),
    (
        "start.frequent_apps",
        "on",
        &[(
            r"Software\Microsoft\Windows\CurrentVersion\Start",
            "ShowFrequentList",
            1,
        )],
    ),
];

fn temp_history(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("rusty-catalog-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    dir.join("history.json")
}

#[test]
fn corrected_entries_write_the_right_values() {
    let mut e = Engine::new(
        Catalog::embedded().unwrap(),
        MockBackend::new(),
        temp_history("writes"),
        26100,
    )
    .unwrap();
    for (id, value, writes) in WINDOWS {
        e.backend.values.clear();
        e.apply_setting(id, value, false).unwrap();
        let mut expected = MockBackend::new();
        for (key, name, number) in *writes {
            expected.seed(key, name, Value::Dword(*number));
        }
        assert_eq!(e.backend.values, expected.values, "{id} = {value}");
    }
}

#[test]
fn finder_search_scope_writes_the_right_values() {
    let mut e = Engine::new(
        Catalog::parse(MACOS_CATALOG).unwrap(),
        MockBackend::new(),
        temp_history("finder"),
        0,
    )
    .unwrap();
    let setting = e.catalog.get("mac.finder_search_scope").unwrap().clone();
    assert_eq!(e.state(&setting).unwrap(), State::Enum("mac".to_string()));
    for (option, value) in [("mac", "SCev"), ("previous", "SCsp"), ("folder", "SCcf")] {
        e.apply_setting(&setting.id, option, false).unwrap();
        let mut expected = MockBackend::new();
        expected.seed(
            "com.apple.finder",
            "FXDefaultSearchScope",
            Value::Text(value.into()),
        );
        assert_eq!(e.backend.values, expected.values, "{option}");
    }
}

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
