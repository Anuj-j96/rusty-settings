<p align="center">
  <img src="assets/rusty-settings-logo-full.png" alt="Rusty Settings logo" width="240">
</p>

<h1 align="center">Rusty Settings</h1>

<p align="center">
  <strong>Todas as configurações do seu computador em um app rápido - com desfazer para cada mudança.</strong>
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

> **Nota:** esta tradução pode ficar atrás da versão em inglês.

<p align="center">
  <img alt="Rust" src="https://img.shields.io/badge/Rust-stable-orange?style=flat-square&logo=rust">
  <img alt="Platform" src="https://img.shields.io/badge/Windows%20%7C%20Linux%20%7C%20macOS-0078D4?style=flat-square">
  <img alt="Version" src="https://img.shields.io/badge/version-v4.0.0-E8683A?style=flat-square">
  <img alt="License" src="https://img.shields.io/badge/license-MIT-green?style=flat-square">
  <img alt="PRs welcome" src="https://img.shields.io/badge/PRs-welcome-brightgreen?style=flat-square">
</p>

<p align="center">
  <img src="docs/screenshots/v4-final-home.png" alt="Página inicial do Rusty Settings" width="900">
</p>

---

## O que é isso?

O Rusty Settings é um app pequeno, gratuito e de código aberto que
coloca centenas de configurações do computador em um só lugar. Você
pode pesquisar uma configuração, mudar com um clique e **desfazer a
qualquer momento** se não gostar do resultado.

Ele não substitui o app Configurações do seu sistema. Ele muda as
mesmas configurações reais que o seu sistema usa e, para qualquer
outra coisa, abre a página certa do sistema para você.

| Sistema | Configurações incluídas | Status |
|---|---|---|
| **Windows 10 / 11** | 265 configurações | ✅ Pronto |
| **Linux (GNOME)** | 60 configurações | 🧪 Beta |
| **macOS** | 45 configurações | 🧪 Beta |

## ⬇️ Baixar

**[⬇️ Baixar a versão mais recente](https://github.com/Anuj-j96/rusty-settings/releases/latest)**

Escolha o arquivo para o seu computador:

| Seu computador | Arquivo para baixar |
|---|---|
| Windows | `RustySettings-Setup.exe` (instalador) - ou `RustySettings-Windows-Portable.zip` se você não quiser instalar |
| Linux | `RustySettings-Linux-x86_64.AppImage` - ou `RustySettings-Linux.tar.gz` |
| macOS | `RustySettings-macOS.zip` (Apple Silicon) |

> **Nota sobre o Windows:** o instalador ainda não é assinado com
> código, então o Windows pode mostrar um aviso de "editor
> desconhecido". Clique em **Mais informações → Executar assim mesmo**.
>
> **Nota sobre o macOS:** o app ainda não é assinado pela Apple. Na
> primeira abertura, **clique com o botão direito no app → Abrir**.

## 📸 Capturas de tela

<table>
  <tr>
    <td align="center"><img src="docs/screenshots/v4-final-home.png" alt="Início" width="440"><br><sub><b>Início</b> - configuração rápida</sub></td>
    <td align="center"><img src="docs/screenshots/v4-final-appearance.png" alt="Aparência" width="440"><br><sub><b>Aparência</b> - temas e efeito de vidro</sub></td>
  </tr>
  <tr>
    <td align="center"><img src="docs/screenshots/v4-final-category.png" alt="Página de categoria" width="440"><br><sub><b>Categorias</b> - interruptores simples de ligar/desligar</sub></td>
    <td align="center"><img src="docs/screenshots/v4-final-search.png" alt="Pesquisa" width="440"><br><sub><b>Pesquisa</b> - encontre qualquer configuração rápido</sub></td>
  </tr>
</table>

## ✨ O que ele pode fazer?

- 🔎 **Encontrar configurações rápido** - digite `dark`, `wifi` ou
  `bluetooth` e receba resultados na hora. Pressione `Ctrl+K` para
  pesquisar de qualquer lugar.
- ↩️ **Desfazer tudo** - cada mudança é salva antes de acontecer. Um
  clique coloca tudo de volta exatamente como estava.
- ⭐ **Favoritos** - marque com estrela as configurações que você mais usa.
- 🎛️ **Predefinições** - grupos prontos de configurações (por exemplo,
  "Privacy Basic"). Você vê o que vai mudar antes de aplicar.
- 🎨 **Visual bonito** - temas escuro, claro e preto, efeito de vidro
  com controles de desfoque e transparência.
- 🛡️ **Seguro por design** - configurações que precisam de direitos de
  administrador são marcadas claramente como **ADMIN** e ficam
  desligadas até o ajudante de administrador seguro ficar pronto. Nada
  é mudado em silêncio.
- ⌨️ **Linha de comando também** - as mesmas configurações funcionam em
  um terminal: `search`, `get`, `set`, `presets`, `undo`, `history`.

## 🚀 Como usar

1. Baixe e abra o app (veja [Download](#️-download) acima).
2. Pesquise uma configuração ou escolha uma categoria à esquerda.
3. Clique no interruptor para ligar ou desligar. Só isso - aplica na hora.
4. Mudou de ideia? Abra o **Histórico** e clique em **Desfazer**.

Algumas configurações precisam de reinício ou de sair da conta para
aplicar por completo. O app avisa quando isso acontece - ele nunca
reinicia nada sozinho.

## 🔒 É seguro?

Sim - segurança é a ideia principal deste app:

1. Antes de qualquer mudança, o app salva o valor antigo.
2. Depois de mudar, ele lê o valor de volta para verificar se funcionou.
3. Se algo falhar no meio do caminho, ele coloca tudo de volta.
4. **Desfazer** restaura o estado antigo exato - mesmo se não havia
   valor antes, desfazer remove o valor de novo em vez de adivinhar.
5. Configurações de administrador são bloqueadas até existir um
   ajudante de administrador seguro e limitado.

## 📊 Quanta memória ele usa?

Números reais medidos no Windows 10 (Gerenciador de Tarefas), sem conta
de marketing:

| Versão | Memória |
|---|---|
| v4.0.0 (atual) | **44.4 MB** |
| v2–v3 | 57.4 MB |
| v1.1.0 (versão antiga simples) | 1.9 MB |
| App Configurações do Windows (para comparar) | cerca de 50–150 MB |

## 🛠️ Compilar do código-fonte

Você precisa do [Rust](https://rustup.rs) instalado. Depois:

```bash
git clone https://github.com/Anuj-j96/rusty-settings.git
cd rusty-settings
cargo build --release --bin rusty-settings-v4
```

O app pronto fica em `target/release/` (`rusty-settings-v4.exe` no
Windows). O mesmo código compila no Windows, Linux e macOS - cada
sistema recebe automaticamente sua própria lista de configurações.

## 🤝 Contribuir

**Qualquer pessoa pode contribuir.** Faça um fork do projeto, faça sua
mudança e abra um pull request. Cada pull request é verificado pelos
mantenedores antes de ser mesclado - nada é lançado sem verificação.

Primeiras contribuições fáceis: adicionar uma nova configuração (é só
um pequeno texto), testar no Windows 11 / Linux / macOS, corrigir
palavras nos documentos ou traduzir este README.

Leia [CONTRIBUTING.md](CONTRIBUTING.md) antes do seu primeiro pull
request.

## 🙏 Créditos

O design da janela de configurações é adaptado do
[RustyFiles](https://github.com/gelenmedya/rustyfiles) de Özer Güzel,
usado sob a Licença MIT - veja [ACKNOWLEDGMENTS.md](ACKNOWLEDGMENTS.md)
e [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md). O motor de
configurações, a lista de configurações e o sistema de segurança são
originais deste projeto.

## 📄 Licença

MIT - livre para usar, copiar e mudar. Veja [LICENSE](LICENSE).

<p align="center"><sub>Feito por um estudante de diploma que cansou de procurar nas Configurações. 🦀</sub></p>
