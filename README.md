<p align="center">
  <img src="assets/rusty-settings-logo-full.png" alt="Rusty Settings logo" width="240">
</p>

<h1 align="center">Rusty Settings</h1>

<p align="center">
  <strong>All your computer settings in one fast app - with undo for every change.</strong>
</p>

<p align="center">
  <a href="README.md">English</a> ·
  <a href="README.hi.md">हिन्दी</a> ·
  <a href="README.es.md">Español</a> ·
  <a href="README.fr.md">Français</a> ·
  <a href="README.de.md">Deutsch</a> ·
  <a href="README.pt-BR.md">Português</a> ·
  <a href="README.ru.md">Русский</a> ·
  <a href="README.ja.md">日本語</a> ·
  <a href="README.zh-CN.md">简体中文</a> ·
  <a href="README.ar.md">العربية</a>
</p>

<p align="center">
  <img alt="Rust" src="https://img.shields.io/badge/Rust-stable-orange?style=flat-square&logo=rust">
  <img alt="Platform" src="https://img.shields.io/badge/Windows%20%7C%20Linux%20%7C%20macOS-0078D4?style=flat-square">
  <img alt="Version" src="https://img.shields.io/badge/version-v4.3.0-E8683A?style=flat-square">
  <img alt="License" src="https://img.shields.io/badge/license-MIT-green?style=flat-square">
  <img alt="PRs welcome" src="https://img.shields.io/badge/PRs-welcome-brightgreen?style=flat-square">
</p>

<p align="center">
  <img src="docs/screenshots/v4-final-home.png" alt="Rusty Settings home page" width="900">
</p>

---

## What is this?

Rusty Settings is a small, free, open-source app that puts hundreds of
computer settings in one place. You can search for a setting, change it
with one click, and **undo it any time** if you don't like the result.

It does not replace your system's Settings app. It changes the same real
settings your system uses, and for anything else it opens the correct
system page for you.

| System | Settings included | Status |
|---|---|---|
| **Windows 10 / 11** | 237 settings - 121 you can change here, 76 that need admin rights (not available yet), 40 links to Windows Settings | ✅ Ready |
| **Linux (GNOME)** | 60 settings | 🧪 Beta |
| **macOS** | 41 settings | 🧪 Beta |

115+ downloads and 3 contributors so far (1 Jan 2027). Request a setting - we will add it. Contribute, or drop a star.

## ⬇️ Download

**[⬇️ Download the latest version](https://github.com/Anuj-j96/rustysettings/releases/latest)**

Pick the file for your computer:

| Your computer | File to download |
|---|---|
| Windows | `RustySettings-Setup.exe` (installer) - or `RustySettings-Windows-Portable.zip` if you don't want to install |
| Linux | `RustySettings-Linux-x86_64.AppImage` - or `RustySettings-Linux.tar.gz` |
| macOS | `RustySettings-macOS.zip` (Apple Silicon only: M1 or newer) |

> **Windows note:** the installer is not code-signed yet, so Windows may
> show an "unknown publisher" warning. Click **More info → Run anyway**.
>
> **macOS note:** the app is not signed by Apple yet. On first launch,
> **right-click the app → Open**.

## 📸 Screenshots

<table>
  <tr>
    <td align="center"><img src="docs/screenshots/v4-final-home.png" alt="Home" width="440"><br><sub><b>Home</b> - quick setup</sub></td>
    <td align="center"><img src="docs/screenshots/v4-final-appearance.png" alt="Appearance" width="440"><br><sub><b>Appearance</b> - themes and glass effect</sub></td>
  </tr>
  <tr>
    <td align="center"><img src="docs/screenshots/v4-final-category.png" alt="Category page" width="440"><br><sub><b>Categories</b> - simple on/off switches</sub></td>
    <td align="center"><img src="docs/screenshots/v4-final-search.png" alt="Search" width="440"><br><sub><b>Search</b> - find any setting fast</sub></td>
  </tr>
</table>

## ✨ What can it do?

- 🔎 **Find settings fast** - type `dark`, `wifi` or `bluetooth` and get
  results instantly. Press `Ctrl+K` to search from anywhere.
- 💻 **Close-lid action** - search `close lid`: Sleep / Hibernate /
  Do nothing / Shut down, separately on battery and plugged in.
- 🧭 **Easy sidebar** - Rusty custom features on top, Windows most-used next, less-used collapsed inside More/Advanced.
- 🔎 **Search speaks user** - "close lid", "stop apps tracking me", typos and related suggestions.
- 🙋 **Request a setting** - describe it in the app, open a prefilled GitHub issue or copy the text.
- 🛑 **Force stop** - Copilot/Recall/Widgets/OneDrive stop-now + disable, ADMIN services labelled, Efficiency Mode.
- 🛡️ **Antivirus & firewall** - Defender status with Tamper Protection label, profile toggles with warnings.
- 🌙 **Auto Dark schedule, Hot Corners, Ctrl+Shift+M mic mute** - Mac/Linux features Windows does not have.
- 📋 **Clipboard history** - text + screenshots, auto-clean 1/3/7/30 days, pin/delete/search.
- 🚀 **Startup manager + Battery health + Add-ons** (Taskbar, Dynamic Island coming soon).
- 🎧 **Per-app audio** - search `send Discord to headphones`: see
  where each app plays now, then move it to headphones or speakers.
- ↩️ **Undo everything** - every change is saved before it happens.
  One click puts things back exactly as they were.
- ⭐ **Favourites** - star the settings you use most.
- 🎛️ **Presets** - ready-made groups of settings (for example
  "Privacy Basic"). You see what will change before you apply it.
- 🎨 **Nice look** - dark, light and black themes, glass effect with
  blur and transparency controls.
- 🛡️ **Safe by design** - settings that need admin rights are clearly
  marked **ADMIN** and stay off until the safe admin helper is ready.
  Nothing is changed silently.
- ⌨️ **Command line too** - the same settings work in a Windows terminal:
  `search`, `get`, `set`, `presets`, `undo`, `history`. The downloads don't
  include this tool: build it with
  `cargo build --release --bin rusty-settings-cli`. On Linux and macOS it
  only simulates changes.

## 🚀 How to use

1. Download and open the app (see [Download](#️-download) above).
2. Search for a setting, or pick a category on the left.
3. Click the switch to turn it on or off. That's it - it applies right away.
4. Changed your mind? Open **History** and click **Undo**.

Some settings need a restart or sign-out to fully apply. The app tells
you when that happens - it never restarts anything by itself.

## 🔒 Is it safe?

Yes - safety is the main idea of this app:

1. Before any change, the app saves the old value.
2. After changing, it reads the value back to check it worked.
3. If something fails halfway, it puts everything back.
4. **Undo** restores the exact old state - even if there was no value
   before, undo removes the value again instead of guessing. (On Linux
   `gsettings` does not tell whether a value was set, so undo writes the
   old value back.)
5. Admin settings are blocked until a safe, limited admin helper exists.

## 📊 How much memory does it use?

Real numbers measured on Windows 10 (Task Manager), no marketing math:

| Version | Memory |
|---|---|
| v4.0.0 (current) | **44.4 MB** |
| v2–v3 | 57.4 MB |
| v1.1.0 (old simple version) | 1.9 MB |
| Windows Settings app (for comparison) | about 50–150 MB |

## 🛠️ Build from source

You need [Rust](https://rustup.rs) installed. Then:

```bash
git clone https://github.com/Anuj-j96/rustysettings.git
cd rustysettings
cargo build --release --bin rusty-settings-v4
```

The finished app is in `target/release/` (`rusty-settings-v4.exe` on
Windows). The same code builds on Windows, Linux and macOS - each system
automatically gets its own settings list.

## 🤝 Contributing

**Anyone can contribute.** Fork the project, make your change, and open
a pull request. Every pull request is checked by the maintainers before
it is merged - nothing ships unchecked.

Easy first contributions: add a new setting (it's just a small text
entry), test on Windows 11 / Linux / macOS, fix words in the docs, or
translate this README.

Please read [CONTRIBUTING.md](CONTRIBUTING.md) before your first pull
request.

## 👥 Contributors

<table>
  <tr>
    <td align="center">
      <a href="https://github.com/Anuj-j96"><img src="https://github.com/Anuj-j96.png" width="80" alt="Anuj-j96" /></a><br />
      <strong>Anuj-j96</strong><br />
      <sub>Owner/maintainer</sub>
    </td>
    <td align="center">
      <a href="https://github.com/toobi-jpg"><img src="https://github.com/toobi-jpg.png" width="80" alt="toobi-jpg" /></a><br />
      <strong>toobi-jpg</strong><br />
      <sub>Contributor</sub>
    </td>
    <td align="center">
      <a href="https://github.com/Anuj-j19"><img src="https://github.com/Anuj-j19.png" width="80" alt="Anuj-j19" /></a><br />
      <strong>Anuj-j19</strong><br />
      <sub>Anuj's second account</sub>
    </td>
  </tr>
</table>

## 🙏 Credits

The settings window design is adapted from
[RustyFiles](https://github.com/gelenmedya/rustyfiles) by Özer Güzel,
used under the MIT License - see [ACKNOWLEDGMENTS.md](ACKNOWLEDGMENTS.md)
and [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md). The settings
engine, the settings list and the safety system are original to this
project.

## 📄 License

MIT - free to use, copy and change. See [LICENSE](LICENSE).

<p align="center"><sub>Built by a diploma student who got tired of hunting through Settings. 🦀</sub></p>
