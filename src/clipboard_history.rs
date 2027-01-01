//! Clipboard history: text + screenshot images, saved on disk.
//!
//! The watcher runs while Rusty Settings is open and the feature is
//! enabled (off by default: clipboard content is private). Entries
//! auto-clean after the retention the user picks (1/3/7/30 days,
//! default 7); pinned entries never auto-clean. Everything lives in
//! the app state dir: `clipboard.json` + `clipboard-images/*.bmp`.

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ClipKind {
    Text,
    Image,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClipEntry {
    pub id: u64,
    pub timestamp_unix: i64,
    pub kind: ClipKind,
    #[serde(default)]
    pub text: Option<String>,
    /// Image file name inside clipboard-images/ (screenshots).
    #[serde(default)]
    pub image_file: Option<String>,
    #[serde(default)]
    pub pinned: bool,
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct ClipboardStore {
    pub entries: Vec<ClipEntry>,
}

pub const RETENTION_OPTIONS: &[u32] = &[1, 3, 7, 30];
pub const DEFAULT_RETENTION_DAYS: u32 = 7;
const MAX_ENTRIES: usize = 200;
const MAX_TEXT_CHARS: usize = 20_000;

impl ClipboardStore {
    pub fn load(path: &Path) -> Self {
        std::fs::read_to_string(path)
            .ok()
            .and_then(|t| serde_json::from_str(&t).ok())
            .unwrap_or_default()
    }

    pub fn save(&self, path: &Path) -> Result<(), String> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let tmp = path.with_extension("json.tmp");
        std::fs::write(
            &tmp,
            serde_json::to_string_pretty(self).map_err(|e| e.to_string())?,
        )
        .map_err(|e| e.to_string())?;
        std::fs::rename(&tmp, path).map_err(|e| e.to_string())
    }

    fn next_id(&self) -> u64 {
        self.entries.iter().map(|e| e.id).max().unwrap_or(0) + 1
    }

    /// Add text; returns false for empty/duplicate-of-newest content.
    pub fn add_text(&mut self, text: &str, now: i64) -> bool {
        let text: String = text.chars().take(MAX_TEXT_CHARS).collect();
        if text.trim().is_empty() {
            return false;
        }
        if self
            .entries
            .first()
            .is_some_and(|e| e.text.as_deref() == Some(text.as_str()))
        {
            return false;
        }
        self.entries.insert(
            0,
            ClipEntry {
                id: self.next_id(),
                timestamp_unix: now,
                kind: ClipKind::Text,
                text: Some(text),
                image_file: None,
                pinned: false,
            },
        );
        self.trim();
        true
    }

    /// Add a screenshot image already saved as `file_name`.
    pub fn add_image(&mut self, file_name: &str, now: i64) -> bool {
        if self
            .entries
            .first()
            .is_some_and(|e| e.image_file.as_deref() == Some(file_name))
        {
            return false;
        }
        self.entries.insert(
            0,
            ClipEntry {
                id: self.next_id(),
                timestamp_unix: now,
                kind: ClipKind::Image,
                text: None,
                image_file: Some(file_name.to_string()),
                pinned: false,
            },
        );
        self.trim();
        true
    }

    fn trim(&mut self) {
        // Cap unpinned history; pinned entries are kept.
        let mut kept = 0usize;
        self.entries.retain(|e| {
            if e.pinned {
                return true;
            }
            kept += 1;
            kept <= MAX_ENTRIES
        });
    }

    /// Auto-clean: drop unpinned entries older than retention.
    /// Returns image files the caller should delete from disk.
    pub fn prune(&mut self, retention_days: u32, now: i64) -> Vec<String> {
        let cutoff = now - i64::from(retention_days.max(1)) * 86_400;
        let mut removed_images = Vec::new();
        self.entries.retain(|e| {
            let keep = e.pinned || e.timestamp_unix >= cutoff;
            if !keep {
                if let Some(file) = &e.image_file {
                    removed_images.push(file.clone());
                }
            }
            keep
        });
        removed_images
    }

    pub fn search<'a>(&'a self, query: &str) -> Vec<&'a ClipEntry> {
        let q = query.trim().to_lowercase();
        if q.is_empty() {
            return self.entries.iter().collect();
        }
        self.entries
            .iter()
            .filter(|e| {
                e.text
                    .as_deref()
                    .is_some_and(|t| t.to_lowercase().contains(&q))
                    || (q == "image" || q == "screenshot") && e.kind == ClipKind::Image
                    || (q == "pinned" && e.pinned)
            })
            .collect()
    }

    pub fn toggle_pin(&mut self, id: u64) -> bool {
        if let Some(entry) = self.entries.iter_mut().find(|e| e.id == id) {
            entry.pinned = !entry.pinned;
            entry.pinned
        } else {
            false
        }
    }

    /// Delete one entry; returns its image file for disk cleanup.
    pub fn delete(&mut self, id: u64) -> Option<String> {
        let pos = self.entries.iter().position(|e| e.id == id)?;
        self.entries.remove(pos).image_file
    }

    /// Clear everything unpinned; returns image files to delete.
    pub fn clear_unpinned(&mut self) -> Vec<String> {
        let mut removed = Vec::new();
        self.entries.retain(|e| {
            if !e.pinned {
                if let Some(file) = &e.image_file {
                    removed.push(file.clone());
                }
            }
            e.pinned
        });
        removed
    }
}

pub fn store_path(state_dir: &Path) -> PathBuf {
    state_dir.join("clipboard.json")
}

pub fn images_dir(state_dir: &Path) -> PathBuf {
    state_dir.join("clipboard-images")
}

fn delete_images(state_dir: &Path, files: &[String]) {
    for file in files {
        // File names are ours (clip-<ts>.bmp); never follow paths.
        if !file.contains(['\\', '/']) {
            let _ = std::fs::remove_file(images_dir(state_dir).join(file));
        }
    }
}

/// One watcher pass: read the clipboard, save new text/screenshot,
/// prune by retention. Called by the background thread; also directly
/// testable through the store.
pub fn capture_once(state_dir: &Path, retention_days: u32) -> Result<bool, String> {
    let path = store_path(state_dir);
    let mut store = ClipboardStore::load(&path);
    let now = crate::history::now_unix() as i64;
    let mut changed = false;
    #[cfg(windows)]
    {
        if let Some(text) = crate::win::clipboard_text() {
            changed |= store.add_text(&text, now);
        } else if let Some(dib) = crate::win::clipboard_dib() {
            // Screenshot (Win+Shift+S): save DIB as a .bmp file.
            let dir = images_dir(state_dir);
            std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
            let file_name = format!("clip-{now}.bmp");
            let file = dir.join(&file_name);
            if !file.exists() {
                std::fs::write(&file, bmp_from_dib(&dib)).map_err(|e| e.to_string())?;
                changed |= store.add_image(&file_name, now);
            }
        }
    }
    let removed = store.prune(retention_days, now);
    if !removed.is_empty() {
        delete_images(state_dir, &removed);
        changed = true;
    }
    if changed {
        store.save(&path)?;
    }
    Ok(changed)
}

/// BITMAPFILEHEADER + DIB = .bmp bytes.
pub fn bmp_from_dib(dib: &[u8]) -> Vec<u8> {
    let header_size = if dib.len() >= 4 {
        u32::from_le_bytes([dib[0], dib[1], dib[2], dib[3]]) as usize
    } else {
        40
    };
    // Pixel offset: file header + DIB header + colour table (approx:
    // 32bpp screenshots have no palette; 8bpp has 256 entries).
    let bit_count = if dib.len() >= 16 {
        u16::from_le_bytes([dib[14], dib[15]])
    } else {
        32
    };
    let palette = if bit_count <= 8 {
        (1usize << bit_count) * 4
    } else {
        0
    };
    let offset = 14 + header_size + palette;
    let mut out = Vec::with_capacity(14 + dib.len());
    out.extend_from_slice(b"BM");
    out.extend_from_slice(&((14 + dib.len()) as u32).to_le_bytes());
    out.extend_from_slice(&[0, 0, 0, 0]);
    out.extend_from_slice(&(offset as u32).to_le_bytes());
    out.extend_from_slice(dib);
    out
}

static WATCHING: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
static RETENTION: std::sync::atomic::AtomicU32 =
    std::sync::atomic::AtomicU32::new(DEFAULT_RETENTION_DAYS);

/// Start/stop the clipboard watcher (thread starts once, idles off).
pub fn set_watching(enabled: bool, retention_days: u32, state_dir: PathBuf) {
    RETENTION.store(
        if RETENTION_OPTIONS.contains(&retention_days) {
            retention_days
        } else {
            DEFAULT_RETENTION_DAYS
        },
        std::sync::atomic::Ordering::Relaxed,
    );
    WATCHING.store(enabled, std::sync::atomic::Ordering::Relaxed);
    if enabled {
        static STARTED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
        if !STARTED.swap(true, std::sync::atomic::Ordering::Relaxed) {
            std::thread::spawn(move || loop {
                if WATCHING.load(std::sync::atomic::Ordering::Relaxed) {
                    let _ = capture_once(
                        &state_dir,
                        RETENTION.load(std::sync::atomic::Ordering::Relaxed),
                    );
                }
                std::thread::sleep(std::time::Duration::from_millis(800));
            });
        }
    }
}
