//! Startup manager: Run-key programs, enable/disable the way Task
//! Manager does (StartupApproved state byte), never deleting the Run
//! entry itself - so re-enabling is exact and reversible.
//!
//! HKCU entries are live. HKLM entries are ADMIN-labelled: shown, but
//! toggling them needs the elevated helper.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StartupEntry {
    pub name: String,
    pub command: String,
    /// "HKCU" (live) or "HKLM" (ADMIN).
    pub source: &'static str,
    pub enabled: bool,
}

impl StartupEntry {
    pub fn admin(&self) -> bool {
        self.source == "HKLM"
    }
}

#[cfg_attr(not(windows), allow(dead_code))]
const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
#[cfg_attr(not(windows), allow(dead_code))]
const APPROVED: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run";

/// StartupApproved first byte: 2 = enabled, 3 = disabled (Task Manager).
pub fn approved_enabled(bytes: Option<&[u8]>) -> bool {
    !matches!(bytes, Some([3, ..]))
}

pub fn approved_bytes(enabled: bool) -> [u8; 12] {
    let mut bytes = [0u8; 12];
    bytes[0] = if enabled { 2 } else { 3 };
    bytes
}

pub fn list() -> Vec<StartupEntry> {
    #[cfg(windows)]
    {
        let mut out = Vec::new();
        for (source, run_key, approved_key) in [
            ("HKCU", RUN.to_string(), APPROVED.to_string()),
            ("HKLM", format!(r"HKLM\{RUN}"), format!(r"HKLM\{APPROVED}")),
        ] {
            for (name, command) in crate::win::reg_enum_strings(&run_key) {
                if name.is_empty() {
                    continue;
                }
                let enabled =
                    approved_enabled(crate::win::reg_read_binary(&approved_key, &name).as_deref());
                out.push(StartupEntry {
                    name,
                    command,
                    source,
                    enabled,
                });
            }
        }
        out.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
        out
    }
    #[cfg(not(windows))]
    {
        Vec::new()
    }
}

/// Enable/disable an HKCU startup entry. The Run value stays untouched.
pub fn set_enabled(entry: &StartupEntry, enabled: bool) -> Result<String, String> {
    if entry.admin() {
        return Err(format!(
            "{} starts for every user (HKLM): ADMIN, needs the elevated helper",
            entry.name
        ));
    }
    #[cfg(windows)]
    {
        crate::win::reg_write_binary(APPROVED, &entry.name, &approved_bytes(enabled))?;
        Ok(format!(
            "{} {} at sign-in - reversible here",
            entry.name,
            if enabled {
                "will start"
            } else {
                "will not start"
            }
        ))
    }
    #[cfg(not(windows))]
    {
        let _ = enabled;
        Err("Startup manager is a Windows feature in this build".into())
    }
}

pub fn mock_list() -> Vec<StartupEntry> {
    vec![
        StartupEntry {
            name: "OneDrive".into(),
            command: r"C:\Users\you\AppData\Local\Microsoft\OneDrive\OneDrive.exe /background"
                .into(),
            source: "HKCU",
            enabled: true,
        },
        StartupEntry {
            name: "Teams".into(),
            command: "ms-teams.exe".into(),
            source: "HKCU",
            enabled: false,
        },
        StartupEntry {
            name: "SecurityHealth".into(),
            command: r"C:\Windows\System32\SecurityHealthSystray.exe".into(),
            source: "HKLM",
            enabled: true,
        },
    ]
}
