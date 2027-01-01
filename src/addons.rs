//! Add-ons architecture (v4.4): registry + honest placeholders.
//!
//! No add-on code is loaded yet. The page lists planned add-ons with
//! enable toggles that only save the user's preference; the UI says
//! plainly that nothing activates until the add-on ships. The full
//! design (manifest, permissions, signing) is docs/ADDONS.md.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AddonStatus {
    ComingSoon,
    Available,
}

#[derive(Debug, Clone, Copy)]
pub struct Addon {
    pub id: &'static str,
    pub title: &'static str,
    pub description: &'static str,
    pub status: AddonStatus,
    /// Permissions the add-on will ask for (shown before enabling).
    pub permissions: &'static [&'static str],
}

pub const ADDONS: &[Addon] = &[
    Addon {
        id: "rusty-taskbar",
        title: "Rusty Taskbar",
        description: "A Rusty taskbar/dock replacement: centred icons, labels, per-monitor bars, battery percent in the tray. Coming soon - enabling now only saves your preference.",
        status: AddonStatus::ComingSoon,
        permissions: &["taskbar", "window list", "notifications"],
    },
    Addon {
        id: "dynamic-island",
        title: "Dynamic Island",
        description: "A Dynamic Island pill at the top of the screen: music, mic/camera in use, battery, notifications, timers. Coming soon - enabling now only saves your preference.",
        status: AddonStatus::ComingSoon,
        permissions: &["overlay window", "media session", "notifications", "battery"],
    },
];

pub fn addon(id: &str) -> Option<&'static Addon> {
    ADDONS.iter().find(|a| a.id == id)
}

/// Toggle a saved preference. Coming-soon add-ons never pretend to run:
/// the returned message says exactly what happened.
pub fn set_enabled(enabled: &mut Vec<String>, id: &str, on: bool) -> Result<String, String> {
    let addon = addon(id).ok_or_else(|| format!("unknown add-on {id}"))?;
    enabled.retain(|e| e != id);
    if on {
        enabled.push(id.to_string());
    }
    Ok(match (addon.status, on) {
        (AddonStatus::ComingSoon, true) => format!(
            "{} is coming soon: preference saved, nothing is running yet. It will activate when the add-on ships.",
            addon.title
        ),
        (AddonStatus::ComingSoon, false) => {
            format!("{} preference removed (it was not running yet).", addon.title)
        }
        (AddonStatus::Available, true) => format!("{} enabled.", addon.title),
        (AddonStatus::Available, false) => format!("{} disabled.", addon.title),
    })
}

pub fn is_enabled(enabled: &[String], id: &str) -> bool {
    enabled.iter().any(|e| e == id)
}
