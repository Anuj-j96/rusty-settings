//! Linux/macOS backend + catalog tests. Mock command runner only —
//! never touches real gsettings/defaults.
use rusty_settings::backend::{
    format_gsettings, parse_defaults, parse_gsettings, Backend, DefaultsBackend, GsettingsBackend,
};
use rusty_settings::catalog::Catalog;
use rusty_settings::model::{Value, ValueKind};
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
fn macos_catalog_loads_45() {
    let c = Catalog::parse(rusty_settings::catalog::MACOS_CATALOG).unwrap();
    assert_eq!(c.settings.len(), 45);
    assert_eq!(c.presets.len(), 2);
}

#[test]
fn windows_catalog_265_with_lid() {
    let c = Catalog::embedded().unwrap();
    assert_eq!(c.settings.len(), 265);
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
