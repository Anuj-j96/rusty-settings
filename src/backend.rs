use crate::model::{Value, ValueKind};
use std::cell::RefCell;
use std::collections::HashMap;
use std::path::PathBuf;

/// A place settings are read from / written to. v1 ships the Windows HKCU
/// registry backend plus mock/file backends for Linux testing. Later:
/// services, scheduled tasks, elevated helper (see ARCHITECTURE.md).
pub trait Backend {
    /// Ok(None) = value is absent. That distinction is load-bearing for undo.
    fn read(&self, key: &str, value_name: &str) -> Result<Option<Value>, String>;
    /// Write `value`, creating the key if needed.
    fn write(
        &mut self,
        key: &str,
        value_name: &str,
        kind: ValueKind,
        value: &Value,
    ) -> Result<(), String>;
    /// Delete the value. Deleting an absent value is Ok.
    fn delete(&mut self, key: &str, value_name: &str) -> Result<(), String>;
    fn name(&self) -> &'static str;
    /// Drop remembered values: the next read asks the system.
    fn forget(&self) {}
}

fn map_key(key: &str, value_name: &str) -> String {
    format!("{}\u{1}{}", key.to_lowercase(), value_name.to_lowercase())
}

/// In-memory backend for tests.
#[derive(Default)]
pub struct MockBackend {
    pub values: HashMap<String, Value>,
    /// Test hook: fail writes to keys containing this substring.
    pub fail_write_containing: Option<String>,
}

impl MockBackend {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn seed(&mut self, key: &str, value_name: &str, value: Value) {
        self.values.insert(map_key(key, value_name), value);
    }
}

impl Backend for MockBackend {
    fn read(&self, key: &str, value_name: &str) -> Result<Option<Value>, String> {
        Ok(self.values.get(&map_key(key, value_name)).cloned())
    }
    fn write(
        &mut self,
        key: &str,
        value_name: &str,
        _kind: ValueKind,
        value: &Value,
    ) -> Result<(), String> {
        if let Some(f) = &self.fail_write_containing {
            if key.contains(f.as_str()) {
                return Err(format!("mock write failure for {key}"));
            }
        }
        self.values.insert(map_key(key, value_name), value.clone());
        Ok(())
    }
    fn delete(&mut self, key: &str, value_name: &str) -> Result<(), String> {
        self.values.remove(&map_key(key, value_name));
        Ok(())
    }
    fn name(&self) -> &'static str {
        "mock (in-memory)"
    }
}

/// JSON-file backend so the CLI fully works on Linux for testing/demo.
/// Clearly labelled mock - it never touches a real registry.
pub struct FileBackend {
    path: PathBuf,
    values: HashMap<String, Value>,
}

impl FileBackend {
    pub fn open(path: PathBuf) -> Result<Self, String> {
        let values = if path.exists() {
            let text = std::fs::read_to_string(&path)
                .map_err(|e| format!("read {}: {e}", path.display()))?;
            if text.trim().is_empty() {
                HashMap::new()
            } else {
                serde_json::from_str(&text).map_err(|e| format!("parse {}: {e}", path.display()))?
            }
        } else {
            HashMap::new()
        };
        Ok(Self { path, values })
    }
    fn save(&self) -> Result<(), String> {
        if let Some(parent) = self.path.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|e| format!("create {}: {e}", parent.display()))?;
        }
        let text = serde_json::to_string_pretty(&self.values).map_err(|e| e.to_string())?;
        std::fs::write(&self.path, text).map_err(|e| format!("write {}: {e}", self.path.display()))
    }
}

impl Backend for FileBackend {
    fn read(&self, key: &str, value_name: &str) -> Result<Option<Value>, String> {
        Ok(self.values.get(&map_key(key, value_name)).cloned())
    }
    fn write(
        &mut self,
        key: &str,
        value_name: &str,
        _kind: ValueKind,
        value: &Value,
    ) -> Result<(), String> {
        self.values.insert(map_key(key, value_name), value.clone());
        self.save()
    }
    fn delete(&mut self, key: &str, value_name: &str) -> Result<(), String> {
        self.values.remove(&map_key(key, value_name));
        self.save()
    }
    fn name(&self) -> &'static str {
        "mock (JSON file, non-Windows)"
    }
}

/// Real HKCU registry backend (Windows only, direct Win32 FFI, no crates).
/// Also dispatches the two non-registry catalog keys:
///   "powercfg:lid"  -> lid-close action of the power plan (issue #5)
///   "audio:app"     -> per-app persisted output, value_name = program path,
///                      Value::Text(device id, "" = system default)
#[cfg(windows)]
#[derive(Default)]
pub struct RegistryBackend {}

#[cfg(windows)]
fn audio_pid(exe: &str) -> Result<u32, String> {
    crate::audio::session_pid(&crate::audio::snapshot().apps, exe)
}

#[cfg(windows)]
impl Backend for RegistryBackend {
    fn read(&self, key: &str, value_name: &str) -> Result<Option<Value>, String> {
        if key == crate::power::LID_KEY {
            return crate::power_win::lid_read(value_name);
        }
        if key == "audio:app" {
            let pid = audio_pid(value_name)?;
            return Ok(Some(Value::Text(crate::audio::persisted_output(pid)?)));
        }
        if key == "force:process" {
            // value_name = stubborn id, Dword 1 = running, 0 = stopped.
            return Ok(Some(Value::Dword(
                crate::force::is_running(value_name) as u32
            )));
        }
        crate::win::reg_read(key, value_name)
    }
    fn write(
        &mut self,
        key: &str,
        value_name: &str,
        kind: ValueKind,
        value: &Value,
    ) -> Result<(), String> {
        if key == crate::power::LID_KEY {
            return crate::power_win::lid_write(value_name, value);
        }
        if key == "audio:app" {
            let pid = audio_pid(value_name)?;
            let Value::Text(device) = value else {
                return Err("audio:app value must be a device id string".to_string());
            };
            let target = if device.is_empty() {
                None
            } else {
                Some(device.as_str())
            };
            return crate::audio::set_app_output(pid, target);
        }
        if key == "force:process" {
            // Undo of a force-stop restarts it; redo stops it again.
            return match value {
                Value::Dword(0) => crate::force::force_stop(value_name).map(|_| ()),
                Value::Dword(_) => crate::force::start_again(value_name).map(|_| ()),
                _ => Err("force:process value must be a dword".to_string()),
            };
        }
        crate::win::reg_write(key, value_name, kind, value)
    }
    fn delete(&mut self, key: &str, value_name: &str) -> Result<(), String> {
        if key == crate::power::LID_KEY {
            // A power scheme always has a lid value; undo restores the
            // exact prior index instead of deleting. Never fake it.
            return Err(
                "lid-close action always has a value; undo restores the previous one".to_string(),
            );
        }
        if key == "audio:app" {
            return crate::audio::set_app_output(audio_pid(value_name)?, None);
        }
        if key == "force:process" {
            return crate::force::force_stop(value_name).map(|_| ());
        }
        crate::win::reg_delete(key, value_name)
    }
    fn name(&self) -> &'static str {
        "Windows registry (HKCU)"
    }
}

// ---------------------------------------------------------------------------
// Linux (GNOME gsettings/dconf) and macOS (defaults/plist) backends.
// Same Backend trait + snapshot/undo model as Windows: `key` is the
// gsettings schema / defaults domain, `value_name` is the key inside it.
// Booleans map to Dword 1/0, strings to Text, ints to Dword.
// The command runner is injectable so tests use a mock script - tests
// never touch the real desktop settings.
// ---------------------------------------------------------------------------

/// Remembers every read (errors too) until that value is written or
/// `forget` is called: setting_card reads state on every render, and each
/// gsettings/defaults read starts a process.
#[derive(Default)]
pub struct CachedBackend<B> {
    inner: B,
    /// (key, value name) -> read result. Both are case-sensitive here.
    reads: RefCell<HashMap<(String, String), ReadResult>>,
}

type ReadResult = Result<Option<Value>, String>;

impl<B> CachedBackend<B> {
    pub fn new(inner: B) -> Self {
        Self {
            inner,
            reads: RefCell::default(),
        }
    }
    fn drop_read(&self, key: &str, value_name: &str) {
        self.reads
            .borrow_mut()
            .remove(&(key.to_string(), value_name.to_string()));
    }
}

impl<B: Backend> Backend for CachedBackend<B> {
    fn read(&self, key: &str, value_name: &str) -> Result<Option<Value>, String> {
        let id = (key.to_string(), value_name.to_string());
        if let Some(result) = self.reads.borrow().get(&id) {
            return result.clone();
        }
        let result = self.inner.read(key, value_name);
        self.reads.borrow_mut().insert(id, result.clone());
        result
    }
    fn write(
        &mut self,
        key: &str,
        value_name: &str,
        kind: ValueKind,
        value: &Value,
    ) -> Result<(), String> {
        // Also after a failed write: the engine's read-back must be real.
        let result = self.inner.write(key, value_name, kind, value);
        self.drop_read(key, value_name);
        result
    }
    fn delete(&mut self, key: &str, value_name: &str) -> Result<(), String> {
        let result = self.inner.delete(key, value_name);
        self.drop_read(key, value_name);
        result
    }
    fn name(&self) -> &'static str {
        self.inner.name()
    }
    fn forget(&self) {
        self.reads.borrow_mut().clear();
    }
}

pub type CommandRunner = Box<dyn Fn(&[&str]) -> Result<String, String>>;

/// Command for a program that comes with the OS. On Windows, `program` is a
/// path under System32: a bare name is looked up in the app's own folder
/// first, so a curl.exe next to a portable copy would run instead. It also
/// starts without a console window.
pub fn system_command(program: &str) -> std::process::Command {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        let mut cmd = std::process::Command::new(crate::win::system_dir().join(program));
        cmd.creation_flags(CREATE_NO_WINDOW);
        cmd
    }
    #[cfg(not(windows))]
    std::process::Command::new(program)
}

pub fn system_runner(program: &'static str) -> CommandRunner {
    Box::new(move |args: &[&str]| {
        let out = system_command(program)
            .args(args)
            .output()
            .map_err(|e| format!("run {program}: {e}"))?;
        if out.status.success() {
            Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
        } else {
            Err(format!(
                "{program} {} failed: {}",
                args.join(" "),
                String::from_utf8_lossy(&out.stderr).trim()
            ))
        }
    })
}

/// Parse `gsettings get` output: true/false, 'quoted', uint32 N, int, double.
pub fn parse_gsettings(raw: &str) -> Option<Value> {
    let s = raw.trim();
    match s {
        "true" => return Some(Value::Dword(1)),
        "false" => return Some(Value::Dword(0)),
        _ => {}
    }
    if let Some(rest) = s
        .strip_prefix("uint32 ")
        .or_else(|| s.strip_prefix("int32 "))
    {
        return rest.trim().parse::<u32>().ok().map(Value::Dword);
    }
    if s.len() >= 2 && s.starts_with('\'') && s.ends_with('\'') {
        return Some(Value::Text(s[1..s.len() - 1].replace("\\'", "'")));
    }
    if let Ok(n) = s.parse::<i64>() {
        return Some(Value::Dword(n as u32));
    }
    if s.is_empty() {
        None
    } else {
        Some(Value::Text(s.to_string()))
    }
}

/// Format a value for `gsettings set`. Bool keys are catalogued as Dword
/// 1/0 with value_kind string? No: catalog marks bool targets kind=dword
/// and we detect via the current value type in `write` (see below).
pub fn format_gsettings(value: &Value, as_bool: bool) -> String {
    match value {
        Value::Dword(n) if as_bool => {
            if *n != 0 {
                "true".into()
            } else {
                "false".into()
            }
        }
        Value::Dword(n) => n.to_string(),
        Value::Text(s) => format!("'{}'", s.replace('\'', "\\'")),
    }
}

pub struct GsettingsBackend {
    run: CommandRunner,
}
impl Default for GsettingsBackend {
    fn default() -> Self {
        Self {
            run: system_runner("gsettings"),
        }
    }
}
impl GsettingsBackend {
    pub fn with_runner(run: CommandRunner) -> Self {
        Self { run }
    }
}
impl Backend for GsettingsBackend {
    fn read(&self, key: &str, value_name: &str) -> Result<Option<Value>, String> {
        // gsettings always returns the effective value (user or default),
        // so snapshots hold the real prior value; undo writes it back.
        let raw = (self.run)(&["get", key, value_name])?;
        Ok(parse_gsettings(&raw))
    }
    fn write(
        &mut self,
        key: &str,
        value_name: &str,
        _kind: ValueKind,
        value: &Value,
    ) -> Result<(), String> {
        // Detect boolean keys from their current raw value so Dword 1/0
        // is written as true/false (gsettings rejects 1 for bool keys).
        let as_bool = matches!(
            (self.run)(&["get", key, value_name]).as_deref(),
            Ok("true") | Ok("false")
        );
        let formatted = format_gsettings(value, as_bool);
        (self.run)(&["set", key, value_name, &formatted])?;
        Ok(())
    }
    fn delete(&mut self, key: &str, value_name: &str) -> Result<(), String> {
        (self.run)(&["reset", key, value_name])?;
        Ok(())
    }
    fn name(&self) -> &'static str {
        "Linux gsettings (GNOME/dconf)"
    }
}

/// Parse `defaults read <domain> <key>` output: 1/0, true/false, string.
pub fn parse_defaults(raw: &str) -> Option<Value> {
    let s = raw.trim();
    match s {
        "true" | "YES" => return Some(Value::Dword(1)),
        "false" | "NO" => return Some(Value::Dword(0)),
        "" => return None,
        _ => {}
    }
    if let Ok(n) = s.parse::<i64>() {
        return Some(Value::Dword(n as u32));
    }
    Some(Value::Text(s.trim_matches('"').to_string()))
}

pub struct DefaultsBackend {
    run: CommandRunner,
}
impl Default for DefaultsBackend {
    fn default() -> Self {
        Self {
            run: system_runner("defaults"),
        }
    }
}
impl DefaultsBackend {
    pub fn with_runner(run: CommandRunner) -> Self {
        Self { run }
    }
}
impl Backend for DefaultsBackend {
    fn read(&self, key: &str, value_name: &str) -> Result<Option<Value>, String> {
        // Absent key: `defaults read` exits non-zero -> Ok(None), which
        // keeps absent-value-aware undo exact on macOS.
        match (self.run)(&["read", key, value_name]) {
            Ok(raw) => Ok(parse_defaults(&raw)),
            Err(_) => Ok(None),
        }
    }
    fn write(
        &mut self,
        key: &str,
        value_name: &str,
        _kind: ValueKind,
        value: &Value,
    ) -> Result<(), String> {
        // Bool keys catalogued as Dword 1/0: -bool accepts TRUE/FALSE and
        // reads back 1/0. Int keys also accept -int; catalog uses Text
        // for strings and Dword only for bool/int, disambiguated by the
        // "-bool:" / "-int:" prefix convention in value_name is avoided:
        // we write Dword as -int except known bool domains handled by
        // catalog using on/off Dword with default_when_absent - macOS
        // treats -int 1 and -bool true interchangeably for most apps.
        match value {
            Value::Dword(n) => {
                (self.run)(&["write", key, value_name, "-int", &n.to_string()])?;
            }
            Value::Text(s) => {
                (self.run)(&["write", key, value_name, "-string", s])?;
            }
        }
        Ok(())
    }
    fn delete(&mut self, key: &str, value_name: &str) -> Result<(), String> {
        let _ = (self.run)(&["delete", key, value_name]);
        Ok(())
    }
    fn name(&self) -> &'static str {
        "macOS defaults (plist)"
    }
}
