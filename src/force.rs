//! Force-stop / disable for stubborn Windows extras (v4.4).
//!
//! Two honest levels, never mixed up in the UI:
//! - "Stop now" ends the running process (taskkill). It can come back
//!   on its own; the page says so, and Start/undo restarts it where a
//!   launch command is known.
//! - "Disable" flips the catalog policy toggle (HKCU live, HKLM
//!   ADMIN-labelled until the elevated helper). That is the durable,
//!   undoable change and it goes through the normal engine/history.
//!
//! Services (DiagTrack, SearchIndexer...) are ADMIN: stopping them
//! needs elevation, so they are labelled and never silently attempted.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stubborn {
    pub id: &'static str,
    pub title: &'static str,
    pub description: &'static str,
    /// Process image names "Stop now" ends.
    pub processes: &'static [&'static str],
    /// Catalog toggle that disables it durably (off = disabled).
    pub disable_setting: Option<&'static str>,
    /// Needs admin rights to stop/disable (service / HKLM policy).
    pub admin: bool,
    /// How to bring it back after a force-stop, when known.
    pub restart: Option<&'static str>,
}

pub const STUBBORN: &[Stubborn] = &[
    Stubborn {
        id: "copilot",
        title: "Windows Copilot",
        description: "AI assistant. Stop ends it now; Disable sets the user policy so it stays off. Undo restores it.",
        processes: &["Copilot.exe"],
        disable_setting: Some("force.copilot"),
        admin: false,
        restart: None,
    },
    Stubborn {
        id: "recall",
        title: "Windows Recall",
        description: "Snapshot history (Copilot+ PCs). Disable stops new snapshots via user policy; existing snapshots are not deleted here.",
        processes: &["AIXHost.exe", "Recall.exe"],
        disable_setting: Some("force.recall"),
        admin: false,
        restart: None,
    },
    Stubborn {
        id: "widgets",
        title: "Widgets board",
        description: "Weather/news board. Stop ends Widgets now (hovering its taskbar button can restart it); Disable hides the button, the board policy is ADMIN.",
        processes: &["Widgets.exe", "WidgetService.exe"],
        disable_setting: Some("taskbar.widgets_button"),
        admin: false,
        restart: None,
    },
    Stubborn {
        id: "onedrive",
        title: "OneDrive",
        description: "File sync. Stop pauses sync now; the machine-wide sync policy is ADMIN. Your files are never touched.",
        processes: &["OneDrive.exe"],
        disable_setting: Some("debloat.onedrive"),
        admin: true,
        restart: Some("onedrive"),
    },
    Stubborn {
        id: "teams-chat",
        title: "Teams (consumer chat)",
        description: "Chat app that auto-starts with Windows. Stop ends it now; removing the app is in Debloat (ADMIN).",
        processes: &["ms-teams.exe", "Teams.exe"],
        disable_setting: None,
        admin: false,
        restart: None,
    },
    Stubborn {
        id: "diagtrack",
        title: "Telemetry service (DiagTrack)",
        description: "Connected User Experiences and Telemetry service. ADMIN: needs the elevated helper to stop/disable.",
        processes: &[],
        disable_setting: Some("admin.service_diagtrack"),
        admin: true,
        restart: None,
    },
    Stubborn {
        id: "search-indexer",
        title: "Windows Search indexing",
        description: "SearchIndexer can pin disk/CPU. ADMIN service; disabling slows Windows Search results.",
        processes: &["SearchIndexer.exe"],
        disable_setting: Some("admin.service_wsearch"),
        admin: true,
        restart: None,
    },
    Stubborn {
        id: "sysmain",
        title: "SysMain (Superfetch)",
        description: "Preloads apps into RAM; on some PCs it causes disk spikes. ADMIN service.",
        processes: &[],
        disable_setting: Some("admin.service_sysmain"),
        admin: true,
        restart: None,
    },
];

pub fn stubborn(id: &str) -> Option<&'static Stubborn> {
    STUBBORN.iter().find(|s| s.id == id)
}

/// Image names from `tasklist /FO CSV /NH` output.
pub fn parse_tasklist(text: &str) -> Vec<String> {
    text.lines()
        .filter_map(|line| {
            let name = line.trim().strip_prefix('"')?.split('"').next()?;
            (!name.is_empty()).then(|| name.to_string())
        })
        .collect()
}

/// (image name, pid) pairs from the same output.
pub fn parse_tasklist_pids(text: &str) -> Vec<(String, u32)> {
    text.lines()
        .filter_map(|line| {
            let mut fields = line.split("\",\"");
            let name = fields.next()?.trim().trim_start_matches('"');
            let pid: u32 = fields.next()?.trim().trim_end_matches('"').parse().ok()?;
            (!name.is_empty()).then(|| (name.to_string(), pid))
        })
        .collect()
}

#[cfg_attr(not(windows), allow(dead_code))]
fn tasklist() -> Result<String, String> {
    let out = crate::backend::system_command("tasklist.exe")
        .args(["/FO", "CSV", "/NH"])
        .output()
        .map_err(|e| format!("could not list processes: {e}"))?;
    if out.status.success() {
        Ok(String::from_utf8_lossy(&out.stdout).to_string())
    } else {
        Err("could not list processes".into())
    }
}

/// Which stubborn entries are running right now (ids). Empty off Windows.
pub fn running() -> Vec<&'static str> {
    #[cfg(windows)]
    {
        let names = tasklist().map(|t| parse_tasklist(&t)).unwrap_or_default();
        STUBBORN
            .iter()
            .filter(|s| {
                s.processes
                    .iter()
                    .any(|p| names.iter().any(|n| n.eq_ignore_ascii_case(p)))
            })
            .map(|s| s.id)
            .collect()
    }
    #[cfg(not(windows))]
    {
        Vec::new()
    }
}

pub fn is_running(id: &str) -> bool {
    running().contains(&id)
}

/// End the processes now. ADMIN entries refuse here instead of failing
/// halfway: the elevated helper owns services.
pub fn force_stop(id: &str) -> Result<String, String> {
    let item = stubborn(id).ok_or_else(|| format!("unknown entry {id}"))?;
    if item.admin {
        return Err(format!(
            "{} is ADMIN: stopping it needs the elevated helper, not attempted silently",
            item.title
        ));
    }
    #[cfg(windows)]
    {
        let mut stopped = Vec::new();
        for process in item.processes {
            let out = crate::backend::system_command("taskkill.exe")
                .args(["/IM", process, "/F"])
                .output()
                .map_err(|e| format!("could not run taskkill: {e}"))?;
            if out.status.success() {
                stopped.push(*process);
            }
        }
        if stopped.is_empty() {
            Ok(format!("{} was not running", item.title))
        } else {
            Ok(format!(
                "Stopped {} ({}) - Disable keeps it off, undo/Start brings it back",
                item.title,
                stopped.join(", ")
            ))
        }
    }
    #[cfg(not(windows))]
    {
        Err("Force-stop is a Windows feature in this build".into())
    }
}

/// Bring a force-stopped entry back where the launch is known.
pub fn start_again(id: &str) -> Result<String, String> {
    let item = stubborn(id).ok_or_else(|| format!("unknown entry {id}"))?;
    match item.restart {
        Some("onedrive") => {
            #[cfg(windows)]
            {
                let local = std::env::var("LOCALAPPDATA").unwrap_or_default();
                let exe = format!(r"{local}\Microsoft\OneDrive\OneDrive.exe");
                std::process::Command::new(&exe)
                    .spawn()
                    .map_err(|e| format!("could not start OneDrive: {e}"))?;
                Ok("OneDrive started again".into())
            }
            #[cfg(not(windows))]
            {
                Err("OneDrive restart is a Windows feature in this build".into())
            }
        }
        _ => Err(format!(
            "{} restarts on its own (or sign out/in); no launch command is faked here",
            item.title
        )),
    }
}

/// Efficiency Mode (EcoQoS) for every process with this image name.
/// Reversible: `eco=false` restores the default QoS. Own processes and
/// system-critical names are refused.
pub fn set_efficiency(image: &str, eco: bool) -> Result<String, String> {
    const REFUSED: &[&str] = &[
        "rusty-settings-v4.exe",
        "explorer.exe",
        "dwm.exe",
        "csrss.exe",
        "winlogon.exe",
        "services.exe",
        "lsass.exe",
        "svchost.exe",
        "system",
        "registry",
    ];
    if REFUSED.iter().any(|r| r.eq_ignore_ascii_case(image)) {
        return Err(format!("Efficiency Mode is refused for {image}"));
    }
    #[cfg(windows)]
    {
        let pids: Vec<u32> = parse_tasklist_pids(&tasklist()?)
            .into_iter()
            .filter(|(name, _)| name.eq_ignore_ascii_case(image))
            .map(|(_, pid)| pid)
            .collect();
        if pids.is_empty() {
            return Err(format!("{image} is not running"));
        }
        let mut done = 0;
        for pid in &pids {
            if crate::win::set_efficiency_mode(*pid, eco).is_ok() {
                done += 1;
            }
        }
        if done == 0 {
            return Err(format!(
                "Windows refused Efficiency Mode for {image} (admin-owned process?)"
            ));
        }
        Ok(format!(
            "Efficiency Mode {} for {image} ({done} process(es)) - reversible",
            if eco { "on" } else { "off" }
        ))
    }
    #[cfg(not(windows))]
    {
        let _ = eco;
        Err("Efficiency Mode is a Windows feature in this build".into())
    }
}
