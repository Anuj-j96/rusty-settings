//! Lid-close action through powrprof.dll (issue #5).
//! Direct Win32 FFI, no `windows` crate (same style as win.rs).
//! No admin needed for the current user's active scheme indexes.
#![cfg(windows)]

use crate::audio_win::{guid, Guid};
use crate::model::Value;
use crate::power::LidAction;
use std::ffi::c_void;

/// GUID_SYSTEM_BUTTON_SUBGROUP.
const SUB_BUTTONS: Guid = guid(
    0x4F971E89,
    0xEEBD,
    0x4455,
    [0xA8, 0xDE, 0x9E, 0x59, 0x04, 0x0E, 0x73, 0x47],
);
/// GUID_LIDCLOSE_ACTION.
const LID_ACTION: Guid = guid(
    0x5CA83367,
    0x6E45,
    0x459F,
    [0xA2, 0x7B, 0x47, 0x6B, 0x1D, 0x01, 0xC9, 0x36],
);

/// SYSTEM_POWER_CAPABILITIES, only the lid flag is named.
#[repr(C, align(4))]
struct PowerCapabilities {
    _buttons: [u8; 2],
    lid_present: u8,
    _rest: [u8; 73],
}
const _: () = assert!(std::mem::size_of::<PowerCapabilities>() == 76);

type ReadIndexFn = unsafe extern "system" fn(
    root: *mut c_void,
    scheme: *const Guid,
    subgroup: *const Guid,
    setting: *const Guid,
    index: *mut u32,
) -> u32;
type WriteIndexFn = unsafe extern "system" fn(
    root: *mut c_void,
    scheme: *const Guid,
    subgroup: *const Guid,
    setting: *const Guid,
    index: u32,
) -> u32;

#[link(name = "powrprof")]
extern "system" {
    fn GetPwrCapabilities(caps: *mut PowerCapabilities) -> u8;
    fn PowerGetActiveScheme(root: *mut c_void, scheme: *mut *mut Guid) -> u32;
    fn PowerSetActiveScheme(root: *mut c_void, scheme: *const Guid) -> u32;
    fn PowerReadACValueIndex(
        root: *mut c_void,
        scheme: *const Guid,
        subgroup: *const Guid,
        setting: *const Guid,
        index: *mut u32,
    ) -> u32;
    fn PowerReadDCValueIndex(
        root: *mut c_void,
        scheme: *const Guid,
        subgroup: *const Guid,
        setting: *const Guid,
        index: *mut u32,
    ) -> u32;
    fn PowerWriteACValueIndex(
        root: *mut c_void,
        scheme: *const Guid,
        subgroup: *const Guid,
        setting: *const Guid,
        index: u32,
    ) -> u32;
    fn PowerWriteDCValueIndex(
        root: *mut c_void,
        scheme: *const Guid,
        subgroup: *const Guid,
        setting: *const Guid,
        index: u32,
    ) -> u32;
}

#[link(name = "kernel32")]
extern "system" {
    fn LocalFree(mem: *mut c_void) -> *mut c_void;
}

fn check(rc: u32, what: &str) -> Result<(), String> {
    if rc == 0 {
        Ok(())
    } else {
        Err(format!(
            "could not {what}: {}",
            std::io::Error::from_raw_os_error(rc as i32)
        ))
    }
}

fn side(value_name: &str) -> Result<(ReadIndexFn, WriteIndexFn), String> {
    match value_name {
        "ac" => Ok((PowerReadACValueIndex, PowerWriteACValueIndex)),
        "dc" => Ok((PowerReadDCValueIndex, PowerWriteDCValueIndex)),
        other => Err(format!("lid value must be ac|dc, got {other}")),
    }
}

/// Windows stores a lid action on every PC, so ask for the lid itself.
fn require_lid() -> Result<(), String> {
    let mut caps = PowerCapabilities {
        _buttons: [0; 2],
        lid_present: 0,
        _rest: [0; 73],
    };
    if unsafe { GetPwrCapabilities(&mut caps) } == 0 {
        return Err(format!(
            "could not read the power capabilities: {}",
            std::io::Error::last_os_error()
        ));
    }
    if caps.lid_present == 0 {
        return Err("this PC has no lid".to_string());
    }
    Ok(())
}

fn active_scheme() -> Result<Guid, String> {
    let mut scheme: *mut Guid = std::ptr::null_mut();
    unsafe {
        check(
            PowerGetActiveScheme(std::ptr::null_mut(), &mut scheme),
            "read the active power plan",
        )?;
        let guid = *scheme;
        LocalFree(scheme as *mut c_void);
        Ok(guid)
    }
}

fn read_index(read: ReadIndexFn, scheme: &Guid) -> Result<u32, String> {
    let mut index = 0;
    let rc = unsafe {
        read(
            std::ptr::null_mut(),
            scheme,
            &SUB_BUTTONS,
            &LID_ACTION,
            &mut index,
        )
    };
    check(rc, "read the lid-close action")?;
    Ok(index)
}

fn write_index(write: WriteIndexFn, scheme: &Guid, index: u32) -> Result<(), String> {
    let rc = unsafe {
        write(
            std::ptr::null_mut(),
            scheme,
            &SUB_BUTTONS,
            &LID_ACTION,
            index,
        )
    };
    check(rc, "write the lid-close action")
}

/// Backend-trait shaped read for the catalog dispatch: value_name
/// "ac"/"dc" -> Dword(index), so snapshot/undo restores the exact
/// prior index.
pub fn lid_read(value_name: &str) -> Result<Option<Value>, String> {
    let (read, _) = side(value_name)?;
    require_lid()?;
    let index = read_index(read, &active_scheme()?)?;
    let action =
        LidAction::from_index(index).ok_or_else(|| format!("unknown lid action index {index}"))?;
    Ok(Some(Value::Dword(action.index())))
}

pub fn lid_write(value_name: &str, value: &Value) -> Result<(), String> {
    let (read, write) = side(value_name)?;
    let Value::Dword(n) = value else {
        return Err("lid action must be a dword index".to_string());
    };
    let action =
        LidAction::from_index(*n).ok_or_else(|| format!("invalid lid action index {n} (0..=3)"))?;
    require_lid()?;
    let scheme = active_scheme()?;
    let before = read_index(read, &scheme)?;
    write_index(write, &scheme, action.index())?;
    // The new index only takes effect when the plan is activated again.
    let rc = unsafe { PowerSetActiveScheme(std::ptr::null_mut(), &scheme) };
    check(rc, "apply the lid-close action").map_err(|e| match write_index(write, &scheme, before) {
        Ok(()) => e,
        Err(undo) => format!("{e}; the old value was not restored: {undo}"),
    })
}
