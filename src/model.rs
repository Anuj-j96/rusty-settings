use serde::{Deserialize, Serialize};
use std::fmt;

/// A registry value we know how to read/write in v1.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Value {
    Dword(u32),
    Text(String),
}

impl Value {
    pub fn kind(&self) -> ValueKind {
        match self {
            Value::Dword(_) => ValueKind::Dword,
            Value::Text(_) => ValueKind::String,
        }
    }
}

impl fmt::Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Value::Dword(n) => write!(f, "{n}"),
            Value::Text(s) => write!(f, "{s:?}"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ValueKind {
    Dword,
    String,
}

impl ValueKind {
    pub fn matches(&self, v: &Value) -> bool {
        matches!(
            (self, v),
            (ValueKind::Dword, Value::Dword(_)) | (ValueKind::String, Value::Text(_))
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Risk {
    Safe,
    Caution,
    Advanced,
}

impl fmt::Display for Risk {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Risk::Safe => write!(f, "safe"),
            Risk::Caution => write!(f, "caution"),
            Risk::Advanced => write!(f, "advanced"),
        }
    }
}

/// What must happen before a change fully takes effect. Reported, never forced.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Restart {
    #[default]
    None,
    Explorer,
    SignOut,
}

impl Restart {
    pub fn note(&self) -> Option<&'static str> {
        match self {
            Restart::None => None,
            Restart::Explorer => {
                Some("Restart Windows Explorer (or sign out/in) for this to fully apply.")
            }
            Restart::SignOut => Some("Sign out and back in for this to fully apply."),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SettingKind {
    Toggle,
    Enum,
    Link,
}

/// One registry value a toggle writes. `on_delete`/`off_delete` mean that
/// state is represented by the value being ABSENT (e.g. classic context menu).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToggleTarget {
    pub key: String,
    pub value_name: String,
    pub value_kind: ValueKind,
    #[serde(default)]
    pub on_value: Option<Value>,
    #[serde(default)]
    pub off_value: Option<Value>,
    #[serde(default)]
    pub on_delete: bool,
    #[serde(default)]
    pub off_delete: bool,
    #[serde(default)]
    pub default_when_absent: Option<Value>,
}

impl ToggleTarget {
    /// The stored state for `on`: Some(value) to write, None to delete.
    pub fn desired(&self, on: bool) -> Option<Value> {
        if on {
            if self.on_delete {
                None
            } else {
                self.on_value.clone()
            }
        } else if self.off_delete {
            None
        } else {
            self.off_value.clone()
        }
    }
    /// Effective value for state detection: stored, else documented default.
    pub fn effective<'a>(&'a self, stored: &'a Option<Value>) -> Option<&'a Value> {
        stored.as_ref().or(self.default_when_absent.as_ref())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EnumTarget {
    pub key: String,
    pub value_name: String,
    pub value_kind: ValueKind,
    pub value: Value,
    #[serde(default)]
    pub default_when_absent: Option<Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EnumOption {
    pub id: String,
    pub label: String,
    #[serde(default)]
    pub targets: Vec<EnumTarget>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Setting {
    pub id: String,
    pub title: String,
    #[serde(default)]
    pub description: String,
    pub category: String,
    #[serde(default)]
    pub keywords: Vec<String>,
    pub risk: Risk,
    pub kind: SettingKind,
    #[serde(default)]
    pub restart: Restart,
    #[serde(default)]
    pub min_build: Option<u32>,
    #[serde(default)]
    pub max_build: Option<u32>,
    /// For kind=link: an ms-settings: URI.
    #[serde(default)]
    pub uri: Option<String>,
    #[serde(default)]
    pub targets: Vec<ToggleTarget>,
    #[serde(default)]
    pub options: Vec<EnumOption>,
    /// Requires the elevated helper (HKLM / service / task / appx).
    /// Badged ADMIN and disabled until the helper lands (v3.1).
    #[serde(default)]
    pub admin: bool,
    /// Non-registry action, e.g. "task:\\Microsoft\\Windows\\..." or
    /// "appx:Microsoft.BingNews". Only ever executed by the helper.
    #[serde(default)]
    pub action: Option<String>,
    /// Windows service tied to this toggle (helper start/stop).
    #[serde(default)]
    pub service_name: Option<String>,
    /// History row prefix, e.g. "On battery" -> "On battery: Sleep → Do nothing".
    #[serde(default)]
    pub history_prefix: Option<String>,
}

impl Setting {
    pub fn applies_to_build(&self, build: u32) -> bool {
        if let Some(min) = self.min_build {
            if build < min {
                return false;
            }
        }
        if let Some(max) = self.max_build {
            if build > max {
                return false;
            }
        }
        true
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PresetAction {
    pub setting: String,
    /// "on" / "off" for toggles, an option id for enums.
    pub value: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Preset {
    pub id: String,
    pub title: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub actions: Vec<PresetAction>,
}

/// Current state of a setting as read from the backend.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum State {
    On,
    Off,
    /// Targets disagree (some on, some off) or hold unexpected values.
    Mixed,
    /// Value absent and no documented default, so we honestly don't know.
    Unknown,
    /// Enum: the matching option id.
    Enum(String),
    Link,
}

impl fmt::Display for State {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            State::On => write!(f, "ON"),
            State::Off => write!(f, "OFF"),
            State::Mixed => write!(f, "MIXED"),
            State::Unknown => write!(f, "UNKNOWN"),
            State::Enum(id) => write!(f, "{id}"),
            State::Link => write!(f, "LINK"),
        }
    }
}
