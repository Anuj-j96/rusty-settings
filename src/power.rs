//! Lid-close action of the active power plan (issue #5).
//!
//! The lid action is not a plain HKCU value: it lives in the active
//! power scheme, with separate AC (plugged in) and DC (on battery)
//! indexes:
//!   0 = Do nothing, 1 = Sleep, 2 = Hibernate, 3 = Shut down.
//! power_win.rs reads and writes them.

/// Catalog key that routes a target to the power plan instead of the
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
