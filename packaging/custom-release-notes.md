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

- **A number on the Chats button.** It shows how many chats are unread, as Archived already did. Muted and archived chats are not counted.

## Fixed

- **Ticks stay grey when your read receipts are off.** When someone opened a View once photo or played a voice message, everything you had sent before it turned blue. Messages that already turned blue are grey again, in chat search too.
- **Older voice messages are no longer marked as listened to** when someone opens or plays a newer message.
- **Sharp photos in replies.** A reply to a photo shows the real photo once it is on your PC, not the small blurry one.

- **Typing boxes in pop-ups can be seen.** In some themes the boxes for polls, locations, dates, codes and names had the same colour as the window around them.
- **Alignment.** The file name sits in the middle of a document card, the time on calls you made reaches the edge, and vote counts line up.

## From ZapFast 0.22.2

The original's latest fixes, by its authors. The parts you are most likely to notice:

- **Calls:** the other person's voice no longer crackles, a group call you started on your phone no longer rings here, and you can call someone you have not messaged yet.
- **Speed:** search, New chat and forwarding stay quick with many contacts.
- **Links:** YouTube links show a preview.
- **Stickers:** one you send again moves to the top of Recent, and downloads wait when WhatsApp asks for a pause.
- **Privacy:** forwarding a sticker with sound no longer sends along the message it replied to, and one message can no longer overwrite another's file.
- **Windows:** links open in more browsers, and characters typed with Ctrl+Alt appear.

The full list is in the [original's release notes](https://github.com/crmne/zapfast/releases/tag/v0.22.2).

## Since 1.2

- **Big cards for links,** with a button that opens the post. With **Settings > Chats > Show public posts** on, click the picture to play its video. Each site ZapFast asks sees which post you looked at and your internet address, never your chats. YouTube opens in your browser.
- **The sticker picker opens without the long wait.** Emoji tags follow in the background, so searching by emoji can miss some for the first minute.

## Good to know

- **Linux is new.** It is built and tested automatically, but nobody has tried calls, the microphone, the tray icon or notifications on a real Linux desktop yet.
- For 64-bit Windows 10 and 11, and 64-bit Linux. This is an unofficial version of [ZapFast](https://github.com/crmne/zapfast), based on its 0.22.2, and is not made or supported by its authors or by WhatsApp.
- It does not update itself. New versions appear on the [releases page](https://github.com/maxcodl/zapfast/releases/latest).
