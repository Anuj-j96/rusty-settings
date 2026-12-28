//! What happens to history and undo when something goes wrong: a damaged
//! file, a failed save, a failed write, a crash, or two open programs.
use rusty_settings::backend::{Backend, MockBackend};
use rusty_settings::catalog::Catalog;
use rusty_settings::engine::Engine;
use rusty_settings::history::{Batch, History};
use rusty_settings::model::{Value, ValueKind};
use std::path::{Path, PathBuf};

const ADVANCED: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced";
const MOUSE: &str = r"Control Panel\Mouse";

fn temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("rusty-undo-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn engine_at<B: Backend>(path: &Path, backend: B) -> Engine<B> {
    Engine::new(Catalog::embedded().unwrap(), backend, path.into(), 26100).unwrap()
}

fn engine(name: &str) -> Engine<MockBackend> {
    engine_at(&temp_dir(name).join("history.json"), MockBackend::new())
}

fn text(s: &str) -> Value {
    Value::Text(s.into())
}

/// A mock with the type check of the real registry backend, and faults that
/// can be switched on.
#[derive(Default)]
struct FaultyBackend {
    inner: MockBackend,
    writes: usize,
    fail_reads_after_write: bool,
    /// The n-th write stores its value and then reports an error.
    fail_after_write: Option<usize>,
    crash_at_write: Option<usize>,
}

impl Backend for FaultyBackend {
    fn read(&self, key: &str, name: &str) -> Result<Option<Value>, String> {
        if self.fail_reads_after_write && self.writes == 1 {
            return Err("simulated read failure".into());
        }
        self.inner.read(key, name)
    }
    fn write(&mut self, key: &str, name: &str, kind: ValueKind, v: &Value) -> Result<(), String> {
        if !kind.matches(v) {
            return Err(format!("value {v} does not match kind {kind:?}"));
        }
        self.writes += 1;
        if self.crash_at_write == Some(self.writes) {
            panic!("simulated crash");
        }
        self.inner.write(key, name, kind, v)?;
        if self.fail_after_write == Some(self.writes) {
            return Err("simulated half-done write".into());
        }
        Ok(())
    }
    fn delete(&mut self, key: &str, name: &str) -> Result<(), String> {
        self.writes += 1;
        self.inner.delete(key, name)
    }
    fn name(&self) -> &'static str {
        "faulty mock"
    }
}

#[test]
fn damaged_history_is_set_aside_and_reported() {
    for (name, bytes) in [
        ("zeros", vec![0u8; 512]),
        ("truncated", br#"{"batches":[{"id":1,"#.to_vec()),
        ("not-utf8", vec![0xff, 0xfe, 0x00, 0x41]),
    ] {
        let dir = temp_dir(name);
        let path = dir.join("history.json");
        std::fs::write(&path, &bytes).unwrap();
        let mut e = engine_at(&path, MockBackend::new());
        assert!(e.notice.is_some(), "{name}: the user is not told");
        let kept = std::fs::read_dir(&dir)
            .unwrap()
            .flatten()
            .find(|f| f.file_name().to_string_lossy().contains("damaged"))
            .expect("the damaged file is kept");
        assert_eq!(std::fs::read(kept.path()).unwrap(), bytes);
        e.apply_setting("explorer.show_extensions", "on", false)
            .unwrap();
        e.undo_last().unwrap();
    }
}

#[test]
fn nothing_changes_when_history_cannot_be_saved() {
    let dir = temp_dir("unwritable");
    std::fs::write(dir.join("file"), "not a folder").unwrap();
    let mut e = engine_at(&dir.join("file").join("history.json"), MockBackend::new());
    assert!(e
        .apply_setting("explorer.show_extensions", "on", false)
        .is_err());
    assert!(e.backend.values.is_empty());
}

#[test]
fn failed_read_back_is_rolled_back() {
    let backend = FaultyBackend {
        fail_reads_after_write: true,
        ..Default::default()
    };
    let mut e = engine_at(&temp_dir("read-back").join("history.json"), backend);
    assert!(e
        .apply_setting("explorer.show_extensions", "on", false)
        .is_err());
    assert!(e.backend.inner.values.is_empty());
    assert!(e.history.batches.is_empty());
}

#[test]
fn half_done_write_is_rolled_back() {
    let backend = FaultyBackend {
        fail_after_write: Some(1),
        ..Default::default()
    };
    let mut e = engine_at(&temp_dir("half-done").join("history.json"), backend);
    assert!(e
        .apply_setting("explorer.show_extensions", "on", false)
        .is_err());
    assert!(e.backend.inner.values.is_empty());
}

#[test]
fn crash_in_the_middle_can_be_undone_after_restart() {
    let path = temp_dir("crash").join("history.json");
    let backend = FaultyBackend {
        crash_at_write: Some(4),
        ..Default::default()
    };
    let mut e = engine_at(&path, backend);
    let crash = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let _ = e.apply_preset("privacy-basic", false);
    }));
    assert!(crash.is_err());
    assert_eq!(e.backend.inner.values.len(), 3);
    let mut restarted = engine_at(&path, std::mem::take(&mut e.backend.inner));
    restarted.undo_last().unwrap();
    assert!(restarted.backend.values.is_empty());
}

#[test]
fn undo_restores_a_value_of_another_type() {
    let mut backend = FaultyBackend::default();
    // The catalog expects a string here.
    backend
        .inner
        .seed(MOUSE, "MouseSensitivity", Value::Dword(10));
    let mut e = engine_at(&temp_dir("type").join("history.json"), backend);
    e.apply_setting("input.mouse_sensitivity", "fast", false)
        .unwrap();
    e.undo_last().unwrap();
    assert_eq!(
        e.backend.read(MOUSE, "MouseSensitivity").unwrap(),
        Some(Value::Dword(10))
    );
}

#[test]
fn failed_undo_still_restores_the_other_values() {
    let mut e = engine("other-values");
    e.backend.seed(ADVANCED, "HideFileExt", Value::Dword(1));
    e.backend.seed(MOUSE, "MouseSensitivity", text("10"));
    let actions = [
        ("explorer.show_extensions".to_string(), "on".to_string()),
        ("input.mouse_sensitivity".to_string(), "fast".to_string()),
    ];
    e.apply_actions(&actions, "two settings").unwrap();
    e.backend.fail_write_containing = Some("Mouse".into());
    assert!(e.undo_last().is_err());
    assert_eq!(
        e.backend.read(ADVANCED, "HideFileExt").unwrap(),
        Some(Value::Dword(1))
    );
}

#[test]
fn undo_last_goes_past_a_change_that_cannot_be_undone() {
    let mut e = engine("stuck");
    e.backend.seed(MOUSE, "MouseSensitivity", text("10"));
    e.apply_setting("explorer.show_extensions", "on", false)
        .unwrap();
    let mouse = e
        .apply_setting("input.mouse_sensitivity", "fast", false)
        .unwrap();
    e.backend.fail_write_containing = Some("Mouse".into());
    assert!(e.undo_last().is_err(), "the user sees the failure first");
    e.undo_last().unwrap();
    assert_eq!(e.backend.read(ADVANCED, "HideFileExt").unwrap(), None);
    let left = e.undo_last().err().unwrap();
    assert!(left.contains("could not be undone"), "{left}");
    // The history row can retry it.
    e.backend.fail_write_containing = None;
    e.undo_batch(mouse.batch_id).unwrap();
    assert_eq!(e.undo_last().err().unwrap(), "nothing to undo");
}

#[test]
fn older_change_of_the_same_value_waits_for_the_newer_one() {
    let mut e = engine("order");
    e.backend.seed(MOUSE, "MouseSensitivity", text("10"));
    let first = e
        .apply_setting("input.mouse_sensitivity", "slow", false)
        .unwrap();
    let second = e
        .apply_setting("input.mouse_sensitivity", "fastest", false)
        .unwrap();
    let refused = e.undo_batch(first.batch_id).err().unwrap();
    assert!(refused.contains("undo that first"), "{refused}");
    e.undo_batch(second.batch_id).unwrap();
    e.undo_batch(first.batch_id).unwrap();
    assert_eq!(
        e.backend.read(MOUSE, "MouseSensitivity").unwrap(),
        Some(text("10"))
    );
}

#[test]
fn two_open_programs_keep_each_others_history() {
    let path = temp_dir("two").join("history.json");
    let mut app = engine_at(&path, MockBackend::new());
    let mut cli = engine_at(&path, MockBackend::new());
    cli.apply_setting("explorer.show_hidden", "on", false)
        .unwrap();
    app.apply_setting("explorer.show_extensions", "on", false)
        .unwrap();
    let ids = |path: &Path| -> Vec<u64> {
        let saved = History::load(path).unwrap();
        saved.batches.iter().map(|b| b.id).collect()
    };
    assert_eq!(ids(&path), [1, 2]);
    // Per-app audio adds its own batch. `cli` has not seen batch 2 yet.
    let audio = Batch {
        id: 0,
        timestamp_unix: 0,
        description: "Discord: Speakers -> Headphones".into(),
        changes: Vec::new(),
        restart: Vec::new(),
        undone: false,
    };
    assert_eq!(cli.record(audio), Ok(3));
    assert_eq!(ids(&path), [1, 2, 3]);
}

#[test]
fn a_change_is_refused_while_another_program_changes_something() {
    let path = temp_dir("lock").join("history.json");
    let mut e = engine_at(&path, MockBackend::new());
    let held = History::lock(&path).unwrap();
    assert!(e
        .apply_setting("explorer.show_extensions", "on", false)
        .is_err());
    assert!(e.backend.values.is_empty());
    drop(held);
    e.apply_setting("explorer.show_extensions", "on", false)
        .unwrap();
}
