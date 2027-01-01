//! "Request a setting, we will add it" - from inside the app.
//!
//! The user describes the setting in their own words; we open a
//! prefilled GitHub issue (they still press Submit, nothing is sent
//! silently) or hand them the same text to copy anywhere.

pub const REPO: &str = "https://github.com/Anuj-j96/rustysettings";

/// First line of the description, trimmed to an issue-sized title.
fn title(description: &str) -> String {
    let first = description
        .lines()
        .map(str::trim)
        .find(|l| !l.is_empty())
        .unwrap_or("");
    if first.is_empty() {
        return "Request a setting".into();
    }
    let mut title: String = first.chars().take(80).collect();
    if first.chars().count() > 80 {
        title.push_str("...");
    }
    format!("Setting request: {title}")
}

/// The request as plain text: the issue body, and the copy fallback.
pub fn request_text(description: &str, version: &str, os: &str) -> String {
    let description = description.trim();
    let description = if description.is_empty() {
        "(describe the setting here)"
    } else {
        description
    };
    format!(
        "## Setting I want\n\n{description}\n\n\
         ## Why\n\n(what it would help with - optional)\n\n\
         ---\nRequested from Rusty Settings v{version} on {os}. \
         Request a setting, we will add it."
    )
}

/// Prefilled new-issue URL. Opening it sends nothing: GitHub shows the
/// form and the user submits it themselves.
pub fn issue_url(description: &str, version: &str, os: &str) -> String {
    format!(
        "{REPO}/issues/new?title={}&body={}&labels=enhancement",
        encode(&title(description)),
        encode(&request_text(description, version, os)),
    )
}

/// RFC 3986 percent-encoding for query values (no url crate for this).
fn encode(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for byte in text.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(byte as char)
            }
            _ => out.push_str(&format!("%{byte:02X}")),
        }
    }
    out
}
