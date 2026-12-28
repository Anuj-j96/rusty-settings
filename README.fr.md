<p align="center">
  <img src="assets/rusty-settings-logo-full.png" alt="Logo de Rusty Settings" width="240">
</p>

<h1 align="center">Rusty Settings</h1>

<p align="center">
  <strong>Tous les réglages de ton ordinateur dans une seule application rapide - avec annulation pour chaque changement.</strong>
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

> **Remarque :** cette traduction peut être en retard par rapport à la version anglaise.

<p align="center">
  <img alt="Rust" src="https://img.shields.io/badge/Rust-stable-orange?style=flat-square&logo=rust">
  <img alt="Platform" src="https://img.shields.io/badge/Windows%20%7C%20Linux%20%7C%20macOS-0078D4?style=flat-square">
  <img alt="Version" src="https://img.shields.io/badge/version-v4.0.0-E8683A?style=flat-square">
  <img alt="License" src="https://img.shields.io/badge/license-MIT-green?style=flat-square">
  <img alt="PRs welcome" src="https://img.shields.io/badge/PRs-welcome-brightgreen?style=flat-square">
</p>

<p align="center">
  <img src="docs/screenshots/v4-final-home.png" alt="Page d'accueil de Rusty Settings" width="900">
</p>

---

## C'est quoi ?

Rusty Settings est une petite application gratuite et open source qui regroupe des centaines de
réglages d'ordinateur en un seul endroit. Tu peux chercher un réglage, le changer
en un clic, et **l'annuler à tout moment** si le résultat ne te plaît pas.

Elle ne remplace pas l'application Paramètres de ton système. Elle change les mêmes vrais
réglages que ton système utilise, et pour tout le reste, elle ouvre la bonne
page du système pour toi.

| Système | Réglages inclus | État |
|---|---|---|
| **Windows 10 / 11** | 265 réglages | ✅ Prêt |
| **Linux (GNOME)** | 60 réglages | 🧪 Bêta |
| **macOS** | 45 réglages | 🧪 Bêta |

## ⬇️ Télécharger

**[⬇️ Télécharger la dernière version](https://github.com/Anuj-j96/rusty-settings/releases/latest)**

Choisis le fichier pour ton ordinateur :

| Ton ordinateur | Fichier à télécharger |
|---|---|
| Windows | `RustySettings-Setup.exe` (installateur) - ou `RustySettings-Windows-Portable.zip` si tu ne veux pas installer |
| Linux | `RustySettings-Linux-x86_64.AppImage` - ou `RustySettings-Linux.tar.gz` |
| macOS | `RustySettings-macOS.zip` (Apple Silicon) |

> **Note Windows :** l'installateur n'est pas encore signé, donc Windows peut
> afficher un avertissement « éditeur inconnu ». Clique sur **Plus d'informations → Exécuter quand même**.
>
> **Note macOS :** l'application n'est pas encore signée par Apple. Au premier lancement,
> **clique droit sur l'application → Ouvrir**.

## 📸 Captures d'écran

<table>
  <tr>
    <td align="center"><img src="docs/screenshots/v4-final-home.png" alt="Accueil" width="440"><br><sub><b>Accueil</b> - configuration rapide</sub></td>
    <td align="center"><img src="docs/screenshots/v4-final-appearance.png" alt="Apparence" width="440"><br><sub><b>Apparence</b> - thèmes et effet de verre</sub></td>
  </tr>
  <tr>
    <td align="center"><img src="docs/screenshots/v4-final-category.png" alt="Page de catégorie" width="440"><br><sub><b>Catégories</b> - interrupteurs marche/arrêt simples</sub></td>
    <td align="center"><img src="docs/screenshots/v4-final-search.png" alt="Recherche" width="440"><br><sub><b>Recherche</b> - trouve n'importe quel réglage vite</sub></td>
  </tr>
</table>

## ✨ Qu'est-ce qu'elle peut faire ?

- 🔎 **Trouver les réglages vite** - tape `dark`, `wifi` ou `bluetooth` et obtiens
  des résultats tout de suite. Appuie sur `Ctrl+K` pour chercher de partout.
- ↩️ **Tout annuler** - chaque changement est enregistré avant d'être fait.
  Un clic remet tout exactement comme avant.
- ⭐ **Favoris** - mets une étoile sur les réglages que tu utilises le plus.
- 🎛️ **Préréglages** - des groupes de réglages déjà prêts (par exemple
  « Privacy Basic »). Tu vois ce qui va changer avant de l'appliquer.
- 🎨 **Joli look** - thèmes sombre, clair et noir, effet de verre avec
  contrôles de flou et de transparence.
- 🛡️ **Sûre par conception** - les réglages qui ont besoin des droits administrateur sont clairement
  marqués **ADMIN** et restent désactivés jusqu'à ce que l'aide administrateur sûre soit prête.
  Rien n'est changé en silence.
- ⌨️ **Ligne de commande aussi** - les mêmes réglages marchent dans un terminal :
  `search`, `get`, `set`, `presets`, `undo`, `history`.

## 🚀 Comment l'utiliser

1. Télécharge et ouvre l'application (voir [Download](#️-download) ci-dessus).
2. Cherche un réglage, ou choisis une catégorie à gauche.
3. Clique sur l'interrupteur pour l'activer ou le désactiver. C'est tout - ça s'applique tout de suite.
4. Tu as changé d'avis ? Ouvre **History** et clique sur **Undo**.

Certains réglages ont besoin d'un redémarrage ou d'une déconnexion pour s'appliquer complètement. L'application te le dit
quand ça arrive - elle ne redémarre jamais rien toute seule.

## 🔒 Est-ce que c'est sûr ?

Oui - la sécurité est l'idée principale de cette application :

1. Avant chaque changement, l'application enregistre l'ancienne valeur.
2. Après le changement, elle relit la valeur pour vérifier que ça a marché.
3. Si quelque chose échoue en cours de route, elle remet tout comme avant.
4. **Undo** restaure l'ancien état exact - même s'il n'y avait aucune valeur
   avant, l'annulation retire à nouveau la valeur au lieu de deviner.
5. Les réglages administrateur sont bloqués jusqu'à ce qu'une aide administrateur sûre et limitée existe.

## 📊 Combien de mémoire utilise-t-elle ?

Des chiffres réels mesurés sur Windows 10 (Gestionnaire des tâches), pas de calculs marketing :

| Version | Mémoire |
|---|---|
| v4.0.0 (actuelle) | **44.4 MB** |
| v2–v3 | 57.4 MB |
| v1.1.0 (ancienne version simple) | 1.9 MB |
| Application Paramètres de Windows (pour comparer) | environ 50–150 MB |

## 🛠️ Compiler depuis les sources

Il te faut [Rust](https://rustup.rs) installé. Ensuite :

```bash
git clone https://github.com/Anuj-j96/rusty-settings.git
cd rusty-settings
cargo build --release --bin rusty-settings-v4
```

L'application finie est dans `target/release/` (`rusty-settings-v4.exe` sur
Windows). Le même code se compile sur Windows, Linux et macOS - chaque système
reçoit automatiquement sa propre liste de réglages.

## 🤝 Contribuer

**Tout le monde peut contribuer.** Fais un fork du projet, fais ton changement, et ouvre
une pull request. Chaque pull request est vérifiée par les mainteneurs avant
d'être fusionnée - rien ne part sans vérification.

Premières contributions faciles : ajouter un nouveau réglage (c'est juste une petite
entrée de texte), tester sur Windows 11 / Linux / macOS, corriger des mots dans la documentation, ou
traduire ce README.

Merci de lire [CONTRIBUTING.md](CONTRIBUTING.md) avant ta première pull
request.

## 🙏 Crédits

Le design de la fenêtre de réglages est adapté de
[RustyFiles](https://github.com/gelenmedya/rustyfiles) par Özer Güzel,
utilisé sous la licence MIT - voir [ACKNOWLEDGMENTS.md](ACKNOWLEDGMENTS.md)
et [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md). Le moteur de réglages,
la liste de réglages et le système de sécurité sont originaux à ce
projet.

## 📄 Licence

MIT - libre d'utilisation, de copie et de modification. Voir [LICENSE](LICENSE).

<p align="center"><sub>Créé par un étudiant en diplôme qui en avait assez de fouiller dans les Paramètres. 🦀</sub></p>
