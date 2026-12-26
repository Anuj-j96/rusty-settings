//! Auto-update check (v4.0.1): once a day, background, fail-silent.
//! Queries GitHub Releases latest; if newer than this build, the GUI
//! shows a popup (Update now / Later / Skip this version). Nothing
//! downloads without a click. No HTTP dependency: uses the OS curl
//! (curl.exe ships with Windows 10 1803+, curl on Linux/macOS).
use std::path::{Path, PathBuf};

pub const RELEASES_API: &str =
    "https://api.github.com/repos/Anuj-j96/rusty-settings/releases/latest";
pub const CHECK_INTERVAL_SECS: i64 = 24 * 60 * 60;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReleaseInfo {
    pub version: String, // "4.1.0" (no leading v)
    pub asset_name: String,
    pub download_url: String,
    pub size: u64,
}

pub fn parse_version(s: &str) -> Option<(u64, u64, u64)> {
    let s = s.trim().trim_start_matches('v');
    let mut it = s.split(|c: char| c == '.' || c == '-' || c == '+');
    let major: u64 = it.next()?.parse().ok()?;
    let minor: u64 = it.next().unwrap_or("0").parse().ok()?;
    let patch: u64 = it.next().unwrap_or("0").parse().ok()?;
    Some((major, minor, patch))
}

pub fn is_newer(latest: &str, current: &str) -> bool {
    match (parse_version(latest), parse_version(current)) {
        (Some(l), Some(c)) => l > c,
        _ => false,
    }
}

/// Asset file name to download per OS (matches release.yml outputs).
pub fn asset_name_for(os: &str) -> Option<&'static str> {
    match os {
        "windows" => Some("RustySettings-Setup.exe"),
        "linux" => Some("RustySettings-Linux-x86_64.AppImage"),
        "macos" => Some("RustySettings-macOS.dmg"),
        _ => None,
    }
}

pub fn current_os() -> &'static str {
    std::env::consts::OS // "windows" | "linux" | "macos"
}

/// Parse GitHub releases/latest JSON; pick this OS's asset.
pub fn parse_release(json: &str, os: &str) -> Option<ReleaseInfo> {
    let v: serde_json::Value = serde_json::from_str(json).ok()?;
    let tag = v.get("tag_name")?.as_str()?;
    let version = tag.trim_start_matches('v').to_string();
    parse_version(&version)?;
    let want = asset_name_for(os)?;
    let asset = v
        .get("assets")?
        .as_array()?
        .iter()
        .find(|a| a.get("name").and_then(|n| n.as_str()) == Some(want))?;
    Some(ReleaseInfo {
        version,
        asset_name: want.to_string(),
        download_url: asset.get("browser_download_url")?.as_str()?.to_string(),
        size: asset.get("size").and_then(|s| s.as_u64()).unwrap_or(0),
    })
}

pub fn should_check(last_check_unix: i64, now_unix: i64) -> bool {
    now_unix - last_check_unix >= CHECK_INTERVAL_SECS
}

/// Show popup only if newer and not the version the user skipped.
pub fn should_show(info: &ReleaseInfo, current: &str, skipped: &str) -> bool {
    is_newer(&info.version, current) && info.version != skipped.trim_start_matches('v')
}

pub fn now_unix() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

fn curl() -> &'static str {
    if cfg!(windows) {
        "curl.exe"
    } else {
        "curl"
    }
}

/// Blocking; call from a background thread only. None on any failure
/// (offline, rate limit, no curl) — update check must never error UI.
pub fn fetch_latest() -> Option<ReleaseInfo> {
    let out = std::process::Command::new(curl())
        .args([
            "-s",
            "--max-time",
            "10",
            "-H",
            "Accept: application/vnd.github+json",
            "-H",
            concat!("User-Agent: RustySettings/", env!("CARGO_PKG_VERSION")),
            RELEASES_API,
        ])
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    parse_release(&String::from_utf8_lossy(&out.stdout), current_os())
}

/// Blocking download to temp dir; verifies non-empty and (if known)
/// exact size. Call from background thread only, after user click.
pub fn download(info: &ReleaseInfo) -> Result<PathBuf, String> {
    let dir = std::env::temp_dir().join("rusty-settings-update");
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let dest = dir.join(&info.asset_name);
    let status = std::process::Command::new(curl())
        .args(["-L", "--fail", "--max-time", "600", "-o"])
        .arg(&dest)
        .arg(&info.download_url)
        .status()
        .map_err(|e| format!("download failed to start: {e}"))?;
    if !status.success() {
        return Err("download failed (network?)".into());
    }
    let got = std::fs::metadata(&dest).map(|m| m.len()).unwrap_or(0);
    if got == 0 || (info.size > 0 && got != info.size) {
        let _ = std::fs::remove_file(&dest);
        return Err(format!("download incomplete ({got} bytes)"));
    }
    Ok(dest)
}

/// Launch the downloaded installer. Windows: Inno Setup silent-ish
/// per-user install; caller should quit the app right after so files
/// unlock. Linux: make AppImage executable (user replaces/runs it).
/// macOS: open the dmg. Returns a user-facing note.
pub fn launch_installer(path: &Path) -> Result<String, String> {
    #[cfg(windows)]
    {
        std::process::Command::new(path)
            .args(["/SILENT", "/SUPPRESSMSGBOXES", "/NORESTART"])
            .spawn()
            .map_err(|e| e.to_string())?;
        Ok(
            "Installer started — Rusty Settings will close so it can update. Reopen it after."
                .into(),
        )
    }
    #[cfg(target_os = "linux")]
    {
        use std::os::unix::fs::PermissionsExt;
        let mut perm = std::fs::metadata(path)
            .map_err(|e| e.to_string())?
            .permissions();
        perm.set_mode(0o755);
        let _ = std::fs::set_permissions(path, perm);
        Ok(format!(
            "New AppImage downloaded to {}. Replace your old AppImage with it and relaunch.",
            path.display()
        ))
    }
    #[cfg(target_os = "macos")]
    {
        std::process::Command::new("open")
            .arg(path)
            .spawn()
            .map_err(|e| e.to_string())?;
        Ok("Disk image opened — drag Rusty Settings to Applications to update.".into())
    }
    #[cfg(not(any(windows, target_os = "linux", target_os = "macos")))]
    {
        let _ = path;
        Err("updates not supported on this OS".into())
    }
}
