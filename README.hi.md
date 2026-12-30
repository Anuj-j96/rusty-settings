<p align="center">
  <img src="assets/rusty-settings-logo-full.png" alt="Rusty Settings लोगो" width="240">
</p>

<h1 align="center">Rusty Settings</h1>

<p align="center">
  <strong>आपके कंप्यूटर की सभी सेटिंग्स एक तेज़ ऐप में - हर बदलाव को वापस लेने (undo) की सुविधा के साथ।</strong>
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

> **नोट:** यह अनुवाद अंग्रेज़ी संस्करण से पीछे रह सकता है।

<p align="center">
  <img alt="Rust" src="https://img.shields.io/badge/Rust-stable-orange?style=flat-square&logo=rust">
  <img alt="Platform" src="https://img.shields.io/badge/Windows%20%7C%20Linux%20%7C%20macOS-0078D4?style=flat-square">
  <img alt="Version" src="https://img.shields.io/badge/version-v4.0.0-E8683A?style=flat-square">
  <img alt="License" src="https://img.shields.io/badge/license-MIT-green?style=flat-square">
  <img alt="PRs welcome" src="https://img.shields.io/badge/PRs-welcome-brightgreen?style=flat-square">
</p>

<p align="center">
  <img src="docs/screenshots/v4-final-home.png" alt="Rusty Settings का होम पेज" width="900">
</p>

---

## यह क्या है?

Rusty Settings एक छोटा, मुफ़्त, ओपन-सोर्स ऐप है जो कंप्यूटर की सैकड़ों
सेटिंग्स को एक जगह रखता है। आप कोई सेटिंग खोज सकते हैं, एक क्लिक से
उसे बदल सकते हैं, और अगर परिणाम पसंद न आए तो **कभी भी उसे वापस ले सकते हैं**।

यह आपके सिस्टम के Settings ऐप की जगह नहीं लेता। यह वही असली
सेटिंग्स बदलता है जो आपका सिस्टम इस्तेमाल करता है, और बाकी सब के लिए
यह आपके लिए सही सिस्टम पेज खोल देता है।

| सिस्टम | शामिल सेटिंग्स | स्थिति |
|---|---|---|
| **Windows 10 / 11** | 265 सेटिंग्स | ✅ तैयार |
| **Linux (GNOME)** | 60 सेटिंग्स | 🧪 बीटा |
| **macOS** | 45 सेटिंग्स | 🧪 बीटा |

## ⬇️ डाउनलोड

**[⬇️ नवीनतम संस्करण डाउनलोड करें](https://github.com/Anuj-j96/rusty-settings/releases/latest)**

अपने कंप्यूटर के लिए फ़ाइल चुनें:

| आपका कंप्यूटर | डाउनलोड करने वाली फ़ाइल |
|---|---|
| Windows | `RustySettings-Setup.exe` (इंस्टॉलर) - या `RustySettings-Windows-Portable.zip` अगर आप इंस्टॉल नहीं करना चाहते |
| Linux | `RustySettings-Linux-x86_64.AppImage` - या `RustySettings-Linux.tar.gz` |
| macOS | `RustySettings-macOS.zip` (Apple Silicon) |

> **Windows नोट:** इंस्टॉलर अभी कोड-साइन नहीं है, इसलिए Windows
> "unknown publisher" (अज्ञात प्रकाशक) की चेतावनी दिखा सकता है। **More info → Run anyway** पर क्लिक करें।
>
> **macOS नोट:** ऐप अभी Apple द्वारा साइन नहीं है। पहली बार खोलते समय,
> **ऐप पर राइट-क्लिक करें → Open** चुनें।

## 📸 स्क्रीनशॉट

<table>
  <tr>
    <td align="center"><img src="docs/screenshots/v4-final-home.png" alt="होम" width="440"><br><sub><b>होम</b> - त्वरित सेटअप</sub></td>
    <td align="center"><img src="docs/screenshots/v4-final-appearance.png" alt="रूप-रंग" width="440"><br><sub><b>रूप-रंग</b> - थीम और ग्लास इफ़ेक्ट</sub></td>
  </tr>
  <tr>
    <td align="center"><img src="docs/screenshots/v4-final-category.png" alt="श्रेणी पेज" width="440"><br><sub><b>श्रेणियाँ</b> - सरल ऑन/ऑफ़ स्विच</sub></td>
    <td align="center"><img src="docs/screenshots/v4-final-search.png" alt="खोज" width="440"><br><sub><b>खोज</b> - कोई भी सेटिंग तेज़ी से खोजें</sub></td>
  </tr>
</table>

## ✨ यह क्या कर सकता है?

- 🔎 **सेटिंग्स तेज़ी से खोजें** - `dark`, `wifi` या `bluetooth` टाइप करें और
  तुरंत परिणाम पाएँ। कहीं से भी खोजने के लिए `Ctrl+K` दबाएँ।
- ↩️ **सब कुछ वापस लें** - हर बदलाव होने से पहले सहेजा जाता है।
  एक क्लिक से सब कुछ ठीक पहले जैसा हो जाता है।
- ⭐ **पसंदीदा** - जिन सेटिंग्स का आप सबसे ज़्यादा इस्तेमाल करते हैं, उन पर स्टार लगाएँ।
- 🎛️ **प्रीसेट** - सेटिंग्स के तैयार समूह (उदाहरण के लिए
  "Privacy Basic")। लागू करने से पहले आप देख सकते हैं कि क्या बदलेगा।
- 🎨 **सुंदर रूप** - डार्क, लाइट और ब्लैक थीम, ब्लर और
  पारदर्शिता नियंत्रण के साथ ग्लास इफ़ेक्ट।
- 🛡️ **डिज़ाइन से ही सुरक्षित** - जिन सेटिंग्स को एडमिन अधिकार चाहिए, वे साफ़ तौर पर
  **ADMIN** चिह्नित हैं और सुरक्षित एडमिन हेल्पर तैयार होने तक बंद रहती हैं।
  कुछ भी चुपचाप नहीं बदला जाता।
- ⌨️ **कमांड लाइन भी** - वही सेटिंग्स टर्मिनल में भी काम करती हैं:
  `search`, `get`, `set`, `presets`, `undo`, `history`।

## 🚀 कैसे इस्तेमाल करें

1. ऐप डाउनलोड करें और खोलें (ऊपर [Download](#️-download) देखें)।
2. कोई सेटिंग खोजें, या बाईं ओर कोई श्रेणी चुनें।
3. उसे ऑन या ऑफ़ करने के लिए स्विच पर क्लिक करें। बस - यह तुरंत लागू हो जाता है।
4. मन बदल गया? **History** खोलें और **Undo** पर क्लिक करें।

कुछ सेटिंग्स को पूरी तरह लागू होने के लिए रीस्टार्ट या साइन-आउट चाहिए होता है। ऐप आपको
बता देता है जब ऐसा होता है - यह खुद कभी कुछ रीस्टार्ट नहीं करता।

## 🔒 क्या यह सुरक्षित है?

हाँ - सुरक्षा ही इस ऐप का मुख्य विचार है:

1. किसी भी बदलाव से पहले, ऐप पुराना मान सहेजता है।
2. बदलने के बाद, यह मान को फिर से पढ़कर जाँचता है कि यह काम कर गया।
3. अगर बीच में कुछ विफल हो जाए, तो यह सब कुछ वापस रख देता है।
4. **Undo** ठीक पुरानी स्थिति को बहाल करता है - अगर पहले कोई मान था ही नहीं,
   तो भी undo अंदाज़ा लगाने के बजाय मान को फिर से हटा देता है।
5. एडमिन सेटिंग्स तब तक बंद हैं जब तक एक सुरक्षित, सीमित एडमिन हेल्पर मौजूद नहीं होता।

## 📊 यह कितनी मेमोरी इस्तेमाल करता है?

Windows 10 पर मापे गए असली आँकड़े (Task Manager), कोई मार्केटिंग गणित नहीं:

| संस्करण | मेमोरी |
|---|---|
| v4.0.0 (वर्तमान) | **44.4 MB** |
| v2–v3 | 57.4 MB |
| v1.1.0 (पुराना सरल संस्करण) | 1.9 MB |
| Windows Settings ऐप (तुलना के लिए) | लगभग 50–150 MB |

## 🛠️ सोर्स से बनाएँ

आपको [Rust](https://rustup.rs) इंस्टॉल चाहिए। फिर:

```bash
git clone https://github.com/Anuj-j96/rusty-settings.git
cd rusty-settings
cargo build --release --bin rusty-settings-v4
```

तैयार ऐप `target/release/` में है (Windows पर
`rusty-settings-v4.exe`)। वही कोड Windows, Linux और macOS पर बनता है - हर सिस्टम को
अपने आप उसकी अपनी सेटिंग्स सूची मिलती है।

## 🤝 योगदान

**कोई भी योगदान दे सकता है।** प्रोजेक्ट को फ़ोर्क करें, अपना बदलाव करें, और
एक पुल रिक्वेस्ट खोलें। हर पुल रिक्वेस्ट को मर्ज करने से पहले मेंटेनर जाँचते हैं -
कुछ भी बिना जाँचे नहीं जाता।

आसान पहले योगदान: एक नई सेटिंग जोड़ें (यह बस एक छोटी टेक्स्ट
एंट्री है), Windows 11 / Linux / macOS पर टेस्ट करें, दस्तावेज़ों में शब्द ठीक करें, या
इस README का अनुवाद करें।

कृपया अपनी पहली पुल रिक्वेस्ट से पहले [CONTRIBUTING.md](CONTRIBUTING.md) पढ़ें।

## 🙏 श्रेय

सेटिंग्स विंडो का डिज़ाइन Özer Güzel के
[RustyFiles](https://github.com/gelenmedya/rustyfiles) से अनुकूलित है,
MIT License के तहत इस्तेमाल किया गया है - [ACKNOWLEDGMENTS.md](ACKNOWLEDGMENTS.md)
और [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) देखें। सेटिंग्स
इंजन, सेटिंग्स सूची और सुरक्षा प्रणाली इस प्रोजेक्ट की अपनी हैं।

## 📄 लाइसेंस

MIT - इस्तेमाल, कॉपी और बदलाव के लिए मुफ़्त। [LICENSE](LICENSE) देखें।

<p align="center"><sub>एक डिप्लोमा छात्र द्वारा बनाया गया जो Settings में खोजते-खोजते थक गया था। 🦀</sub></p>
