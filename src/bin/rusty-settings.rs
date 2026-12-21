//! Rusty Settings GUI — native Win32, direct FFI, no WebView.
//! On non-Windows this binary is a stub; use rusty-settings-cli there.
//!
//! v1.1 performance rules (Anuj's real-Windows feedback on v1):
//! - A toggle click updates ONLY that row's button in place. Controls are
//!   pooled and reused; nothing is destroyed/recreated per click or per
//!   search keystroke (v1 recreated ~135 controls per click = blink).
//! - Row text/cards are painted by the panel itself, double-buffered,
//!   WM_ERASEBKGND suppressed, InvalidateRect always erase=0.
//! - WM_SETTINGCHANGE is broadcast only for theme settings
//!   (see rusty_settings::is_theme_setting), never for ordinary toggles.
//!
//! Animation (still v1.1.0, Anuj's request): smooth toggle slide, hover
//! fades, sliding sidebar pill, list intro, eased wheel scroll, status
//! fade. Micro-interactions (technique adapted from a reel Anuj sent,
//! original GDI implementation): toggle squash/spring + glossy knob,
//! tab-pill stretch, search-pill expand on focus, magnetic hover glow,
//! preset button-to-progress, origin-aware enum menu. Skipped: hold-to-
//! confirm (no destructive action; presets keep Preview confirm),
//! skeleton handoff (catalog loads instantly, no loading state),
//! velocity tilt (gimmick, hurts list readability), liquid heart
//! (no favourite/like button in v1.1).
//! Memory/CPU honesty: ONE 8 ms timer (1 ms resolution + QPC + DwmFlush vsync pacing) exists only while an
//! animation is in flight and is killed the moment everything settles,
//! so idle cost is exactly zero (no timer, no thread, no repaint).
//! Animation state is a few f32s per pooled button; no per-row bitmaps.
//! If Windows client-area animation is disabled, everything snaps.
#![cfg_attr(windows, windows_subsystem = "windows")]

#[cfg(not(windows))]
fn main() {
    println!(
        "Rusty Settings GUI needs Windows. On this platform use rusty-settings-cli (mock backend)."
    );
}

#[cfg(windows)]
fn main() {
    gui::run();
}

#[cfg(windows)]
mod gui {
    use rusty_settings::backend::RegistryBackend;
    use rusty_settings::catalog::Catalog;
    use rusty_settings::engine::Engine;
    use rusty_settings::history::default_state_dir;
    use rusty_settings::model::{SettingKind, State};
    use rusty_settings::prefs::{recent_ids, Favourites};
    use rusty_settings::search::search;
    use rusty_settings::win;
    use std::ffi::c_void;

    type Hwnd = *mut c_void;
    type Hinstance = *mut c_void;
    type Hbrush = *mut c_void;
    type Hfont = *mut c_void;
    type Hdc = *mut c_void;
    type Wparam = usize;
    type Lparam = isize;
    type Lresult = isize;

    const WS_OVERLAPPEDWINDOW: u32 = 0x00CF_0000;
    const WS_VISIBLE: u32 = 0x1000_0000;
    const WS_CHILD: u32 = 0x4000_0000;
    const WS_VSCROLL: u32 = 0x0020_0000;
    const WS_TABSTOP: u32 = 0x0001_0000;
    const WS_CLIPCHILDREN: u32 = 0x0200_0000;
    const WS_CLIPSIBLINGS: u32 = 0x0400_0000;
    const ES_AUTOHSCROLL: u32 = 0x0080;
    const BS_OWNERDRAW: u32 = 0x000B;
    const LBS_NOTIFY: u32 = 0x0001;
    const LBS_OWNERDRAWFIXED: u32 = 0x0010;
    const LBS_HASSTRINGS: u32 = 0x0040;
    const LBS_NOINTEGRALHEIGHT: u32 = 0x0100;
    const SS_LEFT: u32 = 0;
    const SS_NOPREFIX: u32 = 0x0080;
    const WM_DESTROY: u32 = 0x0002;
    const WM_SIZE: u32 = 0x0005;
    const WM_PAINT: u32 = 0x000F;
    const WM_ERASEBKGND: u32 = 0x0014;
    const WM_COMMAND: u32 = 0x0111;
    const WM_VSCROLL: u32 = 0x0115;
    const WM_MOUSEMOVE: u32 = 0x0200;
    const WM_MOUSEWHEEL: u32 = 0x020A;
    const WM_MOUSELEAVE: u32 = 0x02A3;
    const WM_SETFOCUS: u32 = 0x0007;
    const WM_KILLFOCUS: u32 = 0x0008;
    const WM_KEYDOWN: u32 = 0x0100;
    const WM_LBUTTONDOWN: u32 = 0x0201;
    const WS_POPUP: u32 = 0x8000_0000;
    const WS_EX_TOPMOST: u32 = 0x0000_0008;
    const WS_EX_TOOLWINDOW: u32 = 0x0000_0080;
    const VK_ESCAPE: usize = 0x1B;
    const VK_RETURN: usize = 0x0D;
    const VK_UP: usize = 0x26;
    const VK_DOWN: usize = 0x28;
    const WM_TIMER: u32 = 0x0113;
    const ANIM_TIMER_ID: usize = 1;
    const SPI_GETCLIENTAREAANIMATION: u32 = 0x1042;
    const WM_CTLCOLOREDIT: u32 = 0x0133;
    const WM_CTLCOLORLISTBOX: u32 = 0x0134;
    const WM_CTLCOLORSTATIC: u32 = 0x0138;
    const WM_DRAWITEM: u32 = 0x002B;
    const WM_SETFONT: u32 = 0x0030;
    const EM_SETCUEBANNER: u32 = 0x1501;
    const LB_ADDSTRING: u32 = 0x0180;
    const LB_SETCURSEL: u32 = 0x0186;
    const LB_GETCURSEL: u32 = 0x0188;
    const LB_GETTEXT: u32 = 0x0189;
    const LB_SETITEMHEIGHT: u32 = 0x01A0;
    const EN_CHANGE: u32 = 0x0300;
    const LBN_SELCHANGE: u32 = 1;
    const SB_VERT: i32 = 1;
    const SIF_RANGE: u32 = 0x0001;
    const SIF_PAGE: u32 = 0x0002;
    const SIF_POS: u32 = 0x0004;
    const GWLP_WNDPROC: i32 = -4;
    const GWLP_USERDATA: i32 = -21;
    const SW_HIDE: i32 = 0;
    const SW_SHOW: i32 = 5;
    const CW_USEDEFAULT: i32 = i32::MIN;
    const ID_SEARCH: usize = 1001;
    const ID_UNDO: usize = 1002;
    const ID_SIDEBAR: usize = 1003;
    const ID_ACTION_BASE: usize = 2000;
    const ID_SECONDARY_BASE: usize = 3000;
    const MB_OKCANCEL: u32 = 0x0001;
    const MB_ICONINFORMATION: u32 = 0x0040;
    const IDOK: i32 = 1;
    const ODS_SELECTED: u32 = 0x0001;
    const ODS_FOCUS: u32 = 0x0010;
    // DrawText flags
    const DT_LEFT: u32 = 0x0000;
    const DT_CENTER: u32 = 0x0001;
    const DT_RIGHT: u32 = 0x0002;
    const DT_VCENTER: u32 = 0x0004;
    const DT_BOTTOM: u32 = 0x0008;
    const DT_WORDBREAK: u32 = 0x0010;
    const DT_SINGLELINE: u32 = 0x0020;
    const DT_END_ELLIPSIS: u32 = 0x8000;
    const DT_NOPREFIX: u32 = 0x0800;

    fn rgb(r: u8, g: u8, b: u8) -> u32 {
        r as u32 | ((g as u32) << 8) | ((b as u32) << 16)
    }
    // Official Rusty Settings palette, sampled from Anuj's logo:
    // background #1C1A17, accent #E8683A, cream text #F6F1E9.
    fn col_bg() -> u32 {
        rgb(0x1C, 0x1A, 0x17)
    }
    fn col_card() -> u32 {
        rgb(44, 40, 35) // grouped-list container, a step above bg
    }
    fn col_card_hover() -> u32 {
        rgb(56, 51, 44) // subtle row highlight inside a group
    }
    fn col_border() -> u32 {
        rgb(66, 59, 50)
    }
    fn col_hairline() -> u32 {
        rgb(64, 58, 50) // iOS-style separator
    }
    fn col_sidebar() -> u32 {
        rgb(35, 32, 28) // frosted-look sidebar (simulated, no blur)
    }
    fn col_header() -> u32 {
        rgb(34, 31, 27) // frosted-look header band
    }
    fn col_search() -> u32 {
        rgb(54, 50, 44) // iOS search-field grey fill
    }
    fn col_text() -> u32 {
        rgb(0xF6, 0xF1, 0xE9)
    }
    fn col_muted() -> u32 {
        rgb(176, 168, 156)
    }
    fn col_accent() -> u32 {
        rgb(0xE8, 0x68, 0x3A)
    }
    fn col_accent_hover() -> u32 {
        rgb(0xF2, 0x7A, 0x4C)
    }
    fn col_off() -> u32 {
        rgb(102, 95, 85)
    }
    fn col_btn() -> u32 {
        rgb(60, 55, 48)
    }
    fn col_btn_hover() -> u32 {
        rgb(74, 68, 60)
    }
    fn col_shadow() -> u32 {
        rgb(18, 16, 14)
    }

    /// Linear interpolation between two COLORREFs, t in 0..=1.
    fn lerp_color(a: u32, b: u32, t: f32) -> u32 {
        let t = t.clamp(0.0, 1.0);
        let ch = |shift: u32| {
            let (x, y) = (((a >> shift) & 0xff) as f32, ((b >> shift) & 0xff) as f32);
            (x + (y - x) * t).round() as u32
        };
        ch(0) | (ch(8) << 8) | (ch(16) << 16)
    }
    fn ease_out_cubic(t: f32) -> f32 {
        let t = t.clamp(0.0, 1.0);
        1.0 - (1.0 - t).powi(3)
    }
    /// Frame-rate independent approach factor for a time constant (ms).
    fn approach(dt_ms: f32, tau_ms: f32) -> f32 {
        1.0 - (-dt_ms / tau_ms).exp()
    }

    #[repr(C)]
    struct WndClassExW {
        size: u32,
        style: u32,
        wnd_proc: Option<unsafe extern "system" fn(Hwnd, u32, Wparam, Lparam) -> Lresult>,
        cls_extra: i32,
        wnd_extra: i32,
        instance: Hinstance,
        icon: *mut c_void,
        cursor: *mut c_void,
        background: Hbrush,
        menu_name: *const u16,
        class_name: *const u16,
        icon_sm: *mut c_void,
    }

    #[repr(C)]
    #[derive(Clone, Copy, Default)]
    struct Rect {
        left: i32,
        top: i32,
        right: i32,
        bottom: i32,
    }

    #[repr(C)]
    struct Msg {
        hwnd: Hwnd,
        message: u32,
        wparam: Wparam,
        lparam: Lparam,
        time: u32,
        pt_x: i32,
        pt_y: i32,
        private: u32,
    }

    #[repr(C)]
    struct ScrollInfo {
        size: u32,
        mask: u32,
        min: i32,
        max: i32,
        page: u32,
        pos: i32,
        track_pos: i32,
    }

    #[repr(C)]
    struct DrawItemStruct {
        ctl_type: u32,
        ctl_id: u32,
        item_id: u32,
        item_action: u32,
        item_state: u32,
        hwnd_item: Hwnd,
        hdc: Hdc,
        rc_item: Rect,
        item_data: usize,
    }

    #[repr(C)]
    struct PaintStruct {
        hdc: Hdc,
        erase: i32,
        rc_paint: Rect,
        restore: i32,
        inc_update: i32,
        reserved: [u8; 32],
    }

    #[repr(C)]
    struct TrackMouseEvent {
        size: u32,
        flags: u32,
        hwnd_track: Hwnd,
        hover_time: u32,
    }

    #[link(name = "user32")]
    extern "system" {
        fn RegisterClassExW(cls: *const WndClassExW) -> u16;
        fn CreateWindowExW(
            ex_style: u32,
            class_name: *const u16,
            window_name: *const u16,
            style: u32,
            x: i32,
            y: i32,
            w: i32,
            h: i32,
            parent: Hwnd,
            menu: *mut c_void,
            instance: Hinstance,
            param: *mut c_void,
        ) -> Hwnd;
        fn DefWindowProcW(hwnd: Hwnd, msg: u32, w: Wparam, l: Lparam) -> Lresult;
        fn CallWindowProcW(
            prev: *mut c_void,
            hwnd: Hwnd,
            msg: u32,
            w: Wparam,
            l: Lparam,
        ) -> Lresult;
        fn ShowWindow(hwnd: Hwnd, cmd: i32) -> i32;
        fn UpdateWindow(hwnd: Hwnd) -> i32;
        fn GetMessageW(msg: *mut Msg, hwnd: Hwnd, min: u32, max: u32) -> i32;
        fn TranslateMessage(msg: *const Msg) -> i32;
        fn DispatchMessageW(msg: *const Msg) -> Lresult;
        fn PostQuitMessage(code: i32);
        fn MoveWindow(hwnd: Hwnd, x: i32, y: i32, w: i32, h: i32, repaint: i32) -> i32;
        fn GetClientRect(hwnd: Hwnd, rect: *mut Rect) -> i32;
        fn GetParent(hwnd: Hwnd) -> Hwnd;
        fn SetWindowLongPtrW(hwnd: Hwnd, index: i32, value: isize) -> isize;
        fn GetWindowLongPtrW(hwnd: Hwnd, index: i32) -> isize;
        fn SendMessageW(hwnd: Hwnd, msg: u32, w: Wparam, l: Lparam) -> Lresult;
        fn SetWindowTextW(hwnd: Hwnd, text: *const u16) -> i32;
        fn GetWindowTextW(hwnd: Hwnd, buf: *mut u16, max: i32) -> i32;
        fn EnableWindow(hwnd: Hwnd, enable: i32) -> i32;
        fn LoadIconW(instance: Hinstance, name: *const u16) -> *mut c_void;
        fn LoadCursorW(instance: Hinstance, name: *const u16) -> *mut c_void;
        fn SetScrollInfo(hwnd: Hwnd, bar: i32, info: *const ScrollInfo, redraw: i32) -> i32;
        fn InvalidateRect(hwnd: Hwnd, rect: *const Rect, erase: i32) -> i32;
        fn MessageBoxW(hwnd: Hwnd, text: *const u16, caption: *const u16, ty: u32) -> i32;
        fn FillRect(hdc: Hdc, rect: *const Rect, brush: Hbrush) -> i32;
        fn SetBkMode(hdc: Hdc, mode: i32) -> i32;
        fn SetTextColor(hdc: Hdc, color: u32) -> u32;
        fn SetBkColor(hdc: Hdc, color: u32) -> u32;
        fn DrawTextW(hdc: Hdc, text: *const u16, len: i32, rect: *mut Rect, format: u32) -> i32;
        fn BeginPaint(hwnd: Hwnd, ps: *mut PaintStruct) -> Hdc;
        fn EndPaint(hwnd: Hwnd, ps: *const PaintStruct) -> i32;
        fn TrackMouseEvent(tme: *mut TrackMouseEvent) -> i32;
        fn GetDlgCtrlID(hwnd: Hwnd) -> i32;
        fn GetDpiForWindow(hwnd: Hwnd) -> u32;
        fn SetTimer(hwnd: Hwnd, id: usize, elapse: u32, proc: *mut c_void) -> usize;
        fn KillTimer(hwnd: Hwnd, id: usize) -> i32;
        fn SystemParametersInfoW(action: u32, param: u32, pv: *mut c_void, winini: u32) -> i32;
        fn GetWindowRect(hwnd: Hwnd, rect: *mut Rect) -> i32;
        fn SetFocus(hwnd: Hwnd) -> Hwnd;
        fn SetCapture(hwnd: Hwnd) -> Hwnd;
        fn ReleaseCapture() -> i32;
    }

    #[link(name = "gdi32")]
    extern "system" {
        fn CreateSolidBrush(color: u32) -> Hbrush;
        fn CreateFontW(
            h: i32,
            w: i32,
            esc: i32,
            orient: i32,
            weight: i32,
            italic: u32,
            underline: u32,
            strike: u32,
            charset: u32,
            out_prec: u32,
            clip_prec: u32,
            quality: u32,
            pitch_family: u32,
            face: *const u16,
        ) -> Hfont;
        fn SelectObject(hdc: Hdc, obj: *mut c_void) -> *mut c_void;
        fn CreatePen(style: i32, width: i32, color: u32) -> *mut c_void;
        fn RoundRect(hdc: Hdc, l: i32, t: i32, r: i32, b: i32, w: i32, h: i32) -> i32;
        fn Ellipse(hdc: Hdc, l: i32, t: i32, r: i32, b: i32) -> i32;
        fn DeleteObject(obj: *mut c_void) -> i32;
        fn CreateCompatibleDC(hdc: Hdc) -> Hdc;
        fn CreateCompatibleBitmap(hdc: Hdc, w: i32, h: i32) -> *mut c_void;
        fn GetStockObject(index: i32) -> *mut c_void;
        fn CreateRoundRectRgn(l: i32, t: i32, r: i32, b: i32, w: i32, h: i32) -> *mut c_void;
        fn SelectClipRgn(hdc: Hdc, rgn: *mut c_void) -> i32;
        fn MoveToEx(hdc: Hdc, x: i32, y: i32, prev: *mut c_void) -> i32;
        fn LineTo(hdc: Hdc, x: i32, y: i32) -> i32;
        fn BitBlt(
            dst: Hdc,
            x: i32,
            y: i32,
            w: i32,
            h: i32,
            src: Hdc,
            sx: i32,
            sy: i32,
            rop: u32,
        ) -> i32;
        fn DeleteDC(hdc: Hdc) -> i32;
    }

    #[link(name = "kernel32")]
    extern "system" {
        fn GetModuleHandleW(name: *const u16) -> Hinstance;
        fn GetTickCount64() -> u64;
        fn QueryPerformanceCounter(count: *mut i64) -> i32;
        fn QueryPerformanceFrequency(freq: *mut i64) -> i32;
    }
    #[link(name = "winmm")]
    extern "system" {
        fn timeBeginPeriod(period: u32) -> u32;
        fn timeEndPeriod(period: u32) -> u32;
    }

    fn now_ms() -> u64 {
        unsafe { GetTickCount64() }
    }
    /// High-resolution clock (ms, fractional). GetTickCount64 and the
    /// default WM_TIMER both quantize to ~15.6 ms on Windows, which made
    /// v1.1.0 animation step/jitter instead of gliding; QPC does not.
    fn now_ms_f() -> f64 {
        use std::sync::atomic::{AtomicI64, Ordering};
        static FREQ: AtomicI64 = AtomicI64::new(0);
        let mut freq = FREQ.load(Ordering::Relaxed);
        if freq == 0 {
            unsafe { QueryPerformanceFrequency(&mut freq) };
            if freq == 0 {
                freq = 1000;
            }
            FREQ.store(freq, Ordering::Relaxed);
        }
        let mut c: i64 = 0;
        unsafe { QueryPerformanceCounter(&mut c) };
        c as f64 * 1000.0 / freq as f64
    }
    /// Respect the Windows "show animations" setting; default on.
    fn animations_enabled() -> bool {
        let mut on: i32 = 1;
        let ok = unsafe {
            SystemParametersInfoW(
                SPI_GETCLIENTAREAANIMATION,
                0,
                &mut on as *mut i32 as *mut c_void,
                0,
            )
        };
        ok == 0 || on != 0
    }

    #[link(name = "dwmapi")]
    extern "system" {
        fn DwmSetWindowAttribute(hwnd: Hwnd, attr: u32, value: *const c_void, size: u32) -> i32;
        fn DwmFlush() -> i32;
    }

    #[link(name = "uxtheme")]
    extern "system" {
        fn SetWindowTheme(hwnd: Hwnd, sub_app: *const u16, sub_id: *const u16) -> i32;
    }

    #[derive(Clone)]
    enum RowKind {
        Setting(String),
        Preset(String),
        History(u64),
        Tool(String),
    }

    struct Row {
        kind: RowKind,
        title: String,
        group: String, // section header (category, or Presets)
        group_first: bool,
        group_last: bool,
        subtitle: String,
        action_label: String,
        secondary_label: Option<String>,
        toggle_on: Option<bool>,
        enabled: bool,
        gated: bool, // needs a newer Windows build: show badge, disable
        is_enum: bool,
    }

    /// One pooled pair of buttons. Created once, reused for every row set;
    /// hidden when there are fewer rows. Never destroyed per click.
    struct RowButtons {
        action: Hwnd,
        secondary: Hwnd,
    }

    struct App {
        engine: Engine<RegistryBackend>,
        hwnd: Hwnd,
        panel: Hwnd,
        search_edit: Hwnd,
        sidebar: Hwnd,
        status: Hwnd,
        undo_btn: Hwnd,
        title_ctl: Hwnd,
        subtitle_ctl: Hwnd,
        footer_ctl: Hwnd,
        categories: Vec<String>,
        favourites: Favourites,
        state_dir: std::path::PathBuf,
        category_counts: Vec<usize>,
        rows: Vec<Row>,
        buttons: Vec<RowButtons>,
        scroll: i32,
        hover_id: usize, // control id under mouse, 0 = none
        scale: f32,      // DPI scale, 1.0 at 96 dpi
        instance: Hinstance,
        font: Hfont,
        font_bold: Hfont,
        font_title: Hfont,
        status_text: String,
        font_small: Hfont,
        font_eyebrow: Hfont,
        brush_bg: Hbrush,
        brush_sidebar: Hbrush,
        brush_search: Hbrush,
        row_tops: Vec<i32>, // content-space y per row (grouped layout)
        // --- animation state: a few f32s, one shared timer, idle = off ---
        animations: bool,
        timer_on: bool,
        last_tick: f64,
        toggle_pos: Vec<f32>, // per pooled button, 0=off 1=on (eased in draw)
        hover_pos: Vec<f32>,  // per pooled button hover fade 0..1
        undo_hover: f32,
        sidebar_pos: f32, // selected item index as float (pill slides)
        sidebar_hover: i32,
        sidebar_hover_a: f32,
        intro_start: u64, // tick when list intro began; 0 = no intro
        status_a: f32,    // status text fade-in 0..1
        scroll_pos: f32,
        scroll_target: i32,
        // micro-interaction state (few floats, same shared timer)
        toggle_vel: Vec<f32>, // spring velocity per pooled toggle
        search_a: f32,        // search pill expand 0..1
        search_focus: bool,
        mag_id: usize, // button under cursor for magnetic glow, 0 = none
        mag_x: f32,    // cursor offset in button, -1..1
        mag_y: f32,
        progress_row: Option<usize>, // preset Apply button-to-progress
        progress_start: u64,
        menu: Hwnd, // pooled origin-aware enum menu popup
        menu_open: bool,
        menu_row: usize,
        menu_setting: String,
        menu_options: Vec<(String, String)>, // (id, label)
        menu_current: i32,
        menu_hover: i32,
        menu_a: f32, // grow/fade from button origin 0..1
        menu_from: Rect,
        menu_to: Rect,
    }

    impl App {
        fn s(&self, v: i32) -> i32 {
            (v as f32 * self.scale).round() as i32
        }
        fn row_h(&self) -> i32 {
            self.s(84)
        }
        fn section_h(&self) -> i32 {
            self.s(38) // section header above each group
        }
        fn group_gap(&self) -> i32 {
            self.s(26) // whitespace below each group container
        }

        fn set_status(&mut self, text: &str) {
            self.status_text = text.to_string();
            self.status_a = if self.animations { 0.0 } else { 1.0 };
            self.invalidate_status();
            self.ensure_timer();
        }

        fn invalidate_status(&self) {
            let mut cr = Rect::default();
            unsafe { GetClientRect(self.hwnd, &mut cr) };
            let r = Rect {
                left: 0,
                top: cr.bottom - self.s(48),
                right: cr.right,
                bottom: cr.bottom,
            };
            unsafe { InvalidateRect(self.hwnd, &r, 0) };
        }

        /// Intro progress for row i: staggered fade/slide, capped stagger.
        fn intro_p(&self, i: usize) -> f32 {
            if self.intro_start == 0 || !self.animations {
                return 1.0;
            }
            let elapsed = now_ms().saturating_sub(self.intro_start) as f32;
            let delay = (i.min(8) as f32) * 14.0;
            ease_out_cubic((elapsed - delay) / 190.0)
        }
        fn intro_done(&self) -> bool {
            self.intro_start == 0 || now_ms().saturating_sub(self.intro_start) > 190 + 8 * 14 + 20
        }

        fn toggle_target(&self, i: usize) -> Option<f32> {
            self.rows
                .get(i)
                .and_then(|r| r.toggle_on)
                .map(|on| if on { 1.0 } else { 0.0 })
        }
        fn hover_target(&self, i: usize) -> f32 {
            if self.hover_id == ID_ACTION_BASE + i || self.hover_id == ID_SECONDARY_BASE + i {
                1.0
            } else {
                0.0
            }
        }
        fn sidebar_target(&self) -> f32 {
            let sel = unsafe { SendMessageW(self.sidebar, LB_GETCURSEL, 0, 0) };
            if sel < 0 {
                0.0
            } else {
                sel as f32
            }
        }

        /// True while any animated value is still moving.
        fn animating(&self) -> bool {
            if !self.animations {
                return false;
            }
            if !self.intro_done() || self.status_a < 0.99 {
                return true;
            }
            if (self.sidebar_pos - self.sidebar_target()).abs() > 0.01 {
                return true;
            }
            let sb_hover_t = if self.sidebar_hover >= 0 { 1.0 } else { 0.0 };
            if (self.sidebar_hover_a - sb_hover_t).abs() > 0.02 {
                return true;
            }
            let undo_t = if self.hover_id == ID_UNDO { 1.0 } else { 0.0 };
            if (self.undo_hover - undo_t).abs() > 0.02 {
                return true;
            }
            if (self.scroll_pos - self.scroll_target as f32).abs() > 0.5 {
                return true;
            }
            let search_t = if self.search_focus { 1.0 } else { 0.0 };
            if (self.search_a - search_t).abs() > 0.02 {
                return true;
            }
            if self.progress_row.is_some() {
                return true;
            }
            if self.menu_open && self.menu_a < 0.99 {
                return true;
            }
            for i in 0..self.buttons.len() {
                if let Some(t) = self.toggle_target(i) {
                    if (self.toggle_pos[i] - t).abs() > 0.003 || self.toggle_vel[i].abs() > 0.02 {
                        return true;
                    }
                }
                if (self.hover_pos[i] - self.hover_target(i)).abs() > 0.02 {
                    return true;
                }
            }
            false
        }

        /// Start the single shared timer if needed; snap if reduced-motion.
        fn ensure_timer(&mut self) {
            if !self.animations {
                self.snap_animations();
                return;
            }
            if self.animating() && !self.timer_on {
                self.last_tick = now_ms_f();
                // Raise timer resolution to 1 ms ONLY while animating
                // (restored on settle) so frames pace evenly; 8 ms tick
                // + QPC dt + DwmFlush = vsync-aligned, jitter-free.
                unsafe {
                    timeBeginPeriod(1);
                    SetTimer(self.hwnd, ANIM_TIMER_ID, 8, std::ptr::null_mut());
                }
                self.timer_on = true;
            }
        }

        fn snap_animations(&mut self) {
            for i in 0..self.buttons.len() {
                if let Some(t) = self.toggle_target(i) {
                    self.toggle_pos[i] = t;
                }
                self.hover_pos[i] = self.hover_target(i);
            }
            self.undo_hover = if self.hover_id == ID_UNDO { 1.0 } else { 0.0 };
            self.sidebar_pos = self.sidebar_target();
            self.sidebar_hover_a = if self.sidebar_hover >= 0 { 1.0 } else { 0.0 };
            self.status_a = 1.0;
            self.intro_start = 0;
            self.scroll_pos = self.scroll_target as f32;
            self.scroll = self.scroll_target;
            self.toggle_vel.fill(0.0);
            self.search_a = if self.search_focus { 1.0 } else { 0.0 };
            self.menu_a = 1.0;
            if self.progress_row.is_some() && now_ms().saturating_sub(self.progress_start) > 1100 {
                self.progress_row = None;
            }
        }

        /// One animation frame. Repaints only what moved; kills the timer
        /// when settled so idle CPU/memory cost is zero.
        fn on_anim_tick(&mut self) {
            let now = now_ms_f();
            let dt = ((now - self.last_tick) as f32).clamp(0.1, 50.0);
            self.last_tick = now;
            let mut panel_dirty = false;
            let mut sidebar_dirty = false;

            for i in 0..self.buttons.len() {
                let mut dirty = false;
                if let Some(t) = self.toggle_target(i) {
                    // Spring (toggle squash): slight overshoot + settle.
                    let d = t - self.toggle_pos[i];
                    if d.abs() > 0.003 || self.toggle_vel[i].abs() > 0.02 {
                        // Fixed 240 Hz substeps: spring stays stable and
                        // identical regardless of frame jitter.
                        let steps = ((dt / 4.17).ceil() as i32).clamp(1, 12);
                        let dt_s = dt / 1000.0 / steps as f32;
                        for _ in 0..steps {
                            let dd = t - self.toggle_pos[i];
                            let accel = 380.0 * dd - 30.0 * self.toggle_vel[i];
                            self.toggle_vel[i] += accel * dt_s;
                            self.toggle_pos[i] += self.toggle_vel[i] * dt_s;
                        }
                        if (t - self.toggle_pos[i]).abs() <= 0.003
                            && self.toggle_vel[i].abs() <= 0.05
                        {
                            self.toggle_pos[i] = t;
                            self.toggle_vel[i] = 0.0;
                        }
                        dirty = true;
                    }
                }
                let ht = self.hover_target(i);
                let hd = ht - self.hover_pos[i];
                if hd.abs() > 0.02 {
                    self.hover_pos[i] += hd * approach(dt, 34.0); // ~100ms fade
                    if (ht - self.hover_pos[i]).abs() <= 0.02 {
                        self.hover_pos[i] = ht;
                    }
                    dirty = true;
                    panel_dirty = true; // card hover shade follows
                }
                if dirty && i < self.rows.len() {
                    unsafe {
                        InvalidateRect(self.buttons[i].action, std::ptr::null(), 0);
                        if self.rows[i].secondary_label.is_some() {
                            InvalidateRect(self.buttons[i].secondary, std::ptr::null(), 0);
                        }
                    }
                }
            }
            let undo_t = if self.hover_id == ID_UNDO { 1.0 } else { 0.0 };
            if (undo_t - self.undo_hover).abs() > 0.02 {
                self.undo_hover += (undo_t - self.undo_hover) * approach(dt, 34.0);
                unsafe { InvalidateRect(self.undo_btn, std::ptr::null(), 0) };
            }
            let sb_t = self.sidebar_target();
            if (sb_t - self.sidebar_pos).abs() > 0.01 {
                self.sidebar_pos += (sb_t - self.sidebar_pos) * approach(dt, 52.0);
                if (sb_t - self.sidebar_pos).abs() <= 0.01 {
                    self.sidebar_pos = sb_t;
                }
                sidebar_dirty = true;
            }
            let sbh_t = if self.sidebar_hover >= 0 { 1.0 } else { 0.0 };
            if (sbh_t - self.sidebar_hover_a).abs() > 0.02 {
                self.sidebar_hover_a += (sbh_t - self.sidebar_hover_a) * approach(dt, 34.0);
                sidebar_dirty = true;
            }
            if sidebar_dirty {
                unsafe { InvalidateRect(self.sidebar, std::ptr::null(), 0) };
            }
            if self.status_a < 0.99 {
                self.status_a += (1.0 - self.status_a) * approach(dt, 70.0);
                if self.status_a >= 0.99 {
                    self.status_a = 1.0;
                }
                self.invalidate_status();
            }
            if !self.intro_done() {
                panel_dirty = true;
                self.layout_rows(); // buttons slide with their cards
                for (i, b) in self.buttons.iter().enumerate() {
                    if i < self.rows.len() {
                        unsafe {
                            InvalidateRect(b.action, std::ptr::null(), 0);
                            if self.rows[i].secondary_label.is_some() {
                                InvalidateRect(b.secondary, std::ptr::null(), 0);
                            }
                        }
                    }
                }
            } else if self.intro_start != 0 {
                self.intro_start = 0;
                panel_dirty = true;
                self.layout_rows();
                for (i, b) in self.buttons.iter().enumerate() {
                    if i < self.rows.len() {
                        unsafe { InvalidateRect(b.action, std::ptr::null(), 0) };
                    }
                }
            }
            if (self.scroll_target as f32 - self.scroll_pos).abs() > 0.5 {
                self.scroll_pos +=
                    (self.scroll_target as f32 - self.scroll_pos) * approach(dt, 58.0);
                if (self.scroll_target as f32 - self.scroll_pos).abs() <= 0.5 {
                    self.scroll_pos = self.scroll_target as f32;
                }
                self.scroll = self.scroll_pos.round() as i32;
                self.update_scroll();
                self.layout_rows();
                panel_dirty = true;
            }
            // Search expand: pill grows left from its fixed right edge.
            let search_t = if self.search_focus { 1.0 } else { 0.0 };
            if (search_t - self.search_a).abs() > 0.02 {
                self.search_a += (search_t - self.search_a) * approach(dt, 46.0);
                if (search_t - self.search_a).abs() <= 0.02 {
                    self.search_a = search_t;
                }
                self.layout_search();
                let mut cr = Rect::default();
                unsafe { GetClientRect(self.hwnd, &mut cr) };
                let mut pill = self.search_pill(cr.right - cr.left);
                pill.left -= self.s(120); // cover the expansion sweep
                pill.top -= self.s(4);
                pill.bottom += self.s(4);
                unsafe { InvalidateRect(self.hwnd, &pill, 0) };
            }
            // Preset button-to-progress: ~450ms sweep, then Done, then back.
            if let Some(row) = self.progress_row {
                if let Some(b) = self.buttons.get(row) {
                    unsafe { InvalidateRect(b.action, std::ptr::null(), 0) };
                }
                if now_ms().saturating_sub(self.progress_start) > 1100 {
                    self.progress_row = None;
                    if let Some(b) = self.buttons.get(row) {
                        unsafe { InvalidateRect(b.action, std::ptr::null(), 0) };
                    }
                }
            }
            // Origin-aware menu grows from the enum button rect.
            if self.menu_open && self.menu_a < 0.99 {
                self.menu_a += (1.0 - self.menu_a) * approach(dt, 44.0);
                if self.menu_a >= 0.99 {
                    self.menu_a = 1.0;
                }
                self.layout_menu();
                unsafe { InvalidateRect(self.menu, std::ptr::null(), 0) };
            }
            if panel_dirty {
                unsafe { InvalidateRect(self.panel, std::ptr::null(), 0) };
            }
            if !self.animating() && self.timer_on {
                unsafe {
                    KillTimer(self.hwnd, ANIM_TIMER_ID);
                    timeEndPeriod(1); // back to default: idle cost zero
                }
                self.timer_on = false;
            } else if self.timer_on {
                // Pace to the compositor's vsync so painted frames are
                // presented evenly instead of tearing mid-refresh.
                unsafe { DwmFlush() };
            }
        }

        fn current_category(&self) -> String {
            let sel = unsafe { SendMessageW(self.sidebar, LB_GETCURSEL, 0, 0) };
            if sel < 0 {
                "All".to_string()
            } else {
                self.categories
                    .get(sel as usize)
                    .cloned()
                    .unwrap_or_else(|| "All".to_string())
            }
        }

        fn search_text(&self) -> String {
            let mut buf = vec![0u16; 256];
            let n = unsafe { GetWindowTextW(self.search_edit, buf.as_mut_ptr(), 256) };
            if n <= 0 {
                String::new()
            } else {
                String::from_utf16_lossy(&buf[..n as usize])
            }
        }

        /// (action_label, toggle_on) for a setting's current live state.
        fn setting_face(&self, s: &rusty_settings::model::Setting) -> (String, Option<bool>) {
            let state = self.engine.state(s).unwrap_or(State::Unknown);
            match s.kind {
                SettingKind::Toggle => (
                    match state {
                        State::On => "ON".to_string(),
                        State::Off => "OFF".to_string(),
                        _ => state.to_string(),
                    },
                    Some(state == State::On),
                ),
                SettingKind::Enum => {
                    let label = match &state {
                        State::Enum(id) => s
                            .options
                            .iter()
                            .find(|o| &o.id == id)
                            .map(|o| o.label.clone())
                            .unwrap_or_else(|| id.clone()),
                        _ => "Choose…".to_string(),
                    };
                    (label, None)
                }
                SettingKind::Link => ("Open".to_string(), None),
            }
        }

        fn build_rows(&mut self) {
            let category = self.current_category();
            let query = self.search_text();
            let mut rows = Vec::new();
            if category == "History" {
                for b in self.engine.history.batches.iter().rev() {
                    rows.push(Row {
                        kind: RowKind::History(b.id),
                        title: format!("#{} {}", b.id, b.description),
                        group: "History".to_string(),
                        group_first: false,
                        group_last: false,
                        subtitle: format!(
                            "{} value(s){}",
                            b.changes.len(),
                            if b.undone { " — already undone" } else { "" }
                        ),
                        action_label: if b.undone { "Undone" } else { "Undo" }.to_string(),
                        secondary_label: None,
                        toggle_on: None,
                        enabled: !b.undone,
                        gated: false,
                        is_enum: false,
                    });
                }
                if rows.is_empty() {
                    rows.push(Row {
                        kind: RowKind::Tool("none".to_string()),
                        title: "No changes yet".to_string(),
                        group: "History".to_string(),
                        group_first: false,
                        group_last: false,
                        subtitle: "Every change you make appears here with its own Undo."
                            .to_string(),
                        action_label: "OK".to_string(),
                        secondary_label: None,
                        toggle_on: None,
                        enabled: false,
                        gated: false,
                        is_enum: false,
                    });
                }
            } else if category == "Tools" {
                for (id, title, sub, label) in [
                    (
                        "profile-export",
                        "Export profile",
                        "Save all current toggle/enum states to a JSON file.",
                        "Export",
                    ),
                    (
                        "profile-import",
                        "Import profile",
                        "Apply a profile JSON as one undoable batch.",
                        "Import",
                    ),
                ] {
                    rows.push(Row {
                        kind: RowKind::Tool(id.to_string()),
                        title: title.to_string(),
                        group: "Tools".to_string(),
                        group_first: false,
                        group_last: false,
                        subtitle: sub.to_string(),
                        action_label: label.to_string(),
                        secondary_label: None,
                        toggle_on: None,
                        enabled: true,
                        gated: false,
                        is_enum: false,
                    });
                }
            } else if category == "Presets" {
                for p in &self.engine.catalog.presets {
                    if !query.is_empty() && !p.title.to_lowercase().contains(&query.to_lowercase())
                    {
                        continue;
                    }
                    rows.push(Row {
                        kind: RowKind::Preset(p.id.clone()),
                        title: p.title.clone(),
                        group: "Presets".to_string(),
                        group_first: false,
                        group_last: false,
                        subtitle: p.description.clone(),
                        action_label: "Apply".to_string(),
                        secondary_label: Some("Preview".to_string()),
                        toggle_on: None,
                        enabled: true,
                        gated: false,
                        is_enum: false,
                    });
                }
            } else {
                let mut settings: Vec<_> = if query.trim().is_empty() {
                    self.engine.catalog.settings.iter().collect()
                } else {
                    search(&self.engine.catalog, &query)
                };
                if !query.trim().is_empty() {
                    // Group search hits by category (first-appearance
                    // order, rank kept inside each group) so the grouped
                    // inset list stays coherent while searching.
                    let mut cat_rank: Vec<String> = Vec::new();
                    for st in &settings {
                        if !cat_rank.contains(&st.category) {
                            cat_rank.push(st.category.clone());
                        }
                    }
                    settings.sort_by_key(|st| {
                        cat_rank.iter().position(|c| c == &st.category).unwrap_or(0)
                    });
                }
                let fav_ids = self.favourites.ids.clone();
                let rec_ids = recent_ids(&self.engine.history, 20);
                if category == "Favourites" || category == "Recent" {
                    let order = if category == "Favourites" {
                        &fav_ids
                    } else {
                        &rec_ids
                    };
                    settings.retain(|st| order.contains(&st.id));
                    settings.sort_by_key(|st| order.iter().position(|i| i == &st.id).unwrap_or(0));
                }
                for s in settings {
                    if category != "All"
                        && category != "Favourites"
                        && category != "Recent"
                        && s.category != category
                    {
                        continue;
                    }
                    let applies = s.applies_to_build(self.engine.windows_build);
                    let (action_label, toggle_on) = self.setting_face(s);
                    let mut subtitle = s.description.clone();
                    if s.risk != rusty_settings::model::Risk::Safe {
                        subtitle.push_str(&format!(" [{}]", s.risk));
                    }
                    rows.push(Row {
                        kind: RowKind::Setting(s.id.clone()),
                        title: s.title.clone(),
                        group: s.category.clone(),
                        group_first: false,
                        group_last: false,
                        subtitle,
                        action_label,
                        secondary_label: Some(
                            if self.favourites.contains(&s.id) {
                                "Pinned"
                            } else {
                                "Pin"
                            }
                            .to_string(),
                        ),
                        toggle_on,
                        enabled: applies,
                        gated: !applies,
                        is_enum: s.kind == SettingKind::Enum,
                    });
                }
            }
            // Mark group boundaries + precompute grouped layout tops:
            // [section header][group container rows][whitespace]...
            let n = rows.len();
            for i in 0..n {
                rows[i].group_first = i == 0 || rows[i - 1].group != rows[i].group;
                rows[i].group_last = i + 1 == n || rows[i + 1].group != rows[i].group;
            }
            self.rows = rows;
            self.row_tops.clear();
            let mut y = self.s(4);
            for row in &self.rows {
                if row.group_first {
                    y += self.section_h();
                }
                self.row_tops.push(y);
                y += self.row_h();
                if row.group_last {
                    y += self.group_gap();
                }
            }
            self.scroll = 0;
            self.scroll_pos = 0.0;
            self.scroll_target = 0;
            self.sync_buttons();
            // New row set: toggles snap to their state (no fake flipping),
            // the list itself fades/slides in once.
            for i in 0..self.buttons.len() {
                if let Some(t) = self.toggle_target(i) {
                    self.toggle_pos[i] = t;
                }
            }
            self.intro_start = if self.animations && !self.rows.is_empty() {
                now_ms()
            } else {
                0
            };
            self.update_scroll();
            self.layout_rows();
            unsafe { InvalidateRect(self.panel, std::ptr::null(), 0) };
            self.ensure_timer();
        }

        /// Grow the button pool if needed, then show/hide/label in place.
        fn sync_buttons(&mut self) {
            while self.buttons.len() < self.rows.len() {
                let i = self.buttons.len();
                let button_class = win::wide("BUTTON");
                let action = create_control(
                    &button_class,
                    "",
                    WS_CHILD | WS_TABSTOP | BS_OWNERDRAW | WS_CLIPSIBLINGS,
                    self.panel,
                    ID_ACTION_BASE + i,
                    self.instance,
                );
                let secondary = create_control(
                    &button_class,
                    "",
                    WS_CHILD | WS_TABSTOP | BS_OWNERDRAW | WS_CLIPSIBLINGS,
                    self.panel,
                    ID_SECONDARY_BASE + i,
                    self.instance,
                );
                unsafe {
                    subclass_button(action);
                    subclass_button(secondary);
                }
                self.buttons.push(RowButtons { action, secondary });
                self.toggle_pos.push(0.0);
                self.toggle_vel.push(0.0);
                self.hover_pos.push(0.0);
            }
            for (i, b) in self.buttons.iter().enumerate() {
                unsafe {
                    match self.rows.get(i) {
                        Some(row) => {
                            let w = win::wide(&row.action_label);
                            SetWindowTextW(b.action, w.as_ptr());
                            EnableWindow(b.action, row.enabled as i32);
                            ShowWindow(b.action, SW_SHOW);
                            match &row.secondary_label {
                                Some(label) => {
                                    let w = win::wide(label);
                                    SetWindowTextW(b.secondary, w.as_ptr());
                                    ShowWindow(b.secondary, SW_SHOW);
                                }
                                None => {
                                    ShowWindow(b.secondary, SW_HIDE);
                                }
                            }
                        }
                        None => {
                            ShowWindow(b.action, SW_HIDE);
                            ShowWindow(b.secondary, SW_HIDE);
                        }
                    }
                }
            }
        }

        /// Update ONE row's face from live state; repaint only its button.
        fn refresh_row(&mut self, index: usize) {
            let Some(RowKind::Setting(id)) = self.rows.get(index).map(|r| r.kind.clone()) else {
                return;
            };
            let Some(setting) = self.engine.catalog.get(&id).cloned() else {
                return;
            };
            let (label, toggle_on) = self.setting_face(&setting);
            if let Some(row) = self.rows.get_mut(index) {
                if row.action_label == label && row.toggle_on == toggle_on {
                    return;
                }
                row.action_label = label.clone();
                row.toggle_on = toggle_on;
            }
            if let Some(b) = self.buttons.get(index) {
                unsafe {
                    let w = win::wide(&label);
                    SetWindowTextW(b.action, w.as_ptr());
                    InvalidateRect(b.action, std::ptr::null(), 0);
                }
            }
            // toggle_pos still holds the old value: timer slides it across.
            self.ensure_timer();
        }

        /// Preset/undo: refresh every visible row face in place; only
        /// buttons whose state actually changed repaint.
        fn refresh_all_rows(&mut self) {
            for i in 0..self.rows.len() {
                self.refresh_row(i);
            }
        }

        fn content_height(&self) -> i32 {
            match self.row_tops.last() {
                None => self.s(16),
                Some(top) => top + self.row_h() + self.group_gap() + self.s(8),
            }
        }

        fn panel_size(&self) -> (i32, i32) {
            let mut r = Rect::default();
            unsafe { GetClientRect(self.panel, &mut r) };
            (r.right - r.left, r.bottom - r.top)
        }

        fn update_scroll(&mut self) {
            let (_, h) = self.panel_size();
            let max_scroll = (self.content_height() - h).max(0);
            self.scroll = self.scroll.clamp(0, max_scroll);
            self.scroll_target = self.scroll_target.clamp(0, max_scroll);
            let info = ScrollInfo {
                size: std::mem::size_of::<ScrollInfo>() as u32,
                mask: SIF_RANGE | SIF_PAGE | SIF_POS,
                min: 0,
                max: self.content_height(),
                page: h.max(0) as u32,
                pos: self.scroll,
                track_pos: 0,
            };
            unsafe { SetScrollInfo(self.panel, SB_VERT, &info, 1) };
        }

        fn row_top(&self, i: usize) -> i32 {
            let intro_off = ((1.0 - self.intro_p(i)) * self.s(14) as f32).round() as i32;
            self.row_tops.get(i).copied().unwrap_or(0) - self.scroll + intro_off
        }
        /// Group container rect (panel coords) for the group containing
        /// row i, plus its first/last row indices.
        fn group_rect(&self, i: usize, w: i32) -> (Rect, usize, usize) {
            let mut first = i;
            while first > 0 && !self.rows[first].group_first {
                first -= 1;
            }
            let mut last = i;
            while last + 1 < self.rows.len() && !self.rows[last].group_last {
                last += 1;
            }
            (
                Rect {
                    left: self.s(16),
                    top: self.row_top(first),
                    right: w - self.s(16),
                    bottom: self.row_top(last) + self.row_h(),
                },
                first,
                last,
            )
        }

        fn layout_rows(&self) {
            let (w, _) = self.panel_size();
            let btn_w = self.s(158);
            let btn2_w = self.s(92);
            let btn_h = self.s(40);
            for (i, b) in self.buttons.iter().enumerate() {
                if i >= self.rows.len() {
                    break;
                }
                let y = self.row_top(i) + (self.row_h() - btn_h) / 2;
                let action_x = w - btn_w - self.s(36);
                unsafe {
                    MoveWindow(b.action, action_x, y, btn_w, btn_h, 1);
                    if self.rows[i].secondary_label.is_some() {
                        MoveWindow(
                            b.secondary,
                            action_x - btn2_w - self.s(8),
                            y,
                            btn2_w,
                            btn_h,
                            1,
                        );
                    }
                }
            }
        }

        fn layout_main(&mut self) {
            let mut r = Rect::default();
            unsafe { GetClientRect(self.hwnd, &mut r) };
            let (w, h) = (r.right - r.left, r.bottom - r.top);
            let side_w = self.s(224);
            let top = self.s(104);
            unsafe {
                self.layout_search_in(w);
                MoveWindow(
                    self.undo_btn,
                    w - self.s(140),
                    self.s(26),
                    self.s(116),
                    self.s(38),
                    1,
                );
                MoveWindow(
                    self.sidebar,
                    self.s(20),
                    top,
                    side_w,
                    (h - top - self.s(96)).max(50),
                    1,
                );
                MoveWindow(
                    self.footer_ctl,
                    self.s(32),
                    h - self.s(80),
                    side_w - self.s(16),
                    self.s(20),
                    1,
                );
                MoveWindow(
                    self.panel,
                    self.s(20) + side_w + self.s(16),
                    top,
                    (w - side_w - self.s(60)).max(100),
                    (h - top - self.s(60)).max(50),
                    1,
                );
                MoveWindow(
                    self.status,
                    self.s(24),
                    h - self.s(44),
                    (w - self.s(48)).max(50),
                    self.s(32),
                    1,
                );
            }
            self.update_scroll();
            self.layout_rows();
        }

        /// Search pill geometry: right edge fixed, expands left on focus.
        fn search_pill(&self, win_w: i32) -> Rect {
            let right = win_w - self.s(152);
            let width = self.s(256) + (self.s(104) as f32 * ease_out_cubic(self.search_a)) as i32;
            Rect {
                left: right - width,
                top: self.s(26),
                right,
                bottom: self.s(64),
            }
        }
        fn layout_search_in(&self, win_w: i32) {
            let pill = self.search_pill(win_w);
            unsafe {
                MoveWindow(
                    self.search_edit,
                    pill.left + self.s(38),
                    self.s(33),
                    (pill.right - pill.left - self.s(48)).max(40),
                    self.s(22),
                    1,
                );
            }
        }
        fn layout_search(&self) {
            let mut r = Rect::default();
            unsafe { GetClientRect(self.hwnd, &mut r) };
            self.layout_search_in(r.right - r.left);
        }

        fn menu_item_h(&self) -> i32 {
            self.s(38)
        }
        fn layout_menu(&self) {
            let a = ease_out_cubic(self.menu_a);
            let lerp_i = |x: i32, y: i32| x + ((y - x) as f32 * a).round() as i32;
            let (x, y) = (
                lerp_i(self.menu_from.left, self.menu_to.left),
                lerp_i(self.menu_from.top, self.menu_to.top),
            );
            let w = lerp_i(
                self.menu_from.right - self.menu_from.left,
                self.menu_to.right - self.menu_to.left,
            );
            let h = lerp_i(
                self.menu_from.bottom - self.menu_from.top,
                self.menu_to.bottom - self.menu_to.top,
            );
            unsafe { MoveWindow(self.menu, x, y, w.max(40), h.max(30), 1) };
        }
        /// Origin-aware enum menu: grows/fades out of the clicked button.
        fn open_enum_menu(&mut self, index: usize, setting: &rusty_settings::model::Setting) {
            let state = self.engine.state(setting).unwrap_or(State::Unknown);
            self.menu_options = setting
                .options
                .iter()
                .map(|o| (o.id.clone(), o.label.clone()))
                .collect();
            self.menu_current = match &state {
                State::Enum(cur) => setting
                    .options
                    .iter()
                    .position(|o| &o.id == cur)
                    .map(|p| p as i32)
                    .unwrap_or(-1),
                _ => -1,
            };
            self.menu_hover = self.menu_current;
            self.menu_row = index;
            self.menu_setting = setting.id.clone();
            let btn = self.buttons[index].action;
            let mut br = Rect::default();
            unsafe { GetWindowRect(btn, &mut br) };
            let menu_w = (br.right - br.left).max(self.s(248));
            let menu_h = self.menu_options.len() as i32 * self.menu_item_h() + self.s(16);
            // Grow downward from the button, right-aligned with it.
            self.menu_from = br;
            self.menu_to = Rect {
                left: br.right - menu_w,
                top: br.bottom + self.s(6),
                right: br.right,
                bottom: br.bottom + self.s(6) + menu_h,
            };
            self.menu_a = if self.animations { 0.0 } else { 1.0 };
            self.menu_open = true;
            self.layout_menu();
            unsafe {
                ShowWindow(self.menu, SW_SHOW);
                SetFocus(self.menu);
                SetCapture(self.menu);
                InvalidateRect(self.menu, std::ptr::null(), 0);
            }
            self.ensure_timer();
        }
        fn close_menu(&mut self) {
            if !self.menu_open {
                return;
            }
            self.menu_open = false;
            unsafe {
                ReleaseCapture();
                ShowWindow(self.menu, SW_HIDE);
                if let Some(b) = self.buttons.get(self.menu_row) {
                    SetFocus(b.action);
                }
            }
        }
        fn choose_menu(&mut self, idx: i32) {
            if idx < 0 || idx as usize >= self.menu_options.len() {
                self.close_menu();
                return;
            }
            let (opt_id, _) = self.menu_options[idx as usize].clone();
            let setting_id = self.menu_setting.clone();
            let row = self.menu_row;
            self.close_menu();
            match self.engine.apply_setting(&setting_id, &opt_id, false) {
                Ok(o) => {
                    if rusty_settings::is_theme_setting(&setting_id) {
                        win::notify_setting_change();
                    }
                    self.set_status(&outcome_text(&o));
                    self.refresh_row(row);
                }
                Err(e) => self.set_status(&format!("Error: {e}")),
            }
        }
        fn paint_menu(&self, hdc: Hdc) {
            let mut r = Rect::default();
            unsafe { GetClientRect(self.menu, &mut r) };
            let (w, h) = (r.right, r.bottom);
            if w <= 0 || h <= 0 {
                return;
            }
            let a = ease_out_cubic(self.menu_a);
            let fade = |c: u32| lerp_color(col_bg(), c, a);
            unsafe {
                let mem = CreateCompatibleDC(hdc);
                let bmp = CreateCompatibleBitmap(hdc, w, h);
                let old_bmp = SelectObject(mem, bmp);
                FillRect(mem, &r, self.brush_bg);
                SetBkMode(mem, 1);
                let card = Rect {
                    left: 1,
                    top: 1,
                    right: w - 1,
                    bottom: h - 1,
                };
                // Frosted card (simulated) + soft shadow strip
                let shb = CreateSolidBrush(fade(col_shadow()));
                let shadow = Rect {
                    left: card.left + self.s(2),
                    top: card.top + self.s(4),
                    right: card.right + self.s(2),
                    bottom: card.bottom + self.s(4),
                };
                FillRect(mem, &shadow, shb);
                DeleteObject(shb);
                let bb = CreateSolidBrush(fade(rgb(50, 46, 41)));
                let bp = CreatePen(0, 1, fade(col_hairline()));
                let ob = SelectObject(mem, bb);
                let op = SelectObject(mem, bp);
                RoundRect(
                    mem,
                    card.left,
                    card.top,
                    card.right,
                    card.bottom,
                    self.s(16),
                    self.s(16),
                );
                SelectObject(mem, ob);
                SelectObject(mem, op);
                DeleteObject(bb);
                DeleteObject(bp);
                // light top edge (frosted glass cue)
                let edge = Rect {
                    left: card.left + self.s(16),
                    top: card.top + 1,
                    right: card.right - self.s(16),
                    bottom: card.top + 2,
                };
                let eb = CreateSolidBrush(fade(rgb(84, 78, 69)));
                FillRect(mem, &edge, eb);
                DeleteObject(eb);
                let item_h = self.menu_item_h();
                for (i, (_, label)) in self.menu_options.iter().enumerate() {
                    let slide = ((1.0 - a) * self.s(10) as f32) as i32;
                    let top = self.s(8) + i as i32 * item_h + slide;
                    let ir = Rect {
                        left: self.s(8),
                        top,
                        right: w - self.s(8),
                        bottom: top + item_h - self.s(4),
                    };
                    if i > 0 {
                        let sep = Rect {
                            left: ir.left + self.s(36),
                            top: ir.top - self.s(2),
                            right: ir.right - self.s(10),
                            bottom: ir.top - self.s(2) + 1,
                        };
                        let sb2 = CreateSolidBrush(fade(col_hairline()));
                        FillRect(mem, &sep, sb2);
                        DeleteObject(sb2);
                    }
                    if self.menu_hover == i as i32 {
                        let hb = CreateSolidBrush(fade(rgb(70, 64, 56)));
                        let hp = CreatePen(0, 1, fade(rgb(70, 64, 56)));
                        let ob = SelectObject(mem, hb);
                        let op = SelectObject(mem, hp);
                        RoundRect(
                            mem,
                            ir.left,
                            ir.top,
                            ir.right,
                            ir.bottom,
                            self.s(10),
                            self.s(10),
                        );
                        SelectObject(mem, ob);
                        SelectObject(mem, op);
                        DeleteObject(hb);
                        DeleteObject(hp);
                    }
                    SelectObject(
                        mem,
                        if self.menu_current == i as i32 {
                            self.font_bold
                        } else {
                            self.font
                        },
                    );
                    SetTextColor(mem, fade(col_text()));
                    // checkmark for current option (drawn, font-independent)
                    if self.menu_current == i as i32 {
                        let pen = CreatePen(0, 2, fade(col_accent()));
                        let op = SelectObject(mem, pen);
                        let (cx, cy) = (ir.left + self.s(16), (ir.top + ir.bottom) / 2);
                        MoveToEx(mem, cx - self.s(6), cy, std::ptr::null_mut());
                        LineTo(mem, cx - self.s(1), cy + self.s(5));
                        LineTo(mem, cx + self.s(7), cy - self.s(6));
                        SelectObject(mem, op);
                        DeleteObject(pen);
                    }
                    let wl = win::wide(label);
                    let mut tr = Rect {
                        left: ir.left + self.s(36),
                        top: ir.top,
                        right: ir.right - self.s(10),
                        bottom: ir.bottom,
                    };
                    DrawTextW(
                        mem,
                        wl.as_ptr(),
                        -1,
                        &mut tr,
                        DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS | DT_NOPREFIX,
                    );
                }
                BitBlt(hdc, 0, 0, w, h, mem, 0, 0, 0x00CC_0020);
                SelectObject(mem, old_bmp);
                DeleteObject(bmp);
                DeleteDC(mem);
            }
        }

        fn on_action(&mut self, index: usize, secondary: bool) {
            let Some(row) = self.rows.get(index).cloned_kind() else {
                return;
            };
            match row {
                RowKind::Setting(id) => {
                    if secondary {
                        let pinned = self.favourites.toggle(&id);
                        let path = self.state_dir.join("favourites.json");
                        match self.favourites.save(&path) {
                            Ok(()) => self.set_status(if pinned {
                                "Pinned to Favourites."
                            } else {
                                "Removed from Favourites."
                            }),
                            Err(e) => self.set_status(&format!("Error: {e}")),
                        }
                        if self.current_category() == "Favourites" {
                            self.build_rows();
                        } else if let Some(row) = self.rows.get_mut(index) {
                            row.secondary_label =
                                Some(if pinned { "Pinned" } else { "Pin" }.to_string());
                            if let Some(b) = self.buttons.get(index) {
                                unsafe {
                                    let w = win::wide(if pinned { "Pinned" } else { "Pin" });
                                    SetWindowTextW(b.secondary, w.as_ptr());
                                    InvalidateRect(b.secondary, std::ptr::null(), 0);
                                }
                            }
                        }
                        return;
                    }
                    let Some(setting) = self.engine.catalog.get(&id).cloned() else {
                        return;
                    };
                    if setting.kind == SettingKind::Enum {
                        self.open_enum_menu(index, &setting);
                        return;
                    }
                    let result = match setting.kind {
                        SettingKind::Link => {
                            let uri = setting.uri.clone().unwrap_or_default();
                            win::open_uri(&uri).map(|()| format!("Opened {uri}"))
                        }
                        SettingKind::Toggle => {
                            let state = self.engine.state(&setting).unwrap_or(State::Unknown);
                            let next = if state == State::On { "off" } else { "on" };
                            self.engine
                                .apply_setting(&id, next, false)
                                .map(|o| outcome_text(&o))
                        }
                        SettingKind::Enum => unreachable!("handled by origin menu above"),
                    };
                    match result {
                        Ok(msg) => {
                            // Theme broadcast ONLY for dark mode/transparency.
                            if rusty_settings::is_theme_setting(&id) {
                                win::notify_setting_change();
                            }
                            self.set_status(&msg);
                            self.refresh_row(index);
                        }
                        Err(e) => self.set_status(&format!("Error: {e}")),
                    }
                }
                RowKind::Preset(id) => {
                    if secondary {
                        let Some(preset) = self.engine.catalog.preset(&id).cloned() else {
                            return;
                        };
                        match self.engine.preset_preview(&preset) {
                            Ok(lines) => {
                                let text = format!(
                                    "{}\n\n{}\n\nApply this preset? (One Undo reverses all of it.)",
                                    preset.description,
                                    lines.join("\n")
                                );
                                let wtext = win::wide(&text);
                                let wcap = win::wide(&format!("Rusty Settings — {}", preset.title));
                                let rc = unsafe {
                                    MessageBoxW(
                                        self.hwnd,
                                        wtext.as_ptr(),
                                        wcap.as_ptr(),
                                        MB_OKCANCEL | MB_ICONINFORMATION,
                                    )
                                };
                                if rc != IDOK {
                                    self.set_status("Preset preview closed; nothing changed.");
                                    return;
                                }
                            }
                            Err(e) => {
                                self.set_status(&format!("Error: {e}"));
                                return;
                            }
                        }
                    }
                    let theme = self
                        .engine
                        .catalog
                        .preset(&id)
                        .map(|p| {
                            p.actions
                                .iter()
                                .any(|a| rusty_settings::is_theme_setting(&a.setting))
                        })
                        .unwrap_or(false);
                    match self.engine.apply_preset(&id, false) {
                        Ok(o) => {
                            if theme {
                                win::notify_setting_change();
                            }
                            self.set_status(&outcome_text(&o));
                            self.refresh_all_rows();
                            // Button-to-progress visual (apply already
                            // done synchronously above; this is feedback).
                            self.progress_row = Some(index);
                            self.progress_start = now_ms();
                            if let Some(b) = self.buttons.get(index) {
                                unsafe { InvalidateRect(b.action, std::ptr::null(), 0) };
                            }
                            self.ensure_timer();
                        }
                        Err(e) => self.set_status(&format!("Error: {e}")),
                    }
                }
                RowKind::History(batch_id) => match self.engine.undo_batch(batch_id) {
                    Ok(o) => {
                        self.set_status(&outcome_text(&o));
                        self.build_rows();
                    }
                    Err(e) => self.set_status(&format!("Undo: {e}")),
                },
                RowKind::Tool(id) => self.on_tool(&id),
            }
        }

        fn on_tool(&mut self, id: &str) {
            match id {
                "profile-export" => {
                    if let Some(path) = file_dialog(self.hwnd, true) {
                        let prof = rusty_settings::profile::export(&self.engine);
                        let n = prof.settings.len();
                        match rusty_settings::profile::save(&prof, &path) {
                            Ok(()) => self.set_status(&format!(
                                "Exported {n} setting(s) to {}",
                                path.display()
                            )),
                            Err(e) => self.set_status(&format!("Error: {e}")),
                        }
                    }
                }
                "profile-import" => {
                    if let Some(path) = file_dialog(self.hwnd, false) {
                        match rusty_settings::profile::load(&path).and_then(|prof| {
                            rusty_settings::profile::import(&mut self.engine, &prof)
                        }) {
                            Ok((o, skipped)) => {
                                self.set_status(&format!(
                                    "{} ({} skipped)",
                                    outcome_text(&o),
                                    skipped.len()
                                ));
                                self.refresh_all_rows();
                            }
                            Err(e) => self.set_status(&format!("Error: {e}")),
                        }
                    }
                }
                _ => {}
            }
        }

        fn on_undo(&mut self) {
            let theme = self
                .engine
                .history
                .last_undoable()
                .map(|b| {
                    b.changes
                        .iter()
                        .any(|c| rusty_settings::is_theme_setting(&c.setting_id))
                })
                .unwrap_or(false);
            match self.engine.undo_last() {
                Ok(o) => {
                    if theme {
                        win::notify_setting_change();
                    }
                    self.set_status(&outcome_text(&o));
                    self.refresh_all_rows();
                }
                Err(e) => self.set_status(&format!("Undo: {e}")),
            }
        }

        /// Double-buffered panel paint: Apple-style grouped inset list —
        /// one rounded container per category, hairline separators,
        /// small-caps section headers. Buttons are real child controls
        /// painted by WM_DRAWITEM on top.
        fn paint_panel(&self, hdc: Hdc) {
            let (w, h) = self.panel_size();
            if w <= 0 || h <= 0 {
                return;
            }
            unsafe {
                let mem = CreateCompatibleDC(hdc);
                let bmp = CreateCompatibleBitmap(hdc, w, h);
                let old_bmp = SelectObject(mem, bmp);
                let full = Rect {
                    left: 0,
                    top: 0,
                    right: w,
                    bottom: h,
                };
                FillRect(mem, &full, self.brush_bg);
                SetBkMode(mem, 1); // TRANSPARENT

                let btn_w = self.s(158);
                let corner = self.s(18);
                let mut i = 0;
                while i < self.rows.len() {
                    let (group, first, last) = self.group_rect(i, w);
                    i = last + 1;
                    if group.bottom < -self.section_h() || group.top - self.section_h() > h {
                        continue;
                    }
                    let p = self.intro_p(first);
                    let fade = |c: u32| lerp_color(col_bg(), c, p);

                    // Section header: letterspaced small-caps, quiet grey
                    SelectObject(mem, self.font_eyebrow);
                    SetTextColor(mem, fade(col_muted()));
                    let header: String = self.rows[first]
                        .group
                        .to_uppercase()
                        .chars()
                        .flat_map(|c| [c, '\u{2009}'])
                        .collect();
                    let wh = win::wide(header.trim_end());
                    let mut hr = Rect {
                        left: group.left + self.s(6),
                        top: group.top - self.section_h() + self.s(8),
                        right: group.right,
                        bottom: group.top - self.s(6),
                    };
                    DrawTextW(
                        mem,
                        wh.as_ptr(),
                        -1,
                        &mut hr,
                        DT_LEFT | DT_BOTTOM | DT_SINGLELINE | DT_NOPREFIX,
                    );

                    // Soft shadow (offset dark rounded rect, no blur)
                    let sh = CreateSolidBrush(fade(col_shadow()));
                    let shp = CreatePen(0, 1, fade(col_shadow()));
                    let ob = SelectObject(mem, sh);
                    let op = SelectObject(mem, shp);
                    RoundRect(
                        mem,
                        group.left,
                        group.top + self.s(3),
                        group.right,
                        group.bottom + self.s(3),
                        corner,
                        corner,
                    );
                    SelectObject(mem, ob);
                    SelectObject(mem, op);
                    DeleteObject(sh);
                    DeleteObject(shp);

                    // Group container: gentle vertical gradient clipped
                    // to continuous-looking rounded corners + hairline.
                    let rgn = CreateRoundRectRgn(
                        group.left,
                        group.top,
                        group.right + 1,
                        group.bottom + 1,
                        corner,
                        corner,
                    );
                    SelectClipRgn(mem, rgn);
                    let gb = CreateSolidBrush(fade(col_card()));
                    FillRect(mem, &group, gb);
                    DeleteObject(gb);
                    // Row hover highlight inside the group (clipped, so
                    // first/last rows keep the container corners)
                    for j in first..=last {
                        let hover_a = self.hover_pos.get(j).copied().unwrap_or(0.0);
                        if hover_a > 0.02 {
                            let rt = self.row_top(j);
                            let rr = Rect {
                                left: group.left,
                                top: rt,
                                right: group.right,
                                bottom: rt + self.row_h(),
                            };
                            let col = fade(lerp_color(col_card(), col_card_hover(), hover_a));
                            let b = CreateSolidBrush(col);
                            FillRect(mem, &rr, b);
                            DeleteObject(b);
                        }
                    }
                    SelectClipRgn(mem, std::ptr::null_mut());
                    DeleteObject(rgn);
                    let pen = CreatePen(0, 1, fade(col_hairline()));
                    let hollow = GetStockObject(5);
                    let ob = SelectObject(mem, hollow);
                    let op = SelectObject(mem, pen);
                    RoundRect(
                        mem,
                        group.left,
                        group.top,
                        group.right,
                        group.bottom,
                        corner,
                        corner,
                    );
                    SelectObject(mem, ob);
                    SelectObject(mem, op);
                    DeleteObject(pen);

                    // Rows: hairline separators (inset), title, subtitle
                    for j in first..=last {
                        let row = &self.rows[j];
                        let top = self.row_top(j);
                        if top + self.row_h() < 0 || top > h {
                            continue;
                        }
                        let rp = self.intro_p(j);
                        let rfade = |c: u32| lerp_color(col_bg(), c, rp);
                        let has_secondary = row.secondary_label.is_some();
                        let text_left = group.left + self.s(20);
                        let mut text_right =
                            w - btn_w - self.s(48) - if has_secondary { self.s(100) } else { 0 };
                        if !row.group_last {
                            let sep = Rect {
                                left: text_left,
                                top: top + self.row_h() - 1,
                                right: group.right - self.s(20),
                                bottom: top + self.row_h(),
                            };
                            let b = CreateSolidBrush(rfade(col_hairline()));
                            FillRect(mem, &sep, b);
                            DeleteObject(b);
                        }
                        // Gated chip: subtle grey pill, top-right of text
                        if row.gated {
                            let badge = win::wide("WINDOWS 11 ONLY");
                            SelectObject(mem, self.font_eyebrow);
                            let bw = self.s(124);
                            let br = Rect {
                                left: text_right - bw,
                                top: top + self.s(12),
                                right: text_right,
                                bottom: top + self.s(34),
                            };
                            let bb = CreateSolidBrush(rfade(col_btn()));
                            let bp = CreatePen(0, 1, rfade(col_hairline()));
                            let ob = SelectObject(mem, bb);
                            let op = SelectObject(mem, bp);
                            RoundRect(
                                mem,
                                br.left,
                                br.top,
                                br.right,
                                br.bottom,
                                self.s(22),
                                self.s(22),
                            );
                            SelectObject(mem, ob);
                            SelectObject(mem, op);
                            DeleteObject(bb);
                            DeleteObject(bp);
                            SetTextColor(mem, rfade(col_muted()));
                            let mut btr = br;
                            DrawTextW(
                                mem,
                                badge.as_ptr(),
                                -1,
                                &mut btr,
                                DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
                            );
                            text_right = br.left - self.s(10);
                        }
                        // Title
                        SelectObject(mem, self.font_bold);
                        SetTextColor(
                            mem,
                            rfade(if row.enabled { col_text() } else { col_muted() }),
                        );
                        let wtitle = win::wide(&row.title);
                        let mut tr = Rect {
                            left: text_left,
                            top: top + self.s(12),
                            right: text_right,
                            bottom: top + self.s(38),
                        };
                        DrawTextW(
                            mem,
                            wtitle.as_ptr(),
                            -1,
                            &mut tr,
                            DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS | DT_NOPREFIX,
                        );
                        // Subtitle (wraps, two lines)
                        SelectObject(mem, self.font_small);
                        SetTextColor(mem, rfade(col_muted()));
                        let wsub = win::wide(&row.subtitle);
                        let mut sr = Rect {
                            left: text_left,
                            top: top + self.s(40),
                            right: text_right,
                            bottom: top + self.row_h() - self.s(8),
                        };
                        DrawTextW(
                            mem,
                            wsub.as_ptr(),
                            -1,
                            &mut sr,
                            DT_LEFT | DT_WORDBREAK | DT_NOPREFIX,
                        );
                    }
                }

                if self.rows.is_empty() {
                    draw_gear(mem, w / 2, self.s(120), self.s(34), col_border(), col_bg());
                    SelectObject(mem, self.font_bold);
                    SetTextColor(mem, col_text());
                    let msg = win::wide("No settings match your search");
                    let mut r = Rect {
                        left: self.s(24),
                        top: self.s(172),
                        right: w - self.s(24),
                        bottom: self.s(202),
                    };
                    DrawTextW(
                        mem,
                        msg.as_ptr(),
                        -1,
                        &mut r,
                        DT_CENTER | DT_SINGLELINE | DT_NOPREFIX,
                    );
                    SelectObject(mem, self.font_small);
                    SetTextColor(mem, col_muted());
                    let msg2 = win::wide("Try “dark”, “wifi”, or “right click menu”.");
                    let mut r2 = Rect {
                        left: self.s(24),
                        top: self.s(204),
                        right: w - self.s(24),
                        bottom: self.s(230),
                    };
                    DrawTextW(
                        mem,
                        msg2.as_ptr(),
                        -1,
                        &mut r2,
                        DT_CENTER | DT_SINGLELINE | DT_NOPREFIX,
                    );
                }

                BitBlt(hdc, 0, 0, w, h, mem, 0, 0, 0x00CC_0020); // SRCCOPY
                SelectObject(mem, old_bmp);
                DeleteObject(bmp);
                DeleteDC(mem);
            }
        }
    }

    trait ClonedKind {
        fn cloned_kind(&self) -> Option<RowKind>;
    }
    impl ClonedKind for Option<&Row> {
        fn cloned_kind(&self) -> Option<RowKind> {
            self.map(|r| r.kind.clone())
        }
    }

    fn outcome_text(o: &rusty_settings::engine::ApplyOutcome) -> String {
        let mut s = format!(
            "{} — {} value(s) written & verified (undo batch #{}).",
            o.description, o.changed_values, o.batch_id
        );
        for note in &o.restart_notes {
            s.push(' ');
            s.push_str(note);
        }
        s
    }

    fn create_control(
        class: &[u16],
        text: &str,
        style: u32,
        parent: Hwnd,
        id: usize,
        instance: Hinstance,
    ) -> Hwnd {
        let wtext = win::wide(text);
        unsafe {
            CreateWindowExW(
                0,
                class.as_ptr(),
                wtext.as_ptr(),
                style,
                0,
                0,
                10,
                10,
                parent,
                id as *mut c_void,
                instance,
                std::ptr::null_mut(),
            )
        }
    }

    unsafe fn app_from(hwnd: Hwnd) -> Option<&'static mut App> {
        let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA);
        if ptr == 0 {
            None
        } else {
            Some(&mut *(ptr as *mut App))
        }
    }

    /// Subclass owner-draw buttons only to track hover (mouse move/leave).
    /// Original proc pointer is stored in the button's GWLP_USERDATA.
    unsafe fn subclass_button(hwnd: Hwnd) {
        let orig = SetWindowLongPtrW(
            hwnd,
            GWLP_WNDPROC,
            button_proc as *const () as usize as isize,
        );
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, orig);
    }

    unsafe extern "system" fn button_proc(hwnd: Hwnd, msg: u32, w: Wparam, l: Lparam) -> Lresult {
        let orig = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut c_void;
        if msg == WM_MOUSEMOVE || msg == WM_MOUSELEAVE {
            let parent = GetParent(hwnd);
            let main = if GetDlgCtrlID(hwnd) as usize == ID_UNDO {
                parent
            } else {
                GetParent(parent)
            };
            if let Some(app) = app_from(main) {
                let id = GetDlgCtrlID(hwnd) as usize;
                if msg == WM_MOUSEMOVE {
                    // Magnetic glow: normalized cursor offset in button.
                    let mx = (l & 0xffff) as i16 as i32;
                    let my = ((l >> 16) & 0xffff) as i16 as i32;
                    let mut br = Rect::default();
                    GetClientRect(hwnd, &mut br);
                    let bw = (br.right - br.left).max(1) as f32;
                    let bh = (br.bottom - br.top).max(1) as f32;
                    let nx = ((mx as f32 / bw) * 2.0 - 1.0).clamp(-1.0, 1.0);
                    let ny = ((my as f32 / bh) * 2.0 - 1.0).clamp(-1.0, 1.0);
                    if app.mag_id != id
                        || (app.mag_x - nx).abs() > 0.08
                        || (app.mag_y - ny).abs() > 0.08
                    {
                        app.mag_id = id;
                        app.mag_x = nx;
                        app.mag_y = ny;
                        InvalidateRect(hwnd, std::ptr::null(), 0);
                    }
                    if app.hover_id != id {
                        let old = app.hover_id;
                        app.hover_id = id;
                        let mut tme = TrackMouseEvent {
                            size: std::mem::size_of::<TrackMouseEvent>() as u32,
                            flags: 0x0000_0002, // TME_LEAVE
                            hwnd_track: hwnd,
                            hover_time: 0,
                        };
                        TrackMouseEvent(&mut tme);
                        if old != 0 {
                            invalidate_hover(app, old);
                        }
                        // Hover fade runs on the shared animation timer;
                        // it repaints this button + its card each frame.
                        app.ensure_timer();
                    }
                } else if app.hover_id == id {
                    app.hover_id = 0;
                    if app.mag_id == id {
                        app.mag_id = 0;
                    }
                    app.ensure_timer();
                }
            }
        }
        if msg == WM_KEYDOWN && (w == VK_DOWN || w == VK_UP) {
            // Keyboard-first list navigation: arrows move between row
            // action buttons (Space/Enter activate natively).
            let id = GetDlgCtrlID(hwnd) as usize;
            if id >= ID_ACTION_BASE && id < ID_SECONDARY_BASE {
                let parent = GetParent(hwnd);
                if let Some(app) = app_from(GetParent(parent)) {
                    let cur = id - ID_ACTION_BASE;
                    let next = if w == VK_DOWN {
                        (cur + 1).min(app.rows.len().saturating_sub(1))
                    } else {
                        cur.saturating_sub(1)
                    };
                    if let Some(b) = app.buttons.get(next) {
                        SetFocus(b.action);
                        let top = app.row_tops.get(next).copied().unwrap_or(0);
                        let (_, ph) = app.panel_size();
                        if top - app.scroll_target < 0 {
                            app.scroll_target = (top - app.s(48)).max(0);
                        } else if top - app.scroll_target > ph - app.row_h() {
                            app.scroll_target = top - ph + app.row_h() + app.s(16);
                        }
                        app.ensure_timer();
                    }
                    return 0;
                }
            }
        }
        CallWindowProcW(orig, hwnd, msg, w, l)
    }

    fn invalidate_hover(app: &App, id: usize) {
        unsafe {
            if id == ID_UNDO {
                InvalidateRect(app.undo_btn, std::ptr::null(), 0);
            } else if id >= ID_SECONDARY_BASE {
                if let Some(b) = app.buttons.get(id - ID_SECONDARY_BASE) {
                    InvalidateRect(b.secondary, std::ptr::null(), 0);
                }
            } else if id >= ID_ACTION_BASE {
                if let Some(b) = app.buttons.get(id - ID_ACTION_BASE) {
                    InvalidateRect(b.action, std::ptr::null(), 0);
                }
            }
        }
    }

    /// Subclass sidebar only to track hover item for the fade.
    unsafe fn subclass_sidebar(hwnd: Hwnd) {
        let orig = SetWindowLongPtrW(
            hwnd,
            GWLP_WNDPROC,
            sidebar_proc as *const () as usize as isize,
        );
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, orig);
    }

    unsafe extern "system" fn sidebar_proc(hwnd: Hwnd, msg: u32, w: Wparam, l: Lparam) -> Lresult {
        let orig = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut c_void;
        if msg == WM_MOUSEMOVE || msg == WM_MOUSELEAVE {
            if let Some(app) = app_from(GetParent(hwnd)) {
                if msg == WM_MOUSEMOVE {
                    let y = ((l >> 16) & 0xffff) as i16 as i32;
                    let item_h = app.s(40).max(1);
                    let idx = y / item_h;
                    if app.sidebar_hover != idx {
                        app.sidebar_hover = idx;
                        let mut tme = TrackMouseEvent {
                            size: std::mem::size_of::<TrackMouseEvent>() as u32,
                            flags: 0x0000_0002, // TME_LEAVE
                            hwnd_track: hwnd,
                            hover_time: 0,
                        };
                        TrackMouseEvent(&mut tme);
                        app.ensure_timer();
                    }
                } else if app.sidebar_hover >= 0 {
                    app.sidebar_hover = -1;
                    app.ensure_timer();
                }
            }
        }
        CallWindowProcW(orig, hwnd, msg, w, l)
    }

    unsafe fn subclass_search(hwnd: Hwnd) {
        let orig = SetWindowLongPtrW(
            hwnd,
            GWLP_WNDPROC,
            search_proc as *const () as usize as isize,
        );
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, orig);
    }
    unsafe extern "system" fn search_proc(hwnd: Hwnd, msg: u32, w: Wparam, l: Lparam) -> Lresult {
        let orig = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut c_void;
        if msg == WM_SETFOCUS || msg == WM_KILLFOCUS {
            if let Some(app) = app_from(GetParent(hwnd)) {
                app.search_focus = msg == WM_SETFOCUS;
                app.ensure_timer();
                InvalidateRect(app.hwnd, std::ptr::null(), 0);
            }
        }
        CallWindowProcW(orig, hwnd, msg, w, l)
    }

    unsafe extern "system" fn menu_proc(hwnd: Hwnd, msg: u32, w: Wparam, l: Lparam) -> Lresult {
        // GWLP_USERDATA holds the App pointer directly (popup, no parent).
        let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA);
        if ptr == 0 {
            return DefWindowProcW(hwnd, msg, w, l);
        }
        let app = &mut *(ptr as *mut App);
        match msg {
            WM_ERASEBKGND => 1,
            WM_PAINT => {
                let mut ps = PaintStruct {
                    hdc: std::ptr::null_mut(),
                    erase: 0,
                    rc_paint: Rect::default(),
                    restore: 0,
                    inc_update: 0,
                    reserved: [0; 32],
                };
                let hdc = BeginPaint(hwnd, &mut ps);
                app.paint_menu(hdc);
                EndPaint(hwnd, &ps);
                0
            }
            WM_MOUSEMOVE => {
                let y = ((l >> 16) & 0xffff) as i16 as i32;
                let idx = (y - app.s(8)) / app.menu_item_h().max(1);
                let idx = if idx >= 0 && (idx as usize) < app.menu_options.len() {
                    idx
                } else {
                    -1
                };
                if app.menu_hover != idx {
                    app.menu_hover = idx;
                    InvalidateRect(hwnd, std::ptr::null(), 0);
                }
                0
            }
            WM_LBUTTONDOWN => {
                let x = (l & 0xffff) as i16 as i32;
                let y = ((l >> 16) & 0xffff) as i16 as i32;
                let mut r = Rect::default();
                GetClientRect(hwnd, &mut r);
                if x < 0 || y < 0 || x >= r.right || y >= r.bottom {
                    app.close_menu(); // click outside (captured)
                } else {
                    let idx = (y - app.s(8)) / app.menu_item_h().max(1);
                    app.choose_menu(idx);
                }
                0
            }
            WM_KEYDOWN => {
                let n = app.menu_options.len() as i32;
                match w {
                    VK_ESCAPE => app.close_menu(),
                    VK_DOWN => {
                        app.menu_hover = if app.menu_hover + 1 >= n {
                            0
                        } else {
                            app.menu_hover + 1
                        };
                        InvalidateRect(hwnd, std::ptr::null(), 0);
                    }
                    VK_UP => {
                        app.menu_hover = if app.menu_hover <= 0 {
                            n - 1
                        } else {
                            app.menu_hover - 1
                        };
                        InvalidateRect(hwnd, std::ptr::null(), 0);
                    }
                    VK_RETURN => {
                        let idx = app.menu_hover;
                        app.choose_menu(idx);
                    }
                    _ => {}
                }
                0
            }
            WM_KILLFOCUS => {
                // Capture handles click-outside; focus loss also closes
                // unless we just opened (capture keeps focus semantics).
                if app.menu_open {
                    // Defer: only close if focus left to another window.
                    // Click-outside path already covers the common case.
                }
                0
            }
            _ => DefWindowProcW(hwnd, msg, w, l),
        }
    }

    unsafe extern "system" fn panel_proc(hwnd: Hwnd, msg: u32, w: Wparam, l: Lparam) -> Lresult {
        match msg {
            WM_ERASEBKGND => 1, // painted double-buffered in WM_PAINT
            WM_PAINT => {
                let parent = GetParent(hwnd);
                let mut ps = PaintStruct {
                    hdc: std::ptr::null_mut(),
                    erase: 0,
                    rc_paint: Rect::default(),
                    restore: 0,
                    inc_update: 0,
                    reserved: [0; 32],
                };
                let hdc = BeginPaint(hwnd, &mut ps);
                if let Some(app) = app_from(parent) {
                    app.paint_panel(hdc);
                }
                EndPaint(hwnd, &ps);
                0
            }
            WM_COMMAND => {
                let parent = GetParent(hwnd);
                SendMessageW(parent, WM_COMMAND, w, l)
            }
            WM_VSCROLL | WM_MOUSEWHEEL => {
                let parent = GetParent(hwnd);
                if let Some(app) = app_from(parent) {
                    let (_, page_h) = app.panel_size();
                    if msg == WM_VSCROLL && (w & 0xffff) == 5 {
                        // Scrollbar thumb drag: instant, follows the thumb.
                        let pos = ((w >> 16) & 0xffff) as i16 as i32;
                        app.scroll = pos;
                        app.scroll_pos = pos as f32;
                        app.scroll_target = pos;
                        app.update_scroll();
                        app.layout_rows();
                        InvalidateRect(hwnd, std::ptr::null(), 0);
                    } else {
                        // Wheel / line / page: eased toward the target on
                        // the shared timer (snaps if reduced-motion).
                        let delta = match msg {
                            WM_MOUSEWHEEL => {
                                let d = ((w >> 16) & 0xffff) as i16 as i32;
                                -d / 120 * app.s(96)
                            }
                            _ => match (w & 0xffff) as u32 {
                                0 => -app.s(96),
                                1 => app.s(96),
                                2 => -page_h,
                                3 => page_h,
                                _ => 0,
                            },
                        };
                        if delta != 0 {
                            app.scroll_target += delta;
                            app.update_scroll(); // clamps target
                            if app.animations {
                                app.ensure_timer();
                            } else {
                                app.scroll = app.scroll_target;
                                app.scroll_pos = app.scroll as f32;
                                app.update_scroll();
                                app.layout_rows();
                                InvalidateRect(hwnd, std::ptr::null(), 0);
                            }
                        }
                    }
                }
                0
            }
            WM_DRAWITEM => {
                let parent = GetParent(hwnd);
                if let Some(app) = app_from(parent) {
                    let item = &*(l as *const DrawItemStruct);
                    draw_button(app, item);
                    return 1;
                }
                0
            }
            _ => DefWindowProcW(hwnd, msg, w, l),
        }
    }

    /// Anuj's logo mark drawn in pure GDI (no bitmap loaded): flat gear
    /// with toggle cutout. `bg` is the colour behind it (cutout colour).
    fn draw_gear(hdc: Hdc, cx: i32, cy: i32, r: i32, color: u32, bg: u32) {
        unsafe {
            let brush = CreateSolidBrush(color);
            let pen = CreatePen(0, 1, color);
            let ob = SelectObject(hdc, brush);
            let op = SelectObject(hdc, pen);
            // 8 teeth
            let tooth_w = (r as f32 * 0.34) as i32;
            for k in 0..8 {
                let ang = k as f32 * std::f32::consts::PI / 4.0;
                let tx = cx + (ang.cos() * r as f32 * 0.92) as i32;
                let ty = cy + (ang.sin() * r as f32 * 0.92) as i32;
                RoundRect(
                    hdc,
                    tx - tooth_w / 2,
                    ty - tooth_w / 2,
                    tx + tooth_w / 2,
                    ty + tooth_w / 2,
                    tooth_w / 2,
                    tooth_w / 2,
                );
            }
            // Body
            let br = (r as f32 * 0.82) as i32;
            Ellipse(hdc, cx - br, cy - br, cx + br, cy + br);
            // Toggle cutout
            let bg_brush = CreateSolidBrush(bg);
            let bg_pen = CreatePen(0, 1, bg);
            SelectObject(hdc, bg_brush);
            SelectObject(hdc, bg_pen);
            let tw = (r as f32 * 1.05) as i32;
            let th = (r as f32 * 0.52) as i32;
            RoundRect(
                hdc,
                cx - tw / 2,
                cy - th / 2,
                cx + tw / 2,
                cy + th / 2,
                th,
                th,
            );
            // Knob (on, right)
            SelectObject(hdc, brush);
            SelectObject(hdc, pen);
            let kd = th - (r as f32 * 0.14) as i32;
            let kx = cx + tw / 2 - kd - (r as f32 * 0.07) as i32;
            Ellipse(hdc, kx, cy - kd / 2, kx + kd, cy + kd / 2);
            SelectObject(hdc, ob);
            SelectObject(hdc, op);
            DeleteObject(brush);
            DeleteObject(pen);
            DeleteObject(bg_brush);
            DeleteObject(bg_pen);
        }
    }

    /// Small geometric category glyph (font-independent, no tofu risk).
    fn draw_category_glyph(
        hdc: Hdc,
        category: &str,
        cx: i32,
        cy: i32,
        r: i32,
        color: u32,
        bg: u32,
    ) {
        unsafe {
            let pen = CreatePen(0, 2, color);
            let brush = CreateSolidBrush(color);
            let hollow = GetStockObject(5);
            let ob = SelectObject(hdc, hollow);
            let op = SelectObject(hdc, pen);
            match category {
                "All" => {
                    SelectObject(hdc, brush);
                    let d = r / 2;
                    for (dx, dy) in [(-d, -d), (d, -d), (-d, d), (d, d)] {
                        Ellipse(hdc, cx + dx - 2, cy + dy - 2, cx + dx + 3, cy + dy + 3);
                    }
                }
                "Personalization" => {
                    Ellipse(hdc, cx - r, cy - r, cx + r, cy + r);
                    SelectObject(hdc, brush);
                    Ellipse(hdc, cx - 2, cy - 2, cx + 3, cy + 3);
                }
                "Taskbar" => {
                    RoundRect(hdc, cx - r, cy + r / 3, cx + r, cy + r, 3, 3);
                    SelectObject(hdc, brush);
                    Ellipse(hdc, cx - 2, cy - r, cx + 3, cy - r + 5);
                }
                "Explorer" => {
                    // folder
                    MoveToEx(hdc, cx - r, cy + r, std::ptr::null_mut());
                    LineTo(hdc, cx - r, cy - r / 2);
                    LineTo(hdc, cx - r / 3, cy - r / 2);
                    LineTo(hdc, cx, cy - r);
                    LineTo(hdc, cx + r, cy - r);
                    LineTo(hdc, cx + r, cy + r);
                    LineTo(hdc, cx - r, cy + r);
                }
                "Privacy" => {
                    // shield
                    MoveToEx(hdc, cx, cy - r, std::ptr::null_mut());
                    LineTo(hdc, cx + r, cy - r / 2);
                    LineTo(hdc, cx + r, cy + r / 3);
                    LineTo(hdc, cx, cy + r);
                    LineTo(hdc, cx - r, cy + r / 3);
                    LineTo(hdc, cx - r, cy - r / 2);
                    LineTo(hdc, cx, cy - r);
                }
                "System" => {
                    draw_gear(hdc, cx, cy, r, color, bg);
                }
                "Windows Settings" => {
                    RoundRect(hdc, cx - r, cy - r, cx + r, cy + r, 3, 3);
                    MoveToEx(hdc, cx, cy - r, std::ptr::null_mut());
                    LineTo(hdc, cx, cy + r);
                    MoveToEx(hdc, cx - r, cy, std::ptr::null_mut());
                    LineTo(hdc, cx + r, cy);
                }
                "Presets" => {
                    // sliders
                    for (dy, dx) in [(-r / 2, -r / 3), (0, r / 3), (r / 2, 0)] {
                        MoveToEx(hdc, cx - r, cy + dy, std::ptr::null_mut());
                        LineTo(hdc, cx + r, cy + dy);
                        SelectObject(hdc, brush);
                        Ellipse(hdc, cx + dx - 3, cy + dy - 3, cx + dx + 4, cy + dy + 4);
                        SelectObject(hdc, hollow);
                    }
                }
                _ => {
                    SelectObject(hdc, brush);
                    Ellipse(hdc, cx - 3, cy - 3, cx + 4, cy + 4);
                }
            }
            SelectObject(hdc, ob);
            SelectObject(hdc, op);
            DeleteObject(pen);
            DeleteObject(brush);
        }
    }

    fn draw_button(app: &App, item: &DrawItemStruct) {
        let id = item.ctl_id as usize;
        let (label, toggle_on, enabled) = if id == ID_UNDO {
            ("Undo".to_string(), None, true)
        } else if id >= ID_SECONDARY_BASE {
            match app.rows.get(id - ID_SECONDARY_BASE) {
                Some(r) => (
                    r.secondary_label.clone().unwrap_or_default(),
                    None,
                    r.enabled,
                ),
                None => return,
            }
        } else if id >= ID_ACTION_BASE {
            match app.rows.get(id - ID_ACTION_BASE) {
                Some(r) => (r.action_label.clone(), r.toggle_on, r.enabled),
                None => return,
            }
        } else {
            return;
        };
        let hdc = item.hdc;
        let rc = item.rc_item;
        let pressed = item.item_state & ODS_SELECTED != 0;
        let focused = item.item_state & ODS_FOCUS != 0;
        let row_idx = if id >= ID_SECONDARY_BASE {
            Some(id - ID_SECONDARY_BASE)
        } else if id >= ID_ACTION_BASE {
            Some(id - ID_ACTION_BASE)
        } else {
            None
        };
        let hover_a = if id == ID_UNDO {
            app.undo_hover
        } else {
            row_idx
                .and_then(|i| app.hover_pos.get(i).copied())
                .unwrap_or(0.0)
        };
        let intro = row_idx.map(|i| app.intro_p(i)).unwrap_or(1.0);
        let fade = |c: u32| lerp_color(col_bg(), c, intro);
        unsafe {
            // Backdrop matching the group container (incl. row hover
            // highlight) so the button blends into its group seamlessly.
            let group_mid = lerp_color(col_card(), col_card_hover(), hover_a);
            let backdrop = CreateSolidBrush(if id == ID_UNDO {
                col_header()
            } else {
                fade(group_mid)
            });
            FillRect(hdc, &rc, backdrop);
            DeleteObject(backdrop);
            SetBkMode(hdc, 1);

            if let Some(on) = toggle_on {
                // Big pill toggle on the right, ON/OFF label on the left.
                let track_w = app.s(58);
                let track_h = app.s(34);
                let track_x = rc.right - track_w - app.s(4);
                let track_y = rc.top + (rc.bottom - rc.top - track_h) / 2;
                // Animated position 0..1 drives knob x + track colour.
                let pos = row_idx
                    .and_then(|i| app.toggle_pos.get(i).copied())
                    .unwrap_or(if on { 1.0 } else { 0.0 });
                let eased = ease_out_cubic(pos);
                let off_col = lerp_color(col_btn(), col_btn_hover(), hover_a);
                let on_col = lerp_color(col_accent(), col_accent_hover(), hover_a);
                let fill = if !enabled {
                    fade(col_off())
                } else {
                    fade(lerp_color(off_col, on_col, eased))
                };
                let brush = CreateSolidBrush(fill);
                let pen = CreatePen(0, 1, if enabled { fill } else { fade(col_border()) });
                let old_brush = SelectObject(hdc, brush);
                let old_pen = SelectObject(hdc, pen);
                RoundRect(
                    hdc,
                    track_x,
                    track_y,
                    track_x + track_w,
                    track_y + track_h,
                    track_h,
                    track_h,
                );
                // Inner shadow: darker lip along the top of the track.
                let lip = CreateSolidBrush(fade(lerp_color(fill, col_shadow(), 0.45)));
                let lip_pen = CreatePen(0, 1, fade(lerp_color(fill, col_shadow(), 0.45)));
                SelectObject(hdc, lip);
                SelectObject(hdc, lip_pen);
                RoundRect(
                    hdc,
                    track_x + app.s(3),
                    track_y + app.s(2),
                    track_x + track_w - app.s(3),
                    track_y + app.s(9),
                    app.s(7),
                    app.s(7),
                );
                DeleteObject(lip);
                DeleteObject(lip_pen);
                // Toggle squash: knob stretches wide mid-travel (spring
                // overshoot in pos), settles round. Pressed = squash down.
                let shrink = if pressed && enabled { app.s(3) } else { 0 };
                let knob_d = track_h - app.s(6) - shrink;
                let travel = track_w - knob_d - app.s(6);
                let pos_c = pos.clamp(0.0, 1.0);
                let moving = (pos - if on { 1.0 } else { 0.0 }).abs() > 0.01;
                let stretch = if moving && app.animations {
                    1.0 + 0.42 * (std::f32::consts::PI * pos_c).sin()
                } else {
                    1.0
                };
                let knob_w = (knob_d as f32 * stretch).round() as i32;
                let knob_cx =
                    track_x + app.s(3) + knob_d / 2 + (travel as f32 * pos).round() as i32;
                let knob_x = knob_cx - knob_w / 2;
                let knob_y = track_y + (track_h - knob_d) / 2;
                let shadow = CreateSolidBrush(fade(col_shadow()));
                let shadow_pen = CreatePen(0, 1, fade(col_shadow()));
                SelectObject(hdc, shadow);
                SelectObject(hdc, shadow_pen);
                Ellipse(
                    hdc,
                    knob_x,
                    knob_y + app.s(2),
                    knob_x + knob_w,
                    knob_y + app.s(2) + knob_d,
                );
                DeleteObject(shadow);
                DeleteObject(shadow_pen);
                let knob_brush = CreateSolidBrush(fade(rgb(255, 255, 255)));
                let knob_pen = CreatePen(0, 1, fade(rgb(210, 202, 190)));
                SelectObject(hdc, knob_brush);
                SelectObject(hdc, knob_pen);
                Ellipse(hdc, knob_x, knob_y, knob_x + knob_w, knob_y + knob_d);
                // Glossy highlight (reel's big orange toggle feel)
                let gloss = CreateSolidBrush(fade(rgb(255, 255, 255)));
                let gloss_pen = CreatePen(0, 1, fade(rgb(255, 255, 255)));
                SelectObject(hdc, gloss);
                SelectObject(hdc, gloss_pen);
                let gw = (knob_w as f32 * 0.42) as i32;
                let gh = (knob_d as f32 * 0.30) as i32;
                Ellipse(
                    hdc,
                    knob_x + knob_w / 4,
                    knob_y + app.s(3),
                    knob_x + knob_w / 4 + gw,
                    knob_y + app.s(3) + gh,
                );
                DeleteObject(gloss);
                DeleteObject(gloss_pen);
                SelectObject(hdc, old_brush);
                SelectObject(hdc, old_pen);
                DeleteObject(brush);
                DeleteObject(pen);
                DeleteObject(knob_brush);
                DeleteObject(knob_pen);
                // ON/OFF text
                SelectObject(hdc, app.font_small);
                SetTextColor(
                    hdc,
                    if !enabled {
                        fade(col_muted())
                    } else {
                        fade(lerp_color(col_muted(), col_text(), eased))
                    },
                );
                let wlabel = win::wide(&label);
                let mut text_rc = Rect {
                    left: rc.left,
                    top: rc.top,
                    right: track_x - app.s(10),
                    bottom: rc.bottom,
                };
                DrawTextW(
                    hdc,
                    wlabel.as_ptr(),
                    -1,
                    &mut text_rc,
                    DT_RIGHT | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
                );
                if focused {
                    let pen = CreatePen(0, 2, fade(col_accent()));
                    let hollow = GetStockObject(5);
                    let ob = SelectObject(hdc, hollow);
                    let op = SelectObject(hdc, pen);
                    RoundRect(
                        hdc,
                        track_x - app.s(3),
                        track_y - app.s(3),
                        track_x + track_w + app.s(3),
                        track_y + track_h + app.s(3),
                        track_h + app.s(6),
                        track_h + app.s(6),
                    );
                    SelectObject(hdc, ob);
                    SelectObject(hdc, op);
                    DeleteObject(pen);
                }
            } else {
                // Rounded action button (enum / Open / Apply / Preview / Undo)
                let is_undo = id == ID_UNDO;
                let fill = if !enabled {
                    fade(col_btn())
                } else if pressed {
                    fade(col_accent())
                } else {
                    fade(lerp_color(col_btn(), col_btn_hover(), hover_a))
                };
                let border = fade(lerp_color(
                    col_hairline(),
                    col_accent(),
                    if is_undo {
                        0.45 + 0.35 * hover_a
                    } else {
                        hover_a * 0.7
                    },
                ));
                let brush = CreateSolidBrush(fill);
                let pen = CreatePen(0, 1, border);
                let old_brush = SelectObject(hdc, brush);
                let old_pen = SelectObject(hdc, pen);
                let inset = if is_undo { 1 } else { 0 };
                RoundRect(
                    hdc,
                    rc.left + inset,
                    rc.top + inset,
                    rc.right - inset,
                    rc.bottom - inset,
                    rc.bottom - rc.top,
                    rc.bottom - rc.top,
                );
                SelectObject(hdc, old_brush);
                SelectObject(hdc, old_pen);
                DeleteObject(brush);
                DeleteObject(pen);
                // Magnetic glow: soft highlight follows the cursor inside
                // the button (concentric ellipses, clipped to the pill).
                if enabled && app.mag_id == id && hover_a > 0.05 {
                    let rgn = CreateRoundRectRgn(
                        rc.left,
                        rc.top,
                        rc.right + 1,
                        rc.bottom + 1,
                        rc.bottom - rc.top,
                        rc.bottom - rc.top,
                    );
                    SelectClipRgn(hdc, rgn);
                    let cx = (rc.left + rc.right) / 2
                        + (app.mag_x * (rc.right - rc.left) as f32 * 0.32) as i32;
                    let cy = (rc.top + rc.bottom) / 2
                        + (app.mag_y * (rc.bottom - rc.top) as f32 * 0.32) as i32;
                    for ring in 0..4 {
                        let rad = app.s(34) - ring * app.s(8);
                        let col = fade(lerp_color(
                            fill,
                            col_accent(),
                            (0.10 + 0.09 * ring as f32) * hover_a,
                        ));
                        let gb = CreateSolidBrush(col);
                        let gp = CreatePen(0, 1, col);
                        let ob = SelectObject(hdc, gb);
                        let op = SelectObject(hdc, gp);
                        Ellipse(hdc, cx - rad, cy - rad / 2, cx + rad, cy + rad / 2);
                        SelectObject(hdc, ob);
                        SelectObject(hdc, op);
                        DeleteObject(gb);
                        DeleteObject(gp);
                    }
                    SelectClipRgn(hdc, std::ptr::null_mut());
                    DeleteObject(rgn);
                }
                // Button-to-progress (preset Apply): accent sweep, then Done.
                let progress_p = match app.progress_row {
                    Some(pr)
                        if Some(pr) == row_idx
                            && (ID_ACTION_BASE..ID_SECONDARY_BASE).contains(&id) =>
                    {
                        Some(
                            (now_ms().saturating_sub(app.progress_start) as f32 / 450.0)
                                .clamp(0.0, 1.0),
                        )
                    }
                    _ => None,
                };
                if let Some(pp) = progress_p {
                    let rgn = CreateRoundRectRgn(
                        rc.left,
                        rc.top,
                        rc.right + 1,
                        rc.bottom + 1,
                        rc.bottom - rc.top,
                        rc.bottom - rc.top,
                    );
                    SelectClipRgn(hdc, rgn);
                    let sweep_w = ((rc.right - rc.left) as f32 * ease_out_cubic(pp)) as i32;
                    let sb = CreateSolidBrush(fade(col_accent()));
                    let sweep = Rect {
                        left: rc.left,
                        top: rc.top,
                        right: rc.left + sweep_w,
                        bottom: rc.bottom,
                    };
                    FillRect(hdc, &sweep, sb);
                    DeleteObject(sb);
                    SelectClipRgn(hdc, std::ptr::null_mut());
                    DeleteObject(rgn);
                }
                SelectObject(hdc, if is_undo { app.font_bold } else { app.font });
                SetTextColor(hdc, fade(if enabled { col_text() } else { col_muted() }));
                let disp_label = match app.progress_row {
                    Some(pr)
                        if Some(pr) == row_idx
                            && (ID_ACTION_BASE..ID_SECONDARY_BASE).contains(&id) =>
                    {
                        if now_ms().saturating_sub(app.progress_start) < 450 {
                            "Applying…".to_string()
                        } else {
                            "Done".to_string()
                        }
                    }
                    _ => label.clone(),
                };
                let wlabel = win::wide(&disp_label);
                // Magnetic content shift: text leans 1-2px toward cursor.
                let shift_x = if app.mag_id == id {
                    (app.mag_x * app.s(2) as f32) as i32
                } else {
                    0
                };
                let shift_y = if app.mag_id == id {
                    (app.mag_y * app.s(1) as f32) as i32
                } else {
                    0
                };
                let mut text_rc = Rect {
                    left: rc.left + app.s(6) + shift_x,
                    top: rc.top + shift_y,
                    right: rc.right - app.s(6) + shift_x,
                    bottom: rc.bottom + shift_y,
                };
                DrawTextW(
                    hdc,
                    wlabel.as_ptr(),
                    -1,
                    &mut text_rc,
                    DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS | DT_NOPREFIX,
                );
            }
            // Drawn checkmark beside "Done" (font-independent)
            if app.progress_row == row_idx
                && row_idx.is_some()
                && (ID_ACTION_BASE..ID_SECONDARY_BASE).contains(&id)
                && now_ms().saturating_sub(app.progress_start) >= 450
            {
                let pen = CreatePen(0, 2, fade(rgb(255, 255, 255)));
                let op = SelectObject(hdc, pen);
                let (cx, cy) = (
                    (rc.left + rc.right) / 2 - app.s(30),
                    (rc.top + rc.bottom) / 2,
                );
                MoveToEx(hdc, cx - app.s(6), cy, std::ptr::null_mut());
                LineTo(hdc, cx - app.s(1), cy + app.s(5));
                LineTo(hdc, cx + app.s(7), cy - app.s(6));
                SelectObject(hdc, op);
                DeleteObject(pen);
            }
            // Enum chevron (opens origin-aware menu)
            if toggle_on.is_none()
                && row_idx
                    .and_then(|i| app.rows.get(i))
                    .map(|r| r.is_enum)
                    .unwrap_or(false)
            {
                let pen = CreatePen(0, 2, fade(col_muted()));
                let op = SelectObject(hdc, pen);
                let (cx, cy) = (rc.right - app.s(16), (rc.top + rc.bottom) / 2);
                MoveToEx(hdc, cx - app.s(5), cy - app.s(3), std::ptr::null_mut());
                LineTo(hdc, cx, cy + app.s(3));
                LineTo(hdc, cx + app.s(5), cy - app.s(3));
                SelectObject(hdc, op);
                DeleteObject(pen);
            }
            if focused && toggle_on.is_none() {
                // Keyboard-visible accent ring (not the dotted default).
                let pen = CreatePen(0, 2, fade(col_accent()));
                let hollow = GetStockObject(5);
                let ob = SelectObject(hdc, hollow);
                let op = SelectObject(hdc, pen);
                RoundRect(
                    hdc,
                    rc.left + 1,
                    rc.top + 1,
                    rc.right - 1,
                    rc.bottom - 1,
                    rc.bottom - rc.top,
                    rc.bottom - rc.top,
                );
                SelectObject(hdc, ob);
                SelectObject(hdc, op);
                DeleteObject(pen);
            }
        }
    }

    #[repr(C)]
    struct OpenFileNameW {
        struct_size: u32,
        hwnd_owner: Hwnd,
        instance: Hinstance,
        filter: *const u16,
        custom_filter: *mut u16,
        max_custom_filter: u32,
        filter_index: u32,
        file: *mut u16,
        max_file: u32,
        file_title: *mut u16,
        max_file_title: u32,
        initial_dir: *const u16,
        title: *const u16,
        flags: u32,
        file_offset: u16,
        file_extension: u16,
        def_ext: *const u16,
        cust_data: isize,
        hook: *mut c_void,
        template_name: *const u16,
        reserved: *mut c_void,
        reserved_int: u32,
        flags_ex: u32,
    }
    #[link(name = "comdlg32")]
    extern "system" {
        fn GetOpenFileNameW(ofn: *mut OpenFileNameW) -> i32;
        fn GetSaveFileNameW(ofn: *mut OpenFileNameW) -> i32;
    }
    fn file_dialog(owner: Hwnd, save: bool) -> Option<std::path::PathBuf> {
        let filter: Vec<u16> = "JSON profile\0*.json\0All files\0*.*\0\0"
            .encode_utf16()
            .collect();
        let def_ext = win::wide("json");
        let title = win::wide(if save {
            "Export Rusty Settings profile"
        } else {
            "Import Rusty Settings profile"
        });
        let mut buf = vec![0u16; 1024];
        if save {
            for (i, c) in "rusty-settings-profile.json".encode_utf16().enumerate() {
                buf[i] = c;
            }
        }
        let mut ofn = OpenFileNameW {
            struct_size: std::mem::size_of::<OpenFileNameW>() as u32,
            hwnd_owner: owner,
            instance: std::ptr::null_mut(),
            filter: filter.as_ptr(),
            custom_filter: std::ptr::null_mut(),
            max_custom_filter: 0,
            filter_index: 1,
            file: buf.as_mut_ptr(),
            max_file: buf.len() as u32,
            file_title: std::ptr::null_mut(),
            max_file_title: 0,
            initial_dir: std::ptr::null(),
            title: title.as_ptr(),
            flags: 0x0000_0800 | 0x0000_0002, // EXPLORER | OVERWRITEPROMPT
            file_offset: 0,
            file_extension: 0,
            def_ext: def_ext.as_ptr(),
            cust_data: 0,
            hook: std::ptr::null_mut(),
            template_name: std::ptr::null(),
            reserved: std::ptr::null_mut(),
            reserved_int: 0,
            flags_ex: 0,
        };
        let ok = unsafe {
            if save {
                GetSaveFileNameW(&mut ofn)
            } else {
                GetOpenFileNameW(&mut ofn)
            }
        };
        if ok == 0 {
            return None;
        }
        let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
        Some(std::path::PathBuf::from(String::from_utf16_lossy(
            &buf[..len],
        )))
    }

    fn draw_sidebar_item(app: &App, item: &DrawItemStruct) {
        if item.item_id == u32::MAX {
            return;
        }
        let hdc = item.hdc;
        let rc = item.rc_item;
        let idx = item.item_id as usize;
        unsafe {
            FillRect(hdc, &rc, app.brush_sidebar);
            let mut buf = vec![0u16; 128];
            let n = SendMessageW(
                app.sidebar,
                LB_GETTEXT,
                item.item_id as Wparam,
                buf.as_mut_ptr() as Lparam,
            );
            if n <= 0 {
                return;
            }
            let label = String::from_utf16_lossy(&buf[..n as usize]);
            let item_h = rc.bottom - rc.top;
            // Sliding selection pill: its top follows sidebar_pos (float),
            // drawn in whichever item rects it currently overlaps (the
            // owner-draw DC clips to this item).
            let pill_top = (app.sidebar_pos * item_h as f32).round() as i32 - idx as i32 * item_h;
            // Tab-pill stretch: pill elongates while gliding, settles.
            let glide = (app.sidebar_target() - app.sidebar_pos)
                .abs()
                .clamp(0.0, 1.0);
            let stretch_y = (glide * app.s(7) as f32) as i32;
            let pill = Rect {
                left: rc.left + app.s(2),
                top: rc.top + pill_top + app.s(2) - stretch_y,
                right: rc.right - app.s(2),
                bottom: rc.top + pill_top + item_h - app.s(2) + stretch_y,
            };
            if pill.bottom > rc.top && pill.top < rc.bottom {
                // Soft selection pill: accent tinted toward sidebar
                let pill_col = lerp_color(col_accent(), col_sidebar(), 0.12);
                let brush = CreateSolidBrush(pill_col);
                let pen = CreatePen(0, 1, pill_col);
                let ob = SelectObject(hdc, brush);
                let op = SelectObject(hdc, pen);
                RoundRect(
                    hdc,
                    pill.left,
                    pill.top,
                    pill.right,
                    pill.bottom,
                    app.s(14),
                    app.s(14),
                );
                SelectObject(hdc, ob);
                SelectObject(hdc, op);
                DeleteObject(brush);
                DeleteObject(pen);
            }
            // Hover shade (fades in/out)
            if app.sidebar_hover == idx as i32 && app.sidebar_hover_a > 0.02 {
                let dist = (app.sidebar_pos - idx as f32).abs();
                if dist > 0.6 {
                    let col = lerp_color(col_sidebar(), col_card_hover(), app.sidebar_hover_a);
                    let brush = CreateSolidBrush(col);
                    let pen = CreatePen(0, 1, col);
                    let ob = SelectObject(hdc, brush);
                    let op = SelectObject(hdc, pen);
                    RoundRect(
                        hdc,
                        rc.left + app.s(2),
                        rc.top + app.s(2),
                        rc.right - app.s(2),
                        rc.bottom - app.s(2),
                        app.s(12),
                        app.s(12),
                    );
                    SelectObject(hdc, ob);
                    SelectObject(hdc, op);
                    DeleteObject(brush);
                    DeleteObject(pen);
                }
            }
            // How "selected" this item looks right now (pill proximity)
            let sel_a = (1.0 - (app.sidebar_pos - idx as f32).abs()).clamp(0.0, 1.0);
            SetBkMode(hdc, 1);
            // iOS/macOS Settings icon tile: small rounded square,
            // muted category colour, white glyph inside.
            let tile_col = match label.as_str() {
                "All" => col_accent(),
                "Personalization" => rgb(142, 107, 200),
                "Taskbar" => rgb(74, 144, 217),
                "Explorer" => rgb(232, 163, 58),
                "Privacy" => rgb(63, 164, 106),
                "System" => rgb(138, 141, 147),
                "Windows Settings" => rgb(91, 127, 166),
                "Presets" => rgb(214, 96, 77),
                "History" => rgb(150, 150, 160),
                "Tools" => rgb(90, 180, 170),
                "Favourites" => rgb(232, 184, 58),
                "Recent" => rgb(120, 170, 200),
                "Gaming" => rgb(150, 90, 220),
                "Accessibility" => rgb(70, 160, 190),
                "Input" => rgb(200, 140, 90),
                "Start" => rgb(90, 160, 220),
                "Notifications" => rgb(220, 110, 90),
                "Clipboard" => rgb(110, 190, 160),
                "Multitasking" => rgb(160, 130, 220),
                _ => col_btn(),
            };
            let tile_col = lerp_color(tile_col, rgb(255, 255, 255), sel_a * 0.22);
            let tile = Rect {
                left: rc.left + app.s(10),
                top: (rc.top + rc.bottom) / 2 - app.s(15),
                right: rc.left + app.s(40),
                bottom: (rc.top + rc.bottom) / 2 + app.s(15),
            };
            let tb = CreateSolidBrush(tile_col);
            let tp = CreatePen(0, 1, tile_col);
            let ob = SelectObject(hdc, tb);
            let op = SelectObject(hdc, tp);
            RoundRect(
                hdc,
                tile.left,
                tile.top,
                tile.right,
                tile.bottom,
                app.s(9),
                app.s(9),
            );
            SelectObject(hdc, ob);
            SelectObject(hdc, op);
            DeleteObject(tb);
            DeleteObject(tp);
            draw_category_glyph(
                hdc,
                &label,
                (tile.left + tile.right) / 2,
                (tile.top + tile.bottom) / 2,
                app.s(8),
                rgb(255, 255, 255),
                tile_col,
            );
            SelectObject(hdc, if sel_a > 0.5 { app.font_bold } else { app.font });
            SetTextColor(hdc, lerp_color(col_text(), rgb(255, 255, 255), sel_a));
            let wlabel = win::wide(&label);
            let mut tr = Rect {
                left: rc.left + app.s(52),
                top: rc.top,
                right: rc.right - app.s(44),
                bottom: rc.bottom,
            };
            DrawTextW(
                hdc,
                wlabel.as_ptr(),
                -1,
                &mut tr,
                DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS | DT_NOPREFIX,
            );
            // Category count, right-aligned muted chip text
            if let Some(count) = app.category_counts.get(idx) {
                SelectObject(hdc, app.font_small);
                SetTextColor(
                    hdc,
                    lerp_color(col_muted(), rgb(255, 255, 255), sel_a * 0.85),
                );
                let wcount = win::wide(&count.to_string());
                let mut cr = Rect {
                    left: rc.right - app.s(44),
                    top: rc.top,
                    right: rc.right - app.s(14),
                    bottom: rc.bottom,
                };
                DrawTextW(
                    hdc,
                    wcount.as_ptr(),
                    -1,
                    &mut cr,
                    DT_RIGHT | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
                );
            }
        }
    }
    unsafe extern "system" fn wnd_proc(hwnd: Hwnd, msg: u32, w: Wparam, l: Lparam) -> Lresult {
        match msg {
            WM_DESTROY => {
                KillTimer(hwnd, ANIM_TIMER_ID);
                PostQuitMessage(0);
                0
            }
            WM_TIMER => {
                if w == ANIM_TIMER_ID {
                    if let Some(app) = app_from(hwnd) {
                        app.on_anim_tick();
                    }
                }
                0
            }
            WM_ERASEBKGND => 1,
            WM_PAINT => {
                let mut ps = PaintStruct {
                    hdc: std::ptr::null_mut(),
                    erase: 0,
                    rc_paint: Rect::default(),
                    restore: 0,
                    inc_update: 0,
                    reserved: [0; 32],
                };
                let hdc = BeginPaint(hwnd, &mut ps);
                if let Some(app) = app_from(hwnd) {
                    let mut r = Rect::default();
                    GetClientRect(hwnd, &mut r);
                    FillRect(hdc, &r, app.brush_bg);
                    // Frosted-look header band (simulated: lighter
                    // gradient + light top edge + hairline + soft
                    // shadow; no real blur, zero memory cost)
                    let band_h = app.s(92);
                    for i in 0..8 {
                        let t = i as f32 / 7.0;
                        let col = lerp_color(rgb(40, 37, 32), col_header(), t);
                        let strip = Rect {
                            left: 0,
                            top: band_h * i / 8,
                            right: r.right,
                            bottom: band_h * (i + 1) / 8,
                        };
                        let b = CreateSolidBrush(col);
                        FillRect(hdc, &strip, b);
                        DeleteObject(b);
                    }
                    let edge = Rect {
                        left: 0,
                        top: 0,
                        right: r.right,
                        bottom: 1,
                    };
                    let eb = CreateSolidBrush(rgb(72, 66, 58));
                    FillRect(hdc, &edge, eb);
                    DeleteObject(eb);
                    for (dy, col) in [
                        (0, col_hairline()),
                        (1, rgb(24, 22, 19)),
                        (2, rgb(26, 24, 21)),
                    ] {
                        let line = Rect {
                            left: 0,
                            top: band_h + dy,
                            right: r.right,
                            bottom: band_h + dy + 1,
                        };
                        let b = CreateSolidBrush(col);
                        FillRect(hdc, &line, b);
                        DeleteObject(b);
                    }
                    // Frosted sidebar container behind list + footer
                    let side = Rect {
                        left: app.s(12),
                        top: app.s(104),
                        right: app.s(12) + app.s(224) + app.s(16),
                        bottom: r.bottom - app.s(52),
                    };
                    let sb = CreateSolidBrush(col_sidebar());
                    let sp = CreatePen(0, 1, col_hairline());
                    let ob = SelectObject(hdc, sb);
                    let op = SelectObject(hdc, sp);
                    RoundRect(
                        hdc,
                        side.left,
                        side.top,
                        side.right,
                        side.bottom,
                        app.s(18),
                        app.s(18),
                    );
                    SelectObject(hdc, ob);
                    SelectObject(hdc, op);
                    DeleteObject(sb);
                    DeleteObject(sp);
                    // Header/footer/status text painted directly (static
                    // controls can't blend with the frosted gradient)
                    SetBkMode(hdc, 1);
                    SelectObject(hdc, app.font_title);
                    SetTextColor(hdc, col_text());
                    let wt = win::wide("Rusty Settings");
                    let mut tr = Rect {
                        left: app.s(80),
                        top: app.s(16),
                        right: app.s(460),
                        bottom: app.s(56),
                    };
                    DrawTextW(
                        hdc,
                        wt.as_ptr(),
                        -1,
                        &mut tr,
                        DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
                    );
                    SelectObject(hdc, app.font_small);
                    SetTextColor(hdc, col_muted());
                    let ws = win::wide(
                        "Fast, safe Windows tweaks — every change is undoable. HKCU only, no admin.",
                    );
                    let mut sr = Rect {
                        left: app.s(82),
                        top: app.s(58),
                        right: app.s(620),
                        bottom: app.s(80),
                    };
                    DrawTextW(
                        hdc,
                        ws.as_ptr(),
                        -1,
                        &mut sr,
                        DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
                    );
                    let wf = win::wide("Rusty Settings v1.3.0");
                    let mut fr = Rect {
                        left: app.s(32),
                        top: r.bottom - app.s(80),
                        right: app.s(240),
                        bottom: r.bottom - app.s(58),
                    };
                    DrawTextW(
                        hdc,
                        wf.as_ptr(),
                        -1,
                        &mut fr,
                        DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
                    );
                    SetTextColor(
                        hdc,
                        lerp_color(col_bg(), col_muted(), ease_out_cubic(app.status_a)),
                    );
                    let wst = win::wide(&app.status_text);
                    let mut str_ = Rect {
                        left: app.s(24),
                        top: r.bottom - app.s(44),
                        right: r.right - app.s(24),
                        bottom: r.bottom - app.s(12),
                    };
                    DrawTextW(
                        hdc,
                        wst.as_ptr(),
                        -1,
                        &mut str_,
                        DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS | DT_NOPREFIX,
                    );
                    // RustyFiles-style breadcrumb pill: Home > Category
                    {
                        let cat = app.current_category();
                        let label = format!("Home  \u{203a}  {cat}");
                        let wl = win::wide(&label);
                        let bw = app.s(120) + (label.len() as i32) * app.s(7);
                        let bp = Rect {
                            left: r.right - app.s(24) - bw,
                            top: app.s(70),
                            right: r.right - app.s(24),
                            bottom: app.s(96),
                        };
                        let bb = CreateSolidBrush(col_search());
                        let bpen = CreatePen(0, 1, col_hairline());
                        let ob2 = SelectObject(hdc, bb);
                        let op2 = SelectObject(hdc, bpen);
                        RoundRect(
                            hdc,
                            bp.left,
                            bp.top,
                            bp.right,
                            bp.bottom,
                            app.s(26),
                            app.s(26),
                        );
                        SelectObject(hdc, ob2);
                        SelectObject(hdc, op2);
                        DeleteObject(bb);
                        DeleteObject(bpen);
                        SelectObject(hdc, app.font_small);
                        SetTextColor(hdc, col_muted());
                        let mut bt = bp;
                        DrawTextW(
                            hdc,
                            wl.as_ptr(),
                            -1,
                            &mut bt,
                            DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
                        );
                    }
                    // Thin glassy window border (RustyFiles chrome)
                    {
                        let pen = CreatePen(0, 1, col_hairline());
                        let op3 = SelectObject(hdc, pen);
                        let nb = GetStockObject(5); // NULL_BRUSH
                        let ob3 = SelectObject(hdc, nb);
                        RoundRect(hdc, 0, 0, r.right - 1, r.bottom - 1, app.s(12), app.s(12));
                        SelectObject(hdc, ob3);
                        SelectObject(hdc, op3);
                        DeleteObject(pen);
                    }
                    // Logo mark: Anuj's gear+toggle, drawn in GDI
                    draw_gear(
                        hdc,
                        app.s(44),
                        app.s(46),
                        app.s(24),
                        col_accent(),
                        col_header(),
                    );
                    // Search pill behind the borderless edit + magnifier
                    let pill = app.search_pill(r.right - r.left);
                    let pb = CreateSolidBrush(col_search());
                    let pp =
                        CreatePen(0, 1, lerp_color(col_hairline(), col_accent(), app.search_a));
                    let ob = SelectObject(hdc, pb);
                    let op = SelectObject(hdc, pp);
                    RoundRect(
                        hdc,
                        pill.left,
                        pill.top,
                        pill.right,
                        pill.bottom,
                        app.s(36),
                        app.s(36),
                    );
                    SelectObject(hdc, ob);
                    SelectObject(hdc, op);
                    DeleteObject(pb);
                    DeleteObject(pp);
                    // Magnifier: circle + handle
                    let mg_pen =
                        CreatePen(0, 2, lerp_color(col_muted(), col_accent(), app.search_a));
                    let hollow = GetStockObject(5);
                    let ob2 = SelectObject(hdc, hollow);
                    let op2 = SelectObject(hdc, mg_pen);
                    let (mx, my, mr) = (pill.left + app.s(19), app.s(45), app.s(7));
                    Ellipse(hdc, mx - mr, my - mr, mx + mr, my + mr);
                    MoveToEx(
                        hdc,
                        mx + mr - app.s(2),
                        my + mr - app.s(2),
                        std::ptr::null_mut(),
                    );
                    LineTo(hdc, mx + mr + app.s(5), my + mr + app.s(5));
                    SelectObject(hdc, ob2);
                    SelectObject(hdc, op2);
                    DeleteObject(mg_pen);
                }
                EndPaint(hwnd, &ps);
                0
            }
            WM_SIZE => {
                if let Some(app) = app_from(hwnd) {
                    app.layout_main();
                    InvalidateRect(hwnd, std::ptr::null(), 0);
                }
                0
            }
            WM_COMMAND => {
                let id = w & 0xffff;
                let code = ((w >> 16) & 0xffff) as u32;
                if let Some(app) = app_from(hwnd) {
                    if id == ID_SIDEBAR && code == LBN_SELCHANGE {
                        // Picking a category clears any active search
                        let empty = win::wide("");
                        SetWindowTextW(app.search_edit, empty.as_ptr());
                        app.scroll = 0;
                        app.build_rows();
                    } else if id == ID_SEARCH && code == EN_CHANGE {
                        app.scroll = 0;
                        app.build_rows();
                    } else if id == ID_UNDO {
                        app.on_undo();
                    } else if id >= ID_SECONDARY_BASE {
                        app.on_action(id - ID_SECONDARY_BASE, true);
                    } else if id >= ID_ACTION_BASE {
                        app.on_action(id - ID_ACTION_BASE, false);
                    }
                }
                0
            }
            WM_MOUSEWHEEL => {
                if let Some(app) = app_from(hwnd) {
                    SendMessageW(app.panel, WM_MOUSEWHEEL, w, l);
                }
                0
            }
            WM_CTLCOLORSTATIC | WM_CTLCOLOREDIT | WM_CTLCOLORLISTBOX => {
                if let Some(app) = app_from(hwnd) {
                    let hdc = w as Hdc;
                    let ctl = l as Hwnd;
                    SetBkMode(hdc, 1);
                    let color = if ctl == app.subtitle_ctl || ctl == app.footer_ctl {
                        col_muted()
                    } else if ctl == app.title_ctl {
                        col_text()
                    } else if ctl == app.status {
                        // Status text fades in on every new message
                        lerp_color(col_bg(), col_muted(), ease_out_cubic(app.status_a))
                    } else {
                        col_text()
                    };
                    SetTextColor(hdc, color);
                    if msg == WM_CTLCOLOREDIT {
                        SetBkColor(hdc, col_search());
                        return app.brush_search as Lresult;
                    }
                    if ctl == app.sidebar {
                        SetBkColor(hdc, col_sidebar());
                        return app.brush_sidebar as Lresult;
                    }
                    if ctl == app.title_ctl
                        || ctl == app.subtitle_ctl
                        || ctl == app.footer_ctl
                        || ctl == app.status
                    {
                        // Transparent over the painted header/sidebar
                        return GetStockObject(5) as Lresult; // HOLLOW_BRUSH
                    }
                    SetBkColor(hdc, col_bg());
                    return app.brush_bg as Lresult;
                }
                DefWindowProcW(hwnd, msg, w, l)
            }
            WM_DRAWITEM => {
                if let Some(app) = app_from(hwnd) {
                    let item = &*(l as *const DrawItemStruct);
                    if item.ctl_id as usize == ID_SIDEBAR {
                        draw_sidebar_item(app, item);
                    } else {
                        draw_button(app, item);
                    }
                    return 1;
                }
                0
            }
            _ => DefWindowProcW(hwnd, msg, w, l),
        }
    }

    fn make_font(size: i32, weight: i32, scale: f32) -> Hfont {
        let face = win::wide("Segoe UI");
        unsafe {
            CreateFontW(
                -((size as f32 * scale).round() as i32),
                0,
                0,
                0,
                weight,
                0,
                0,
                0,
                1,
                0,
                0,
                5,
                0,
                face.as_ptr(),
            )
        }
    }

    // MAKEINTRESOURCE: Win32 resource ids are integers cast to pointers.
    #[allow(clippy::manual_dangling_ptr)]
    pub fn run() {
        let catalog = match Catalog::embedded() {
            Ok(c) => c,
            Err(e) => {
                let text = win::wide(&format!("Catalog error: {e}"));
                let cap = win::wide("Rusty Settings");
                unsafe { MessageBoxW(std::ptr::null_mut(), text.as_ptr(), cap.as_ptr(), 0x10) };
                return;
            }
        };
        let build = win::windows_build();
        let build = if build == 0 {
            rusty_settings::DEFAULT_MOCK_BUILD
        } else {
            build
        };
        let history_path = default_state_dir().join("history.json");
        let engine = match Engine::new(catalog, RegistryBackend, history_path, build) {
            Ok(e) => e,
            Err(e) => {
                let text = win::wide(&format!("Startup error: {e}"));
                let cap = win::wide("Rusty Settings");
                unsafe { MessageBoxW(std::ptr::null_mut(), text.as_ptr(), cap.as_ptr(), 0x10) };
                return;
            }
        };

        unsafe {
            let instance = GetModuleHandleW(std::ptr::null());
            let brush_bg = CreateSolidBrush(col_bg());
            let brush_sidebar = CreateSolidBrush(col_sidebar());
            let brush_search = CreateSolidBrush(col_search());

            let mut icon = LoadIconW(instance, 1usize as *const u16);
            if icon.is_null() {
                icon = LoadIconW(std::ptr::null_mut(), 32512usize as *const u16);
            }
            let cursor = LoadCursorW(std::ptr::null_mut(), 32512usize as *const u16);

            let class_name = win::wide("RustySettingsMain");
            let cls = WndClassExW {
                size: std::mem::size_of::<WndClassExW>() as u32,
                style: 0, // no CS_HREDRAW/VREDRAW: avoids full repaint storms
                wnd_proc: Some(wnd_proc),
                cls_extra: 0,
                wnd_extra: 0,
                instance,
                icon,
                cursor,
                background: brush_bg,
                menu_name: std::ptr::null(),
                class_name: class_name.as_ptr(),
                icon_sm: icon,
            };
            RegisterClassExW(&cls);

            let panel_class_name = win::wide("RustySettingsPanel");
            let panel_cls = WndClassExW {
                size: std::mem::size_of::<WndClassExW>() as u32,
                style: 0,
                wnd_proc: Some(panel_proc),
                cls_extra: 0,
                wnd_extra: 0,
                instance,
                icon: std::ptr::null_mut(),
                cursor,
                background: brush_bg,
                menu_name: std::ptr::null(),
                class_name: panel_class_name.as_ptr(),
                icon_sm: std::ptr::null_mut(),
            };
            RegisterClassExW(&panel_cls);

            let menu_class_name = win::wide("RustySettingsMenu");
            let menu_cls = WndClassExW {
                size: std::mem::size_of::<WndClassExW>() as u32,
                style: 0,
                wnd_proc: Some(menu_proc),
                cls_extra: 0,
                wnd_extra: 0,
                instance,
                icon: std::ptr::null_mut(),
                cursor,
                background: brush_bg,
                menu_name: std::ptr::null(),
                class_name: menu_class_name.as_ptr(),
                icon_sm: std::ptr::null_mut(),
            };
            RegisterClassExW(&menu_cls);

            let title = win::wide("Rusty Settings");
            let hwnd = CreateWindowExW(
                0,
                class_name.as_ptr(),
                title.as_ptr(),
                WS_OVERLAPPEDWINDOW | WS_VISIBLE | WS_CLIPCHILDREN,
                CW_USEDEFAULT,
                CW_USEDEFAULT,
                1060,
                720,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                instance,
                std::ptr::null_mut(),
            );
            if hwnd.is_null() {
                return;
            }
            // Dark title bar: attr 20 (Win10 20H1+/Win11), fallback 19.
            let dark: i32 = 1;
            let hr = DwmSetWindowAttribute(hwnd, 20, &dark as *const i32 as *const c_void, 4);
            if hr != 0 {
                DwmSetWindowAttribute(hwnd, 19, &dark as *const i32 as *const c_void, 4);
            }
            // Win11 caption/border/text colours matching the palette.
            let caption = col_bg();
            DwmSetWindowAttribute(hwnd, 35, &caption as *const u32 as *const c_void, 4);
            let caption_text = col_text();
            DwmSetWindowAttribute(hwnd, 36, &caption_text as *const u32 as *const c_void, 4);
            let border = col_border();
            DwmSetWindowAttribute(hwnd, 34, &border as *const u32 as *const c_void, 4);

            let dpi = GetDpiForWindow(hwnd);
            let scale = if dpi == 0 { 1.0 } else { dpi as f32 / 96.0 };
            let font = make_font(15, 400, scale);
            let font_bold = make_font(15, 600, scale);
            let font_small = make_font(13, 400, scale);
            let font_eyebrow = make_font(11, 600, scale);
            let font_title = make_font(28, 700, scale);
            let s = |v: i32| (v as f32 * scale).round() as i32;

            let static_class = win::wide("STATIC");
            let edit_class = win::wide("EDIT");
            let list_class = win::wide("LISTBOX");
            let button_class = win::wide("BUTTON");

            let title_ctl = create_control(
                &static_class,
                "Rusty Settings",
                WS_CHILD | WS_VISIBLE | SS_LEFT | SS_NOPREFIX,
                hwnd,
                0,
                instance,
            );
            MoveWindow(title_ctl, s(80), s(16), s(340), s(40), 1);
            SendMessageW(title_ctl, WM_SETFONT, font_title as Wparam, 1);

            let subtitle_ctl = create_control(
                &static_class,
                "Fast, safe Windows tweaks — every change is undoable. HKCU only, no admin.",
                WS_CHILD | WS_VISIBLE | SS_LEFT | SS_NOPREFIX,
                hwnd,
                0,
                instance,
            );
            MoveWindow(subtitle_ctl, s(82), s(58), s(520), s(22), 1);
            SendMessageW(subtitle_ctl, WM_SETFONT, font_small as Wparam, 1);

            let search_edit = create_control(
                &edit_class,
                "",
                WS_CHILD | WS_VISIBLE | WS_TABSTOP | ES_AUTOHSCROLL,
                hwnd,
                ID_SEARCH,
                instance,
            );
            SendMessageW(search_edit, WM_SETFONT, font as Wparam, 1);
            let cue = win::wide("Search settings…");
            SendMessageW(search_edit, EM_SETCUEBANNER, 1, cue.as_ptr() as Lparam);
            let dark_theme = win::wide("DarkMode_Explorer");
            SetWindowTheme(search_edit, dark_theme.as_ptr(), std::ptr::null());
            subclass_search(search_edit);

            let undo_btn = create_control(
                &button_class,
                "Undo",
                WS_CHILD | WS_VISIBLE | WS_TABSTOP | BS_OWNERDRAW | WS_CLIPSIBLINGS,
                hwnd,
                ID_UNDO,
                instance,
            );
            SendMessageW(undo_btn, WM_SETFONT, font_bold as Wparam, 1);
            subclass_button(undo_btn);

            let sidebar = create_control(
                &list_class,
                "",
                WS_CHILD
                    | WS_VISIBLE
                    | WS_TABSTOP
                    | LBS_NOTIFY
                    | LBS_NOINTEGRALHEIGHT
                    | LBS_OWNERDRAWFIXED
                    | LBS_HASSTRINGS,
                hwnd,
                ID_SIDEBAR,
                instance,
            );
            SendMessageW(sidebar, WM_SETFONT, font as Wparam, 1);
            SendMessageW(sidebar, LB_SETITEMHEIGHT, 0, s(46) as Lparam);
            SetWindowTheme(sidebar, dark_theme.as_ptr(), std::ptr::null());
            subclass_sidebar(sidebar);

            let footer_ctl = create_control(
                &static_class,
                "Rusty Settings v1.1.0",
                WS_CHILD | WS_VISIBLE | SS_LEFT | SS_NOPREFIX,
                hwnd,
                0,
                instance,
            );
            SendMessageW(footer_ctl, WM_SETFONT, font_small as Wparam, 1);

            let panel = CreateWindowExW(
                0,
                panel_class_name.as_ptr(),
                std::ptr::null(),
                WS_CHILD | WS_VISIBLE | WS_VSCROLL | WS_CLIPCHILDREN,
                s(232),
                s(88),
                s(780),
                s(560),
                hwnd,
                std::ptr::null_mut(),
                instance,
                std::ptr::null_mut(),
            );
            SetWindowTheme(panel, dark_theme.as_ptr(), std::ptr::null());

            let status = create_control(
                &static_class,
                "Ready. Toggle a setting, or pick a preset. Undo reverses the last change exactly.",
                WS_CHILD | WS_VISIBLE | SS_LEFT | SS_NOPREFIX,
                hwnd,
                0,
                instance,
            );
            SendMessageW(status, WM_SETFONT, font_small as Wparam, 1);

            // Pooled origin-aware enum menu popup (hidden until used).
            let menu = CreateWindowExW(
                WS_EX_TOPMOST | WS_EX_TOOLWINDOW,
                menu_class_name.as_ptr(),
                std::ptr::null(),
                WS_POPUP | WS_CLIPSIBLINGS,
                0,
                0,
                s(248),
                s(120),
                hwnd,
                std::ptr::null_mut(),
                instance,
                std::ptr::null_mut(),
            );

            let state_dir = default_state_dir();
            let favourites = Favourites::load(&state_dir.join("favourites.json"));
            let mut categories = vec![
                "All".to_string(),
                "Favourites".to_string(),
                "Recent".to_string(),
            ];
            categories.extend(engine.catalog.categories());
            categories.push("Presets".to_string());
            categories.push("History".to_string());
            categories.push("Tools".to_string());
            for cat in &categories {
                let w = win::wide(cat);
                SendMessageW(sidebar, LB_ADDSTRING, 0, w.as_ptr() as Lparam);
            }
            SendMessageW(sidebar, LB_SETCURSEL, 0, 0);

            let category_counts: Vec<usize> = categories
                .iter()
                .map(|c| match c.as_str() {
                    "All" => engine.catalog.settings.len(),
                    "Favourites" => favourites.ids.len(),
                    "Recent" => recent_ids(&engine.history, 20).len(),
                    "Presets" => engine.catalog.presets.len(),
                    "History" => engine.history.batches.len(),
                    "Tools" => 2,
                    _ => engine
                        .catalog
                        .settings
                        .iter()
                        .filter(|st| &st.category == c)
                        .count(),
                })
                .collect();

            let mut app = Box::new(App {
                engine,
                hwnd,
                panel,
                search_edit,
                sidebar,
                status,
                undo_btn,
                title_ctl,
                subtitle_ctl,
                footer_ctl,
                categories,
                favourites,
                state_dir,
                category_counts,
                rows: Vec::new(),
                buttons: Vec::new(),
                scroll: 0,
                hover_id: 0,
                scale,
                instance,
                font,
                font_bold,
                font_title,
                status_text:
                    "Ready. Toggle a setting, or pick a preset. Undo reverses the last change exactly."
                        .to_string(),
                font_small,
                font_eyebrow,
                brush_bg,
                brush_sidebar,
                brush_search,
                row_tops: Vec::new(),
                animations: animations_enabled(),
                timer_on: false,
                last_tick: 0.0,
                toggle_pos: Vec::new(),
                hover_pos: Vec::new(),
                undo_hover: 0.0,
                sidebar_pos: 0.0,
                sidebar_hover: -1,
                sidebar_hover_a: 0.0,
                intro_start: 0,
                status_a: 1.0,
                scroll_pos: 0.0,
                scroll_target: 0,
                toggle_vel: Vec::new(),
                search_a: 0.0,
                search_focus: false,
                mag_id: 0,
                mag_x: 0.0,
                mag_y: 0.0,
                progress_row: None,
                progress_start: 0,
                menu,
                menu_open: false,
                menu_row: 0,
                menu_setting: String::new(),
                menu_options: Vec::new(),
                menu_current: -1,
                menu_hover: -1,
                menu_a: 1.0,
                menu_from: Rect::default(),
                menu_to: Rect::default(),
            });
            let app_ptr = &mut *app as *mut App;
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, app_ptr as isize);
            SetWindowLongPtrW(menu, GWLP_USERDATA, app_ptr as isize);
            // Header/status controls painted once before userdata existed;
            // repaint them now so dark colours apply.
            for ctl in [title_ctl, subtitle_ctl, status, footer_ctl] {
                ShowWindow(ctl, SW_HIDE); // text painted by wnd_proc
            }
            for ctl in [sidebar, search_edit] {
                InvalidateRect(ctl, std::ptr::null(), 0);
            }
            app.layout_main();
            app.build_rows();
            ShowWindow(hwnd, SW_SHOW);
            UpdateWindow(hwnd);

            let mut msg = Msg {
                hwnd: std::ptr::null_mut(),
                message: 0,
                wparam: 0,
                lparam: 0,
                time: 0,
                pt_x: 0,
                pt_y: 0,
                private: 0,
            };
            while GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
            drop(app);
        }
    }
}
