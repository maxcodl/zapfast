---
title: Making a theme
description: Write a JSON palette to colour ZapFast your way.
nav_order: 5
---

## Where themes live

A theme is a small JSON file in the `themes` folder beside `settings.json`:

| Platform | Themes folder |
| --- | --- |
| Linux | `~/.config/zapfast/themes/` |
| macOS | `~/Library/Application Support/me.paolino.zapfast/themes/` |
| Windows | `%APPDATA%\paolino\zapfast\config\themes\` |

The quickest way there is **Settings → Appearance → Open themes folder**,
which creates the folder if needed. Each file shows up in the Theme picker
under its name: `gruvbox.json` becomes **Gruvbox**. With several numbers
linked, each keeps its own theme, so a different one for each tells them apart
at a glance.

The built-in palettes (Citron, Espresso, Evergreen, Sagebrush, Verdigris,
Catppuccin, Nord, Rose Pine, and the others in the picker) are there too, as ordinary files written the first time ZapFast
starts: read them, change them, or start from one. They are yours after that:
ZapFast never rewrites one you changed, and one you delete stays deleted. Only a
Catppuccin, Nord or other shared palette still exactly as it was first written is
replaced once, by the same colours plus those ZapFast added since.

## A first theme

Save this as `themes/gruvbox.json`:

```json
{
  "base": "dark",
  "colors": {
    "window": "#282828",
    "panel": "#1d2021",
    "surface": "#32302f",
    "text": "#ebdbb2",
    "accent": "#b8bb26"
  }
}
```

`base` is `dark` (the default) or `light`. Every colour you leave out comes
from that base, so a theme can be as short as one accent colour. Colours are
`#RRGGBB`, or `#RRGGBBAA` with transparency.

## Colours

| Name | What it colours |
| --- | --- |
| `window` | The window's background |
| `panel` | The chat list and Settings |
| `surface` | Fields, cards, and menus |
| `surface_hover` | A surface under the pointer |
| `surface_active` | The selected chat |
| `outline` | Borders and dividers |
| `text` | Main text |
| `secondary` | Less important text, such as previews and times |
| `dim` | Hints and placeholders |
| `accent` | Buttons, selection, and highlights |
| `accent_hover` | An accent control under the pointer |
| `on_accent` | Text and icons on the accent colour |
| `danger` | Destructive actions and errors |
| `warning` | Warnings |
| `overlay` | Dialogs and floating cards |
| `shadow` | Shadows |
| `chat` | The conversation background, and the **Theme** wallpaper |
| `bubble_in` | Messages from others |
| `bubble_out` | Your messages |
| `link` | Links in messages |
| `read` | The ticks of read messages |
| `focus` | The outline around the control or field reached with the keyboard |
| `edge` | The thin line along the top of selected chats, the message box and bubbles |
| `heard` | The playing position and microphone of a voice message that was heard |
| `spotlight` | The light under the pointer on a chat; give it transparency, as in `#FFFFFF12` |
| `close` | The Close button under the pointer, with the custom title bar on Windows |
| `unheard` | The playing position and microphone of a voice message not heard yet |
| `voice_bars` | The bars of a voice message, before they are played |
| `hd` | The HD mark on photos and videos; may be see-through, as in `#0000008C` |
| `hd_text` | The letters of the HD mark |
| `reply` | The box around a quoted message; may be see-through |
| `unread` | The count of unread messages, and the `@` beside it |
| `preview_icon` | The small icons before a message in the chat list, such as a photo's |
| `status` | What a status's picture or video lies on |
| `doodles` | The drawings behind a chat; keep them faint, as in `#FFFFFF10` |

When a theme sets some colours but not the chat ones, ZapFast works them out:
`chat` follows `window`, `bubble_in` follows `surface`, `bubble_out` is
`surface` tinted with `accent`, `link`, `read` and `focus` follow `accent`, and
`overlay` follows `panel`. That is why Spotifast palettes work as they are.
Leave out the last thirteen and `heard` follows `read`, `close` follows `danger`,
`spotlight` is a trace of `text`, and `edge` is a little lighter than the
surface it runs along. `unheard` and `unread` follow `accent` (`unheard` is
`text` on your own messages), `voice_bars` is a faint `secondary`, `reply` a
faint `window`, `preview_icon` follows the preview's text, `doodles` is
worked out from the background, `status` follows `chat`, and the HD mark is
white on dark.
**Edge lines** in Settings turns `edge` off in any theme.

## Trying it out

On Linux, ZapFast notices a new or changed file by itself. On macOS and
Windows, run `zapfast reload-themes` after saving; it refreshes the list and
the selected theme without restarting, and never opens a stopped app.

A file with a mistake is skipped, and its reason is in the log. ZapFast keeps
the last palette that worked, so a broken or deleted file never resets your
appearance.

On Omarchy, **Follow system** already uses your current Omarchy colours, and
ZapFast follows each theme change as it happens.

On other Linux desktops, **Follow system** picks up changes to the light or
dark appearance and accent colour through the desktop settings portal.
ZapFast adjusts the shade if needed to keep labels readable against the panel.
If the desktop provides no accent or you clear it, ZapFast uses its usual
green. Light, Dark, Messages and custom themes keep their own colours.
