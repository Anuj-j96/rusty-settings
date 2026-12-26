//! Lid-close action via Windows `powercfg` (issue #5).
//!
//! The lid action is not a plain HKCU value: it lives in the active
//! power scheme, subgroup SUB_BUTTONS (4f971e89-eebd-4455-a8de-9e59040e7347),
//! setting LIDACTION (5ca83367-6e45-459f-a27b-476b1d01c936), with separate
//! AC (plugged in) and DC (on battery) indexes:
//!   0 = Do nothing, 1 = Sleep, 2 = Hibernate, 3 = Shut down.
//! Read:  powercfg /query SCHEME_CURRENT SUB_BUTTONS LIDACTION
//! Write: powercfg /setacvalueindex SCHEME_CURRENT SUB_BUTTONS LIDACTION n
//!        powercfg /setdcvalueindex SCHEME_CURRENT SUB_BUTTONS LIDACTION n
//!        powercfg /setactive SCHEME_CURRENT   (apply the scheme)
//! No admin needed for the current user's active scheme indexes.
//! The command runner is injectable: tests use a mock and never touch
//! the real power scheme.

use crate::backend::CommandRunner;
use crate::model::Value;

/// Catalog key that routes a target to this module instead of the
/// registry (see backend::RegistryBackend dispatch). value_name is
/// "ac" (plugged in) or "dc" (on battery).
pub const LID_KEY: &str = "powercfg:lid";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LidAction {
    DoNothing = 0,
    Sleep = 1,
    Hibernate = 2,
    ShutDown = 3,
}

impl LidAction {
    pub fn from_index(n: u32) -> Option<Self> {
        match n {
            0 => Some(Self::DoNothing),
            1 => Some(Self::Sleep),
            2 => Some(Self::Hibernate),
            3 => Some(Self::ShutDown),
            _ => None,
        }
    }
    pub fn index(self) -> u32 {
        self as u32
    }
    pub fn label(self) -> &'static str {
        match self {
            Self::DoNothing => "Do nothing",
            Self::Sleep => "Sleep",
            Self::Hibernate => "Hibernate",
            Self::ShutDown => "Shut down",
        }
    }
    /// Catalog option id for this action.
    pub fn option_id(self) -> &'static str {
        match self {
            Self::DoNothing => "do_nothing",
            Self::Sleep => "sleep",
            Self::Hibernate => "hibernate",
            Self::ShutDown => "shut_down",
        }
    }
}

/// Current lid actions read from the active scheme.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LidState {
    pub ac: LidAction,
    pub dc: LidAction,
}

/// Parse `powercfg /query SCHEME_CURRENT SUB_BUTTONS LIDACTION` output.
/// Relevant lines (localised label text varies, the AC/DC markers and
/// hex index are stable):
///   Current AC Power Setting Index: 0x00000001
///   Current DC Power Setting Index: 0x00000001
pub fn parse_lid_query(output: &str) -> Result<LidState, String> {
    let mut ac = None;
    let mut dc = None;
    for line in output.lines() {
        let lower = line.to_lowercase();
        let Some(hex) = lower.split("0x").nth(1) else {
            continue;
        };
        let hex: String = hex.chars().take_while(|c| c.is_ascii_hexdigit()).collect();
        let Ok(n) = u32::from_str_radix(&hex, 16) else {
            continue;
        };
        if lower.contains("ac power setting index") {
            ac = LidAction::from_index(n);
        } else if lower.contains("dc power setting index") {
            dc = LidAction::from_index(n);
        }
    }
    match (ac, dc) {
        (Some(ac), Some(dc)) => Ok(LidState { ac, dc }),
        _ => Err("could not read lid-close action from powercfg output".to_string()),
    }
}

pub fn read_lid(run: &CommandRunner) -> Result<LidState, String> {
    let out = run(&["/query", "SCHEME_CURRENT", "SUB_BUTTONS", "LIDACTION"])?;
    parse_lid_query(&out)
}

/// Write one side ("ac"/"dc") and re-activate the scheme so it applies.
pub fn write_lid(run: &CommandRunner, side: &str, action: LidAction) -> Result<(), String> {
    let verb = match side {
        "ac" => "/setacvalueindex",
        "dc" => "/setdcvalueindex",
        other => return Err(format!("lid side must be ac|dc, got {other}")),
    };
    let idx = action.index().to_string();
    run(&[verb, "SCHEME_CURRENT", "SUB_BUTTONS", "LIDACTION", &idx])?;
    run(&["/setactive", "SCHEME_CURRENT"])?;
    Ok(())
}

/// Backend-trait shaped read for the catalog dispatch: value_name
/// "ac"/"dc" -> Dword(index). Always Some: a scheme always has a value,
/// so snapshot/undo restores the exact prior index.
pub fn lid_read(run: &CommandRunner, value_name: &str) -> Result<Option<Value>, String> {
    let state = read_lid(run)?;
    let action = match value_name {
        "ac" => state.ac,
        "dc" => state.dc,
        other => return Err(format!("lid value must be ac|dc, got {other}")),
    };
    Ok(Some(Value::Dword(action.index())))
}

pub fn lid_write(run: &CommandRunner, value_name: &str, value: &Value) -> Result<(), String> {
    let Value::Dword(n) = value else {
        return Err("lid action must be a dword index".to_string());
    };
    let action =
        LidAction::from_index(*n).ok_or_else(|| format!("invalid lid action index {n} (0..=3)"))?;
    write_lid(run, value_name, action)
}
