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

## What's new

- **Pick your app icon.** Ten new ones, from Emerald to Gold, in **Settings > Appearance > App icon**. It changes the window, the taskbar while ZapFast runs, and the tray. Shortcuts keep the original.
- **Five themes included:** Citron, Espresso, Evergreen, Sagebrush and Verdigris. Dracula, Nord, Catppuccin and the other built-in themes now use all the new colours too. Themes you changed or deleted stay that way.
- **Replies to a status look like it.** They say "Status", show the picture, and open the status on a click.
- **Stickers send at once.** They appear the moment you pick them, and sending the same one again needs no new upload for a day.
- **More stickers at hand.** Up to 300 recent ones. Set how many recent and favourite stickers the picker shows in **Settings > Appearance**.
- **The picker remembers.** It opens on Stickers, then on whichever tab you used last.
- **Edit your sticker packs.** Rename a pack with the pencil beside its name, and right-click a sticker to remove it.
- **More on a sticker.** Click a sticker in a chat to add it to a pack, edit it, make your own, or open its pack.
- **Real numbers on badges,** up to 999 instead of 99.
- **ZapFast for Linux.**
- **Public posts in the chat.** Turn on Settings > Chats > Show public posts, and links to X, Instagram, TikTok, Reddit, Bluesky, Pixiv and YouTube show the post's picture and text. Videos play on the original site. Off by default, because a helper site reads the post for you.

## Fixed

- **Some voice messages looked like music files.** They now show their wave and the sender's picture, as in WhatsApp. Real music files get a wave too.
- **Repeated stickers take space once.** ZapFast kept a copy for every message; the first start of this version frees the rest.
- **Sticker packs keep their emoji tags and author.** Add an older pack again to tag the stickers you already have.

## Changed

- **React and Reply** are the only buttons beside a message now. Forward is in the right-click menu.
- **A single heart** is big and red, as on the phone.
- **Automatic downloads** pause when WhatsApp's servers ask to slow down.

## Good to know

- **Linux is new.** It is built and tested automatically, but nobody has tried calls, the microphone, the tray icon or notifications on a real Linux desktop yet.
- For 64-bit Windows 10 and 11, and 64-bit Linux. This is an unofficial version of [ZapFast](https://github.com/crmne/zapfast), based on its 0.22.1, and is not made or supported by its authors or by WhatsApp.
- It does not update itself. New versions appear on the [releases page](https://github.com/maxcodl/zapfast/releases/latest).
