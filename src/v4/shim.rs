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

    // Stage 2: live values pushed from AppSettings by the v4 bin.
    pub static THEME: std::sync::Mutex<ThemePref> = std::sync::Mutex::new(ThemePref::Dark);
    pub static BACKDROP: std::sync::Mutex<BackdropPref> =
        std::sync::Mutex::new(BackdropPref::Glass);
    pub static HG_SURFACE: std::sync::Mutex<u8> = std::sync::Mutex::new(80);
    pub static ANIMATIONS: std::sync::Mutex<bool> = std::sync::Mutex::new(true);
    pub fn theme_override() -> ThemePref {
        *THEME.lock().unwrap_or_else(|e| e.into_inner())
    }
    pub fn backdrop_kind() -> BackdropPref {
        *BACKDROP.lock().unwrap_or_else(|e| e.into_inner())
    }
    pub fn solid_backdrop() -> bool {
        backdrop_kind() == BackdropPref::Solid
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
        *HG_SURFACE.lock().unwrap_or_else(|e| e.into_inner())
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
        *ANIMATIONS.lock().unwrap_or_else(|e| e.into_inner())
    }
    pub fn text_scale() -> f32 {
        1.0
    }
    pub fn text_rem() -> f32 {
        16.0
    }
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum MenuMaterial {
        Automatic,
    }
    impl MenuMaterial {
        pub fn resolve(
            self,
            auto_liquid: bool,
            _force: bool,
            _materials: bool,
            _glass: bool,
        ) -> (bool, gpui_kit::WindowBackgroundAppearance) {
            (
                auto_liquid,
                if auto_liquid {
                    gpui_kit::WindowBackgroundAppearance::Transparent
                } else {
                    gpui_kit::WindowBackgroundAppearance::Blurred
                },
            )
        }
    }
    pub struct Settings {
        pub menu_material: MenuMaterial,
    }
    impl gpui_kit::Global for Settings {}
}

pub mod themes {
    use crate::theme::Palette;
    /// No user theme folder in stage 1: palette unchanged.
    pub fn apply(_p: &mut Palette) {}
}

pub mod glass {
    /// Stage 2: glass shown when Glass material chosen (backdrop
    /// itself is DWM Acrylic/Mica via window_background; upstream
    /// HyperGlass capture engine remains stage 3).
    pub fn forced() -> bool {
        false
    }
    pub fn liquid(_hwnd: usize) -> bool {
        shown(_hwnd)
    }
    pub fn shown(_hwnd: usize) -> bool {
        crate::settings::backdrop_kind() == crate::settings::BackdropPref::Glass
    }
}

/// Shim for upstream glass_watch (popup glass capture engine not
/// copied): popups use theme::popup_fill acrylic path.
pub mod glass_watch {
    pub struct PopupGlass;
    impl PopupGlass {
        pub fn start(_hwnd: usize, _dark: bool) -> Self {
            Self
        }
        pub fn fallback(&self) -> bool {
            true
        }
    }
    pub fn watch<T: 'static>(
        cx: &mut gpui_kit::Context<T>,
        _get: impl Fn(&mut T) -> Option<&mut PopupGlass> + 'static,
    ) -> gpui_kit::Task<()> {
        cx.spawn(async move |_, _| {})
    }
    pub fn panel_fill(dark: bool, _fallback: bool) -> gpui_kit::Hsla {
        let mut c: gpui_kit::Hsla = gpui_kit::rgb(if dark { 0x2C2C2C } else { 0xF9F9F9 }).into();
        c.a = 0.85;
        c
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

/// Stage-2 shims for select_box.rs (copied verbatim): upstream
/// Settings global (menu material), fluent_menu dismiss plumbing and
/// text_menu input styling are stubbed; select drawing code unchanged.
pub mod fluent_menu {
    pub fn observe_lost<T: 'static>(
        window: &mut gpui_kit::Window,
        cx: &mut gpui_kit::Context<T>,
        cb: impl Fn(&mut T, &mut gpui_kit::Window, &mut gpui_kit::Context<T>) + 'static,
    ) -> gpui_kit::Subscription {
        cx.observe_window_activation(window, move |this, window, cx| {
            if !window.is_window_active() {
                cb(this, window, cx);
            }
        })
    }
    pub fn is_open_for(_wid: gpui_kit::WindowId, _cx: &gpui_kit::App) -> bool {
        false
    }
    pub fn on_dismiss_for(
        _wid: gpui_kit::WindowId,
        _cb: impl FnOnce(&mut gpui_kit::App) + 'static,
        _cx: &mut gpui_kit::App,
    ) {
    }
}

pub mod text_menu {
    pub fn input(
        state: &gpui_kit::Entity<gpui_kit::component::input::InputState>,
    ) -> gpui_kit::component::input::Input {
        gpui_kit::component::input::Input::new(state)
    }
}
