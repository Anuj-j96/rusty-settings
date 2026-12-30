<p align="center">
  <img src="assets/rusty-settings-logo-full.png" alt="Rusty Settings logo" width="240">
</p>

<h1 align="center">Rusty Settings</h1>

<p align="center">
  <strong>Alle Einstellungen deines Computers in einer schnellen App - mit Rückgängig-Funktion für jede Änderung.</strong>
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

> **Hinweis:** Diese Übersetzung kann hinter der englischen Version zurückbleiben.

<p align="center">
  <img alt="Rust" src="https://img.shields.io/badge/Rust-stable-orange?style=flat-square&logo=rust">
  <img alt="Platform" src="https://img.shields.io/badge/Windows%20%7C%20Linux%20%7C%20macOS-0078D4?style=flat-square">
  <img alt="Version" src="https://img.shields.io/badge/version-v4.0.0-E8683A?style=flat-square">
  <img alt="License" src="https://img.shields.io/badge/license-MIT-green?style=flat-square">
  <img alt="PRs welcome" src="https://img.shields.io/badge/PRs-welcome-brightgreen?style=flat-square">
</p>

<p align="center">
  <img src="docs/screenshots/v4-final-home.png" alt="Startseite von Rusty Settings" width="900">
</p>

---

## Was ist das?

Rusty Settings ist eine kleine, kostenlose Open-Source-App, die Hunderte
von Computereinstellungen an einem Ort sammelt. Du kannst nach einer
Einstellung suchen, sie mit einem Klick ändern und sie **jederzeit
rückgängig machen**, wenn dir das Ergebnis nicht gefällt.

Sie ersetzt die Einstellungen-App deines Systems nicht. Sie ändert
dieselben echten Einstellungen, die dein System verwendet, und für
alles andere öffnet sie die richtige Systemseite für dich.

| System | Enthaltene Einstellungen | Status |
|---|---|---|
| **Windows 10 / 11** | 265 Einstellungen | ✅ Fertig |
| **Linux (GNOME)** | 60 Einstellungen | 🧪 Beta |
| **macOS** | 45 Einstellungen | 🧪 Beta |

## ⬇️ Herunterladen

**[⬇️ Neueste Version herunterladen](https://github.com/Anuj-j96/rusty-settings/releases/latest)**

Wähle die Datei für deinen Computer:

| Dein Computer | Datei zum Herunterladen |
|---|---|
| Windows | `RustySettings-Setup.exe` (Installationsprogramm) - oder `RustySettings-Windows-Portable.zip`, wenn du nichts installieren möchtest |
| Linux | `RustySettings-Linux-x86_64.AppImage` - oder `RustySettings-Linux.tar.gz` |
| macOS | `RustySettings-macOS.zip` (Apple Silicon) |

> **Hinweis zu Windows:** Das Installationsprogramm ist noch nicht
> code-signiert, deshalb kann Windows eine Warnung über einen
> „unbekannten Herausgeber“ zeigen. Klicke auf **Weitere Informationen → Trotzdem ausführen**.
>
> **Hinweis zu macOS:** Die App ist noch nicht von Apple signiert.
> Klicke beim ersten Start mit der **rechten Maustaste auf die App → Öffnen**.

## 📸 Bildschirmfotos

<table>
  <tr>
    <td align="center"><img src="docs/screenshots/v4-final-home.png" alt="Start" width="440"><br><sub><b>Start</b> - schnelle Einrichtung</sub></td>
    <td align="center"><img src="docs/screenshots/v4-final-appearance.png" alt="Aussehen" width="440"><br><sub><b>Aussehen</b> - Designs und Glaseffekt</sub></td>
  </tr>
  <tr>
    <td align="center"><img src="docs/screenshots/v4-final-category.png" alt="Kategorieseite" width="440"><br><sub><b>Kategorien</b> - einfache Ein-/Aus-Schalter</sub></td>
    <td align="center"><img src="docs/screenshots/v4-final-search.png" alt="Suche" width="440"><br><sub><b>Suche</b> - jede Einstellung schnell finden</sub></td>
  </tr>
</table>

## ✨ Was kann sie?

- 🔎 **Einstellungen schnell finden** - tippe `dark`, `wifi` oder
  `bluetooth` und erhalte sofort Ergebnisse. Drücke `Ctrl+K`, um von
  überall zu suchen.
- ↩️ **Alles rückgängig machen** - jede Änderung wird gespeichert,
  bevor sie geschieht. Ein Klick stellt alles genau so wieder her,
  wie es war.
- ⭐ **Favoriten** - markiere die Einstellungen, die du am häufigsten
  verwendest, mit einem Stern.
- 🎛️ **Voreinstellungen** - fertige Gruppen von Einstellungen (zum
  Beispiel „Privacy Basic“). Du siehst, was sich ändert, bevor du es
  anwendest.
- 🎨 **Schönes Aussehen** - dunkle, helle und schwarze Designs,
  Glaseffekt mit Unschärfe- und Transparenz-Reglern.
- 🛡️ **Sicher durch Design** - Einstellungen, die Admin-Rechte
  brauchen, sind deutlich mit **ADMIN** markiert und bleiben aus, bis
  der sichere Admin-Helfer fertig ist. Nichts wird still geändert.
- ⌨️ **Auch in der Kommandozeile** - dieselben Einstellungen
  funktionieren in einem Terminal: `search`, `get`, `set`, `presets`,
  `undo`, `history`.

## 🚀 So verwendest du sie

1. Lade die App herunter und öffne sie (siehe [Download](#️-download) oben).
2. Suche nach einer Einstellung oder wähle links eine Kategorie.
3. Klicke auf den Schalter, um sie ein- oder auszuschalten. Das ist
   alles - sie gilt sofort.
4. Deine Meinung geändert? Öffne den **Verlauf** und klicke auf
   **Rückgängig**.

Manche Einstellungen brauchen einen Neustart oder eine Abmeldung, um
vollständig zu gelten. Die App sagt dir, wann das passiert - sie
startet nie etwas von selbst neu.

## 🔒 Ist sie sicher?

Ja - Sicherheit ist die Hauptidee dieser App:

1. Vor jeder Änderung speichert die App den alten Wert.
2. Nach der Änderung liest sie den Wert zurück, um zu prüfen, ob es
   funktioniert hat.
3. Wenn etwas auf halbem Weg fehlschlägt, stellt sie alles wieder her.
4. **Rückgängig** stellt den genauen alten Zustand wieder her - auch
   wenn es vorher keinen Wert gab, entfernt Rückgängig den Wert wieder,
   statt zu raten.
5. Admin-Einstellungen sind blockiert, bis es einen sicheren,
   begrenzten Admin-Helfer gibt.

## 📊 Wie viel Speicher verwendet sie?

Echte Zahlen, gemessen auf Windows 10 (Task-Manager), keine
Marketing-Rechnung:

| Version | Speicher |
|---|---|
| v4.0.0 (aktuell) | **44.4 MB** |
| v2–v3 | 57.4 MB |
| v1.1.0 (alte einfache Version) | 1.9 MB |
| Windows-Einstellungen-App (zum Vergleich) | etwa 50–150 MB |

## 🛠️ Aus dem Quellcode bauen

Du brauchst [Rust](https://rustup.rs) installiert. Dann:

```bash
git clone https://github.com/Anuj-j96/rusty-settings.git
cd rusty-settings
cargo build --release --bin rusty-settings-v4
```

Die fertige App ist in `target/release/` (`rusty-settings-v4.exe` auf
Windows). Derselbe Code baut auf Windows, Linux und macOS - jedes
System erhält automatisch seine eigene Einstellungsliste.

## 🤝 Mitmachen

**Jede und jeder kann mitmachen.** Forke das Projekt, mache deine
Änderung und öffne einen Pull Request. Jeder Pull Request wird von den
Betreuern geprüft, bevor er zusammengeführt wird - nichts wird
ungeprüft veröffentlicht.

Einfache erste Beiträge: eine neue Einstellung hinzufügen (es ist nur
ein kleiner Texteintrag), auf Windows 11 / Linux / macOS testen, Wörter
in den Dokumenten korrigieren oder diese README übersetzen.

Bitte lies [CONTRIBUTING.md](CONTRIBUTING.md) vor deinem ersten Pull
Request.

## 🙏 Danksagungen

Das Design des Einstellungsfensters ist angepasst von
[RustyFiles](https://github.com/gelenmedya/rustyfiles) von Özer Güzel,
verwendet unter der MIT-Lizenz - siehe [ACKNOWLEDGMENTS.md](ACKNOWLEDGMENTS.md)
und [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md). Die
Einstellungs-Engine, die Einstellungsliste und das Sicherheitssystem
sind original aus diesem Projekt.

## 📄 Lizenz

MIT - kostenlos zu verwenden, zu kopieren und zu ändern. Siehe [LICENSE](LICENSE).

<p align="center"><sub>Gebaut von einem Diplom-Studenten, der es satt hatte, in den Einstellungen zu suchen. 🦀</sub></p>
