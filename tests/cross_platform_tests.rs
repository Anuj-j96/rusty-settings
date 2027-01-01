//! Linux/macOS backend + catalog tests. Mock command runner only -
//! never touches real gsettings/defaults.
use rusty_settings::backend::{
    format_gsettings, parse_defaults, parse_gsettings, Backend, CachedBackend, DefaultsBackend,
    GsettingsBackend,
};
use rusty_settings::catalog::Catalog;
use rusty_settings::engine::Engine;
use rusty_settings::model::{State, Value, ValueKind};
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

#[test]
fn linux_catalog_loads_60() {
    let c = Catalog::parse(rusty_settings::catalog::LINUX_CATALOG).unwrap();
    assert_eq!(c.settings.len(), 60);
    assert_eq!(c.presets.len(), 2);
}

#[test]
fn macos_catalog_loads_41() {
    let c = Catalog::parse(rusty_settings::catalog::MACOS_CATALOG).unwrap();
    assert_eq!(c.settings.len(), 41);
    assert_eq!(c.presets.len(), 2);
}

#[test]
fn windows_catalog_237_with_lid() {
    let c = Catalog::embedded().unwrap();
    assert_eq!(c.settings.len(), 237);
}

#[test]
fn gsettings_parse_format() {
    assert_eq!(parse_gsettings("true"), Some(Value::Dword(1)));
    assert_eq!(parse_gsettings("false"), Some(Value::Dword(0)));
    assert_eq!(
        parse_gsettings("'prefer-dark'"),
        Some(Value::Text("prefer-dark".into()))
    );
    assert_eq!(parse_gsettings("uint32 300"), Some(Value::Dword(300)));
    assert_eq!(parse_gsettings("48"), Some(Value::Dword(48)));
    assert_eq!(format_gsettings(&Value::Dword(1), true), "true");
    assert_eq!(format_gsettings(&Value::Dword(0), true), "false");
    assert_eq!(format_gsettings(&Value::Dword(48), false), "48");
    assert_eq!(
        format_gsettings(&Value::Text("prefer-dark".into()), false),
        "'prefer-dark'"
    );
}

#[test]
fn defaults_parse() {
    assert_eq!(parse_defaults("1"), Some(Value::Dword(1)));
    assert_eq!(parse_defaults("0"), Some(Value::Dword(0)));
    assert_eq!(parse_defaults("Dark"), Some(Value::Text("Dark".into())));
    assert_eq!(parse_defaults(""), None);
}

#[test]
fn gsettings_backend_mock_roundtrip() {
    let store: Rc<RefCell<HashMap<String, String>>> = Rc::new(RefCell::new(
        [(
            "org.gnome.desktop.interface enable-animations".to_string(),
            "true".to_string(),
        )]
        .into_iter()
        .collect(),
    ));
    let s2 = store.clone();
    let mut be = GsettingsBackend::with_runner(Box::new(move |args: &[&str]| {
        let key = format!("{} {}", args[1], args[2]);
        match args[0] {
            "get" => s2
                .borrow()
                .get(&key)
                .cloned()
                .ok_or_else(|| "no such key".to_string()),
            "set" => {
                s2.borrow_mut().insert(key, args[3].to_string());
                Ok(String::new())
            }
            "reset" => {
                s2.borrow_mut().remove(&key);
                Ok(String::new())
            }
            _ => Err("bad cmd".into()),
        }
    }));
    let k = "org.gnome.desktop.interface";
    assert_eq!(
        be.read(k, "enable-animations").unwrap(),
        Some(Value::Dword(1))
    );
    // Bool key: Dword 0 must be written as "false", not "0".
    be.write(k, "enable-animations", ValueKind::Dword, &Value::Dword(0))
        .unwrap();
    assert_eq!(
        store
            .borrow()
            .get("org.gnome.desktop.interface enable-animations")
            .unwrap(),
        "false"
    );
    assert_eq!(
        be.read(k, "enable-animations").unwrap(),
        Some(Value::Dword(0))
    );
    be.delete(k, "enable-animations").unwrap();
    assert!(be.read(k, "enable-animations").is_err());
}

#[test]
fn defaults_backend_mock_absent_and_roundtrip() {
    let store: Rc<RefCell<HashMap<String, String>>> = Rc::default();
    let s2 = store.clone();
    let mut be = DefaultsBackend::with_runner(Box::new(move |args: &[&str]| {
        let key = format!("{} {}", args[1], args[2]);
        match args[0] {
            "read" => s2
                .borrow()
                .get(&key)
                .cloned()
                .ok_or_else(|| "does not exist".to_string()),
            "write" => {
                s2.borrow_mut().insert(key, args[4].to_string());
                Ok(String::new())
            }
            "delete" => {
                s2.borrow_mut().remove(&key);
                Ok(String::new())
            }
            _ => Err("bad cmd".into()),
        }
    }));
    // Absent -> Ok(None): absent-value-aware undo stays exact.
    assert_eq!(
        be.read("NSGlobalDomain", "AppleInterfaceStyle").unwrap(),
        None
    );
    be.write(
        "NSGlobalDomain",
        "AppleInterfaceStyle",
        ValueKind::String,
        &Value::Text("Dark".into()),
    )
    .unwrap();
    assert_eq!(
        be.read("NSGlobalDomain", "AppleInterfaceStyle").unwrap(),
        Some(Value::Text("Dark".into()))
    );
    be.delete("NSGlobalDomain", "AppleInterfaceStyle").unwrap();
    assert_eq!(
        be.read("NSGlobalDomain", "AppleInterfaceStyle").unwrap(),
        None
    );
}

const INTERFACE: &str = "org.gnome.desktop.interface";
const ANIMATIONS: &str = "org.gnome.desktop.interface enable-animations";

/// Fake GNOME desktop that logs every gsettings call.
#[derive(Default)]
struct FakeDesktop {
    values: RefCell<HashMap<String, String>>,
    calls: RefCell<Vec<String>>,
    /// Test hook: `set` changes nothing and returns this.
    set_result: RefCell<Option<Result<String, String>>>,
}

impl FakeDesktop {
    fn put(&self, key: &str, raw: &str) {
        self.values.borrow_mut().insert(key.into(), raw.into());
    }
    fn count(&self, call: &str) -> usize {
        self.calls.borrow().iter().filter(|c| *c == call).count()
    }
}

fn cached_engine(name: &str) -> (Rc<FakeDesktop>, Engine<CachedBackend<GsettingsBackend>>) {
    let desktop = Rc::new(FakeDesktop::default());
    desktop.put(ANIMATIONS, "true");
    desktop.put("org.gnome.desktop.interface color-scheme", "'default'");
    let d2 = desktop.clone();
    let backend = GsettingsBackend::with_runner(Box::new(move |args: &[&str]| {
        d2.calls.borrow_mut().push(args[..3].join(" "));
        let key = format!("{} {}", args[1], args[2]);
        match args[0] {
            "get" => d2
                .values
                .borrow()
                .get(&key)
                .cloned()
                .ok_or_else(|| "no such key".to_string()),
            "set" => {
                if let Some(result) = d2.set_result.borrow().clone() {
                    return result;
                }
                d2.put(&key, args[3]);
                Ok(String::new())
            }
            _ => Err("bad cmd".into()),
        }
    }));
    let dir = std::env::temp_dir().join(format!(
        "rusty-settings-test-{}-{}",
        name,
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    let engine = Engine::new(
        Catalog::parse(rusty_settings::catalog::LINUX_CATALOG).unwrap(),
        CachedBackend::new(backend),
        dir.join("history.json"),
        rusty_settings::DEFAULT_MOCK_BUILD,
    )
    .unwrap();
    (desktop, engine)
}

fn state(engine: &Engine<CachedBackend<GsettingsBackend>>, id: &str) -> State {
    engine.state(engine.catalog.get(id).unwrap()).unwrap()
}

#[test]
fn repeated_state_starts_one_process_per_value() {
    let (desktop, engine) = cached_engine("cached-reads");
    for _ in 0..5 {
        assert_eq!(state(&engine, "linux.animations"), State::On);
        // Three options, all on the same value.
        assert_eq!(
            state(&engine, "linux.color_scheme"),
            State::Enum("default".into())
        );
        // A read that fails is remembered too.
        assert!(engine.backend.read(INTERFACE, "missing").is_err());
    }
    assert_eq!(desktop.calls.borrow().len(), 3);
}

#[test]
fn change_made_elsewhere_shows_after_forget() {
    let (desktop, engine) = cached_engine("cached-forget");
    assert_eq!(state(&engine, "linux.animations"), State::On);
    desktop.put(ANIMATIONS, "false");
    assert_eq!(state(&engine, "linux.animations"), State::On);
    engine.backend.forget();
    assert_eq!(state(&engine, "linux.animations"), State::Off);
}

#[test]
fn read_back_after_write_is_real() {
    let (desktop, mut engine) = cached_engine("cached-verify");
    assert_eq!(state(&engine, "linux.animations"), State::On);
    // gsettings reports success, but the value stays the same.
    *desktop.set_result.borrow_mut() = Some(Ok(String::new()));
    let err = engine
        .apply_setting("linux.animations", "off", false)
        .err()
        .unwrap();
    assert!(err.contains("verify failed"), "{err}");
    assert!(engine.history.batches.is_empty());
    assert_eq!(state(&engine, "linux.animations"), State::On);
}

#[test]
fn failed_write_drops_the_remembered_value() {
    let (desktop, mut engine) = cached_engine("cached-failed-write");
    *desktop.set_result.borrow_mut() = Some(Err("denied".into()));
    let read = format!("get {ANIMATIONS}");
    engine.backend.read(INTERFACE, "enable-animations").unwrap();
    assert!(engine
        .backend
        .write(
            INTERFACE,
            "enable-animations",
            ValueKind::Dword,
            &Value::Dword(0)
        )
        .is_err());
    // write itself also reads the raw value once.
    assert_eq!(desktop.count(&read), 2);
    engine.backend.read(INTERFACE, "enable-animations").unwrap();
    assert_eq!(desktop.count(&read), 3);
}

#[test]
fn undo_saves_the_current_value_not_a_remembered_one() {
    let (desktop, mut engine) = cached_engine("cached-undo");
    assert_eq!(state(&engine, "linux.animations"), State::On);
    desktop.put(ANIMATIONS, "false");
    engine
        .apply_setting("linux.animations", "on", false)
        .unwrap();
    let change = &engine.history.batches[0].changes[0];
    assert_eq!(change.before, Some(Value::Dword(0)));
    let label = change.label.as_deref().unwrap();
    assert!(label.ends_with("Off \u{2192} On"), "{label}");
    assert_eq!(state(&engine, "linux.animations"), State::On);
    engine.undo_last().unwrap();
    assert_eq!(desktop.values.borrow()[ANIMATIONS], "false");
    assert_eq!(state(&engine, "linux.animations"), State::Off);
}

#[test]
fn open_uri_wrapper_must_not_recurse() {
    // v4.0.0 hang: cross-platform open_uri wrapper called itself on
    // Windows (infinite recursion -> Not responding) instead of
    // cx.open_url. Guard the exact regression.
    let src = std::fs::read_to_string("src/bin/rusty-settings-v4.rs").unwrap();
    assert!(
        src.contains("cx.open_url(uri)"),
        "open_uri must delegate to cx.open_url"
    );
    assert!(
        !src.contains("\n    open_uri(cx, uri);\n}"),
        "open_uri wrapper must not call itself"
    );
}
