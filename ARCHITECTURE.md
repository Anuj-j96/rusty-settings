# Rusty Settings - Architecture

Design origin: an architecture sketch by Claude (declarative catalog,
trait backends, snapshot/undo change engine, presets, elevated helper
with allowlist), adopted with changes by JARVIS for low RAM and v1
safety. App name and logo/palette are Anuj's: background `#1C1A17`,
accent `#E8683A`, cream `#F6F1E9`.

## Core idea

Never reimplement Windows features. Read/write the same underlying
settings Windows uses, through a declarative catalog; deep-link
(`ms-settings:`) to native pages for the rest. Recreating Settings
screens is easy; making hundreds of pages behave correctly across
Windows builds is the fragile part - so we don't.

## Layers

```
┌──────────────────────────────────────────────┐
│ UI: native Win32 GUI (direct FFI) + CLI      │
│  search · categories · toggles · undo        │
├──────────────────────────────────────────────┤
│ App core (pure Rust, UI-free, tested)        │
│  Catalog · fuzzy search · change engine      │
│  snapshot/undo · presets · build gating      │
├──────────────────────────────────────────────┤
│ Backends (trait)                             │
│  Registry HKCU (v1) · mock/file (tests)      │
│  later: services, tasks, Appx                │
├──────────────────────────────────────────────┤
│ Privileged helper (later, not v1)            │
│  elevated, named pipe, setting-ID allowlist  │
└──────────────────────────────────────────────┘
```

## Catalog (the heart)

Every setting is TOML data in `catalog/settings.toml`, embedded with
`include_str!`:

- `kind = toggle | enum | link`; toggles/enums have one or more registry
  targets (key, value name, dword/string, on/off or option values).
- `default_when_absent` documents what Windows effectively uses when the
  value does not exist; omitted when not confidently known, in which
  case state honestly reports `UNKNOWN` until set.
- Delete-states are first-class (`off_delete = true`): e.g. the classic
  context menu is *on* when the `(Default)` value is `""` and *off* when
  the value is absent.
- `risk`, `keywords`, `min_build`/`max_build`, `restart`
  (`none|explorer|sign-out`, reported, never forced).
- Presets are bundles of catalog IDs with preview + single batch undo.

Validation at load rejects duplicate ids, non-HKCU keys, kind/value
mismatches, broken preset references, and non-`ms-settings:` links.
Adding a setting needs no Rust - a TOML entry plus verification.

## Change engine

`snapshot → apply → read-back verify → log batch` (`src/engine.rs`).
History is JSON (`%APPDATA%\RustySettings\history.json`, write-then-
rename). A batch records `before: Option<Value>` per registry value;
`None` means ABSENT, and undo deletes the value again rather than
writing a default. Mid-batch failure rolls back already-written values.
One user action (setting or whole preset) = one undo unit.

## Search

Own ranked fuzzy matcher (`src/search.rs`): whole-query and per-term
scoring over title/keywords/id/category/description, subsequence
fallback. The catalog is tiny; this runs in microseconds and needs no
search-engine crate.

## Backends

`trait Backend { read, write, delete }` where `read` returns
`Option<Value>` - the absent/present distinction is load-bearing.
v1: `RegistryBackend` (Windows, direct advapi32 FFI: RegOpenKeyExW /
RegQueryValueExW / RegSetValueExW / RegDeleteValueW, HKCU only),
`MockBackend` (tests), `FileBackend` (JSON, so the CLI fully works on
Linux for testing, clearly labelled mock, with its own `cli-mock` state
folder).

Windows build detection uses `RtlGetVersion` (no compatibility shim);
the build number is injectable for tests and via CLI `--build`.

## JARVIS changes vs the original sketch

| Sketch | v1 | Why |
|---|---|---|
| Slint / egui / Tauri UI | Native Win32, direct FFI | Tauri = WebView2 RAM; native controls + owner-drawn toggles keep the <20 MB target credible and the binary small |
| `windows` + `winreg` crates | Hand-written FFI for the ~20 APIs used | Fewer dependencies, smaller binary, full control |
| tantivy / nucleo search | Own ~80-line ranked matcher | Catalog is dozens of entries, not documents |
| SQLite history | JSON file, write-then-rename | One less dependency; history is small and human-readable |
| Elevated helper in scope | Deferred; v1 is HKCU-only | Safety first: no admin, no HKLM, no debloat until undo/verify is proven on real Windows |
| 30–50 settings | 45 entries (34 real + 11 links), each key checked, unsure defaults omitted | Correctness over count |

The settings engine depends on `serde`, `toml` and `serde_json` only. The
v4 window is built with GPUI, which brings the Windows build to about 400
crates.

## GUI notes

Single window: header (title, search, Undo), category sidebar
(ListBox), scrolling panel of setting rows (title, description/state,
owner-drawn toggle pill or action button), status line. Dark title bar
via `DwmSetWindowAttribute`, `DarkMode_Explorer` theme for edit/listbox,
Segoe UI. Enum buttons cycle options; preset rows have Preview
(confirm dialog listing every change) and Apply. Gated settings are
disabled with the required build shown.

## Known limits (v1)

- Tested on Linux + Wine sandbox only; real Windows 10/11 run, live
  effect of each toggle, GUI look and actual RAM still to verify.
- Some settings need Explorer restart / sign-out to fully apply; the
  app reports this instead of forcing it.
- No HKLM/admin settings, no services, no debloat - by design.
- Logo icon is upscaled from a small source image; high-res recreation
  is a polish item.
