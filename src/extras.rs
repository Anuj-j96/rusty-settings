//! Rusty-only extras Windows does not have (v4.4): Auto Dark Mode
//! schedule, Hot Corners, global mic-mute hotkey, battery percent.
//!
//! Honest scope: the background threads run while Rusty Settings is
//! open (there is no tray helper yet), and the UI says exactly that.
//! Pure decisions (schedule, corner) are unit-tested; the Windows
//! calls are thin FFI in `win.rs`.

use std::sync::atomic::{AtomicBool, AtomicU16, Ordering};

static AUTO_DARK: AtomicBool = AtomicBool::new(false);
static DARK_FROM: AtomicU16 = AtomicU16::new(19 * 60);
static LIGHT_FROM: AtomicU16 = AtomicU16::new(7 * 60);
static HOT_CORNERS: AtomicBool = AtomicBool::new(false);
static MIC_HOTKEY: AtomicBool = AtomicBool::new(false);

/// Should the theme be dark at `now` (minutes since midnight)?
/// Dark from `dark_from`, light from `light_from`; wraps midnight.
pub fn should_be_dark(now: u16, dark_from: u16, light_from: u16) -> bool {
    if dark_from == light_from {
        return false;
    }
    if dark_from < light_from {
        now >= dark_from && now < light_from
    } else {
        now >= dark_from || now < light_from
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Corner {
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
}

/// Which screen corner the cursor is in (4px zone), if any.
pub fn corner_at(x: i32, y: i32, width: i32, height: i32) -> Option<Corner> {
    const ZONE: i32 = 4;
    let left = x <= ZONE;
    let right = x >= width - 1 - ZONE;
    let top = y <= ZONE;
    let bottom = y >= height - 1 - ZONE;
    match (top, bottom, left, right) {
        (true, _, true, _) => Some(Corner::TopLeft),
        (true, _, _, true) => Some(Corner::TopRight),
        (_, true, true, _) => Some(Corner::BottomLeft),
        (_, true, _, true) => Some(Corner::BottomRight),
        _ => None,
    }
}

/// Win+key each corner sends: Task View, notifications, Start, desktop.
pub fn corner_key(corner: Corner) -> u16 {
    match corner {
        Corner::TopLeft => 0x09,     // Tab
        Corner::TopRight => 0x4E,    // N
        Corner::BottomLeft => 0x5B,  // Win itself (Start)
        Corner::BottomRight => 0x44, // D
    }
}

pub fn battery_percent() -> Option<u8> {
    #[cfg(windows)]
    {
        crate::win::battery_percent()
    }
    #[cfg(not(windows))]
    {
        None
    }
}

fn now_minutes() -> u16 {
    // Local time without a date crate: seconds since epoch + the OS
    // offset is not portable, so Windows asks PowerShell-free via the
    // registry-free route below; elsewhere the schedule is inert.
    #[cfg(windows)]
    {
        // `time /t` is localized; SYSTEMTIME via kernel32 is exact.
        #[repr(C)]
        struct SystemTime {
            year: u16,
            month: u16,
            day_of_week: u16,
            day: u16,
            hour: u16,
            minute: u16,
            second: u16,
            millis: u16,
        }
        #[link(name = "kernel32")]
        extern "system" {
            fn GetLocalTime(time: *mut SystemTime);
        }
        let mut t = SystemTime {
            year: 0,
            month: 0,
            day_of_week: 0,
            day: 0,
            hour: 0,
            minute: 0,
            second: 0,
            millis: 0,
        };
        unsafe { GetLocalTime(&mut t) };
        t.hour * 60 + t.minute
    }
    #[cfg(not(windows))]
    {
        12 * 60
    }
}

fn apply_dark(dark: bool) {
    #[cfg(windows)]
    {
        use crate::backend::Backend;
        let mut backend = crate::backend::RegistryBackend::default();
        let key = r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize";
        let value = crate::model::Value::Dword(if dark { 0 } else { 1 });
        let mut changed = false;
        for name in ["AppsUseLightTheme", "SystemUsesLightTheme"] {
            if backend.read(key, name).ok().flatten().as_ref() != Some(&value) {
                changed |= backend
                    .write(key, name, crate::model::ValueKind::Dword, &value)
                    .is_ok();
            }
        }
        if changed {
            crate::win::notify_setting_change();
        }
    }
    #[cfg(not(windows))]
    {
        let _ = dark;
    }
}

/// Turn the schedule on/off. The watcher thread starts once and idles
/// while off; it only writes when the theme actually flips.
pub fn set_auto_dark(enabled: bool, dark_from: u16, light_from: u16) {
    DARK_FROM.store(dark_from, Ordering::Relaxed);
    LIGHT_FROM.store(light_from, Ordering::Relaxed);
    AUTO_DARK.store(enabled, Ordering::Relaxed);
    if enabled {
        apply_dark(should_be_dark(now_minutes(), dark_from, light_from));
        static STARTED: AtomicBool = AtomicBool::new(false);
        if !STARTED.swap(true, Ordering::Relaxed) {
            std::thread::spawn(|| loop {
                std::thread::sleep(std::time::Duration::from_secs(60));
                if AUTO_DARK.load(Ordering::Relaxed) {
                    apply_dark(should_be_dark(
                        now_minutes(),
                        DARK_FROM.load(Ordering::Relaxed),
                        LIGHT_FROM.load(Ordering::Relaxed),
                    ));
                }
            });
        }
    }
}

pub fn set_hot_corners(enabled: bool) {
    HOT_CORNERS.store(enabled, Ordering::Relaxed);
    if enabled {
        static STARTED: AtomicBool = AtomicBool::new(false);
        if !STARTED.swap(true, Ordering::Relaxed) {
            std::thread::spawn(|| {
                #[cfg(windows)]
                let mut armed: Option<Corner> = None;
                #[cfg(windows)]
                let mut fired = false;
                loop {
                    std::thread::sleep(std::time::Duration::from_millis(150));
                    if !HOT_CORNERS.load(Ordering::Relaxed) {
                        #[cfg(windows)]
                        {
                            armed = None;
                        }
                        continue;
                    }
                    #[cfg(windows)]
                    {
                        let (w, h) = crate::win::screen_size();
                        let corner =
                            crate::win::cursor_pos().and_then(|(x, y)| corner_at(x, y, w, h));
                        match corner {
                            // Dwell one poll in the corner, fire once,
                            // re-arm only after leaving it.
                            Some(c) if armed == Some(c) && !fired => {
                                crate::win::send_win_chord(corner_key(c));
                                fired = true;
                            }
                            Some(c) => armed = Some(c),
                            None => {
                                armed = None;
                                fired = false;
                            }
                        }
                    }
                }
            });
        }
    }
}

/// Global Ctrl+Shift+M mic mute. Returns Err when the chord is taken;
/// turning it off stops toggling (the registration idles until exit).
pub fn set_mic_hotkey(enabled: bool) -> Result<(), String> {
    MIC_HOTKEY.store(enabled, Ordering::Relaxed);
    if !enabled {
        return Ok(());
    }
    #[cfg(windows)]
    {
        static STARTED: AtomicBool = AtomicBool::new(false);
        if !STARTED.swap(true, Ordering::Relaxed) {
            let (tx, rx) = std::sync::mpsc::channel::<Result<(), String>>();
            std::thread::spawn(move || {
                let result = crate::win::mic_hotkey_loop(|| {
                    if MIC_HOTKEY.load(Ordering::Relaxed) {
                        if let Some(muted) = crate::audio::mic_muted() {
                            let _ = crate::audio::set_mic_muted(!muted);
                        }
                    }
                });
                let _ = tx.send(result.map(|_| ()));
            });
            // Registration failure surfaces fast; success blocks in the
            // message loop, so a short wait is the honest check.
            match rx.recv_timeout(std::time::Duration::from_millis(300)) {
                Ok(Err(e)) => {
                    STARTED.store(false, Ordering::Relaxed);
                    MIC_HOTKEY.store(false, Ordering::Relaxed);
                    return Err(e);
                }
                _ => {}
            }
        }
        Ok(())
    }
    #[cfg(not(windows))]
    {
        Err("Global mic hotkey is a Windows feature in this build".into())
    }
}
