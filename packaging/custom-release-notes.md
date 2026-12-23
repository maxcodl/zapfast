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

- **Big cards for links.** A link to Instagram, TikTok, X, YouTube, Reddit, Bluesky or Pixiv that came with a large picture shows it in its own shape: tall for reels, wide for landscape videos.
- **Play the video in the chat.** With **Settings > Chats > Show public posts** on, click the picture to play it. YouTube still opens in your browser, because it does not give its videos to other apps.
- **Fallback sources.** If one site cannot show a post, ZapFast tries the next one by itself. You can edit the list in the settings. Each site it asks sees which post you looked at and your internet address, never your chats.

## Fixed

- **The sticker picker opens without the long wait.** With many packs it could sit on "Loading your stickers…" for a long time after each start. The stickers now show first, and their emoji tags follow in the background, so searching by emoji can miss some for the first minute.
- **Instagram posts and reels show their picture again** with **Show public posts** on. The site that read them had stopped working.
- **Installing on NixOS.** Version 1.2 stopped with a time zone error in its own tests. This version gives them the time zone list they need.

## Calls

- The log now notes how loud the sound sent to the other person is, to find out why they sometimes cannot hear you. It never holds the sound itself.

## Good to know

- **Linux is new.** It is built and tested automatically, but nobody has tried calls, the microphone, the tray icon or notifications on a real Linux desktop yet.
- For 64-bit Windows 10 and 11, and 64-bit Linux. This is an unofficial version of [ZapFast](https://github.com/crmne/zapfast), based on its 0.22.1, and is not made or supported by its authors or by WhatsApp.
- It does not update itself. New versions appear on the [releases page](https://github.com/maxcodl/zapfast/releases/latest).
