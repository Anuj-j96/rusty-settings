<p align="center">
  <img src="assets/rusty-settings-logo-full.png" alt="Rusty Settings" width="220">
</p>

# Rusty Settings

A lightweight, native Rust settings hub for Windows: the tweaks people
install third-party tools for, plus one fast search over both those tweaks
and the native Windows Settings pages — with **snapshot/undo on every
change**.

Rusty Settings does **not** reimplement Windows Settings. It reads and
writes the same underlying settings Windows itself uses, through a
declarative TOML catalog, and deep-links (`ms-settings:`) to the native
pages for everything else.

![Wine test screenshot](docs/wine-screenshot.png)

*Screenshot: the GUI running in a Wine sandbox on Linux during testing.
Fonts/rendering on real Windows will differ slightly.*

## Why

- Windows Settings is fine at being Windows Settings. It is bad at:
  finding things fast, exposing power-user tweaks, and undoing changes.
- Existing tweak tools are powerful but often unsafe: no preview, no
  undo, admin-by-default, mystery registry writes.
- Rusty Settings v1 is deliberately boring and safe: **HKCU only, no
  admin, no HKLM, no debloat, no service/telemetry disabling.** Every
  change snapshots the old value first (including "value was absent"),
  writes, reads back to verify, and logs one undo unit. Undo restores
  the exact previous state — absent values are deleted again, not
  replaced with a guessed default.

## What's inside (v3.0.0)

- **263 catalog entries**: 173 toggles + 30 enums + 60 `ms-settings:`
  deep links across 25 categories (incl. Display, Network, Sound,
  Apps, Update, Security, Developer, Power, Admin, Debloat).
  201 are live HKCU/link entries; **62 ADMIN entries** (HKLM policy,
  services, tasks, Appx) are badged and disabled until the elevated
  helper (v3.1) — never written silently.
- **8 presets** with preview-before-apply and single batch undo
  (admin actions inside presets are skipped until the helper).
- **Ranked fuzzy search** over title/keywords/category (try `dark`,
  `wifi`, `right click menu`).
- **Windows build gating**: settings that need a newer build are marked
  and refused (CLI `--force` overrides; presets skip them).
- **Native Win32 GUI** (direct FFI, no WebView/Tauri): Apple-style
  grouped inset list (one rounded container per category, hairline
  separators, section headers), frosted-look header/sidebar with
  coloured icon tiles, iOS-proportioned squash toggles and smooth
  micro-interactions — all in the official palette (background
  `#1C1A17`, accent `#E8683A`, cream `#F6F1E9`), one shared animation
  timer that stops at idle (zero idle CPU). Undo button, status line
  with restart-needed notes. Explorer is never
  force-restarted silently; the app tells you when a restart/sign-out is
  needed.
- **CLI** with the same engine: `list`, `search`, `get`, `set`, `open`,
  `presets`, `preset preview/apply`, `undo`, `history`.

## RAM honesty

Measured: **1.9 MB idle** for the v1.1.0 **GDI** GUI, measured by the
author in Task Manager on Windows 10 (native Win32 + three
small crates: serde, toml, serde_json).

The GPUI shell (v2.0.0+) (RustyFiles-style UI clone + spring animation)
is **not** covered by that number: its RAM is unmeasured yet and will
be far higher. UI/animation came first; RAM optimization is a later
version.

## Build & run (Windows)

Requires Rust (stable, MSVC toolchain) — https://rustup.rs

```bat
build.bat
target\release\rusty-settings.exe        :: GUI
target\release\rusty-settings-cli.exe list
```

Or directly:

```bat
cargo build --release
cargo run --release --bin rusty-settings
cargo run --release --bin rusty-settings-cli -- search dark
```

State (history) lives in `%APPDATA%\RustySettings\history.json`.
CLI testing override: `--state <dir>`, `--build <n>`.

On Linux/macOS the CLI runs against a clearly-labelled mock JSON
backend so the engine can be tested anywhere; the GUI binary prints a
"needs Windows" message.

## Safety model

1. Catalog is data (`catalog/settings.toml`), validated at load:
   unique ids, HKCU-relative keys only (HKLM/HKCR roots are rejected),
   value kinds must match, presets must reference real settings/options.
2. Apply = snapshot → write → read-back verify → append history batch.
   Any failure rolls back the values already written in that batch.
3. Undo = replay the snapshot exactly, then verify.
4. Risk labels (`safe` / `caution` / `advanced`) are shown in the UI;
   the one advanced entry (classic context menu) deletes its override
   value to turn off, returning Windows to its own default behaviour.

## Roadmap

- Real-Windows verification pass (each toggle's live effect, GUI look,
  actual RAM) and a proper screenshot.
- Elevated helper process with a strict setting-ID allowlist for the
  first HKLM settings (never raw registry paths over the pipe).
- Services / scheduled-tasks backends.
- Catalog updates independent of app releases; community TOML entries.
- Exe icon embedding is best-effort in `build.rs` (uses windres/rc.exe
  when present, never fails the build); make it unconditional.
- High-res recreation of the logo (current icon is upscaled from a
  small source image) in the same style and palette.

## License

MIT. See [LICENSE](LICENSE). Architecture notes: [ARCHITECTURE.md](ARCHITECTURE.md).
