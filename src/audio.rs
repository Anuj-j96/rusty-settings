//! Per-app audio output (issue #7): model + platform dispatch.
//!
//! Windows implementation lives in `audio_win` (Core Audio COM:
//! IMMDeviceEnumerator for render endpoints, IAudioSessionManager2 /
//! IAudioSessionControl2 for running app sessions, and the undocumented
//! IAudioPolicyConfigFactory for per-app persisted endpoints - the same
//! interface Windows' own volume mixer uses). If that factory is
//! unavailable we still show devices + sessions + current routing and
//! we never fake a successful change.
//!
//! Current routing is shown FIRST (the unplug-headset test): each app
//! row displays where it plays now before any change control.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AudioDevice {
    /// Endpoint id string (persisted-endpoint key on Windows).
    pub id: String,
    pub name: String,
    pub is_default: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppSession {
    pub pid: u32,
    /// Friendly app name (process basename without .exe, or session name).
    pub app: String,
    /// Full path of the program, empty if Windows does not tell.
    pub exe: String,
    /// Device id this app is persisted to; None = system default.
    pub routed_device_id: Option<String>,
    /// Human label of where it plays NOW (resolved, never blank).
    pub current_label: String,
}

#[derive(Debug, Clone, Default)]
pub struct AudioSnapshot {
    pub devices: Vec<AudioDevice>,
    pub apps: Vec<AppSession>,
    /// True when per-app write (policy factory) is available.
    pub can_route: bool,
    /// Honest note when routing is read-only / unsupported.
    pub note: Option<String>,
}

impl AudioSnapshot {
    pub fn default_device(&self) -> Option<&AudioDevice> {
        self.devices.iter().find(|d| d.is_default)
    }
    pub fn device_name(&self, id: &str) -> Option<&str> {
        self.devices
            .iter()
            .find(|d| d.id == id)
            .map(|d| d.name.as_str())
    }
}

const PATH_PREFIX: &str = r"\\?\SWD#MMDEVAPI#";
const PATH_SUFFIX: &str = "#{e6327cad-dcec-4949-ae8a-991e976a79d2}";

/// Endpoint id -> device path, the form the policy factory stores.
pub fn pack(id: &str) -> String {
    format!("{PATH_PREFIX}{}{PATH_SUFFIX}", unpack(id))
}

/// Device path -> endpoint id; an id without the wrapping stays as is.
pub fn unpack(path: &str) -> &str {
    let id = path.strip_prefix(PATH_PREFIX).unwrap_or(path);
    id.strip_suffix(PATH_SUFFIX).unwrap_or(id)
}

/// File name of a Windows path.
pub fn file_name(path: &str) -> &str {
    path.rsplit(['\\', '/']).next().unwrap_or(path)
}

/// Find the running app a history entry belongs to by the path of its
/// program: many apps share a file name such as launcher.exe. Windows
/// stores the output per program, so any process of it will do.
pub fn session_pid(apps: &[AppSession], exe: &str) -> Result<u32, String> {
    if exe.is_empty() {
        return Err("this entry has no app name and cannot be undone safely".to_string());
    }
    if exe.parse::<u32>().is_ok() {
        return Err(format!(
            "this entry was recorded by process number ({exe}) and cannot be undone safely"
        ));
    }
    apps.iter()
        .find(|a| a.exe.eq_ignore_ascii_case(exe))
        .map(|a| a.pid)
        .ok_or_else(|| {
            format!(
                "{} is not playing audio; start it and undo again",
                file_name(exe)
            )
        })
}

/// Resolve the "plays now" label: persisted device if it still exists,
/// else the system default (e.g. headset unplugged -> falls back).
pub fn current_label(routed_device_id: Option<&str>, devices: &[AudioDevice]) -> String {
    if let Some(id) = routed_device_id {
        if let Some(d) = devices.iter().find(|d| d.id == id) {
            return d.name.clone();
        }
        // Persisted device is gone (unplugged): Windows falls back to
        // the default endpoint - say exactly that.
        if let Some(d) = devices.iter().find(|d| d.is_default) {
            return format!("{} (saved device unavailable)", d.name);
        }
    }
    match devices.iter().find(|d| d.is_default) {
        Some(d) => format!("System default - {}", d.name),
        None => "System default".to_string(),
    }
}

/// Search keywords that should surface the per-app audio page.
pub const AUDIO_KEYWORDS: &[&str] = &[
    "send discord to headphones",
    "per-app audio",
    "per app audio",
    "volume mixer",
    "headphones",
    "app output",
    "audio output",
    "discord headphones",
];

pub fn query_matches_audio(query: &str) -> bool {
    let q = query.trim().to_lowercase();
    if q.is_empty() {
        return false;
    }
    AUDIO_KEYWORDS
        .iter()
        .any(|k| q.contains(k) || k.contains(&q))
        || (q.contains("discord") && (q.contains("headphone") || q.contains("audio")))
        || (q.contains("app") && q.contains("audio"))
}

/// Mock snapshot for Linux screenshot/dev (RS_V4_AUDIO_MOCK=1) and
/// tests. Clearly labelled in the UI when used.
pub fn mock_snapshot() -> AudioSnapshot {
    let devices = vec![
        AudioDevice {
            id: "mock-headphones".into(),
            name: "Headphones (USB Audio)".into(),
            is_default: false,
        },
        AudioDevice {
            id: "mock-speakers".into(),
            name: "Speakers (Realtek Audio)".into(),
            is_default: true,
        },
    ];
    let apps = vec![
        ("Discord", 4100, Some("mock-headphones")),
        ("Spotify", 5200, None),
        ("Chrome", 6100, Some("mock-speakers")),
    ]
    .into_iter()
    .map(|(app, pid, routed)| AppSession {
        pid,
        app: app.into(),
        exe: format!(r"C:\Program Files\{app}\{app}.exe"),
        routed_device_id: routed.map(|s| s.to_string()),
        current_label: current_label(routed, &devices),
    })
    .collect();
    AudioSnapshot {
        devices,
        apps,
        can_route: true,
        note: Some("Preview with sample data - real app sessions appear on Windows.".into()),
    }
}

/// Read devices + sessions + current routing. Never panics; errors
/// become an honest note with whatever could be read.
pub fn snapshot() -> AudioSnapshot {
    #[cfg(windows)]
    {
        crate::audio_win::snapshot()
    }
    #[cfg(not(windows))]
    {
        AudioSnapshot {
            note: Some(
                "Per-app audio routing is a Windows feature. On this OS use your system sound settings."
                    .into(),
            ),
            ..Default::default()
        }
    }
}

/// Route one app (by pid) to a device id; None = back to system
/// default (this is also the undo path). Err = not changed, honestly.
pub fn set_app_output(pid: u32, device_id: Option<&str>) -> Result<(), String> {
    #[cfg(windows)]
    {
        crate::audio_win::set_app_output(pid, device_id)
    }
    #[cfg(not(windows))]
    {
        let _ = (pid, device_id);
        Err("per-app audio routing is only available on Windows".to_string())
    }
}

/// Current persisted device id for a pid ("" = system default), for
/// history snapshot/undo through the backend dispatch.
pub fn persisted_output(pid: u32) -> Result<String, String> {
    #[cfg(windows)]
    {
        crate::audio_win::persisted_output(pid)
    }
    #[cfg(not(windows))]
    {
        let _ = pid;
        Err("per-app audio routing is only available on Windows".to_string())
    }
}

pub fn master_volume() -> Option<(f32, bool)> {
    #[cfg(windows)]
    {
        crate::audio_win::master_volume()
    }
    #[cfg(not(windows))]
    {
        None
    }
}
pub fn set_master_volume(level: f32) -> Result<(), String> {
    #[cfg(windows)]
    {
        crate::audio_win::set_master_volume(level)
    }
    #[cfg(not(windows))]
    {
        let _ = level;
        Err("volume control is only available on Windows".into())
    }
}
pub fn set_muted(muted: bool) -> Result<(), String> {
    #[cfg(windows)]
    {
        crate::audio_win::set_muted(muted)
    }
    #[cfg(not(windows))]
    {
        let _ = muted;
        Err("volume control is only available on Windows".into())
    }
}

/// Microphone (capture endpoint) mute state, None = no mic.
pub fn mic_muted() -> Option<bool> {
    #[cfg(windows)]
    {
        crate::audio_win::mic_muted()
    }
    #[cfg(not(windows))]
    {
        None
    }
}
pub fn set_mic_muted(muted: bool) -> Result<(), String> {
    #[cfg(windows)]
    {
        crate::audio_win::set_mic_muted(muted)
    }
    #[cfg(not(windows))]
    {
        let _ = muted;
        Err("microphone control is only available on Windows".into())
    }
}
