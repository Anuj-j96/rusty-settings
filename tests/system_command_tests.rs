//! Windows tools must run from System32, not from a folder that is searched.
#![cfg(windows)]
use rusty_settings::backend::system_command;

#[test]
fn windows_tools_start_from_system32() {
    for (program, args) in [
        ("curl.exe", &["--version"][..]),
        ("netsh", &["/?"]),
        ("powercfg", &["/?"]),
        (
            r"WindowsPowerShell\v1.0\powershell.exe",
            &["-NoProfile", "-Command", "exit"],
        ),
    ] {
        let mut cmd = system_command(program);
        let path = std::path::PathBuf::from(cmd.get_program());
        assert!(path.starts_with(rusty_settings::win::system_dir()));
        assert!(path.is_absolute(), "{path:?}");
        cmd.args(args).output().expect(program);
    }
}
