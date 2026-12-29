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

## Fixed

- **Clicking a reply takes you to its message** right away when that message is already loaded. Before, the click did nothing while ZapFast was waiting for your phone to send older messages, up to 30 seconds after you scrolled to the top of a chat. You also stay on that message when the older ones arrive.

Coming from an older version? [Version 1.4.0](https://github.com/maxcodl/zapfast/releases/tag/1.4.0) brought about 100 changes from ZapFast 0.23.0 and fixed favorite stickers that never arrived. [Version 1.3](https://github.com/maxcodl/zapfast/releases/tag/1.3) brought notification popups with replies and calls, sorted downloads, and about 150 changes from the original ZapFast.

## Good to know

- **Linux is new.** It is built and tested automatically, but nobody has tried calls, the microphone, the tray icon or notifications on a real Linux desktop yet.
- For 64-bit Windows 10 and 11, and 64-bit Linux. This is an unofficial version of [ZapFast](https://github.com/crmne/zapfast), based on its 0.23.0, and is not made or supported by its authors or by WhatsApp.
- It tells you when there is a new version, but does not install it. New versions appear on the [releases page](https://github.com/maxcodl/zapfast/releases/latest).
