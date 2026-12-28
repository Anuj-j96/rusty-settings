//! v4.1 tests: lid-close (powercfg) + per-app audio model + history
//! old→new labels. Mock runners only - never touches the real power
//! scheme or audio devices.
use rusty_settings::audio::{
    current_label, mock_snapshot, pack, query_matches_audio, session_pid, unpack, AudioDevice,
};
use rusty_settings::backend::MockBackend;
use rusty_settings::catalog::Catalog;
use rusty_settings::engine::Engine;
use rusty_settings::model::Value;
use rusty_settings::power::{lid_read, lid_write, parse_lid_query, LidAction, LidState, LID_KEY};
use rusty_settings::search::search;
use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;

const QUERY_SAMPLE: &str = "\
Power Scheme GUID: 381b4222-f694-41f0-9685-ff5bb260df2e  (Balanced)
  Subgroup GUID: 4f971e89-eebd-4455-a8de-9e59040e7347  (Power buttons and lid)
    Power Setting GUID: 5ca83367-6e45-459f-a27b-476b1d01c936  (Lid close action)
      Possible Setting Index: 000
      Possible Setting Friendly Name: Do nothing
      Possible Setting Index: 001
      Possible Setting Friendly Name: Sleep
      Possible Setting Index: 002
      Possible Setting Friendly Name: Hibernate
      Possible Setting Index: 003
      Possible Setting Friendly Name: Shut down
    Current AC Power Setting Index: 0x00000000
    Current DC Power Setting Index: 0x00000001
";

#[test]
fn powercfg_parse_ac_dc() {
    let state = parse_lid_query(QUERY_SAMPLE).unwrap();
    assert_eq!(
        state,
        LidState {
            ac: LidAction::DoNothing,
            dc: LidAction::Sleep
        }
    );
    assert!(parse_lid_query("garbage").is_err());
    assert!(parse_lid_query("Current AC Power Setting Index: 0x00000009").is_err());
}

#[test]
fn lid_action_mapping() {
    for (n, label, id) in [
        (0, "Do nothing", "do_nothing"),
        (1, "Sleep", "sleep"),
        (2, "Hibernate", "hibernate"),
        (3, "Shut down", "shut_down"),
    ] {
        let a = LidAction::from_index(n).unwrap();
        assert_eq!(a.index(), n);
        assert_eq!(a.label(), label);
        assert_eq!(a.option_id(), id);
    }
    assert!(LidAction::from_index(4).is_none());
}

#[test]
fn lid_read_write_via_mock_runner() {
    let calls: Rc<RefCell<Vec<Vec<String>>>> = Rc::new(RefCell::new(Vec::new()));
    let calls2 = calls.clone();
    let run: rusty_settings::backend::CommandRunner = Box::new(move |args: &[&str]| {
        calls2
            .borrow_mut()
            .push(args.iter().map(|s| s.to_string()).collect());
        if args[0] == "/query" {
            Ok(QUERY_SAMPLE.to_string())
        } else {
            Ok(String::new())
        }
    });
    assert_eq!(lid_read(&run, "dc").unwrap(), Some(Value::Dword(1)));
    assert_eq!(lid_read(&run, "ac").unwrap(), Some(Value::Dword(0)));
    assert!(lid_read(&run, "xx").is_err());
    lid_write(&run, "dc", &Value::Dword(0)).unwrap();
    lid_write(&run, "ac", &Value::Dword(2)).unwrap();
    assert!(lid_write(&run, "dc", &Value::Dword(9)).is_err());
    let calls = calls.borrow();
    assert!(calls.iter().any(|c| c
        == &[
            "/setdcvalueindex",
            "SCHEME_CURRENT",
            "SUB_BUTTONS",
            "LIDACTION",
            "0"
        ]));
    assert!(calls.iter().any(|c| c
        == &[
            "/setacvalueindex",
            "SCHEME_CURRENT",
            "SUB_BUTTONS",
            "LIDACTION",
            "2"
        ]));
    assert!(calls.iter().any(|c| c == &["/setactive", "SCHEME_CURRENT"]));
}

fn temp_history(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("rusty-v41-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    dir.join("history.json")
}

#[test]
fn lid_catalog_search_and_history_label() {
    let catalog = Catalog::embedded().unwrap();
    assert_eq!(catalog.settings.len(), 239);
    for q in ["close lid", "external monitor", "laptop awake"] {
        let results = search(&catalog, q);
        assert!(
            results
                .iter()
                .take(2)
                .any(|s| s.id.starts_with("power.lid_close")),
            "query {q} should surface lid settings first, got {:?}",
            results.iter().take(3).map(|s| &s.id).collect::<Vec<_>>()
        );
    }
    // Engine apply/undo with mock backend seeded like powercfg state.
    let mut backend = MockBackend::new();
    backend.seed(LID_KEY, "dc", Value::Dword(1)); // battery: Sleep
    backend.seed(LID_KEY, "ac", Value::Dword(0)); // plugged: Do nothing
    let mut engine = Engine::new(catalog, backend, temp_history("lid"), 26100).unwrap();
    let out = engine
        .apply_setting("power.lid_close_battery", "do_nothing", false)
        .unwrap();
    assert_eq!(out.description, "On battery: Sleep \u{2192} Do nothing");
    let batch = engine.history.batches.last().unwrap();
    assert_eq!(
        batch.changes[0].label.as_deref(),
        Some("On battery: Sleep \u{2192} Do nothing")
    );
    assert_eq!(batch.changes[0].before, Some(Value::Dword(1)));
    engine.undo_last().unwrap();
    let setting = engine
        .catalog
        .get("power.lid_close_battery")
        .unwrap()
        .clone();
    assert_eq!(engine.state_label(&setting), "Sleep");
}

#[test]
fn history_label_for_toggle_and_enum() {
    let catalog = Catalog::embedded().unwrap();
    let mut engine =
        Engine::new(catalog, MockBackend::new(), temp_history("labels"), 26100).unwrap();
    let out = engine
        .apply_setting("explorer.show_extensions", "on", false)
        .unwrap();
    assert!(out.description.contains(": "), "{}", out.description);
    assert!(
        out.description.ends_with("\u{2192} On"),
        "{}",
        out.description
    );
}

#[test]
fn audio_current_label_unplug_fallback() {
    let devices = vec![
        AudioDevice {
            id: "hp".into(),
            name: "Headphones".into(),
            is_default: false,
        },
        AudioDevice {
            id: "sp".into(),
            name: "Speakers".into(),
            is_default: true,
        },
    ];
    assert_eq!(current_label(Some("hp"), &devices), "Headphones");
    assert_eq!(current_label(None, &devices), "System default - Speakers");
    // Headset unplugged: persisted device gone -> honest fallback label.
    let only_speakers = vec![devices[1].clone()];
    assert_eq!(
        current_label(Some("hp"), &only_speakers),
        "Speakers (saved device unavailable)"
    );
}

#[test]
fn audio_device_path_round_trip() {
    let id = "{0.0.0.00000000}.{01234567-89ab-cdef-0123-456789abcdef}";
    let path = "\\\\?\\SWD#MMDEVAPI#{0.0.0.00000000}.{01234567-89ab-cdef-0123-456789abcdef}\
        #{e6327cad-dcec-4949-ae8a-991e976a79d2}";
    assert_eq!(pack(id), path);
    assert_eq!(pack(path), path);
    assert_eq!(unpack(path), id);
    assert_eq!(unpack(id), id);
    assert_eq!(unpack(""), "");
    let devices = vec![AudioDevice {
        id: id.into(),
        name: "Headphones".into(),
        is_default: false,
    }];
    assert_eq!(current_label(Some(unpack(path)), &devices), "Headphones");
}

#[test]
fn audio_history_finds_app_by_program_path() {
    let mut apps = mock_snapshot().apps;
    let discord = r"C:\Program Files\Discord\Discord.exe";
    assert_eq!(session_pid(&apps, discord), Ok(4100));
    assert_eq!(session_pid(&apps, &discord.to_uppercase()), Ok(4100));
    // The same file name in another folder is another app.
    apps[0].exe = r"D:\Tools\Discord.exe".into();
    assert_eq!(
        session_pid(&apps, discord).unwrap_err(),
        "Discord.exe is not playing audio; start it and undo again"
    );
    // Entries of older versions hold the process ID.
    assert!(session_pid(&apps, "4100")
        .unwrap_err()
        .contains("recorded by process number"));
    assert!(session_pid(&apps, "").is_err());
}

#[test]
fn audio_mock_and_search_keywords() {
    let snap = mock_snapshot();
    assert_eq!(snap.apps.len(), 3);
    let discord = snap.apps.iter().find(|a| a.app == "Discord").unwrap();
    assert_eq!(discord.current_label, "Headphones (USB Audio)");
    for q in [
        "send Discord to headphones",
        "volume mixer",
        "per-app audio",
        "headphones",
    ] {
        assert!(query_matches_audio(q), "{q}");
    }
    assert!(!query_matches_audio("dark mode"));
    assert!(!query_matches_audio(""));
}
