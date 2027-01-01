//! Rusty Settings - lightweight native Windows settings hub.
//!
//! The app never reimplements Windows features. It reads/writes the same
//! underlying HKCU settings through a declarative TOML catalog, with
//! snapshot/undo on every change, plus ms-settings: deep links to the
//! native Settings pages. See ARCHITECTURE.md.

pub mod addons;
pub mod app_settings;
pub mod audio;
#[cfg(windows)]
pub mod audio_win;
pub mod backend;
pub mod battery;
pub mod catalog;
pub mod clipboard_history;
pub mod engine;
pub mod extras;
pub mod force;
pub mod history;
pub mod model;
pub mod native;
pub mod power;
#[cfg(windows)]
pub mod power_win;
pub mod prefs;
pub mod profile;
pub mod request;
pub mod search;
pub mod security;
pub mod startup;
pub mod update;
pub mod wlan;
#[cfg(windows)]
pub mod wlan_win;

#[cfg(windows)]
pub mod win;

/// Fallback build used for version gating when the real build is unknown
/// (Linux mock testing). Windows 11 24H2.
pub const DEFAULT_MOCK_BUILD: u32 = 26100;

/// Settings whose change Windows only picks up after a theme broadcast.
/// ONLY these may trigger a WM_SETTINGCHANGE broadcast: broadcasting makes
/// Explorer and every app refresh, which lags the whole system when done
/// for ordinary toggles (v1 bug, fixed in v1.1).
pub fn is_theme_setting(id: &str) -> bool {
    matches!(id, "appearance.dark_mode" | "appearance.transparency")
}
