<p align="center">
  <img src="assets/rusty-settings-logo-full.png" alt="Logotipo de Rusty Settings" width="240">
</p>

<h1 align="center">Rusty Settings</h1>

<p align="center">
  <strong>Todos los ajustes de tu computadora en una aplicación rápida, con opción de deshacer cada cambio.</strong>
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

> **Nota:** esta traducción puede estar desactualizada respecto a la versión en inglés.

<p align="center">
  <img alt="Rust" src="https://img.shields.io/badge/Rust-stable-orange?style=flat-square&logo=rust">
  <img alt="Platform" src="https://img.shields.io/badge/Windows%20%7C%20Linux%20%7C%20macOS-0078D4?style=flat-square">
  <img alt="Version" src="https://img.shields.io/badge/version-v4.0.0-E8683A?style=flat-square">
  <img alt="License" src="https://img.shields.io/badge/license-MIT-green?style=flat-square">
  <img alt="PRs welcome" src="https://img.shields.io/badge/PRs-welcome-brightgreen?style=flat-square">
</p>

<p align="center">
  <img src="docs/screenshots/v4-final-home.png" alt="Página de inicio de Rusty Settings" width="900">
</p>

---

## ¿Qué es esto?

Rusty Settings es una aplicación pequeña, gratuita y de código abierto que reúne cientos de
ajustes de la computadora en un solo lugar. Puedes buscar un ajuste, cambiarlo
con un clic y **deshacerlo en cualquier momento** si no te gusta el resultado.

No reemplaza la aplicación de Ajustes de tu sistema. Cambia los mismos ajustes reales
que usa tu sistema, y para todo lo demás abre la página correcta
del sistema por ti.

| Sistema | Ajustes incluidos | Estado |
|---|---|---|
| **Windows 10 / 11** | 265 ajustes | ✅ Listo |
| **Linux (GNOME)** | 60 ajustes | 🧪 Beta |
| **macOS** | 45 ajustes | 🧪 Beta |

## ⬇️ Descargar

**[⬇️ Descargar la última versión](https://github.com/Anuj-j96/rusty-settings/releases/latest)**

Elige el archivo para tu computadora:

| Tu computadora | Archivo para descargar |
|---|---|
| Windows | `RustySettings-Setup.exe` (instalador), o `RustySettings-Windows-Portable.zip` si no quieres instalar |
| Linux | `RustySettings-Linux-x86_64.AppImage`, o `RustySettings-Linux.tar.gz` |
| macOS | `RustySettings-macOS.zip` (Apple Silicon) |

> **Nota para Windows:** el instalador aún no está firmado, así que Windows puede
> mostrar una advertencia de "editor desconocido". Haz clic en **Más información → Ejecutar de todas formas**.
>
> **Nota para macOS:** la aplicación aún no está firmada por Apple. La primera vez que la abras,
> **haz clic derecho en la aplicación → Abrir**.

## 📸 Capturas de pantalla

<table>
  <tr>
    <td align="center"><img src="docs/screenshots/v4-final-home.png" alt="Inicio" width="440"><br><sub><b>Inicio</b> - configuración rápida</sub></td>
    <td align="center"><img src="docs/screenshots/v4-final-appearance.png" alt="Apariencia" width="440"><br><sub><b>Apariencia</b> - temas y efecto de cristal</sub></td>
  </tr>
  <tr>
    <td align="center"><img src="docs/screenshots/v4-final-category.png" alt="Página de categoría" width="440"><br><sub><b>Categorías</b> - interruptores simples de encendido/apagado</sub></td>
    <td align="center"><img src="docs/screenshots/v4-final-search.png" alt="Buscar" width="440"><br><sub><b>Buscar</b> - encuentra cualquier ajuste rápido</sub></td>
  </tr>
</table>

## ✨ ¿Qué puede hacer?

- 🔎 **Encuentra ajustes rápido** - escribe `dark`, `wifi` o `bluetooth` y obtén
  resultados al instante. Pulsa `Ctrl+K` para buscar desde cualquier lugar.
- ↩️ **Deshaz todo** - cada cambio se guarda antes de hacerse.
  Un clic deja todo exactamente como estaba.
- ⭐ **Favoritos** - marca con una estrella los ajustes que más usas.
- 🎛️ **Ajustes predefinidos** - grupos de ajustes ya listos (por ejemplo,
  "Privacy Basic"). Ves qué va a cambiar antes de aplicarlo.
- 🎨 **Buen aspecto** - temas oscuro, claro y negro, efecto de cristal con
  controles de desenfoque y transparencia.
- 🛡️ **Seguro por diseño** - los ajustes que necesitan permisos de administrador están claramente
  marcados como **ADMIN** y permanecen desactivados hasta que el ayudante seguro de administrador esté listo.
  Nada se cambia en silencio.
- ⌨️ **También por línea de comandos** - los mismos ajustes funcionan en una terminal:
  `search`, `get`, `set`, `presets`, `undo`, `history`.

## 🚀 Cómo usarlo

1. Descarga y abre la aplicación (mira [Download](#️-download) arriba).
2. Busca un ajuste, o elige una categoría a la izquierda.
3. Haz clic en el interruptor para activarlo o desactivarlo. Eso es todo: se aplica enseguida.
4. ¿Cambiaste de opinión? Abre **History** y haz clic en **Undo**.

Algunos ajustes necesitan reiniciar o cerrar sesión para aplicarse por completo. La aplicación te avisa
cuando eso pasa: nunca reinicia nada por sí sola.

## 🔒 ¿Es seguro?

Sí: la seguridad es la idea principal de esta aplicación:

1. Antes de cualquier cambio, la aplicación guarda el valor anterior.
2. Después de cambiarlo, lee el valor de nuevo para comprobar que funcionó.
3. Si algo falla a mitad de camino, deja todo como estaba.
4. **Undo** restaura el estado anterior exacto: incluso si antes no había ningún valor,
   deshacer elimina el valor de nuevo en lugar de adivinar.
5. Los ajustes de administrador están bloqueados hasta que exista un ayudante de administrador seguro y limitado.

## 📊 ¿Cuánta memoria usa?

Números reales medidos en Windows 10 (Administrador de tareas), sin trucos de marketing:

| Versión | Memoria |
|---|---|
| v4.0.0 (actual) | **44.4 MB** |
| v2–v3 | 57.4 MB |
| v1.1.0 (versión simple antigua) | 1.9 MB |
| Aplicación de Ajustes de Windows (para comparar) | unos 50–150 MB |

## 🛠️ Compilar desde el código fuente

Necesitas tener [Rust](https://rustup.rs) instalado. Después:

```bash
git clone https://github.com/Anuj-j96/rusty-settings.git
cd rusty-settings
cargo build --release --bin rusty-settings-v4
```

La aplicación terminada está en `target/release/` (`rusty-settings-v4.exe` en
Windows). El mismo código se compila en Windows, Linux y macOS: cada sistema
recibe automáticamente su propia lista de ajustes.

## 🤝 Contribuir

**Cualquiera puede contribuir.** Haz un fork del proyecto, haz tu cambio y abre
un pull request. Cada pull request es revisado por los mantenedores antes de
fusionarse: nada se publica sin revisar.

Primeras contribuciones fáciles: añadir un ajuste nuevo (es solo una pequeña entrada de texto),
probar en Windows 11 / Linux / macOS, corregir palabras en la documentación, o
traducir este README.

Por favor lee [CONTRIBUTING.md](CONTRIBUTING.md) antes de tu primer pull
request.

## 🙏 Créditos

El diseño de la ventana de ajustes está adaptado de
[RustyFiles](https://github.com/gelenmedya/rustyfiles), de Özer Güzel,
usado bajo la Licencia MIT: mira [ACKNOWLEDGMENTS.md](ACKNOWLEDGMENTS.md)
y [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md). El motor de ajustes,
la lista de ajustes y el sistema de seguridad son originales de este
proyecto.

## 📄 Licencia

MIT: libre para usar, copiar y cambiar. Mira [LICENSE](LICENSE).

<p align="center"><sub>Hecho por un estudiante de diploma que se cansó de buscar entre los Ajustes. 🦀</sub></p>
