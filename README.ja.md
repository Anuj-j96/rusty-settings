<p align="center">
  <img src="assets/rusty-settings-logo-full.png" alt="Rusty Settings ロゴ" width="240">
</p>

<h1 align="center">Rusty Settings</h1>

<p align="center">
  <strong>パソコンの設定をすべて、高速な1つのアプリに。どの変更も元に戻せます。</strong>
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

> **注意:** この翻訳は英語版より古い場合があります。

<p align="center">
  <img alt="Rust" src="https://img.shields.io/badge/Rust-stable-orange?style=flat-square&logo=rust">
  <img alt="Platform" src="https://img.shields.io/badge/Windows%20%7C%20Linux%20%7C%20macOS-0078D4?style=flat-square">
  <img alt="Version" src="https://img.shields.io/badge/version-v4.0.0-E8683A?style=flat-square">
  <img alt="License" src="https://img.shields.io/badge/license-MIT-green?style=flat-square">
  <img alt="PRs welcome" src="https://img.shields.io/badge/PRs-welcome-brightgreen?style=flat-square">
</p>

<p align="center">
  <img src="docs/screenshots/v4-final-home.png" alt="Rusty Settings ホームページ" width="900">
</p>

---

## これは何ですか？

Rusty Settings は、何百ものパソコンの設定を1つの場所にまとめた、小さくて無料のオープンソースアプリです。設定を検索し、1クリックで変更でき、結果が気に入らなければ**いつでも元に戻せます**。

システムの設定アプリに取って代わるものではありません。システムが使うのと同じ本当の設定を変更し、それ以外のものについては、正しいシステムページを開きます。

| システム | 含まれる設定 | 状態 |
|---|---|---|
| **Windows 10 / 11** | 265 設定 | ✅ 準備完了 |
| **Linux (GNOME)** | 60 設定 | 🧪 ベータ |
| **macOS** | 45 設定 | 🧪 ベータ |

## ⬇️ ダウンロード

**[⬇️ 最新版をダウンロード](https://github.com/Anuj-j96/rusty-settings/releases/latest)**

あなたのパソコン用のファイルを選んでください：

| あなたのパソコン | ダウンロードするファイル |
|---|---|
| Windows | `RustySettings-Setup.exe`（インストーラー） -  または、インストールしたくない場合は `RustySettings-Windows-Portable.zip` |
| Linux | `RustySettings-Linux-x86_64.AppImage` - または `RustySettings-Linux.tar.gz` |
| macOS | `RustySettings-macOS.zip` (Apple Silicon) |

> **Windows の注意:** インストーラーはまだコード署名されていないため、Windows が「不明な発行元」という警告を表示する場合があります。**詳細情報 → 実行** をクリックしてください。
>
> **macOS の注意:** アプリはまだ Apple によって署名されていません。初回起動時は、**アプリを右クリック → 開く** を選んでください。

## 📸 スクリーンショット

<table>
  <tr>
    <td align="center"><img src="docs/screenshots/v4-final-home.png" alt="ホーム" width="440"><br><sub><b>ホーム</b> - かんたんセットアップ</sub></td>
    <td align="center"><img src="docs/screenshots/v4-final-appearance.png" alt="外観" width="440"><br><sub><b>外観</b> - テーマとガラス効果</sub></td>
  </tr>
  <tr>
    <td align="center"><img src="docs/screenshots/v4-final-category.png" alt="カテゴリページ" width="440"><br><sub><b>カテゴリ</b> - シンプルなオン／オフスイッチ</sub></td>
    <td align="center"><img src="docs/screenshots/v4-final-search.png" alt="検索" width="440"><br><sub><b>検索</b> - どの設定もすばやく見つける</sub></td>
  </tr>
</table>

## ✨ 何ができますか？

- 🔎 **設定をすばやく見つける** - `dark`、`wifi`、`bluetooth` と入力すると、すぐに結果が出ます。どこからでも検索するには `Ctrl+K` を押してください。
- ↩️ **すべて元に戻す** - どの変更も、行われる前に保存されます。1クリックで、すべてが元の状態に正確に戻ります。
- ⭐ **お気に入り** - よく使う設定に星を付けられます。
- 🎛️ **プリセット** - あらかじめ用意された設定のグループです（たとえば「Privacy Basic」）。適用する前に、何が変わるかを確認できます。
- 🎨 **きれいな見た目** - ダーク、ライト、ブラックのテーマ、ぼかしと透明度を調整できるガラス効果があります。
- 🛡️ **安全な設計** - 管理者権限が必要な設定には **ADMIN** とはっきり表示され、安全な管理者ヘルパーの準備ができるまでオフのままです。何もこっそり変更されません。
- ⌨️ **コマンドラインでも** - 同じ設定がターミナルでも使えます：`search`、`get`、`set`、`presets`、`undo`、`history`。

## 🚀 使い方

1. アプリをダウンロードして開きます（上の [ダウンロード](#️-download) を見てください）。
2. 設定を検索するか、左側でカテゴリを選びます。
3. スイッチをクリックしてオン／オフを切り替えます。それだけです - すぐに適用されます。
4. 気が変わりましたか？ **履歴** を開いて **元に戻す** をクリックしてください。

一部の設定は、完全に適用するために再起動やサインアウトが必要です。その場合、アプリが知らせます - アプリが勝手に何かを再起動することはありません。

## 🔒 安全ですか？

はい - 安全がこのアプリの主な考え方です：

1. 変更の前に、アプリは古い値を保存します。
2. 変更の後、値を読み戻して、うまくいったか確認します。
3. 途中で何かが失敗したら、すべてを元に戻します。
4. **元に戻す** は、正確な古い状態を復元します - 前に値がなかった場合でも、推測するのではなく、値を再び削除します。
5. 管理者設定は、安全で制限された管理者ヘルパーができるまでブロックされます。

## 📊 メモリはどれくらい使いますか？

Windows 10（タスク マネージャー）で測った本当の数字です。宣伝用の計算はありません：

| バージョン | メモリ |
|---|---|
| v4.0.0（現在） | **44.4 MB** |
| v2–v3 | 57.4 MB |
| v1.1.0（古いシンプル版） | 1.9 MB |
| Windows 設定アプリ（比較用） | 約 50–150 MB |

## 🛠️ ソースからビルド

[Rust](https://rustup.rs) がインストールされている必要があります。その後：

```bash
git clone https://github.com/Anuj-j96/rusty-settings.git
cd rusty-settings
cargo build --release --bin rusty-settings-v4
```

完成したアプリは `target/release/` にあります（Windows では `rusty-settings-v4.exe`）。同じコードが Windows、Linux、macOS でビルドできます - 各システムには自動的にそのシステム用の設定リストが入ります。

## 🤝 貢献

**誰でも貢献できます。** プロジェクトをフォークし、変更を行い、プルリクエストを開いてください。すべてのプルリクエストは、マージされる前にメンテナーによって確認されます - 確認なしで出荷されるものはありません。

簡単な最初の貢献：新しい設定を追加する（小さなテキスト項目だけです）、Windows 11 / Linux / macOS でテストする、ドキュメントの言葉を直す、またはこの README を翻訳する。

最初のプルリクエストの前に [CONTRIBUTING.md](CONTRIBUTING.md) を読んでください。

## 🙏 クレジット

設定ウィンドウのデザインは、Özer Güzel による [RustyFiles](https://github.com/gelenmedya/rustyfiles) から適応したもので、MIT License の下で使用しています - [ACKNOWLEDGMENTS.md](ACKNOWLEDGMENTS.md) と [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) を見てください。設定エンジン、設定リスト、安全システムはこのプロジェクト独自のものです。

## 📄 ライセンス

MIT - 無料で使用、コピー、変更できます。[LICENSE](LICENSE) を見てください。

<p align="center"><sub>設定を探し回るのに疲れた専門学校生が作りました。🦀</sub></p>
