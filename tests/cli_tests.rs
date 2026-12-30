//! Outside Windows the command-line tool is a mock. It must not touch the
//! history of the app.
#![cfg(not(windows))]
use std::process::Command;

#[test]
fn mock_cli_leaves_the_app_history_alone() {
    let data = std::env::temp_dir().join(format!("rs-cli-{}", std::process::id()));
    let app_history = data.join("rusty-settings").join("history.json");
    std::fs::create_dir_all(app_history.parent().unwrap()).unwrap();
    let before = r#"{"batches":[{"id":1,"timestamp_unix":1,"description":"app","changes":[]}]}"#;
    std::fs::write(&app_history, before).unwrap();

    for args in [&["set", "explorer.show_extensions", "on"][..], &["undo"]] {
        let out = Command::new(env!("CARGO_BIN_EXE_rusty-settings-cli"))
            .env("XDG_DATA_HOME", &data)
            .args(args)
            .output()
            .unwrap();
        assert!(out.status.success(), "{out:?}");
    }
    assert_eq!(std::fs::read_to_string(&app_history).unwrap(), before);
    std::fs::remove_dir_all(&data).unwrap();
}
