//! Rusty Settings — lightweight native Windows settings hub.
//!
//! The app never reimplements Windows features. It reads/writes the same
//! underlying HKCU settings through a declarative TOML catalog, with
//! snapshot/undo on every change, plus ms-settings: deep links to the
//! native Settings pages. See ARCHITECTURE.md.

pub mod backend;
pub mod catalog;
pub mod engine;
pub mod history;
pub mod model;
pub mod search;

#[cfg(windows)]
pub mod win;

/// Fallback build used for version gating when the real build is unknown
/// (Linux mock testing). Windows 11 24H2.
pub const DEFAULT_MOCK_BUILD: u32 = 26100;
