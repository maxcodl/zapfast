<!-- The release page of the next version. windows-build.yml puts its number in place of {VERSION}. Rewrite "What's new" for every version. -->
## What to download

| Download | Pick this if |
|---|---|
| **[ZapFast-{VERSION}-installer.exe](https://github.com/maxcodl/zapfast/releases/download/{VERSION}/ZapFast-{VERSION}-installer.exe)** | **You want ZapFast on your PC. This is the one for almost everyone,** also to update from an older version. |
| [ZapFast-{VERSION}-portable.zip](https://github.com/maxcodl/zapfast/releases/download/{VERSION}/ZapFast-{VERSION}-portable.zip) | You do not want to install anything. Unzip it and open `zapfast.exe`. |
| [ZapFast-{VERSION}-linux.tar.gz](https://github.com/maxcodl/zapfast/releases/download/{VERSION}/ZapFast-{VERSION}-linux.tar.gz) | You use Linux (64-bit). **New, please read the note below.** Easier: use the one-line installer below. |

GitHub adds the two "Source code" files by itself. You do not need them.

**To update:** quit ZapFast from its tray icon, then run the installer. Your chats, settings and linked phone stay as they are.

**On Linux,** paste this into a terminal, also to update. It works on NixOS too, where Nix builds ZapFast on your computer:

```sh
curl -fsSL https://raw.githubusercontent.com/maxcodl/zapfast/main/install.sh | sh
```

Windows may say it does not know this app, because it is not signed. Choose **More info**, then **Run anyway**.

## New

- **Popups in your theme's colours, on Windows.** A message's popup shows its text and its photo or sticker, with **Reply**, **Mark as read** and **Mute** (8 hours). You can reply without opening ZapFast.
- **Answer calls from the popup.** Voice and video calls show **Accept** and **Decline** until the call stops ringing.
- **Prefer Windows' own popups?** Turn off **Settings > Notifications > Use ZapFast's popups**. They have the same buttons.
- **Quiet in full screen.** While a video, game or presentation fills the screen, messages and calls go to the notification center without a popup or sound. **Stay quiet in full screen**, in the same place, turns this off.
- **Downloaded files are sorted.** Photos, videos, stickers, voice messages and documents each have a folder of their own. The first start moves the files you already have.
- **A cleaner icon** on notifications.

## Fixed

- **The page no longer jumps** while old messages load after opening ZapFast.
- **The sticker picker remembers emoji tags** between starts, so searching by emoji finds everything at once.

## From the original ZapFast

Everything in its [0.23.0-beta.1](https://github.com/crmne/zapfast/releases/tag/v0.23.0-beta.1), about 150 changes by its authors. The original calls it a beta: much of it has only been tried with sample data. The parts you are most likely to notice:

- **Languages:** Arabic, Hebrew, Czech and Ukrainian, with the whole window mirrored for right-to-left languages.
- **Photos:** the viewer loads the next and previous photos ahead, and a see-through picture stays see-through when you send it.
- **Reactions** show at once.
- **Tray icon** in colour, white or black.
- **Deleted stays deleted:** a message deleted for everyone no longer comes back when it is delivered again.
- **Shift+Insert** pastes pictures and files too.

## Since 1.2

- **Big cards for links,** with a button that opens the post. With **Settings > Chats > Show public posts** on, click the picture to play its video. Each site ZapFast asks sees which post you looked at and your internet address, never your chats. YouTube opens in your browser.
- **The sticker picker opens without the long wait.**
## Good to know

- **Linux is new.** It is built and tested automatically, but nobody has tried calls, the microphone, the tray icon or notifications on a real Linux desktop yet.
- For 64-bit Windows 10 and 11, and 64-bit Linux. This is an unofficial version of [ZapFast](https://github.com/crmne/zapfast), based on its 0.23.0-beta.1, and is not made or supported by its authors or by WhatsApp.
- It does not update itself. New versions appear on the [releases page](https://github.com/maxcodl/zapfast/releases/latest).
