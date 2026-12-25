<p align="center">
  <img src="docs/assets/images/logo.svg" alt="ZapFast logo" width="88" height="88">
</p>

<h1 align="center">ZapFast</h1>

<p align="center"><strong>WhatsApp, native and fast.</strong><br>A custom Windows build of <a href="https://github.com/crmne/zapfast">ZapFast</a>, with a closer WhatsApp look and more to customise.</p>

<p align="center">
  <a href="https://github.com/maxcodl/zapfast/releases/latest"><strong>Download for Windows</strong></a> ·
  <a href="https://zapfast.rocks/getting-started/">Getting started</a> ·
  <a href="https://zapfast.rocks/using-zapfast/">User guide</a> ·
  <a href="CONTRIBUTING.md">Contribute</a>
</p>

<p align="center">
  <a href="Cargo.toml"><img src="https://img.shields.io/badge/Built_with-Rust-00a884" alt="Built with Rust"></a>
  <a href="https://github.com/maxcodl/zapfast/releases/latest"><img src="https://img.shields.io/badge/Windows-10_%C2%B7_11-24292f" alt="Windows 10 and 11"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-MIT-00a884" alt="MIT license"></a>
</p>

ZapFast is a WhatsApp client written in Rust with
[egui](https://www.egui.rs) and [fastframe](https://fastframe.dev), the
framework behind a family of native desktop apps. It links to your phone as a
companion device through
[whatsapp-rust](https://github.com/oxidezap/whatsapp-rust) and has no browser
engine. In our Linux test it opens in under a second and uses about 200 MB of
idle RAM, against 1.13 GB for WhatsApp Web.
[See the measurements](https://zapfast.rocks/benchmarks/).

The interface is available in English, Chinese (Simplified and Traditional),
Arabic, Czech, Dutch, French, German, Hebrew, Indonesian, Italian, Javanese,
Polish, Portuguese (Brazil and Portugal), Russian, Spanish, Sundanese, Turkish,
and Ukrainian.

<picture>
  <source media="(prefers-color-scheme: light)" srcset="docs/assets/images/custom/chat-light.png">
  <img src="docs/assets/images/custom/chat-dark.png" alt="A conversation with a document, voice messages with the sender's picture, a quoted reply, and a link preview">
</picture>

[What this build adds](#what-this-build-adds) · [Features](#your-chats-on-your-desktop) · [Install](#install) · [Link your phone](#link-your-phone) · [Help](#guides-and-help)

## What this build adds

| | |
|---|---|
| ![Photos and videos marked HD with their size](docs/assets/images/custom/hd.png) | ![A chat with its own purple colours](docs/assets/images/custom/chat-colours.png) |
| **HD photos and videos** are marked before you download them, with their real size. | **Colours for each chat,** with your own wallpaper colour, corner roundness and fonts. |
| ![The sticker picker with its packs](docs/assets/images/custom/stickers.png) | ![The icon packs to choose from](docs/assets/images/custom/icon-packs.png) |
| **Sticker search and packs:** find stickers by emoji, word or pack, and add whole packs. | **Icon packs:** thin, bold, rounded or filled icons, or your own SVG files. |

- **WhatsApp's look:** its bubble shape, voice messages, message box and chat list icons.
- **App icons:** ten to choose from, for the window, the taskbar and the tray.
- **Downloads by themselves,** with a switch in Settings and a choice for each chat.
- **All your media in one window,** with documents and links from every chat.
- **PDF and Office files** open inside the app.
- **Public posts in the chat:** see posts from X, Instagram, TikTok and others, if you turn it on.
- **Scheduled messages as reminders:** ZapFast tells you when it is time, and you press Send.
- **Deleted messages** can stay on your PC, marked the way you choose.
- **Smooth motion:** messages slide into place, and lists, buttons and pages move gently.

The pictures here show made-up sample chats.

### Themes

Five themes of its own come with it, Citron, Espresso, Evergreen, Sagebrush and
Verdigris, beside Catppuccin, Dracula, Nord, Rose Pine and more. Pick one in
**Settings > Appearance > Theme**.

### More colours for your themes

A theme file can set thirteen more colours than in the original ZapFast:

| Name | What it colours |
|---|---|
| `edge` | The thin line along the top of selected chats, the message box and bubbles |
| `heard` | The playing position and microphone of a voice message you have heard |
| `unheard` | The same, for a voice message you have not heard yet |
| `voice_bars` | The bars of a voice message |
| `reply` | The box around a quoted message |
| `unread` | The count of unread messages, and the `@` beside it |
| `preview_icon` | The small icons before a message in the chat list |
| `hd` | The HD mark on photos and videos |
| `hd_text` | The letters of the HD mark |
| `status` | What a status's picture or video lies on |
| `doodles` | The drawings behind a chat |
| `spotlight` | The light under the pointer on a chat |
| `close` | The window's Close button under the pointer, with the custom title bar |

All of them are optional: older themes keep working, and ZapFast picks a matching
colour for each one left out. Add them beside the others under `colors`:

```json
{
  "base": "dark",
  "colors": {
    "accent": "#4CC38A",
    "edge": "#307B4F",
    "heard": "#F0D27C",
    "unheard": "#4CC38A",
    "spotlight": "#4CC38A1F",
    "close": "#C24A3C"
  }
}
```

[Making a theme](docs/_reference/themes.md) lists every colour and where to put
the file.

## Your chats, on your desktop

| Feature | What you can do |
|---|---|
| **Messages** | Send formatted text, replies, edits, reactions, forwards, pictures, files, stickers, GIFs, polls, and voice messages. |
| **Media in the chat** | Play voice messages, videos, round video messages, GIFs, and animated stickers in place. |
| **Your history** | Keep your chats in an encrypted archive on this computer, fetch older messages from your phone as you scroll, and export locally saved chat history as text or a ZIP with downloaded attachments. |
| **Several numbers** | Link more than one WhatsApp number and switch between them in one window. |
| **Desktop controls** | Use keyboard shortcuts, select and copy text across messages, and stay linked in the tray with notifications. |
| **Themes** | Choose light, dark, system appearance, or custom colours. On Omarchy, follow your desktop theme. |
| **Privacy** | Hide locked chats behind a code, or the whole window behind an app lock. Nothing goes to a server of ours. |

## Install

Open the [latest release](https://github.com/maxcodl/zapfast/releases/latest)
and pick one:

- **`ZapFast-…-installer.exe`** installs ZapFast, or updates the copy you have.
  This is the one for almost everyone.
- **`ZapFast-…-portable.zip`** runs without installing. Unzip it and open
  `zapfast.exe`.

Quit ZapFast from its tray icon before you update. Your chats, settings and
linked phone stay as they are. Windows may warn about an unknown app, because
these builds are not signed: choose **More info**, then **Run anyway**.

### Linux

From version 1.2, on 64-bit Linux, run this in a terminal. Run it again to update:

```sh
curl -fsSL https://raw.githubusercontent.com/maxcodl/zapfast/main/install.sh | sh
```

It installs ZapFast for you alone, without `sudo`, on Debian 12, Ubuntu 24.04,
Fedora, Arch, openSUSE and others as new. On NixOS it has Nix build ZapFast,
which can take a long time the first time. Calls, the microphone, the tray icon
and notifications are not tried on a real Linux desktop yet.

For macOS, or the original apps for Windows and Linux, use the original project's
[Download page](https://zapfast.rocks/download/).

## Link your phone

1. Open ZapFast. It shows a QR code.
2. On your phone, open WhatsApp, then **Settings**, **Linked devices**,
   **Link a device**, and scan the code. Or click **Link with phone number**
   and enter the eight-character code on your phone.
3. Your recent chats arrive from the phone. Older messages follow as you
   scroll up.

The link survives restarts, and your phone does not need to stay online to
read what ZapFast has already stored. See
[Getting started](https://zapfast.rocks/getting-started/) for the full
walkthrough and [How it links](https://zapfast.rocks/how-it-links/) for the
details.

## Guides and help

The original project's guide lives at **[zapfast.rocks](https://zapfast.rocks/)**.
What this build adds is described in [this copy of the guide](docs/_guide/using-zapfast.md).

| You want to… | Read |
|---|---|
| Know what ZapFast does and does not do yet | [What is ZapFast?](https://zapfast.rocks/what-is-zapfast/) |
| Link your phone or build from source | [Getting started](https://zapfast.rocks/getting-started/) |
| Learn messages, stickers, polls, and shortcuts | [Using ZapFast](https://zapfast.rocks/using-zapfast/) |
| Find settings, stored files, encryption, the app lock, and updates | [Settings and files](https://zapfast.rocks/settings-and-files/) |
| Make your own theme | [Making a theme](https://zapfast.rocks/themes/) |
| Understand what stays on this computer | [How it links](https://zapfast.rocks/how-it-links/) |
| Understand account risk | [Account safety](https://zapfast.rocks/what-is-zapfast/#account-safety) |
| Report a bug or propose a feature | Read [Contributing](CONTRIBUTING.md), then use the [issue forms](https://github.com/crmne/zapfast/issues/new/choose). |

## Contributing

Read [CONTRIBUTING.md](CONTRIBUTING.md) before opening an issue or pull
request. To look at the interface without a WhatsApp account, run:

```sh
cargo run --features demo -- --demo
```

[AGENTS.md](AGENTS.md) describes the architecture, [DEMO.md](DEMO.md) the
demo pages, screenshots, and recorded tours, and
[PACKAGING.md](PACKAGING.md) releases and packages.

Native notifications use Fastframe on Linux, macOS and Windows. ZapFast keeps
its account/chat routing, privacy settings, notification limits and sound
previews. Clicks open the announced message; reading a chat withdraws its
tracked notifications. OS permissions and notification presentation still apply.


## More native apps

**Want Spotify just as fast and native?** [Spotifast](https://spotifast.rocks)
is ZapFast's sibling. Both are built on
[fastframe](https://fastframe.dev).

## Acknowledgements

ZapFast uses [whatsapp-rust](https://github.com/oxidezap/whatsapp-rust),
[egui](https://www.egui.rs), [fastframe](https://fastframe.dev), the
[Inter](https://rsms.me/inter/) and
[Nunito](https://github.com/googlefonts/nunito) typefaces and Noto Color Emoji (OFL), and
[Lucide](https://lucide.dev) icons (ISC), also used for the chat wallpaper
doodles. The optional icon packs are [Tabler](https://tabler.io/icons) and
[Phosphor](https://phosphoricons.com) and
[Fluent](https://github.com/microsoft/fluentui-system-icons) (MIT),
[Material Symbols](https://fonts.google.com/icons) (Apache 2.0) and
[Solar](https://www.figma.com/community/file/1166831539721848736) by 480 Design
(CC BY 4.0, recoloured); see
`assets/icons/packs/`. The notification sounds are [Pidgin](https://pidgin.im)'s, under the
GPL-2.0 (see `assets/sounds/`).

ZapFast is an unofficial client and is not affiliated with WhatsApp or Meta.
Using an unofficial client may be against WhatsApp's terms of service and
could get an account suspended. Use it at your own risk. WhatsApp is a
trademark of WhatsApp LLC.

Licensed under the [MIT License](LICENSE).

## Star history

<a href="https://www.star-history.com/?repos=crmne%2Fzapfast&amp;type=date">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/chart?repos=crmne/zapfast&amp;type=date&amp;theme=dark">
    <img alt="ZapFast GitHub stars over time" src="https://api.star-history.com/chart?repos=crmne/zapfast&amp;type=date">
  </picture>
</a>
