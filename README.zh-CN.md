<p align="center">
  <img src="assets/rusty-settings-logo-full.png" alt="Rusty Settings 标志" width="240">
</p>

<h1 align="center">Rusty Settings</h1>

<p align="center">
  <strong>把电脑的所有设置放在一个快速的应用里 - 每次更改都可以撤销。</strong>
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

> **注意：** 此翻译可能落后于英文版。

<p align="center">
  <img alt="Rust" src="https://img.shields.io/badge/Rust-stable-orange?style=flat-square&logo=rust">
  <img alt="Platform" src="https://img.shields.io/badge/Windows%20%7C%20Linux%20%7C%20macOS-0078D4?style=flat-square">
  <img alt="Version" src="https://img.shields.io/badge/version-v4.0.0-E8683A?style=flat-square">
  <img alt="License" src="https://img.shields.io/badge/license-MIT-green?style=flat-square">
  <img alt="PRs welcome" src="https://img.shields.io/badge/PRs-welcome-brightgreen?style=flat-square">
</p>

<p align="center">
  <img src="docs/screenshots/v4-final-home.png" alt="Rusty Settings 主页" width="900">
</p>

---

## 这是什么？

Rusty Settings 是一个小巧、免费、开源的应用，它把几百个电脑设置放在一个地方。你可以搜索一个设置，一键更改它，如果不喜欢结果，**随时可以撤销**。

它不会取代你系统的“设置”应用。它更改的是你的系统使用的同样的真实设置，对于其他内容，它会为你打开正确的系统页面。

| 系统 | 包含的设置 | 状态 |
|---|---|---|
| **Windows 10 / 11** | 265 个设置 | ✅ 已就绪 |
| **Linux (GNOME)** | 60 个设置 | 🧪 测试版 |
| **macOS** | 45 个设置 | 🧪 测试版 |

## ⬇️ 下载

**[⬇️ 下载最新版](https://github.com/Anuj-j96/rusty-settings/releases/latest)**

选择适合你电脑的文件：

| 你的电脑 | 要下载的文件 |
|---|---|
| Windows | `RustySettings-Setup.exe`（安装程序） -  或者，如果你不想安装，用 `RustySettings-Windows-Portable.zip` |
| Linux | `RustySettings-Linux-x86_64.AppImage` - 或者 `RustySettings-Linux.tar.gz` |
| macOS | `RustySettings-macOS.zip` (Apple Silicon) |

> **Windows 注意：** 安装程序还没有代码签名，所以 Windows 可能会显示“未知发布者”警告。点击 **更多信息 → 仍要运行**。
>
> **macOS 注意：** 这个应用还没有 Apple 签名。第一次启动时，**右键点击应用 → 打开**。

## 📸 截图

<table>
  <tr>
    <td align="center"><img src="docs/screenshots/v4-final-home.png" alt="主页" width="440"><br><sub><b>主页</b> - 快速设置</sub></td>
    <td align="center"><img src="docs/screenshots/v4-final-appearance.png" alt="外观" width="440"><br><sub><b>外观</b> - 主题和玻璃效果</sub></td>
  </tr>
  <tr>
    <td align="center"><img src="docs/screenshots/v4-final-category.png" alt="类别页面" width="440"><br><sub><b>类别</b> - 简单的开/关开关</sub></td>
    <td align="center"><img src="docs/screenshots/v4-final-search.png" alt="搜索" width="440"><br><sub><b>搜索</b> - 快速找到任何设置</sub></td>
  </tr>
</table>

## ✨ 它能做什么？

- 🔎 **快速找到设置** - 输入 `dark`、`wifi` 或 `bluetooth`，马上就能看到结果。按 `Ctrl+K` 可以在任何地方搜索。
- ↩️ **撤销一切** - 每次更改在发生之前都会保存。一键就能让一切准确恢复原样。
- ⭐ **收藏** - 给你最常用的设置加星。
- 🎛️ **预设** - 现成的设置组合（例如“Privacy Basic”）。在应用之前，你能看到什么会改变。
- 🎨 **好看的外观** - 深色、浅色和黑色主题，带模糊和透明度控制的玻璃效果。
- 🛡️ **设计安全** - 需要管理员权限的设置会清楚地标为 **ADMIN**，在安全的管理员助手准备好之前保持关闭。什么都不会被悄悄更改。
- ⌨️ **也有命令行** - 同样的设置可以在终端里用：`search`、`get`、`set`、`presets`、`undo`、`history`。

## 🚀 如何使用

1. 下载并打开应用（见上面的[下载](#️-download)）。
2. 搜索一个设置，或者在左边选择一个类别。
3. 点击开关来打开或关闭它。就这样 - 它会马上生效。
4. 改变主意了？打开**历史记录**，点击**撤销**。

有些设置需要重启或退出登录才能完全生效。发生这种情况时，应用会告诉你 - 它永远不会自己重启任何东西。

## 🔒 它安全吗？

是的 - 安全是这个应用的主要想法：

1. 在任何更改之前，应用会保存旧值。
2. 更改之后，它会把值读回来，检查是否成功。
3. 如果中途有什么失败，它会把一切恢复原样。
4. **撤销**会恢复准确的旧状态 - 即使之前没有值，撤销也会再次删除该值，而不是猜测。
5. 管理员设置会被阻止，直到有了一个安全、受限的管理员助手。

## 📊 它用多少内存？

在 Windows 10（任务管理器）上测量的真实数字，没有营销式的算法：

| 版本 | 内存 |
|---|---|
| v4.0.0（当前） | **44.4 MB** |
| v2–v3 | 57.4 MB |
| v1.1.0（旧的简单版） | 1.9 MB |
| Windows 设置应用（用于比较） | 约 50–150 MB |

## 🛠️ 从源代码构建

你需要安装 [Rust](https://rustup.rs)。然后：

```bash
git clone https://github.com/Anuj-j96/rusty-settings.git
cd rusty-settings
cargo build --release --bin rusty-settings-v4
```

构建好的应用在 `target/release/` 里（Windows 上是 `rusty-settings-v4.exe`）。同样的代码可以在 Windows、Linux 和 macOS 上构建 - 每个系统都会自动得到自己的设置列表。

## 🤝 参与贡献

**任何人都可以参与贡献。** 复刻（fork）这个项目，做出你的更改，然后打开一个拉取请求（pull request）。每个拉取请求在合并之前都会被维护者检查 - 没有任何东西会未经检查就发布。

简单的首次贡献：添加一个新设置（只是一个小文本条目），在 Windows 11 / Linux / macOS 上测试，修正文档里的文字，或者翻译这个 README。

请在你的第一个拉取请求之前阅读 [CONTRIBUTING.md](CONTRIBUTING.md)。

## 🙏 致谢

设置窗口的设计改编自 Özer Güzel 的 [RustyFiles](https://github.com/gelenmedya/rustyfiles)，在 MIT License 下使用 - 见 [ACKNOWLEDGMENTS.md](ACKNOWLEDGMENTS.md) 和 [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)。设置引擎、设置列表和安全系统是这个项目原创的。

## 📄 许可证

MIT - 可以免费使用、复制和更改。见 [LICENSE](LICENSE)。

<p align="center"><sub>由一个厌倦了在设置里到处找东西的大专学生制作。🦀</sub></p>
