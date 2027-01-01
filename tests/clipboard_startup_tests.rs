//! Clipboard history, startup manager, battery health (v4.4).
use rusty_settings::battery;
use rusty_settings::clipboard_history::{self as clip, ClipKind, ClipboardStore};
use rusty_settings::startup;

#[test]
fn clipboard_text_image_pin_delete_search() {
    let mut store = ClipboardStore::default();
    assert!(store.add_text("hello world", 1000));
    assert!(!store.add_text("hello world", 1001), "duplicate of newest");
    assert!(!store.add_text("   ", 1002));
    assert!(store.add_image("clip-1003.bmp", 1003));
    assert_eq!(store.entries.len(), 2);
    assert_eq!(store.entries[0].kind, ClipKind::Image);
    assert_eq!(store.search("hello").len(), 1);
    assert_eq!(store.search("screenshot").len(), 1);
    assert_eq!(store.search("").len(), 2);
    let text_id = store.entries[1].id;
    assert!(store.toggle_pin(text_id));
    assert_eq!(store.search("pinned").len(), 1);
    let image_id = store.entries[0].id;
    assert_eq!(store.delete(image_id).as_deref(), Some("clip-1003.bmp"));
    assert_eq!(store.entries.len(), 1);
}

#[test]
fn clipboard_auto_clean_respects_retention_and_pins() {
    let day = 86_400i64;
    let now = 100 * day;
    let mut store = ClipboardStore::default();
    store.add_text("old", now - 8 * day);
    store.add_image("clip-old.bmp", now - 8 * day);
    store.add_text("fresh", now - day);
    // Pin the oldest text: pinned never auto-clean.
    let old_id = store.entries[2].id;
    store.toggle_pin(old_id);
    let removed = store.prune(7, now);
    assert_eq!(removed, vec!["clip-old.bmp".to_string()]);
    assert_eq!(store.entries.len(), 2);
    // 1-day retention removes the fresh-but-yesterday entry too.
    store.prune(1, now + day);
    assert_eq!(store.entries.len(), 1);
    assert!(store.entries[0].pinned);
    assert_eq!(clip::DEFAULT_RETENTION_DAYS, 7);
    assert_eq!(clip::RETENTION_OPTIONS, &[1, 3, 7, 30]);
    // Clear unpinned keeps pinned, reports image files.
    store.add_image("clip-x.bmp", now);
    assert_eq!(store.clear_unpinned(), vec!["clip-x.bmp".to_string()]);
    assert_eq!(store.entries.len(), 1);
}

#[test]
fn clipboard_store_round_trip_and_bmp() {
    let dir = std::env::temp_dir().join(format!("rs-clip-test-{}", std::process::id()));
    let path = clip::store_path(&dir);
    let mut store = ClipboardStore::default();
    store.add_text("saved text", 42);
    store.save(&path).unwrap();
    let loaded = ClipboardStore::load(&path);
    assert_eq!(loaded.entries.len(), 1);
    assert_eq!(loaded.entries[0].text.as_deref(), Some("saved text"));
    let _ = std::fs::remove_dir_all(&dir);
    // DIB (40-byte header, 32bpp) -> BMP with BM magic + right size.
    let mut dib = vec![0u8; 40 + 16];
    dib[0] = 40;
    dib[14] = 32;
    let bmp = clip::bmp_from_dib(&dib);
    assert_eq!(&bmp[0..2], b"BM");
    assert_eq!(bmp.len(), 14 + dib.len());
}

#[test]
fn startup_approved_bytes_match_task_manager() {
    assert!(startup::approved_enabled(None));
    assert!(startup::approved_enabled(Some(&startup::approved_bytes(
        true
    ))));
    assert!(!startup::approved_enabled(Some(&startup::approved_bytes(
        false
    ))));
    let hkcu = startup::StartupEntry {
        name: "App".into(),
        command: "app.exe".into(),
        source: "HKCU",
        enabled: true,
    };
    assert!(!hkcu.admin());
    let hklm = startup::StartupEntry {
        source: "HKLM",
        ..hkcu.clone()
    };
    assert!(hklm.admin());
    // HKLM refuses instead of attempting an admin write.
    assert!(startup::set_enabled(&hklm, false)
        .unwrap_err()
        .contains("ADMIN"));
}

#[test]
fn battery_health_parse_and_math() {
    assert_eq!(
        battery::health_percent(Some(50_000), Some(43_500)),
        Some(87)
    );
    assert_eq!(battery::health_percent(Some(0), Some(10)), None);
    assert_eq!(battery::health_percent(None, Some(10)), None);
    let health = battery::parse_battery(
        "EstimatedChargeRemaining=82\nBatteryStatus=2\nDesignedCapacity=50000\nFullChargedCapacity=43500\nCycleCount=312\n",
    );
    assert_eq!(health.percent, Some(82));
    assert_eq!(health.charging, Some(true));
    assert_eq!(health.health_percent, Some(87));
    assert_eq!(health.cycle_count, Some(312));
    let desktop = battery::parse_battery("");
    assert!(desktop.note.unwrap().contains("No battery"));
}
