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

This version brings in ZapFast 0.23.0 and the fixes made after it, about 100 changes, and keeps the look of this one.

## New

- **Change the caption** of a photo, video or document you already sent, for as long as WhatsApp allows edits.
- **Send a video as view once,** as you could a photo.
- **See the picture you are replying to** above the text box: a photo, GIF or sticker. A quoted sticker shows its picture too.
- **Clearer cards** for files, contacts, places, polls, group invites and sticker packs, with buttons across the whole card. An album has a **Download all** button.
- **Pin, order and fold communities.**
- **Delete a contact** from its info panel.
- **Drag files onto a chat in the list** to open it and drop them there.
- **Bold and italic with Ctrl+B and Ctrl+I.**
- **Search inside a chat** goes past the newest 80 matches.
- **Check for updates** with a button in Settings. Updates now come from this version's page, not the original's.
- **The computer stays awake during a call.**

## Fixed

- **Favorite stickers that never arrived.** Some favorites from your phone failed to download every time ZapFast connected.
- **Animated stickers that said "Download failed",** such as WhatsApp's turtle. If one still shows it, click it once. The message no longer runs over the time.
- **Videos you send open on phones** that refused them before.
- **A deleted chat stays deleted,** and clearing a chat keeps its starred messages.
- **Muted and archived groups** notify you when somebody mentions you or replies to you.
- **Calls** keep the other person's voice at an even volume.

Coming from an older version? [Version 1.3](https://github.com/maxcodl/zapfast/releases/tag/1.3) brought notification popups with replies and calls, sorted downloads, and about 150 changes from the original ZapFast.

## Good to know

- **Linux is new.** It is built and tested automatically, but nobody has tried calls, the microphone, the tray icon or notifications on a real Linux desktop yet.
- For 64-bit Windows 10 and 11, and 64-bit Linux. This is an unofficial version of [ZapFast](https://github.com/crmne/zapfast), based on its 0.23.0, and is not made or supported by its authors or by WhatsApp.
- It tells you when there is a new version, but does not install it. New versions appear on the [releases page](https://github.com/maxcodl/zapfast/releases/latest).
