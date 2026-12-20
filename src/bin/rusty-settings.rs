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
//! fade. Memory/CPU honesty: ONE 16 ms timer exists only while an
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
        rgb(42, 38, 33)
    }
    fn col_card_hover() -> u32 {
        rgb(50, 45, 39)
    }
    fn col_border() -> u32 {
        rgb(66, 59, 50)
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
        rgb(96, 89, 80)
    }
    fn col_btn() -> u32 {
        rgb(58, 53, 47)
    }
    fn col_btn_hover() -> u32 {
        rgb(74, 68, 60)
    }
    fn col_card_top() -> u32 {
        rgb(48, 43, 37)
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
    }

    fn now_ms() -> u64 {
        unsafe { GetTickCount64() }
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
    }

    #[link(name = "uxtheme")]
    extern "system" {
        fn SetWindowTheme(hwnd: Hwnd, sub_app: *const u16, sub_id: *const u16) -> i32;
    }

    #[derive(Clone)]
    enum RowKind {
        Setting(String),
        Preset(String),
    }

    struct Row {
        kind: RowKind,
        title: String,
        eyebrow: String, // category (or PRESET), shown small above title
        subtitle: String,
        action_label: String,
        secondary_label: Option<String>,
        toggle_on: Option<bool>,
        enabled: bool,
        gated: bool, // needs a newer Windows build: show badge, disable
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
        category_counts: Vec<usize>,
        rows: Vec<Row>,
        buttons: Vec<RowButtons>,
        scroll: i32,
        hover_id: usize, // control id under mouse, 0 = none
        scale: f32,      // DPI scale, 1.0 at 96 dpi
        instance: Hinstance,
        font: Hfont,
        font_bold: Hfont,
        font_small: Hfont,
        font_eyebrow: Hfont,
        brush_bg: Hbrush,
        brush_card: Hbrush,
        // --- animation state: a few f32s, one shared timer, idle = off ---
        animations: bool,
        timer_on: bool,
        last_tick: u64,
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
    }

    impl App {
        fn s(&self, v: i32) -> i32 {
            (v as f32 * self.scale).round() as i32
        }
        fn row_h(&self) -> i32 {
            self.s(96)
        }
        fn row_gap(&self) -> i32 {
            self.s(10)
        }

        fn set_status(&mut self, text: &str) {
            let w = win::wide(text);
            unsafe { SetWindowTextW(self.status, w.as_ptr()) };
            self.status_a = if self.animations { 0.0 } else { 1.0 };
            unsafe { InvalidateRect(self.status, std::ptr::null(), 0) };
            self.ensure_timer();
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
            for i in 0..self.buttons.len() {
                if let Some(t) = self.toggle_target(i) {
                    if (self.toggle_pos[i] - t).abs() > 0.005 {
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
                self.last_tick = now_ms();
                unsafe { SetTimer(self.hwnd, ANIM_TIMER_ID, 16, std::ptr::null_mut()) };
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
        }

        /// One animation frame. Repaints only what moved; kills the timer
        /// when settled so idle CPU/memory cost is zero.
        fn on_anim_tick(&mut self) {
            let now = now_ms();
            let dt = (now.saturating_sub(self.last_tick) as f32).clamp(1.0, 50.0);
            self.last_tick = now;
            let mut panel_dirty = false;
            let mut sidebar_dirty = false;

            for i in 0..self.buttons.len() {
                let mut dirty = false;
                if let Some(t) = self.toggle_target(i) {
                    let d = t - self.toggle_pos[i];
                    if d.abs() > 0.005 {
                        self.toggle_pos[i] += d * approach(dt, 42.0); // ~140ms slide
                        if (t - self.toggle_pos[i]).abs() <= 0.005 {
                            self.toggle_pos[i] = t;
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
                unsafe { InvalidateRect(self.status, std::ptr::null(), 0) };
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
            if panel_dirty {
                unsafe { InvalidateRect(self.panel, std::ptr::null(), 0) };
            }
            if !self.animating() && self.timer_on {
                unsafe { KillTimer(self.hwnd, ANIM_TIMER_ID) };
                self.timer_on = false;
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
            if category == "Presets" {
                for p in &self.engine.catalog.presets {
                    if !query.is_empty() && !p.title.to_lowercase().contains(&query.to_lowercase())
                    {
                        continue;
                    }
                    rows.push(Row {
                        kind: RowKind::Preset(p.id.clone()),
                        title: p.title.clone(),
                        eyebrow: "PRESET".to_string(),
                        subtitle: p.description.clone(),
                        action_label: "Apply".to_string(),
                        secondary_label: Some("Preview".to_string()),
                        toggle_on: None,
                        enabled: true,
                        gated: false,
                    });
                }
            } else {
                let settings: Vec<_> = if query.trim().is_empty() {
                    self.engine.catalog.settings.iter().collect()
                } else {
                    search(&self.engine.catalog, &query)
                };
                for s in settings {
                    if category != "All" && s.category != category {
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
                        eyebrow: s.category.to_uppercase(),
                        subtitle,
                        action_label,
                        secondary_label: None,
                        toggle_on,
                        enabled: applies,
                        gated: !applies,
                    });
                }
            }
            self.rows = rows;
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
            let n = self.rows.len() as i32;
            if n == 0 {
                self.s(16)
            } else {
                n * self.row_h() + (n - 1) * self.row_gap() + self.s(16)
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
            let intro_off = ((1.0 - self.intro_p(i)) * self.s(16) as f32).round() as i32;
            self.s(8) + i as i32 * (self.row_h() + self.row_gap()) - self.scroll + intro_off
        }

        fn layout_rows(&self) {
            let (w, _) = self.panel_size();
            let btn_w = self.s(176);
            let btn2_w = self.s(96);
            let btn_h = self.s(42);
            for (i, b) in self.buttons.iter().enumerate() {
                if i >= self.rows.len() {
                    break;
                }
                let y = self.row_top(i) + (self.row_h() - btn_h) / 2;
                let action_x = w - btn_w - self.s(24);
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
            let side_w = self.s(204);
            let top = self.s(88);
            unsafe {
                // Edit sits inside the rounded pill painted by WM_PAINT,
                // leaving room for the drawn magnifier on its left.
                MoveWindow(
                    self.search_edit,
                    w - self.s(392) + self.s(36),
                    self.s(27),
                    self.s(248) - self.s(48),
                    self.s(22),
                    1,
                );
                MoveWindow(
                    self.undo_btn,
                    w - self.s(132),
                    self.s(20),
                    self.s(116),
                    self.s(36),
                    1,
                );
                MoveWindow(
                    self.sidebar,
                    self.s(16),
                    top,
                    side_w,
                    (h - top - self.s(88)).max(50),
                    1,
                );
                MoveWindow(
                    self.footer_ctl,
                    self.s(20),
                    h - self.s(74),
                    side_w,
                    self.s(20),
                    1,
                );
                MoveWindow(
                    self.panel,
                    self.s(16) + side_w + self.s(12),
                    top,
                    (w - side_w - self.s(44)).max(100),
                    (h - top - self.s(56)).max(50),
                    1,
                );
                MoveWindow(
                    self.status,
                    self.s(16),
                    h - self.s(44),
                    (w - self.s(32)).max(50),
                    self.s(32),
                    1,
                );
            }
            self.update_scroll();
            self.layout_rows();
        }

        fn on_action(&mut self, index: usize, secondary: bool) {
            let Some(row) = self.rows.get(index).cloned_kind() else {
                return;
            };
            match row {
                RowKind::Setting(id) => {
                    let Some(setting) = self.engine.catalog.get(&id).cloned() else {
                        return;
                    };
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
                        SettingKind::Enum => {
                            let state = self.engine.state(&setting).unwrap_or(State::Unknown);
                            let current = match &state {
                                State::Enum(cur) => setting
                                    .options
                                    .iter()
                                    .position(|o| &o.id == cur)
                                    .map(|p| (p + 1) % setting.options.len())
                                    .unwrap_or(0),
                                _ => 0,
                            };
                            let next_id = setting.options[current].id.clone();
                            self.engine
                                .apply_setting(&id, &next_id, false)
                                .map(|o| outcome_text(&o))
                        }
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
                        }
                        Err(e) => self.set_status(&format!("Error: {e}")),
                    }
                }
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

        /// Double-buffered panel paint: cards + row text. Buttons are real
        /// child controls painted by WM_DRAWITEM on top.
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

                let btn_w = self.s(176);
                for (i, row) in self.rows.iter().enumerate() {
                    let top = self.row_top(i);
                    if top + self.row_h() < 0 || top > h {
                        continue;
                    }
                    let p = self.intro_p(i); // intro fade 0..1
                    let fade = |c: u32| lerp_color(col_bg(), c, p);
                    let card = Rect {
                        left: self.s(8),
                        top,
                        right: w - self.s(8),
                        bottom: top + self.row_h(),
                    };
                    let hover_a = self.hover_pos.get(i).copied().unwrap_or(0.0);
                    // Card: soft vertical gradient (12 strips, visible
                    // cards only, double-buffered, clipped to rounded
                    // corners) + 1px border. Hover fades it lighter.
                    let corner = self.s(14);
                    let rgn = CreateRoundRectRgn(
                        card.left,
                        card.top,
                        card.right + 1,
                        card.bottom + 1,
                        corner,
                        corner,
                    );
                    SelectClipRgn(mem, rgn);
                    let base_top = lerp_color(col_card_top(), col_card_hover(), hover_a);
                    let base_bot = lerp_color(col_card(), col_card_hover(), hover_a * 0.7);
                    let strips = 12;
                    let card_h = card.bottom - card.top;
                    for s_i in 0..strips {
                        let t = s_i as f32 / (strips - 1) as f32;
                        let col = fade(lerp_color(base_top, base_bot, t));
                        let strip = Rect {
                            left: card.left,
                            top: card.top + card_h * s_i / strips,
                            right: card.right,
                            bottom: card.top + card_h * (s_i + 1) / strips,
                        };
                        let b = CreateSolidBrush(col);
                        FillRect(mem, &strip, b);
                        DeleteObject(b);
                    }
                    SelectClipRgn(mem, std::ptr::null_mut());
                    DeleteObject(rgn);
                    let pen_col = fade(lerp_color(col_border(), col_accent(), hover_a * 0.55));
                    let pen = CreatePen(0, 1, pen_col);
                    let hollow = GetStockObject(5); // HOLLOW_BRUSH
                    let old_brush = SelectObject(mem, hollow);
                    let old_pen = SelectObject(mem, pen);
                    RoundRect(
                        mem,
                        card.left,
                        card.top,
                        card.right,
                        card.bottom,
                        corner,
                        corner,
                    );
                    SelectObject(mem, old_brush);
                    SelectObject(mem, old_pen);
                    DeleteObject(pen);

                    // Accent bar: faint at rest, full accent on hover.
                    if row.enabled {
                        let bar_col = fade(lerp_color(
                            col_border(),
                            col_accent(),
                            0.35 + 0.65 * hover_a,
                        ));
                        let bar = Rect {
                            left: card.left + self.s(10),
                            top: card.top + self.s(18),
                            right: card.left + self.s(14),
                            bottom: card.bottom - self.s(18),
                        };
                        let b = CreateSolidBrush(bar_col);
                        FillRect(mem, &bar, b);
                        DeleteObject(b);
                    }

                    let has_secondary = row.secondary_label.is_some();
                    let text_right =
                        w - btn_w - self.s(36) - if has_secondary { self.s(104) } else { 0 };
                    let text_left = card.left + self.s(28);

                    // Eyebrow: category, small accent caps
                    SelectObject(mem, self.font_eyebrow);
                    SetTextColor(
                        mem,
                        fade(if row.enabled {
                            col_accent()
                        } else {
                            col_muted()
                        }),
                    );
                    let weye = win::wide(&row.eyebrow);
                    let mut er = Rect {
                        left: text_left,
                        top: card.top + self.s(10),
                        right: text_right,
                        bottom: card.top + self.s(28),
                    };
                    DrawTextW(
                        mem,
                        weye.as_ptr(),
                        -1,
                        &mut er,
                        DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS | DT_NOPREFIX,
                    );

                    // Title (single line, ellipsis)
                    SelectObject(mem, self.font_bold);
                    SetTextColor(
                        mem,
                        fade(if row.enabled { col_text() } else { col_muted() }),
                    );
                    let wtitle = win::wide(&row.title);
                    let mut tr = Rect {
                        left: text_left,
                        top: card.top + self.s(28),
                        right: text_right,
                        bottom: card.top + self.s(54),
                    };
                    DrawTextW(
                        mem,
                        wtitle.as_ptr(),
                        -1,
                        &mut tr,
                        DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS | DT_NOPREFIX,
                    );

                    // Subtitle (wraps, two lines fit inside the card)
                    SelectObject(mem, self.font_small);
                    SetTextColor(mem, fade(col_muted()));
                    let wsub = win::wide(&row.subtitle);
                    let mut sr = Rect {
                        left: text_left,
                        top: card.top + self.s(56),
                        right: text_right,
                        bottom: card.bottom - self.s(8),
                    };
                    DrawTextW(
                        mem,
                        wsub.as_ptr(),
                        -1,
                        &mut sr,
                        DT_LEFT | DT_WORDBREAK | DT_NOPREFIX,
                    );

                    // Build-gated badge as a proper pill chip
                    if row.gated {
                        let badge = win::wide("WINDOWS 11 ONLY");
                        SelectObject(mem, self.font_eyebrow);
                        let bw = self.s(132);
                        let br = Rect {
                            left: text_right - bw,
                            top: card.top + self.s(10),
                            right: text_right,
                            bottom: card.top + self.s(32),
                        };
                        let bb = CreateSolidBrush(fade(col_btn()));
                        let bp = CreatePen(0, 1, fade(col_accent()));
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
                        SetTextColor(mem, fade(col_accent()));
                        let mut btr = br;
                        DrawTextW(
                            mem,
                            badge.as_ptr(),
                            -1,
                            &mut btr,
                            DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
                        );
                    }
                }

                if self.rows.is_empty() {
                    // Empty state: gear mark + two lines, centered.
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
                    app.ensure_timer();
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
    fn draw_category_glyph(hdc: Hdc, category: &str, cx: i32, cy: i32, r: i32, color: u32) {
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
                    draw_gear(hdc, cx, cy, r, color, col_bg());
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
            // Backdrop matching the card gradient mid-tone (incl. hover
            // fade) so the button blends into its card seamlessly.
            let card_mid = lerp_color(
                lerp_color(col_card_top(), col_card(), 0.5),
                col_card_hover(),
                hover_a * 0.85,
            );
            let backdrop = CreateSolidBrush(if id == ID_UNDO {
                col_bg()
            } else {
                fade(card_mid)
            });
            FillRect(hdc, &rc, backdrop);
            DeleteObject(backdrop);
            SetBkMode(hdc, 1);

            if let Some(on) = toggle_on {
                // Big pill toggle on the right, ON/OFF label on the left.
                let track_w = app.s(66);
                let track_h = app.s(32);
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
                // Knob slides with eased position; soft shadow under it,
                // slight shrink while pressed.
                let shrink = if pressed && enabled { app.s(3) } else { 0 };
                let knob_d = track_h - app.s(8) - shrink;
                let travel = track_w - knob_d - app.s(8);
                let knob_x = track_x + app.s(4) + (travel as f32 * eased).round() as i32;
                let knob_y = track_y + (track_h - knob_d) / 2;
                let shadow = CreateSolidBrush(fade(col_shadow()));
                let shadow_pen = CreatePen(0, 1, fade(col_shadow()));
                SelectObject(hdc, shadow);
                SelectObject(hdc, shadow_pen);
                Ellipse(
                    hdc,
                    knob_x,
                    knob_y + app.s(2),
                    knob_x + knob_d,
                    knob_y + app.s(2) + knob_d,
                );
                DeleteObject(shadow);
                DeleteObject(shadow_pen);
                let knob_brush = CreateSolidBrush(fade(rgb(255, 255, 255)));
                let knob_pen = CreatePen(0, 1, fade(rgb(210, 202, 190)));
                SelectObject(hdc, knob_brush);
                SelectObject(hdc, knob_pen);
                Ellipse(hdc, knob_x, knob_y, knob_x + knob_d, knob_y + knob_d);
                SelectObject(hdc, old_brush);
                SelectObject(hdc, old_pen);
                DeleteObject(brush);
                DeleteObject(pen);
                DeleteObject(knob_brush);
                DeleteObject(knob_pen);
                // ON/OFF text
                SelectObject(hdc, app.font_bold);
                SetTextColor(
                    hdc,
                    if !enabled {
                        fade(col_muted())
                    } else {
                        fade(lerp_color(col_muted(), col_accent(), eased))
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
                    col_border(),
                    col_accent(),
                    if is_undo {
                        0.65 + 0.35 * hover_a
                    } else {
                        hover_a
                    },
                ));
                let brush = CreateSolidBrush(fill);
                let pen = CreatePen(0, if is_undo { 2 } else { 1 }, border);
                let old_brush = SelectObject(hdc, brush);
                let old_pen = SelectObject(hdc, pen);
                let inset = if is_undo { 1 } else { 0 };
                RoundRect(
                    hdc,
                    rc.left + inset,
                    rc.top + inset,
                    rc.right - inset,
                    rc.bottom - inset,
                    app.s(12),
                    app.s(12),
                );
                SelectObject(hdc, old_brush);
                SelectObject(hdc, old_pen);
                DeleteObject(brush);
                DeleteObject(pen);
                SelectObject(hdc, if is_undo { app.font_bold } else { app.font });
                SetTextColor(hdc, fade(if enabled { col_text() } else { col_muted() }));
                let wlabel = win::wide(&label);
                let mut text_rc = Rect {
                    left: rc.left + app.s(6),
                    top: rc.top,
                    right: rc.right - app.s(6),
                    bottom: rc.bottom,
                };
                DrawTextW(
                    hdc,
                    wlabel.as_ptr(),
                    -1,
                    &mut text_rc,
                    DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS | DT_NOPREFIX,
                );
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
                    app.s(12),
                    app.s(12),
                );
                SelectObject(hdc, ob);
                SelectObject(hdc, op);
                DeleteObject(pen);
            }
        }
    }

    fn draw_sidebar_item(app: &App, item: &DrawItemStruct) {
        if item.item_id == u32::MAX {
            return;
        }
        let hdc = item.hdc;
        let rc = item.rc_item;
        let idx = item.item_id as usize;
        unsafe {
            FillRect(hdc, &rc, app.brush_bg);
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
            let pill = Rect {
                left: rc.left + app.s(2),
                top: rc.top + pill_top + app.s(2),
                right: rc.right - app.s(2),
                bottom: rc.top + pill_top + item_h - app.s(2),
            };
            if pill.bottom > rc.top && pill.top < rc.bottom {
                let brush = CreateSolidBrush(col_accent());
                let pen = CreatePen(0, 1, col_accent());
                let ob = SelectObject(hdc, brush);
                let op = SelectObject(hdc, pen);
                RoundRect(
                    hdc,
                    pill.left,
                    pill.top,
                    pill.right,
                    pill.bottom,
                    app.s(12),
                    app.s(12),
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
                    let col = lerp_color(col_bg(), col_card_hover(), app.sidebar_hover_a);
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
            draw_category_glyph(
                hdc,
                &label,
                rc.left + app.s(22),
                (rc.top + rc.bottom) / 2,
                app.s(8),
                lerp_color(col_muted(), rgb(255, 255, 255), sel_a),
            );
            SelectObject(hdc, if sel_a > 0.5 { app.font_bold } else { app.font });
            SetTextColor(hdc, lerp_color(col_text(), rgb(255, 255, 255), sel_a));
            let wlabel = win::wide(&label);
            let mut tr = Rect {
                left: rc.left + app.s(42),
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
                    // Logo mark: Anuj's gear+toggle, drawn in GDI
                    draw_gear(hdc, app.s(40), app.s(40), app.s(24), col_accent(), col_bg());
                    // Search pill behind the borderless edit + magnifier
                    let pill = Rect {
                        left: r.right - app.s(392),
                        top: app.s(20),
                        right: r.right - app.s(144),
                        bottom: app.s(56),
                    };
                    let pb = CreateSolidBrush(col_card());
                    let pp = CreatePen(0, 1, col_border());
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
                    let mg_pen = CreatePen(0, 2, col_muted());
                    let hollow = GetStockObject(5);
                    let ob2 = SelectObject(hdc, hollow);
                    let op2 = SelectObject(hdc, mg_pen);
                    let (mx, my, mr) = (pill.left + app.s(18), app.s(36), app.s(7));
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
                    // Accent gradient line under the header
                    let line_w = (r.right - app.s(32)).max(1);
                    let segs = 24;
                    for i in 0..segs {
                        let t = i as f32 / (segs - 1) as f32;
                        let col = lerp_color(col_accent(), col_bg(), t * t);
                        let seg = Rect {
                            left: app.s(16) + line_w * i / segs,
                            top: app.s(76),
                            right: app.s(16) + line_w * (i + 1) / segs,
                            bottom: app.s(78),
                        };
                        let b = CreateSolidBrush(col);
                        FillRect(hdc, &seg, b);
                        DeleteObject(b);
                    }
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
                    if (id == ID_SEARCH && code == EN_CHANGE)
                        || (id == ID_SIDEBAR && code == LBN_SELCHANGE)
                    {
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
                    SetBkColor(hdc, col_card());
                    if msg == WM_CTLCOLOREDIT {
                        return app.brush_card as Lresult;
                    }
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
            let brush_card = CreateSolidBrush(col_card());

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
            let font_bold = make_font(16, 600, scale);
            let font_small = make_font(13, 400, scale);
            let font_eyebrow = make_font(11, 700, scale);
            let font_title = make_font(27, 700, scale);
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
            MoveWindow(title_ctl, s(76), s(10), s(320), s(38), 1);
            SendMessageW(title_ctl, WM_SETFONT, font_title as Wparam, 1);

            let subtitle_ctl = create_control(
                &static_class,
                "Fast, safe Windows tweaks — every change is undoable. HKCU only, no admin.",
                WS_CHILD | WS_VISIBLE | SS_LEFT | SS_NOPREFIX,
                hwnd,
                0,
                instance,
            );
            MoveWindow(subtitle_ctl, s(78), s(50), s(520), s(22), 1);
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
            SendMessageW(sidebar, LB_SETITEMHEIGHT, 0, s(40) as Lparam);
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

            let mut categories = vec!["All".to_string()];
            categories.extend(engine.catalog.categories());
            categories.push("Presets".to_string());
            for cat in &categories {
                let w = win::wide(cat);
                SendMessageW(sidebar, LB_ADDSTRING, 0, w.as_ptr() as Lparam);
            }
            SendMessageW(sidebar, LB_SETCURSEL, 0, 0);

            let category_counts: Vec<usize> = categories
                .iter()
                .map(|c| match c.as_str() {
                    "All" => engine.catalog.settings.len(),
                    "Presets" => engine.catalog.presets.len(),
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
                category_counts,
                rows: Vec::new(),
                buttons: Vec::new(),
                scroll: 0,
                hover_id: 0,
                scale,
                instance,
                font,
                font_bold,
                font_small,
                font_eyebrow,
                brush_bg,
                brush_card,
                animations: animations_enabled(),
                timer_on: false,
                last_tick: 0,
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
            });
            let app_ptr = &mut *app as *mut App;
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, app_ptr as isize);
            // Header/status controls painted once before userdata existed;
            // repaint them now so dark colours apply.
            for ctl in [title_ctl, subtitle_ctl, status, sidebar, search_edit] {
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
