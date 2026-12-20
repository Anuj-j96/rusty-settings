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
    const WS_BORDER: u32 = 0x0080_0000;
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
    const WM_DESTROY: u32 = 0x0002;
    const WM_SIZE: u32 = 0x0005;
    const WM_PAINT: u32 = 0x000F;
    const WM_ERASEBKGND: u32 = 0x0014;
    const WM_COMMAND: u32 = 0x0111;
    const WM_VSCROLL: u32 = 0x0115;
    const WM_MOUSEMOVE: u32 = 0x0200;
    const WM_MOUSEWHEEL: u32 = 0x020A;
    const WM_MOUSELEAVE: u32 = 0x02A3;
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
        fn DrawFocusRect(hdc: Hdc, rect: *const Rect) -> i32;
        fn BeginPaint(hwnd: Hwnd, ps: *mut PaintStruct) -> Hdc;
        fn EndPaint(hwnd: Hwnd, ps: *const PaintStruct) -> i32;
        fn TrackMouseEvent(tme: *mut TrackMouseEvent) -> i32;
        fn GetDlgCtrlID(hwnd: Hwnd) -> i32;
        fn GetDpiForWindow(hwnd: Hwnd) -> u32;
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
        categories: Vec<String>,
        rows: Vec<Row>,
        buttons: Vec<RowButtons>,
        scroll: i32,
        hover_id: usize, // control id under mouse, 0 = none
        scale: f32,      // DPI scale, 1.0 at 96 dpi
        instance: Hinstance,
        font: Hfont,
        font_bold: Hfont,
        font_small: Hfont,
        brush_bg: Hbrush,
        brush_card: Hbrush,
    }

    impl App {
        fn s(&self, v: i32) -> i32 {
            (v as f32 * self.scale).round() as i32
        }
        fn row_h(&self) -> i32 {
            self.s(88)
        }
        fn row_gap(&self) -> i32 {
            self.s(10)
        }

        fn set_status(&self, text: &str) {
            let w = win::wide(text);
            unsafe { SetWindowTextW(self.status, w.as_ptr()) };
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
                    let mut subtitle = format!("{} · {}", s.category, s.description);
                    if s.risk != rusty_settings::model::Risk::Safe {
                        subtitle.push_str(&format!(" [{}]", s.risk));
                    }
                    rows.push(Row {
                        kind: RowKind::Setting(s.id.clone()),
                        title: s.title.clone(),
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
            self.sync_buttons();
            self.update_scroll();
            self.layout_rows();
            unsafe { InvalidateRect(self.panel, std::ptr::null(), 0) };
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
            self.s(8) + i as i32 * (self.row_h() + self.row_gap()) - self.scroll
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
                MoveWindow(
                    self.search_edit,
                    w - self.s(392),
                    self.s(22),
                    self.s(248),
                    self.s(32),
                    1,
                );
                MoveWindow(
                    self.undo_btn,
                    w - self.s(132),
                    self.s(22),
                    self.s(116),
                    self.s(32),
                    1,
                );
                MoveWindow(
                    self.sidebar,
                    self.s(16),
                    top,
                    side_w,
                    (h - top - self.s(56)).max(50),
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
                    let card = Rect {
                        left: self.s(8),
                        top,
                        right: w - self.s(8),
                        bottom: top + self.row_h(),
                    };
                    let hovered = self.hover_id == ID_ACTION_BASE + i
                        || self.hover_id == ID_SECONDARY_BASE + i;
                    let fill = if hovered && row.enabled {
                        col_card_hover()
                    } else {
                        col_card()
                    };
                    let brush = CreateSolidBrush(fill);
                    let pen = CreatePen(0, 1, col_border());
                    let old_brush = SelectObject(mem, brush);
                    let old_pen = SelectObject(mem, pen);
                    let radius = self.s(14);
                    RoundRect(
                        mem,
                        card.left,
                        card.top,
                        card.right,
                        card.bottom,
                        radius,
                        radius,
                    );
                    SelectObject(mem, old_brush);
                    SelectObject(mem, old_pen);
                    DeleteObject(brush);
                    DeleteObject(pen);

                    // Accent bar on the left edge of enabled cards.
                    if row.enabled {
                        let bar = Rect {
                            left: card.left + self.s(10),
                            top: card.top + self.s(16),
                            right: card.left + self.s(14),
                            bottom: card.bottom - self.s(16),
                        };
                        let b = CreateSolidBrush(col_accent());
                        FillRect(mem, &bar, b);
                        DeleteObject(b);
                    }

                    let has_secondary = row.secondary_label.is_some();
                    let text_right =
                        w - btn_w - self.s(36) - if has_secondary { self.s(104) } else { 0 };
                    let text_left = card.left + self.s(28);

                    // Title (single line, ellipsis)
                    SelectObject(mem, self.font_bold);
                    SetTextColor(mem, if row.enabled { col_text() } else { col_muted() });
                    let wtitle = win::wide(&row.title);
                    let mut tr = Rect {
                        left: text_left,
                        top: card.top + self.s(12),
                        right: text_right,
                        bottom: card.top + self.s(38),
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
                    SetTextColor(mem, col_muted());
                    let wsub = win::wide(&row.subtitle);
                    let mut sr = Rect {
                        left: text_left,
                        top: card.top + self.s(40),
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

                    // Build-gated badge
                    if row.gated {
                        let badge = win::wide("WINDOWS 11 ONLY");
                        SelectObject(mem, self.font_small);
                        let bw = self.s(148);
                        let br = Rect {
                            left: text_right - bw,
                            top: card.top + self.s(10),
                            right: text_right,
                            bottom: card.top + self.s(30),
                        };
                        let bb = CreateSolidBrush(col_btn());
                        let bp = CreatePen(0, 1, col_border());
                        let ob = SelectObject(mem, bb);
                        let op = SelectObject(mem, bp);
                        RoundRect(
                            mem,
                            br.left,
                            br.top,
                            br.right,
                            br.bottom,
                            self.s(10),
                            self.s(10),
                        );
                        SelectObject(mem, ob);
                        SelectObject(mem, op);
                        DeleteObject(bb);
                        DeleteObject(bp);
                        SetTextColor(mem, col_accent());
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
                    SelectObject(mem, self.font);
                    SetTextColor(mem, col_muted());
                    let msg = win::wide("No settings match your search.");
                    let mut r = Rect {
                        left: self.s(24),
                        top: self.s(24),
                        right: w - self.s(24),
                        bottom: self.s(60),
                    };
                    DrawTextW(
                        mem,
                        msg.as_ptr(),
                        -1,
                        &mut r,
                        DT_LEFT | DT_SINGLELINE | DT_NOPREFIX,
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
                        InvalidateRect(hwnd, std::ptr::null(), 0);
                        if old != 0 {
                            invalidate_hover(app, old);
                        }
                        InvalidateRect(app.panel, std::ptr::null(), 0);
                    }
                } else if app.hover_id == id {
                    app.hover_id = 0;
                    InvalidateRect(hwnd, std::ptr::null(), 0);
                    InvalidateRect(app.panel, std::ptr::null(), 0);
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
                    let delta = match msg {
                        WM_MOUSEWHEEL => {
                            let d = ((w >> 16) & 0xffff) as i16 as i32;
                            -d / 120 * app.s(72)
                        }
                        _ => match (w & 0xffff) as u32 {
                            0 => -app.s(72),
                            1 => app.s(72),
                            2 => -page_h,
                            3 => page_h,
                            5 => ((w >> 16) & 0xffff) as i16 as i32 - app.scroll,
                            _ => 0,
                        },
                    };
                    if delta != 0 {
                        app.scroll += delta;
                        app.update_scroll();
                        app.layout_rows();
                        InvalidateRect(hwnd, std::ptr::null(), 0);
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
        let hovered = app.hover_id == id && enabled;
        unsafe {
            // Card-coloured backdrop so rounded corners blend into the card.
            FillRect(hdc, &rc, app.brush_card);
            SetBkMode(hdc, 1);

            if let Some(on) = toggle_on {
                // Big pill toggle on the right, ON/OFF label on the left.
                let track_w = app.s(66);
                let track_h = app.s(32);
                let track_x = rc.right - track_w - app.s(4);
                let track_y = rc.top + (rc.bottom - rc.top - track_h) / 2;
                let fill = if !enabled {
                    col_off()
                } else if on {
                    if hovered {
                        col_accent_hover()
                    } else {
                        col_accent()
                    }
                } else if hovered || pressed {
                    col_btn_hover()
                } else {
                    col_btn()
                };
                let brush = CreateSolidBrush(fill);
                let pen = CreatePen(0, 1, if enabled { fill } else { col_border() });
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
                // Knob with subtle ring
                let knob_d = track_h - app.s(8);
                let knob_x = if on {
                    track_x + track_w - knob_d - app.s(4)
                } else {
                    track_x + app.s(4)
                };
                let knob_brush = CreateSolidBrush(rgb(255, 255, 255));
                let knob_pen = CreatePen(0, 1, rgb(210, 202, 190));
                SelectObject(hdc, knob_brush);
                SelectObject(hdc, knob_pen);
                Ellipse(
                    hdc,
                    knob_x,
                    track_y + app.s(4),
                    knob_x + knob_d,
                    track_y + app.s(4) + knob_d,
                );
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
                        col_muted()
                    } else if on {
                        col_accent()
                    } else {
                        col_muted()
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
            } else {
                // Rounded action button (enum / Open / Apply / Preview / Undo)
                let is_undo = id == ID_UNDO;
                let fill = if !enabled {
                    col_btn()
                } else if pressed {
                    col_accent()
                } else if hovered {
                    col_btn_hover()
                } else {
                    col_btn()
                };
                let border = if is_undo || hovered {
                    col_accent()
                } else {
                    col_border()
                };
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
                SetTextColor(hdc, if enabled { col_text() } else { col_muted() });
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
            if focused {
                let fr = Rect {
                    left: rc.left + 2,
                    top: rc.top + 2,
                    right: rc.right - 2,
                    bottom: rc.bottom - 2,
                };
                DrawFocusRect(hdc, &fr);
            }
        }
    }

    fn draw_sidebar_item(app: &App, item: &DrawItemStruct) {
        if item.item_id == u32::MAX {
            return;
        }
        let hdc = item.hdc;
        let rc = item.rc_item;
        let selected = item.item_state & ODS_SELECTED != 0;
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
            if selected {
                let brush = CreateSolidBrush(col_accent());
                let pen = CreatePen(0, 1, col_accent());
                let ob = SelectObject(hdc, brush);
                let op = SelectObject(hdc, pen);
                RoundRect(
                    hdc,
                    rc.left + app.s(2),
                    rc.top + app.s(2),
                    rc.right - app.s(2),
                    rc.bottom - app.s(2),
                    app.s(10),
                    app.s(10),
                );
                SelectObject(hdc, ob);
                SelectObject(hdc, op);
                DeleteObject(brush);
                DeleteObject(pen);
            }
            SetBkMode(hdc, 1);
            SelectObject(hdc, if selected { app.font_bold } else { app.font });
            SetTextColor(
                hdc,
                if selected {
                    rgb(255, 255, 255)
                } else {
                    col_text()
                },
            );
            let wlabel = win::wide(&label);
            let mut tr = Rect {
                left: rc.left + app.s(16),
                top: rc.top,
                right: rc.right - app.s(8),
                bottom: rc.bottom,
            };
            DrawTextW(
                hdc,
                wlabel.as_ptr(),
                -1,
                &mut tr,
                DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS | DT_NOPREFIX,
            );
        }
    }

    unsafe extern "system" fn wnd_proc(hwnd: Hwnd, msg: u32, w: Wparam, l: Lparam) -> Lresult {
        match msg {
            WM_DESTROY => {
                PostQuitMessage(0);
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
                    // Accent line under the header
                    let line = Rect {
                        left: app.s(16),
                        top: app.s(76),
                        right: r.right - app.s(16),
                        bottom: app.s(78),
                    };
                    let b = CreateSolidBrush(col_accent());
                    FillRect(hdc, &line, b);
                    DeleteObject(b);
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
                    SetBkMode(hdc, 1);
                    SetTextColor(hdc, col_text());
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
            let font_title = make_font(27, 700, scale);
            let s = |v: i32| (v as f32 * scale).round() as i32;

            let static_class = win::wide("STATIC");
            let edit_class = win::wide("EDIT");
            let list_class = win::wide("LISTBOX");
            let button_class = win::wide("BUTTON");

            let title_ctl = create_control(
                &static_class,
                "Rusty Settings",
                WS_CHILD | WS_VISIBLE | SS_LEFT,
                hwnd,
                0,
                instance,
            );
            MoveWindow(title_ctl, s(16), s(10), s(320), s(38), 1);
            SendMessageW(title_ctl, WM_SETFONT, font_title as Wparam, 1);

            let subtitle_ctl = create_control(
                &static_class,
                "Fast, safe Windows tweaks — every change is undoable. HKCU only, no admin.",
                WS_CHILD | WS_VISIBLE | SS_LEFT,
                hwnd,
                0,
                instance,
            );
            MoveWindow(subtitle_ctl, s(16), s(50), s(560), s(22), 1);
            SendMessageW(subtitle_ctl, WM_SETFONT, font_small as Wparam, 1);

            let search_edit = create_control(
                &edit_class,
                "",
                WS_CHILD | WS_VISIBLE | WS_BORDER | WS_TABSTOP | ES_AUTOHSCROLL,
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
            SendMessageW(sidebar, LB_SETITEMHEIGHT, 0, s(38) as Lparam);
            SetWindowTheme(sidebar, dark_theme.as_ptr(), std::ptr::null());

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
                WS_CHILD | WS_VISIBLE | SS_LEFT,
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

            let mut app = Box::new(App {
                engine,
                hwnd,
                panel,
                search_edit,
                sidebar,
                status,
                undo_btn,
                categories,
                rows: Vec::new(),
                buttons: Vec::new(),
                scroll: 0,
                hover_id: 0,
                scale,
                instance,
                font,
                font_bold,
                font_small,
                brush_bg,
                brush_card,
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
