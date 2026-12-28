//! Auto-update check (v4.0.1): every app open, background, fail-silent.
//! Queries GitHub Releases latest; if newer than this build, the GUI
//! shows a popup (Update now / Skip for today / Skip this version). Nothing
//! downloads without a click. No HTTP dependency: uses the OS curl
//! (curl.exe ships with Windows 10 1803+, curl on Linux/macOS).
use std::path::{Path, PathBuf};

pub const RELEASES_API: &str =
    "https://api.github.com/repos/Anuj-j96/rusty-settings/releases/latest";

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

/// Show popup only if newer, not the skipped version, and not
/// skipped-for-today (skip_date == today, "YYYY-MM-DD" local).
/// Check itself runs on every app open - no rate limit.
pub fn should_show(
    info: &ReleaseInfo,
    current: &str,
    skipped_version: &str,
    skip_date: &str,
    today: &str,
) -> bool {
    is_newer(&info.version, current)
        && info.version != skipped_version.trim_start_matches('v')
        && skip_date != today
}

/// Civil date (YYYY-MM-DD) from days since 1970-01-01 (Howard Hinnant).
pub fn date_from_days(z: i64) -> String {
    let z = z + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    format!("{y:04}-{m:02}-{d:02}")
}

/// Today's local date "YYYY-MM-DD" (OS local time, no chrono dep).
pub fn today_local() -> String {
    #[cfg(windows)]
    {
        #[repr(C)]
        struct SystemTime {
            year: u16,
            month: u16,
            _dow: u16,
            day: u16,
            _h: u16,
            _m: u16,
            _s: u16,
            _ms: u16,
        }
        extern "system" {
            fn GetLocalTime(st: *mut SystemTime);
        }
        let mut st = SystemTime {
            year: 0,
            month: 0,
            _dow: 0,
            day: 0,
            _h: 0,
            _m: 0,
            _s: 0,
            _ms: 0,
        };
        unsafe { GetLocalTime(&mut st) };
        if st.year > 0 {
            return format!("{:04}-{:02}-{:02}", st.year, st.month, st.day);
        }
    }
    #[cfg(unix)]
    {
        #[repr(C)]
        struct Tm {
            tm_sec: i32,
            tm_min: i32,
            tm_hour: i32,
            tm_mday: i32,
            tm_mon: i32,
            tm_year: i32,
            tm_wday: i32,
            tm_yday: i32,
            tm_isdst: i32,
            tm_gmtoff: i64,
            tm_zone: *const u8,
        }
        extern "C" {
            fn localtime_r(timep: *const i64, result: *mut Tm) -> *mut Tm;
        }
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs() as i64)
            .unwrap_or(0);
        let mut tm = Tm {
            tm_sec: 0,
            tm_min: 0,
            tm_hour: 0,
            tm_mday: 0,
            tm_mon: 0,
            tm_year: 0,
            tm_wday: 0,
            tm_yday: 0,
            tm_isdst: 0,
            tm_gmtoff: 0,
            tm_zone: std::ptr::null(),
        };
        if !unsafe { localtime_r(&now, &mut tm) }.is_null() && tm.tm_year > 0 {
            return format!(
                "{:04}-{:02}-{:02}",
                tm.tm_year + 1900,
                tm.tm_mon + 1,
                tm.tm_mday
            );
        }
    }
    // Fallback: UTC date.
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    date_from_days(secs.div_euclid(86_400))
}

fn curl() -> &'static str {
    if cfg!(windows) {
        "curl.exe"
    } else {
        "curl"
    }
}

/// Blocking; call from a background thread only. None on any failure
/// (offline, rate limit, no curl) - update check must never error UI.
pub fn fetch_latest() -> Option<ReleaseInfo> {
    let out = crate::backend::system_command(curl())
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
    let status = crate::backend::system_command(curl())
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
            "Installer started - Rusty Settings will close so it can update. Reopen it after."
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
        Ok("Disk image opened - drag Rusty Settings to Applications to update.".into())
    }
    #[cfg(not(any(windows, target_os = "linux", target_os = "macos")))]
    {
        let _ = path;
        Err("updates not supported on this OS".into())
    }
}
