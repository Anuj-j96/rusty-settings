//! Stage-1 shims for types the copied RustyFiles modules reference from
//! modules we deliberately did not copy (their Settings struct, theme
//! folders, HyperGlass engine, file-kind icons). Drawing code in the
//! copied files is unchanged; these stubs only supply the data/types.
//! Defaults mirror a stock RustyFiles install: System theme, Mica
//! backdrop, no glass, no Explorer look, animations on.

pub mod settings {
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum ThemePref {
        Light,
        Dark,
        Black,
        System,
    }
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum BackdropPref {
        Mica,
        MicaAlt,
        Acrylic,
        Glass,
        Solid,
    }
    /// HyperGlass defaults; index 4 is surface wash (50 = shipped veil).
    pub const HG_DEFAULT: [u8; 5] = [50, 50, 50, 50, 50];

    pub fn theme_override() -> ThemePref {
        ThemePref::System
    }
    pub fn backdrop_kind() -> BackdropPref {
        BackdropPref::Mica
    }
    pub fn solid_backdrop() -> bool {
        false
    }
    pub fn solid_cleartype() -> bool {
        false
    }
    pub fn windows_file_explorer_theme() -> bool {
        false
    }
    pub fn explorer_metrics() -> bool {
        false
    }
    pub fn hg_surface() -> u8 {
        HG_DEFAULT[4]
    }
    pub fn materials_available() -> bool {
        // Windows 11 materials; false on Windows 10 / Linux so the
        // palette paints its own ground (upstream behaviour).
        cfg!(windows)
    }
    pub fn glass_available() -> bool {
        false
    }
    pub fn compact_window() -> bool {
        false
    }
    pub fn compact_menus() -> bool {
        false
    }
    pub fn command_bar_height() -> u16 {
        0
    }
    pub fn animations() -> bool {
        true
    }
    pub fn text_scale() -> f32 {
        1.0
    }
}

pub mod themes {
    use crate::theme::Palette;
    /// No user theme folder in stage 1: palette unchanged.
    pub fn apply(_p: &mut Palette) {}
}

pub mod glass {
    /// HyperGlass engine not copied in stage 1: never shown/liquid.
    pub fn forced() -> bool {
        false
    }
    pub fn liquid(_hwnd: usize) -> bool {
        false
    }
    pub fn shown(_hwnd: usize) -> bool {
        false
    }
}

pub mod look {
    pub mod window {
        use gpui_kit::Window;
        /// Stage 1 has no HWND plumbing; glass shims ignore it.
        pub fn hwnd_of(_window: &Window) -> usize {
            0
        }
    }
}

pub mod icons {
    /// File-kind categories theme::kind_color tints (copied enum shape
    /// from crates/rf-app/src/icons.rs; icon rendering not copied).
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum Category {
        Folder,
        Image,
        Video,
        Audio,
        Archive,
        Code,
        Document,
        Spreadsheet,
        Pdf,
        Executable,
        Text,
        Other,
    }
}

/// Stand-in for the `rf_win` crate paths theme.rs uses. `accent` is the
/// copied upstream file; watchers are no-ops in stage 1 (accent is read
/// once at palette build, live-follow is a later stage).
pub mod rf_win {
    pub(crate) use crate::accent;
    pub mod desktop {
        pub mod regnotify {
            pub fn watch_keys_with(
                _keys: &[&'static str],
                _recursive: bool,
                _cb: std::sync::Arc<dyn Fn(&'static str) + Send + Sync>,
            ) -> Option<()> {
                None
            }
        }
    }
    pub mod watch {
        pub fn watch_dir(
            _dir: &std::path::Path,
            _debounce: std::time::Duration,
            _cb: impl Fn() + Send + Sync + 'static,
        ) -> Result<Option<()>, std::io::Error> {
            Ok(None)
        }
    }
    pub mod osver {}
}
