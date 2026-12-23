<p align="center">
  <img src="assets/rusty-settings-logo-full.png" alt="Rusty Settings logo" width="240">
</p>

<h1 align="center">Rusty Settings</h1>

<p align="center">
  <strong>Windows Settings, rebuilt in Rust — 263 settings, instant search,<br>
  and undo for every single change.</strong>
</p>

<p align="center">
  <img alt="Rust" src="https://img.shields.io/badge/Rust-stable-orange?style=flat-square&logo=rust">
  <img alt="Platform" src="https://img.shields.io/badge/Windows-10%20%7C%2011-0078D4?style=flat-square&logo=windows">
  <img alt="Version" src="https://img.shields.io/badge/version-v3.0.0-E8683A?style=flat-square">
  <img alt="License" src="https://img.shields.io/badge/license-MIT-green?style=flat-square">
  <img alt="PRs welcome" src="https://img.shields.io/badge/PRs-welcome-brightgreen?style=flat-square">
</p>

<p align="center">
  <img src="docs/screenshots/home.png" alt="Rusty Settings home page" width="900">
</p>

---

## Why Rusty Settings?

Windows Settings is fine at being Windows Settings. It is bad at finding
things fast, exposing power-user tweaks, and undoing changes.

Existing tweak tools are powerful but often unsafe: no preview, no undo,
admin-by-default, mystery registry writes.

**Rusty Settings is the opposite.** It does not reimplement Windows
Settings — it reads and writes the same underlying settings Windows
itself uses, through a declarative TOML catalog, and deep-links
(`ms-settings:`) to the native pages for everything else. Every change
is snapshotted first, verified after writing, and can be undone exactly.

## ✨ Features

| | |
|---|---|
| 🧩 **263 settings** | 173 toggles + 30 enums + 60 `ms-settings:` deep links across **25 categories** — Personalization, Taskbar, Explorer, Privacy, System, Accessibility, Gaming, Display, Network, Security, Developer and more |
| 🔎 **Instant search** | Ranked fuzzy search over title, keywords and category — try `dark`, `wifi`, `right click menu` |
| ↩️ **Undo everything** | Every change snapshots the old value first — including *"value was absent"*. Undo restores the exact previous state; absent values are deleted again, never replaced with a guessed default |
| 🎛️ **8 presets** | Clean Taskbar, Privacy Basic, Explorer Pro… with preview-before-apply and single batch undo |
| ⭐ **Favourites** | Star any setting for one-click access from the Favourites page |
| 🎨 **Themes & HyperGlass** | Light / Dark / System, 6 accent colours, density + animation toggles, frosted-glass look with adjustable blur and opacity sliders |
| 🛡️ **Safe by design** | 201 settings live now (HKCU + deep links). 62 ADMIN settings (HKLM policy, services, tasks, Appx debloat) are badged **ADMIN** and disabled until the elevated helper lands — never written silently |
| 🪟 **Build-aware** | Settings that need a newer Windows build are badged (e.g. **WINDOWS 11 ONLY**) and refused instead of breaking |
| ⌨️ **CLI included** | Same engine in the terminal: `list`, `search`, `get`, `set`, `open`, `presets`, `undo`, `history` |

## 📸 Screenshots

<table>
  <tr>
    <td align="center"><img src="docs/screenshots/home.png" alt="Home" width="440"><br><sub><b>Home</b> — quick setup & quick access</sub></td>
    <td align="center"><img src="docs/screenshots/appearance.png" alt="Appearance" width="440"><br><sub><b>Appearance</b> — themes, accents, HyperGlass sliders</sub></td>
  </tr>
  <tr>
    <td align="center"><img src="docs/screenshots/category.png" alt="Category page" width="440"><br><sub><b>Category</b> — grouped settings with spring toggles</sub></td>
    <td align="center"><img src="docs/screenshots/search.png" alt="Search" width="440"><br><sub><b>Search</b> — instant results across all 263 settings</sub></td>
  </tr>
</table>

<sub>Screenshots rendered from the v3.0.0 GPUI build. Toggle states shown are
defaults; on your PC the app reads your real Windows settings.</sub>

## 🚀 Build & run (Windows)

Requires Rust (stable, MSVC toolchain) — https://rustup.rs

```bat
git clone https://github.com/Anuj-j96/rusty-settings.git
cd rusty-settings
cargo build --release
target\release\rusty-settings.exe
```

CLI:

```bat
target\release\rusty-settings-cli.exe search dark
target\release\rusty-settings-cli.exe presets
target\release\rusty-settings-cli.exe undo
```

State (history + preferences) lives in `%APPDATA%\RustySettings\`.
On Linux/macOS the CLI runs against a clearly-labelled mock backend so
the engine can be tested anywhere.

## 📊 RAM honesty

Real numbers, measured in Task Manager on Windows 10 — no marketing math:

| Build | Idle RAM |
|---|---|
| v1.1.0 (native Win32 GDI GUI) | **1.9 MB** |
| v2.0.0+ (GPUI, RustyFiles-style UI + spring animation) | **~57 MB** |
| Windows Settings (for comparison) | ~50–150 MB |

UI and animation came first; RAM optimization is a planned later phase.
The GDI line is preserved in history if you want the featherweight build.

## 🔒 Safety model

1. **Catalog is data** (`catalog/settings.toml`), validated at load:
   unique ids, value kinds must match, presets must reference real
   settings/options.
2. **Apply** = snapshot → write → read-back verify → append history.
   Any failure rolls back the values already written in that batch.
3. **Undo** = replay the snapshot exactly, then verify.
4. **Admin stays gated**: HKLM writes are blocked until the elevated
   helper (allowlist of catalog IDs only, never raw registry paths).
5. Explorer is never force-restarted silently — the app tells you when
   a restart or sign-out is needed.

## 🗺️ Roadmap

- [ ] **v3.1** — elevated allowlisted helper → unlocks the 62 ADMIN settings
- [ ] Startup / apps / context-menu managers
- [ ] Services, scheduled tasks, power plans
- [ ] Opt-in debloat (restore-first, never in presets)
- [ ] Real DWM backdrop blur for HyperGlass
- [ ] RAM optimization phase
- [ ] Installer + signed releases

## 🤝 Contributing

**Fully open source — anyone can contribute.** Fork, branch, and open a
pull request. Every PR is reviewed and verified by the maintainers
before it merges; nothing ships unverified.

Great first contributions: new catalog settings (they're just TOML),
Windows 11 testing, UI polish, docs.

Read [CONTRIBUTING.md](CONTRIBUTING.md) before your first PR.

## 🙏 Acknowledgments

Settings UI layout adapted from
[RustyFiles](https://github.com/gelenmedya/rustyfiles) by Özer Güzel
(gelenmedya), used under the MIT License — see
[ACKNOWLEDGMENTS.md](ACKNOWLEDGMENTS.md). Settings engine, catalog and
safety model are original to this project.

## 📄 License

MIT — see [LICENSE](LICENSE). Architecture notes:
[ARCHITECTURE.md](ARCHITECTURE.md).

<p align="center"><sub>Built by a diploma student who got tired of hunting through Windows Settings. 🦀</sub></p>
