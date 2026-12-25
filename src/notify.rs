//! Desktop notifications when the app is hidden, unfocused, or on another chat.
//!
//! Delivery uses the platform notification service. Each notification runs on
//! its own thread because delivery and click handling can block. A click hands
//! back the chat and the message it announced, with the activation token the
//! notification server sent for the window raised in answer.

use crate::settings::NotificationSound;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

pub use fastframe_dock::Badge;
#[cfg(target_os = "windows")]
pub use fastframe_dock::Taskbar;

/// The localized accessible text for the Windows unread overlay.
#[cfg(any(target_os = "windows", test))]
pub fn badge_description(count: u32, locale: crate::i18n::Locale) -> String {
    crate::i18n::ngettext(locale, "{} unread message", "{} unread messages", count)
        .replace("{}", &count.to_string())
}

/// Chat and message a clicked notification opens. The message id travels with
/// the click, so the reader lands on what was announced instead of on the end
/// of the chat. An incoming call has no message: its click only brings the
/// window up, where the call is waiting.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NotificationTarget {
    pub account: crate::model::AccountId,
    pub chat: String,
    pub message: Option<String>,
}

/// The xdg-activation token a notification server sends with a click (GNOME
/// and KDE do), for the window raised in answer. GNOME shows ZapFast as
/// starting until a window is activated with it (#1072). Each is single use.
/// It is never logged: `Debug` leaves it out.
#[derive(Clone, PartialEq, Eq)]
pub struct ActivationToken(String);

impl ActivationToken {
    pub fn new(token: String) -> Self {
        Self(token)
    }
}

impl std::fmt::Debug for ActivationToken {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("ActivationToken(..)")
    }
}

/// A clicked notification: what it opens, and the token for the window that
/// comes up for it, when the server sent one.
#[derive(Debug, PartialEq, Eq)]
pub struct Click {
    pub target: NotificationTarget,
    pub activation: Option<ActivationToken>,
    /// What was done on the notification itself, beyond opening it.
    pub answer: Option<Answer>,
}

/// What a person did on a notification without opening ZapFast.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Answer {
    Call(CallAnswer),
    /// A message written in the popup, for the chat it announced.
    Reply(String),
    /// Mark the chat as read.
    Read,
    /// Mute the chat for a while.
    Mute,
}

/// A message's own picture, handed to its popup once the file has come.
pub type Preview = Arc<Mutex<Option<PathBuf>>>;

/// What a message's notification offers without opening ZapFast.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Offers {
    #[default]
    Nothing,
    /// Mark as read and Mute.
    Mark,
    /// Those, and Reply where ZapFast draws the popup.
    Reply,
}

/// What a message's notification has beyond its text.
#[derive(Clone, Default)]
pub struct Extras {
    pub offers: Offers,
    pub preview: Preview,
    /// Whether the message has a picture still to come.
    pub picture_due: bool,
}

impl Offers {
    #[cfg(windows)]
    fn buttons(self, locale: crate::i18n::Locale) -> crate::popup::Buttons {
        let text = |text| crate::i18n::gettext(locale, text).into_owned();
        if self == Self::Nothing {
            return crate::popup::Buttons::None;
        }
        crate::popup::Buttons::Message {
            reply: (self == Self::Reply).then(|| (text("Reply"), text("Send"))),
            read: text("Mark as read"),
            mute: text("Mute"),
        }
    }
}

/// What a press on a message's notification asked for: `None` opens it.
fn message_answer(button: &str, typed: String) -> Option<Answer> {
    match button {
        "read" => Some(Answer::Read),
        "mute" => Some(Answer::Mute),
        "reply" if !typed.is_empty() => Some(Answer::Reply(typed)),
        _ => None,
    }
}

/// Accept or Decline on a ringing call's notification, naming the call it
/// rang for, so a late press never answers a newer one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CallAnswer {
    pub generation: u64,
    pub accept: bool,
}

/// What a ringing call's notification says.
pub struct Ringing {
    pub locale: crate::i18n::Locale,
    pub title: String,
    pub body: String,
    pub picture: Option<PathBuf>,
    /// The call Accept and Decline answer; behind the app lock there are none.
    pub answers: Option<u64>,
}

impl Click {
    fn new(target: NotificationTarget, activation_token: Option<String>) -> Self {
        Self {
            target,
            activation: activation_token
                .filter(|token| !token.is_empty())
                .map(ActivationToken),
            answer: None,
        }
    }
}

impl From<NotificationTarget> for Click {
    fn from(target: NotificationTarget) -> Self {
        Self::new(target, None)
    }
}

/// Hands `token` to the next window eframe creates, which activates itself
/// with it on Linux (Wayland and X11), ending the desktop's busy cursor.
///
/// eframe offers no option for it: the apps' egui fork reads
/// `XDG_ACTIVATION_TOKEN` (and `DESKTOP_STARTUP_ID`) as it creates each window,
/// passes it to winit's `with_activation_token`, and clears both. So the token
/// goes through that variable, set just before the window is made.
#[cfg(target_os = "linux")]
pub fn hand_to_next_window(token: ActivationToken) {
    // SAFETY: not provably sound. Writing the environment races with any
    // other thread reading it at the same moment, and ZapFast's runtimes,
    // audio and notification threads keep running while a window is made
    // (none of ZapFast's own code reads or writes the environment there).
    // This is called on the UI thread right before `eframe::run_native`, and
    // eframe itself removes this variable a moment later on the same thread
    // with the same threads running (egui-winit's call to winit's
    // `reset_activation_token_env`), so it adds a write of the kind eframe
    // already makes for every window, not a new hazard. Making it sound needs
    // a window option for the token in the egui fork.
    unsafe { std::env::set_var("XDG_ACTIVATION_TOKEN", token.0) };
}

/// The key a call's notification waits under, apart from the chat's message
/// notifications: answering a call takes back its own notification and leaves
/// a message that arrived meanwhile on the desktop.
fn call_key(chat: &str) -> String {
    format!("call:{chat}")
}

/// Notifications that may still wait for a click. Each one waiting holds a
/// thread, a runtime, and a D-Bus connection, about five file descriptors,
/// and the desktop may never say it closed: KDE Plasma files notifications
/// that arrive during Do Not Disturb (on by default while sharing the screen)
/// straight into its history without a signal. Without a limit they piled up
/// until the process ran out of descriptors and aborted.
const WAITING_LIMIT: usize = 32;

/// How long a chat stays quiet after a notification when its notifications
/// are limited. Opening the chat ends the wait early.
const THROTTLE_WINDOW: Duration = Duration::from_secs(10 * 60);

/// How long any chat stays quiet after a notification, so several messages in
/// quick succession make one sound and one banner, not one each. Opening the
/// chat ends the wait early.
pub(crate) const BURST_WINDOW: Duration = Duration::from_secs(5);

/// How long a chat stays quiet after it shows a notification.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Quiet {
    /// Not at all: a mention of us or a reply to us in a group, which neither
    /// starts nor uses a wait.
    Never,
    /// For a burst of messages.
    Burst,
    /// For `THROTTLE_WINDOW`: the chat's repeat notifications are limited.
    Limited,
}

impl Quiet {
    fn window(self) -> Option<Duration> {
        match self {
            Self::Never => None,
            Self::Burst => Some(BURST_WINDOW),
            Self::Limited => Some(THROTTLE_WINDOW),
        }
    }
}

type Throttle = Arc<Mutex<std::collections::HashMap<(String, String), Instant>>>;

type PendingByAccountChat =
    std::collections::HashMap<(String, String), Vec<(u64, tokio::sync::oneshot::Sender<Stop>)>>;

/// How a notification stops waiting for a click.
#[derive(Debug, PartialEq, Eq)]
enum Stop {
    /// The chat was read: take the notification off the desktop.
    Close,
    /// Newer notifications took its place: leave it on the desktop, but stop
    /// waiting, so a click on it no longer opens the chat.
    Release,
}

/// What a notification still to be shown was told meanwhile: `None` when its
/// chat was read (don't show it), else whether it may wait for a click. A
/// notification released in a burst before it appeared is still shown.
fn before_showing(cancelled: &mut tokio::sync::oneshot::Receiver<Stop>) -> Option<bool> {
    match cancelled.try_recv() {
        Err(tokio::sync::oneshot::error::TryRecvError::Empty) => Some(true),
        Ok(Stop::Release) => Some(false),
        Ok(Stop::Close) | Err(tokio::sync::oneshot::error::TryRecvError::Closed) => None,
    }
}

/// Cancellation is registered before delivery starts, so reading a chat while
/// its notification is still being delivered cannot leave a stale notification.
#[derive(Default)]
pub struct Notifications {
    pending: PendingByAccountChat,
    /// Order of registration, so the oldest waiting notification is released first.
    registered: u64,
    /// When each chat last showed a notification. Shared so a failed
    /// delivery, which happens on the notification's own thread, can undo it.
    throttle: Throttle,
    /// The theme's colours, for the popups ZapFast draws itself.
    look: Option<crate::popup::Look>,
    /// Whether nothing shows over a full-screen program (Windows).
    quiet_in_full_screen: bool,
    /// Popups whose message's picture may still be downloading.
    previews: Vec<(NotificationTarget, std::sync::Weak<Mutex<Option<PathBuf>>>)>,
    /// What unit tests would have shown, recorded instead of shown on the
    /// desktop. Always empty outside tests.
    pub shown: Vec<Shown>,
}

/// A notification a unit test asked for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Shown {
    pub title: String,
    pub body: String,
    pub picture: Option<PathBuf>,
    pub sound: NotificationSound,
    /// The call its Accept and Decline answer, if it has them.
    pub answers: Option<u64>,
    pub offers: Offers,
    /// The message's own picture, if its file had come.
    pub preview: Option<PathBuf>,
}

impl Notifications {
    fn register(
        &mut self,
        account: &crate::model::AccountId,
        chat: &str,
    ) -> tokio::sync::oneshot::Receiver<Stop> {
        self.pending.retain(|_, entries| {
            entries.retain(|(_, entry)| !entry.is_closed());
            !entries.is_empty()
        });
        while self.pending.values().map(Vec::len).sum::<usize>() >= WAITING_LIMIT {
            self.release_oldest();
        }
        let (cancel, cancelled) = tokio::sync::oneshot::channel();
        self.registered += 1;
        self.pending
            .entry((account.as_str().to_owned(), chat.to_owned()))
            .or_default()
            .push((self.registered, cancel));
        cancelled
    }

    fn release_oldest(&mut self) {
        let oldest = self
            .pending
            .iter()
            .flat_map(|(key, entries)| entries.iter().map(move |(order, _)| (*order, key)))
            .min()
            .map(|(order, key)| (order, key.clone()));
        let Some((order, key)) = oldest else {
            return;
        };
        if let Some(entries) = self.pending.get_mut(&key) {
            if let Some(index) = entries.iter().position(|(entry, _)| *entry == order) {
                let (_, cancel) = entries.remove(index);
                let _ = cancel.send(Stop::Release);
            }
            if entries.is_empty() {
                self.pending.remove(&key);
            }
        }
    }

    pub fn clear(&mut self, account: &crate::model::AccountId, chat: &str) {
        if let Some(entries) = self
            .pending
            .remove(&(account.as_str().to_owned(), chat.to_owned()))
        {
            for (_, cancel) in entries {
                let _ = cancel.send(Stop::Close);
            }
        }
    }

    /// Takes back a call's notification, and only that one.
    pub fn clear_call(&mut self, account: &crate::model::AccountId, chat: &str) {
        self.clear(account, &call_key(chat));
    }

    /// Whether a notification for this chat may be shown at `now`. Unless
    /// `quiet` is [`Quiet::Never`], the chat is allowed once, then refused for
    /// the quiet window counted from the message that was allowed;
    /// refused messages do not extend the wait. The wait starts here, so a
    /// burst of messages shows one notification; [`Self::show`] ends it again
    /// if the desktop then fails to show that notification.
    pub fn allow(
        &self,
        account: &crate::model::AccountId,
        chat: &str,
        now: Instant,
        quiet: Quiet,
    ) -> bool {
        let Some(window) = quiet.window() else {
            return true;
        };
        let key = (account.as_str().to_owned(), chat.to_owned());
        let mut throttle = self.throttle.lock().unwrap_or_else(|p| p.into_inner());
        // Every chat that notifies leaves an entry. None can matter past the
        // longest window, whichever window the chat's next message uses.
        throttle.retain(|_, last| now.saturating_duration_since(*last) < THROTTLE_WINDOW);
        if throttle
            .get(&key)
            .is_some_and(|last| now.saturating_duration_since(*last) < window)
        {
            return false;
        }
        throttle.insert(key, now);
        true
    }

    /// Lets the chat's next message notify at once, because the chat was looked at.
    pub fn reset_throttle(&self, account: &crate::model::AccountId, chat: &str) {
        self.throttle
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .remove(&(account.as_str().to_owned(), chat.to_owned()));
    }

    /// Ends the wait the chat has now, unless a newer one has replaced it by
    /// the time the returned function runs.
    fn undo_throttle(
        &self,
        account: &crate::model::AccountId,
        chat: &str,
    ) -> Box<dyn FnOnce() + Send> {
        let key = (account.as_str().to_owned(), chat.to_owned());
        let throttle = Arc::clone(&self.throttle);
        let started = throttle
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .get(&key)
            .copied();
        Box::new(move || {
            let mut throttle = throttle.lock().unwrap_or_else(|p| p.into_inner());
            if started.is_some() && throttle.get(&key).copied() == started {
                throttle.remove(&key);
            }
        })
    }

    /// Moves every wait back by `by`, as if that much time had passed.
    #[cfg(test)]
    pub fn elapse(&self, by: Duration) {
        for last in self
            .throttle
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .values_mut()
        {
            *last = last.checked_sub(by).unwrap_or(*last);
        }
    }

    pub fn clear_account(&mut self, account: &crate::model::AccountId) {
        let account = account.as_str();
        self.throttle
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .retain(|(id, _), _| id != account);
        let keys: Vec<_> = self
            .pending
            .keys()
            .filter(|(id, _)| id == account)
            .cloned()
            .collect();
        for key in keys {
            if let Some(entries) = self.pending.remove(&key) {
                for (_, cancel) in entries {
                    let _ = cancel.send(Stop::Close);
                }
            }
        }
    }

    pub fn clear_all(&mut self) {
        self.pending.clear();
    }

    /// Popups shown from now on follow these settings, in the theme's colours
    /// unless Windows' own are preferred.
    pub fn set_style(
        &mut self,
        palette: &crate::theme::Palette,
        settings: &crate::settings::Settings,
    ) {
        self.look = settings.own_popups.then(|| crate::popup::Look::of(palette));
        self.quiet_in_full_screen = settings.quiet_in_full_screen;
    }

    /// Hands a message's downloaded picture to its popup, if one still shows.
    pub fn picture_came(
        &mut self,
        account: &crate::model::AccountId,
        chat: &str,
        message: &str,
        path: &std::path::Path,
    ) {
        self.previews.retain(|(target, preview)| {
            let Some(preview) = preview.upgrade() else {
                return false;
            };
            let its = target.account == *account
                && target.chat == chat
                && target.message.as_deref() == Some(message);
            if its {
                *preview.lock().unwrap_or_else(|p| p.into_inner()) = Some(path.to_owned());
            }
            !its
        });
    }

    /// Shows a ringing call until it stops ringing (`clear_call`) or is
    /// answered, with Accept and Decline. It makes no sound: the ringtone is
    /// ZapFast's own.
    pub fn show_call(
        &mut self,
        ringing: Ringing,
        target: NotificationTarget,
        opened: Arc<Mutex<Vec<Click>>>,
        wake: impl Fn() + Send + 'static,
    ) {
        let cancelled = self.register(&target.account, &call_key(&target.chat));
        if cfg!(test) {
            self.shown.push(Shown {
                title: ringing.title,
                body: ringing.body,
                picture: ringing.picture,
                sound: NotificationSound::None,
                answers: ringing.answers,
                offers: Offers::Nothing,
                preview: None,
            });
            return;
        }
        let popup = self.popup(Extras::default());
        let spawned = std::thread::Builder::new()
            .name("call-notification".into())
            .spawn(move || ring(&ringing, &popup, target, &opened, wake, cancelled));
        if let Err(error) = spawned {
            log::warn!("no thread for a call's notification: {error}");
        }
    }

    fn popup(&self, extras: Extras) -> Popup {
        Popup {
            look: self.look,
            quiet_in_full_screen: self.quiet_in_full_screen,
            extras,
        }
    }

    /// Shows a notification; platform delivery runs outside the interface thread.
    #[expect(clippy::too_many_arguments)]
    pub fn show(
        &mut self,
        locale: crate::i18n::Locale,
        title: String,
        body: String,
        picture: Option<PathBuf>,
        sound: NotificationSound,
        target: NotificationTarget,
        opened: Arc<Mutex<Vec<Click>>>,
        wake: impl Fn() + Send + 'static,
        waits: bool,
        extras: Extras,
    ) {
        let key = match target.message {
            Some(_) => target.chat.clone(),
            None => call_key(&target.chat),
        };
        let cancelled = self.register(&target.account, &key);
        // The chat's wait ends again if the desktop does not show this.
        let failed: Box<dyn FnOnce() + Send> = if waits {
            self.undo_throttle(&target.account, &target.chat)
        } else {
            Box::new(|| {})
        };
        if cfg!(test) {
            self.shown.push(Shown {
                title,
                body,
                picture,
                sound,
                answers: None,
                offers: extras.offers,
                preview: extras
                    .preview
                    .lock()
                    .unwrap_or_else(|p| p.into_inner())
                    .clone(),
            });
            return;
        }
        self.previews
            .retain(|(_, preview)| preview.strong_count() > 0);
        self.previews
            .push((target.clone(), Arc::downgrade(&extras.preview)));
        let popup = self.popup(extras);
        let undo = Arc::new(Mutex::new(Some(failed)));
        let undo_spawn = Arc::clone(&undo);
        let spawned = std::thread::Builder::new()
            .name("notification".into())
            .spawn(move || {
                let failed = move || {
                    if let Some(undo) = undo_spawn.lock().unwrap_or_else(|p| p.into_inner()).take()
                    {
                        undo();
                    }
                };
                if !played_by_notification(&sound)
                    && crate::popup::may_sound(popup.quiet_in_full_screen)
                {
                    play_sound(sound.clone());
                }
                deliver(
                    locale,
                    &title,
                    &body,
                    picture.as_deref(),
                    &sound,
                    &popup,
                    target,
                    opened,
                    wake,
                    cancelled,
                    failed,
                )
            });
        if let Err(error) = spawned {
            log::debug!("no thread for a notification: {error}");
            if let Some(undo) = undo.lock().unwrap_or_else(|p| p.into_inner()).take() {
                undo();
            }
        }
    }
}

/// Pidgin's message and alert sounds (GPL-2.0, see `assets/sounds/README.md`).
const RECEIVE: &[u8] = include_bytes!("../assets/sounds/receive.wav");
const ALERT: &[u8] = include_bytes!("../assets/sounds/alert.wav");

/// Whether the notification itself plays the sound, instead of ZapFast. On
/// macOS a sound the notification plays is silenced along with the banner by
/// Do Not Disturb, Focus, and the app's notification settings, so Pidgin's
/// sounds go with it when the application bundle carries them.
fn sound_file(sound: &NotificationSound) -> Option<&'static str> {
    match sound {
        NotificationSound::Receive => Some("zapfast-receive.wav"),
        NotificationSound::Alert => Some("zapfast-alert.wav"),
        _ => None,
    }
}

fn played_by_notification(sound: &NotificationSound) -> bool {
    sound_file(sound).is_some_and(fastframe_notifications::bundled_sound_exists)
}

fn native_sound(sound: &NotificationSound) -> fastframe_notifications::Sound {
    use fastframe_notifications::Sound;
    if *sound == NotificationSound::System {
        Sound::Default
    } else if let Some(name) =
        sound_file(sound).filter(|name| fastframe_notifications::bundled_sound_exists(name))
    {
        Sound::Named(name.into())
    } else {
        Sound::Silent
    }
}

/// Plays a notification sound on its own thread, for notifications and
/// their preview in Settings. System sounds and silence play nothing here.
pub fn play_sound(sound: NotificationSound) {
    let source: Box<dyn Fn() -> std::io::Result<Box<dyn ReadSeek>> + Send> = match sound {
        NotificationSound::Receive => Box::new(|| Ok(Box::new(std::io::Cursor::new(RECEIVE)))),
        NotificationSound::Alert => Box::new(|| Ok(Box::new(std::io::Cursor::new(ALERT)))),
        NotificationSound::Custom(path) => Box::new(move || {
            Ok(Box::new(std::io::BufReader::new(std::fs::File::open(
                &path,
            )?)))
        }),
        NotificationSound::System | NotificationSound::None => return,
    };
    let spawned = std::thread::Builder::new()
        .name("notification-sound".into())
        .spawn(move || {
            let played = (|| -> Result<(), String> {
                let reader = source().map_err(|error| error.to_string())?;
                let decoder = rodio::Decoder::new(reader).map_err(|error| error.to_string())?;
                let device = crate::audio::open_output(None)?;
                let player = rodio::Player::connect_new(device.mixer());
                player.append(decoder);
                // Not `sleep_until_end`: a stream that keeps failing plays nothing, so the
                // sound would never end and the stream would stay open (#507).
                while !player.empty() {
                    if device.failed() {
                        return Err("the sound output failed".to_owned());
                    }
                    std::thread::sleep(std::time::Duration::from_millis(50));
                }
                Ok(())
            })();
            if let Err(error) = played {
                log::debug!("notification sound not played: {error}");
            }
        });
    if let Err(error) = spawned {
        log::debug!("no thread for a notification sound: {error}");
    }
}

trait ReadSeek: std::io::Read + std::io::Seek + Send + Sync {}
impl<T: std::io::Read + std::io::Seek + Send + Sync> ReadSeek for T {}

/// The title and body of a notification while the app lock is on, or with
/// notification content turned off, which name neither the chat nor the
/// sender and carry none of the message. The body has a context of its own:
/// without one, catalogs gave it the composer placeholder's translation
/// ("Type a message").
pub fn locked_lines(locale: crate::i18n::Locale) -> (String, String) {
    (
        "ZapFast".to_owned(),
        // Translators: the body of a notification that hides who wrote and
        // what: a message has arrived.
        crate::i18n::pgettext(locale, "notification", "New message").into_owned(),
    )
}

/// Builds the notification title and body, including the group sender.
pub fn lines(
    locale: crate::i18n::Locale,
    chat_name: &str,
    is_group: bool,
    sender: &str,
    summary: &str,
    account: Option<&str>,
) -> (String, String) {
    // Filled in one pass: a name that reads like a placeholder of the text
    // around it is put in as it is.
    let body = if is_group {
        crate::a11y::fill(
            &crate::i18n::gettext(locale, "{sender}: {summary}"),
            &[("sender", sender), ("summary", summary)],
        )
    } else {
        summary.to_owned()
    };
    let title = match account {
        Some(account) => crate::a11y::fill(
            &crate::i18n::gettext(locale, "{chat_name} · {account}"),
            &[("chat_name", chat_name), ("account", account)],
        ),
        None => chat_name.to_owned(),
    };
    (title, body)
}

/// The bundle identifier packaging/macos gives the app.
const MACOS_BUNDLE_ID: &str = "me.paolino.fastsapp";

/// The identity notifications are sent under. macOS refuses a client whose
/// identity is not the running bundle's before it asks for permission, so a
/// mismatch leaves the app out of Notification Center: no banners, no sound,
/// and no Dock badge. Elsewhere it is the app id the desktop entry and the
/// Windows shortcuts use.
pub(crate) fn app_id() -> &'static str {
    if cfg!(target_os = "macos") {
        MACOS_BUNDLE_ID
    } else {
        "me.paolino.zapfast"
    }
}

/// ZapFast's mark as it reads at a notification's size: flat, without the app
/// icon's plate, whose own margins left the bubble a speck in Windows' tile.
pub(crate) fn mark() -> image::DynamicImage {
    use resvg::{tiny_skia, usvg};
    const SIDE: u32 = 256;
    let svg = include_str!("../packaging/icons/zapfast-small.svg");
    let tree = usvg::Tree::from_str(svg, &usvg::Options::default()).expect("the mark is an SVG");
    let mut pixels = tiny_skia::Pixmap::new(SIDE, SIDE).expect("a side above zero");
    let scale = SIDE as f32 / tree.size().width();
    resvg::render(
        &tree,
        tiny_skia::Transform::from_scale(scale, scale),
        &mut pixels.as_mut(),
    );
    image::RgbaImage::from_fn(SIDE, SIDE, |x, y| {
        let pixel = pixels.pixel(x, y).expect("inside").demultiply();
        image::Rgba([pixel.red(), pixel.green(), pixel.blue(), pixel.alpha()])
    })
    .into()
}

/// The mark as the PNG the desktop is handed.
fn mark_png() -> Vec<u8> {
    let mut png = std::io::Cursor::new(Vec::new());
    mark()
        .write_to(&mut png, image::ImageFormat::Png)
        .expect("writing to memory");
    png.into_inner()
}

/// The desktop's notification service, registered under ZapFast's identity.
fn client()
-> Result<&'static fastframe_notifications::Client, &'static fastframe_notifications::Error> {
    use fastframe_notifications::{App, Client, Error};
    static CLIENT: std::sync::OnceLock<Result<Client, Error>> = std::sync::OnceLock::new();
    CLIENT
        .get_or_init(|| {
            Client::new(
                App::new(app_id(), "ZapFast")
                    .desktop_entry("zapfast")
                    .icon("zapfast")
                    // The mark's own green behind it on Windows toasts: one
                    // plain tile, saturated enough that Windows 11's dark
                    // theme leaves it as drawn.
                    .logo(&mark_png(), [0x00, 0xa8, 0x84]),
            )
        })
        .as_ref()
}

/// How long Windows' own popup waits for a message's picture to download.
#[cfg(windows)]
const PICTURE_WAIT: Duration = Duration::from_secs(2);

/// How ZapFast's own popup looks, where it may show, and what it holds.
#[cfg_attr(not(windows), allow(dead_code, reason = "Windows' popups only"))]
struct Popup {
    look: Option<crate::popup::Look>,
    quiet_in_full_screen: bool,
    extras: Extras,
}

/// Whether a notification still waiting was told to go.
#[cfg(windows)]
fn told_to_close(cancelled: &mut tokio::sync::oneshot::Receiver<Stop>) -> bool {
    use tokio::sync::oneshot::error::TryRecvError;
    matches!(
        cancelled.try_recv(),
        Ok(Stop::Close) | Err(TryRecvError::Closed)
    )
}

/// Shows a ringing call until it stops ringing or is answered: in ZapFast's
/// own popup, or by Windows where the person's settings leave it to Windows.
#[cfg(windows)]
fn ring(
    ringing: &Ringing,
    popup: &Popup,
    target: NotificationTarget,
    opened: &Mutex<Vec<Click>>,
    wake: impl Fn(),
    mut cancelled: tokio::sync::oneshot::Receiver<Stop>,
) {
    use crate::popup::{self, Buttons, Card, Delivery, Outcome, ToastEvent};
    // Registers the identity the settings are asked for.
    if let Err(error) = client().and_then(|client| {
        client.request_permission_blocking().map_err(|error| {
            log::warn!("no permission to show a call: {error}");
            &fastframe_notifications::Error::PermissionDenied
        })
    }) {
        log::warn!("a call is not shown: {error}");
        return;
    }
    let accept = crate::i18n::gettext(ringing.locale, "Accept").into_owned();
    let decline = crate::i18n::gettext(ringing.locale, "Decline").into_owned();
    let mut outcome = None;
    let delivery = popup::delivery(popup.quiet_in_full_screen);
    log::info!("[CALL] notification delivery={delivery:?}");
    if delivery == Delivery::Off {
        return;
    }
    if let (Delivery::Themed, Some(look)) = (delivery, popup.look) {
        let card = Card {
            preview: Preview::default(),
            look,
            title: ringing.title.clone(),
            body: ringing.body.clone(),
            picture: ringing.picture.clone(),
            initials: ringing.answers.is_some(),
            buttons: if ringing.answers.is_some() {
                Buttons::Call(accept.clone(), decline.clone())
            } else {
                Buttons::None
            },
            stays: true,
        };
        match popup::show(card, || told_to_close(&mut cancelled)) {
            Ok(shown) => outcome = shown,
            Err(error) => log::warn!("a call's popup failed, Windows shows it instead: {error}"),
        }
    }
    if outcome.is_none() {
        let text = popup::ToastText {
            title: &ringing.title,
            body: &ringing.body,
            picture: ringing.picture.as_deref(),
            preview: None,
            buttons: &if ringing.answers.is_some() {
                Buttons::Call(accept, decline)
            } else {
                Buttons::None
            },
            audible: false,
        };
        let mut toast = match popup::toast(&text, delivery == Delivery::Listed) {
            Ok(toast) => toast,
            Err(error) => {
                log::warn!("a call is not shown: {error}");
                return;
            }
        };
        outcome = Some(loop {
            match toast.events.try_recv() {
                Ok(ToastEvent::Clicked { button, .. }) => {
                    break match button.as_str() {
                        "accept" => Outcome::Accepted,
                        "decline" => Outcome::Declined,
                        _ => Outcome::Opened,
                    };
                }
                Ok(ToastEvent::Dismissed) => break Outcome::Closed,
                Ok(ToastEvent::Failed) => {
                    log::warn!("Windows did not show a call");
                    break Outcome::Closed;
                }
                Err(_) => {}
            }
            if told_to_close(&mut cancelled) {
                toast.hide();
                break Outcome::Withdrawn;
            }
            std::thread::sleep(Duration::from_millis(100));
        });
    }
    let accept = match outcome {
        Some(Outcome::Accepted) => Some(true),
        Some(Outcome::Declined) => Some(false),
        Some(Outcome::Opened) => None,
        _ => return,
    };
    push_call_click(target, None, ringing.answers, accept, opened);
    wake();
}

/// Shows a ringing call through the desktop, which decides how long it stays.
#[cfg(not(windows))]
fn ring(
    ringing: &Ringing,
    _popup: &Popup,
    target: NotificationTarget,
    opened: &Mutex<Vec<Click>>,
    wake: impl Fn(),
    mut cancelled: tokio::sync::oneshot::Receiver<Stop>,
) {
    use fastframe_notifications::{Event, Notification, Sound};
    if before_showing(&mut cancelled).is_none() {
        return;
    }
    let text = |text| crate::i18n::gettext(ringing.locale, text).into_owned();
    let mut notification = Notification::new(&ringing.title)
        .body(&ringing.body)
        .category("call.incoming")
        .sound(Sound::Silent)
        .persistent(true)
        .action("default", text("Open"));
    if ringing.answers.is_some() {
        notification = notification
            .action("accept", text("Accept"))
            .action("decline", text("Decline"));
    }
    if let Some(picture) = &ringing.picture {
        notification = notification.image(picture);
    }
    let client = match client() {
        Ok(client) => client,
        Err(error) => {
            log::warn!("a call is not shown: {error}");
            return;
        }
    };
    let runtime = match tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
    {
        Ok(runtime) => runtime,
        Err(error) => {
            log::warn!("a call is not shown: {error}");
            return;
        }
    };
    runtime.block_on(async {
        if let Err(error) = client.request_permission().await {
            log::warn!("no permission to show a call: {error}");
            return;
        }
        let (events, mut responses) = tokio::sync::mpsc::unbounded_channel();
        let shown = client.show_with(notification, move |event| {
            let _ = events.send(event);
        });
        let handle = match shown {
            Ok(handle) => handle,
            Err(error) => {
                log::warn!("a call is not shown: {error}");
                return;
            }
        };
        loop {
            tokio::select! {
                biased;
                _ = &mut cancelled => {
                    handle.close();
                    return;
                }
                response = responses.recv() => {
                    let (accept, token) = match response {
                        Some(Event::Shown) => continue,
                        Some(Event::Activated { activation_token }) => (None, activation_token),
                        Some(Event::Action { id, activation_token }) => {
                            (Some(id == "accept"), activation_token)
                        }
                        Some(Event::Failed(error)) => {
                            log::warn!("a call is not shown: {error}");
                            return;
                        }
                        _ => return,
                    };
                    push_call_click(target, token, ringing.answers, accept, opened);
                    wake();
                    return;
                }
            }
        }
    });
}

/// Queues what was done on a call's notification: `accept` for its buttons,
/// `None` for the notification itself.
fn push_call_click(
    target: NotificationTarget,
    activation_token: Option<String>,
    answers: Option<u64>,
    accept: Option<bool>,
    opened: &Mutex<Vec<Click>>,
) {
    let mut click = Click::new(target, activation_token);
    click.answer = answers
        .zip(accept)
        .map(|(generation, accept)| Answer::Call(CallAnswer { generation, accept }));
    opened.lock().unwrap_or_else(|p| p.into_inner()).push(click);
}

/// Fastframe owns the platform adapters and one bounded native worker. This
/// thread only keeps ZapFast's account-scoped cancellation and click routing.
#[expect(clippy::too_many_arguments)]
fn deliver(
    locale: crate::i18n::Locale,
    title: &str,
    body: &str,
    picture: Option<&std::path::Path>,
    sound: &NotificationSound,
    popup: &Popup,
    target: NotificationTarget,
    opened: Arc<Mutex<Vec<Click>>>,
    wake: impl Fn() + Send + 'static,
    mut cancelled: tokio::sync::oneshot::Receiver<Stop>,
    failed: impl FnOnce(),
) {
    use fastframe_notifications::{Event, Notification};
    let Some(may_wait) = before_showing(&mut cancelled) else {
        return;
    };
    let client = match client() {
        Ok(client) => client,
        Err(error) => {
            log::warn!("notifications are unavailable: {error}");
            failed();
            return;
        }
    };
    let runtime = match tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
    {
        Ok(runtime) => runtime,
        Err(_) => {
            failed();
            return;
        }
    };
    runtime.block_on(async {
        // Retain the existing permission request on first notification. The
        // framework rechecks OS settings without caching a permission denial.
        if let Err(error) = client.request_permission().await {
            log::warn!("native notification permission unavailable: {error}");
            failed();
            return;
        }
        // Reading the chat during a permission prompt must suppress delivery.
        let may_wait = if may_wait {
            let Some(wait) = before_showing(&mut cancelled) else { return; };
            wait
        } else { false };
        #[cfg(windows)]
        {
            use crate::popup::Delivery;
            let delivery = match crate::popup::delivery(popup.quiet_in_full_screen) {
                Delivery::Themed if popup.look.is_none() => Delivery::Native,
                delivery => delivery,
            };
            let message = (title, body, picture);
            let system_sound = *sound == NotificationSound::System;
            if delivery != Delivery::Off
                && show_on_windows(locale, message, system_sound, delivery, popup, &target, &opened, &wake, &mut cancelled, may_wait).await
            {
                return;
            }
        }
        let mut notification = Notification::new(title).body(body).category("im.received").sound(native_sound(sound)).action("default", crate::i18n::gettext(locale, "Open").as_ref());
        if popup.extras.offers != Offers::Nothing {
            notification = notification
                .action("read", crate::i18n::gettext(locale, "Mark as read").as_ref())
                .action("mute", crate::i18n::gettext(locale, "Mute").as_ref());
        }
        if let Some(picture) = picture { notification = notification.image(picture); }
        let (events, mut responses) = tokio::sync::mpsc::unbounded_channel();
        let handle = match client.show_with(notification, move |event| { let _ = events.send(event); }) {
            Ok(handle) => handle,
            Err(error) => { log::warn!("native notification unavailable: {error}"); failed(); return; }
        };
        loop {
            tokio::select! {
                biased;
                stop = &mut cancelled, if may_wait => {
                    if stop != Ok(Stop::Release) { handle.close(); }
                    return;
                }
                response = responses.recv() => match response {
                    Some(Event::Shown) if may_wait => {},
                    Some(Event::Shown) => return,
                    Some(Event::Activated { activation_token }) => {
                        opened.lock().unwrap_or_else(|p| p.into_inner()).push(Click::new(target, activation_token));
                        wake();
                        return;
                    }
                    Some(Event::Action { id, activation_token }) => {
                        let mut click = Click::new(target, activation_token);
                        click.answer = message_answer(&id, String::new());
                        opened.lock().unwrap_or_else(|p| p.into_inner()).push(click);
                        wake();
                        return;
                    }
                    Some(Event::Failed(error)) => { log::warn!("native notification unavailable: {error}"); failed(); return; }
                    _ => return,
                }
            }
        }
    });
}

/// Announces a message in ZapFast's own popup, or in Windows', and leaves it
/// in the notification centre, where it waits for a click. `false` when it
/// could not: the shared notification service then tries.
#[cfg(windows)]
#[expect(clippy::too_many_arguments)]
async fn show_on_windows(
    locale: crate::i18n::Locale,
    (title, body, picture): (&str, &str, Option<&std::path::Path>),
    system_sound: bool,
    delivery: crate::popup::Delivery,
    popup: &Popup,
    target: &NotificationTarget,
    opened: &Mutex<Vec<Click>>,
    wake: &impl Fn(),
    cancelled: &mut tokio::sync::oneshot::Receiver<Stop>,
    may_wait: bool,
) -> bool {
    use crate::popup::{self, Card, Delivery, Outcome, ToastEvent};
    let extras = &popup.extras;
    let come = || {
        let preview = extras.preview.lock().unwrap_or_else(|p| p.into_inner());
        preview.clone()
    };
    // A toast takes no picture once it is up, so it waits a moment for one;
    // ZapFast's own popup makes room when it comes.
    if delivery == Delivery::Native && extras.picture_due {
        let until = Instant::now() + PICTURE_WAIT;
        while come().is_none() && Instant::now() < until {
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
    }
    let preview = come().and_then(|path| popup::ToastPicture::new(&path));
    let text = popup::ToastText {
        title,
        body,
        picture,
        preview: preview.as_ref().map(popup::ToastPicture::path),
        buttons: &extras.offers.buttons(locale),
        audible: system_sound && delivery == Delivery::Native,
    };
    let mut listed = match popup::toast(&text, delivery != Delivery::Native) {
        Ok(toast) => toast,
        Err(error) => {
            log::warn!("a message was not listed: {error}");
            return false;
        }
    };
    let look = popup.look.filter(|_| delivery == Delivery::Themed);
    let card = look.map(|look| Card {
        preview: Arc::clone(&extras.preview),
        look,
        title: title.to_owned(),
        body: body.to_owned(),
        picture: picture.map(std::path::Path::to_owned),
        initials: extras.offers != Offers::Nothing,
        buttons: extras.offers.buttons(locale),
        stays: false,
    });
    if card.is_some() && system_sound {
        popup::play_system_sound();
    }
    // What was pressed in the notification centre while the popup is up.
    let mut pressed = None;
    let mut released = !may_wait;
    let withdrawn = || {
        if let Ok(ToastEvent::Clicked { button, typed }) = listed.events.try_recv() {
            pressed = Some((button, typed));
            return true;
        }
        if released {
            return false;
        }
        match before_showing(cancelled) {
            None => true,
            Some(waits) => {
                released = !waits;
                false
            }
        }
    };
    let outcome = match card {
        Some(card) => popup::show(card, withdrawn),
        None => Ok(None),
    };
    let answer = match outcome {
        _ if let Some((button, typed)) = pressed.take() => message_answer(&button, typed),
        Err(error) => {
            log::warn!("a message's popup failed, Windows shows it instead: {error}");
            listed.hide();
            return false;
        }
        Ok(Some(Outcome::Replied(text))) => Some(Answer::Reply(text)),
        Ok(Some(Outcome::Read)) => Some(Answer::Read),
        Ok(Some(Outcome::Muted)) => Some(Answer::Mute),
        Ok(Some(Outcome::Opened)) => None,
        // Left by itself, or no room for it: it waits in the centre.
        Ok(Some(Outcome::Expired) | None) => {
            if released {
                return true;
            }
            tokio::select! {
                biased;
                stop = cancelled => {
                    if stop != Ok(Stop::Release) {
                        listed.hide();
                    }
                    return true;
                }
                event = listed.events.recv() => match event {
                    Some(ToastEvent::Clicked { button, typed }) => message_answer(&button, typed),
                    _ => return true,
                }
            }
        }
        Ok(Some(_)) => {
            listed.hide();
            return true;
        }
    };
    listed.hide();
    let mut click = Click::new(target.clone(), None);
    click.answer = answer;
    opened.lock().unwrap_or_else(|p| p.into_inner()).push(click);
    wake();
    true
}

#[cfg(test)]
mod tests {
    /// Notifications on macOS need the bundle's own identifier, or the
    /// system never asks for permission.
    #[test]
    fn the_macos_notification_identity_is_the_bundle_identifier() {
        let plist = include_str!("../packaging/macos/Info.plist");
        let key = "<key>CFBundleIdentifier</key>";
        let after = &plist[plist.find(key).expect("Info.plist names the bundle") + key.len()..];
        let value = after
            .trim_start()
            .strip_prefix("<string>")
            .and_then(|rest| rest.split_once("</string>"))
            .map(|(value, _)| value);
        assert_eq!(value, Some(super::MACOS_BUNDLE_ID));
        #[cfg(target_os = "macos")]
        assert_eq!(super::app_id(), super::MACOS_BUNDLE_ID);
    }

    /// Windows draws the mark on a tile of this green: any other colour at
    /// its rim would show as a second shape.
    #[test]
    fn the_mark_melts_into_its_tile() {
        let mark = super::mark().to_rgba8();
        let (side, middle) = (mark.width(), mark.width() / 2);
        assert_eq!(mark.get_pixel(0, 0)[3], 0, "round, with clear corners");
        for (x, y) in [(middle, 8), (middle, side - 9), (8, middle)] {
            assert_eq!(mark.get_pixel(x, y).0, [0x00, 0xa8, 0x84, 0xff]);
        }
    }

    #[test]
    fn badge_description_agrees_with_the_count() {
        use crate::i18n::Locale;
        assert_eq!(
            super::badge_description(1, Locale::English),
            "1 unread message"
        );
        assert_eq!(
            super::badge_description(3, Locale::English),
            "3 unread messages"
        );
    }

    use super::*;
    use crate::model::AccountId;

    fn account(id: &str) -> AccountId {
        AccountId(id.into())
    }
    #[test]
    fn native_sound_preserves_system_sound_and_silence() {
        assert_eq!(
            native_sound(&NotificationSound::System),
            fastframe_notifications::Sound::Default
        );
        assert_eq!(
            native_sound(&NotificationSound::None),
            fastframe_notifications::Sound::Silent
        );
    }

    #[test]
    fn the_bundle_script_ships_every_built_in_sound() {
        let script = include_str!("../packaging/macos/bundle.sh");
        for sound in [NotificationSound::Receive, NotificationSound::Alert] {
            assert!(script.contains(sound_file(&sound).expect("bundled sound")));
        }
        assert_eq!(
            sound_file(&NotificationSound::Custom("/a.wav".into())),
            None
        );
    }

    #[test]
    fn the_windows_shortcut_uses_the_notification_identity() {
        let installer = include_str!("../packaging/windows/zapfast.iss");
        let shortcuts: Vec<_> = installer
            .lines()
            .filter(|line| {
                line.starts_with("Name: \"{autoprograms}")
                    || line.starts_with("Name: \"{autodesktop}")
            })
            .collect();
        assert_eq!(shortcuts.len(), 2);
        for shortcut in shortcuts {
            assert!(shortcut.contains("AppUserModelID: \"me.paolino.zapfast\""));
        }
    }

    /// Answering a call takes back its own notification and leaves a
    /// message that arrived while it rang on the desktop.
    #[test]
    fn answering_a_call_leaves_its_chats_message_notifications_alone() {
        let mut notifications = Notifications::default();
        let one = account("1");
        let mut message = notifications.register(&one, "a");
        let mut call = notifications.register(&one, &call_key("a"));
        notifications.clear_call(&one, "a");
        assert_eq!(call.try_recv(), Ok(Stop::Close));
        assert_eq!(
            message.try_recv(),
            Err(tokio::sync::oneshot::error::TryRecvError::Empty)
        );
    }

    #[test]
    fn reading_cancels_delivered_and_pending_notifications_for_only_that_chat() {
        let mut notifications = Notifications::default();
        let one = account("1");
        let mut first = notifications.register(&one, "a");
        let mut second = notifications.register(&one, "a");
        let mut other = notifications.register(&one, "b");
        notifications.clear(&one, "a");
        assert_eq!(first.try_recv(), Ok(Stop::Close));
        assert_eq!(second.try_recv(), Ok(Stop::Close));
        assert_eq!(
            other.try_recv(),
            Err(tokio::sync::oneshot::error::TryRecvError::Empty)
        );
        let mut next = notifications.register(&one, "a");
        assert_eq!(
            next.try_recv(),
            Err(tokio::sync::oneshot::error::TryRecvError::Empty)
        );
        notifications.clear_all();
        assert!(other.try_recv().is_err());
        assert_eq!(
            next.try_recv(),
            Err(tokio::sync::oneshot::error::TryRecvError::Closed)
        );
    }

    #[test]
    fn a_limited_chat_notifies_once_then_waits_ten_minutes() {
        let notifications = Notifications::default();
        let one = account("1");
        let start = Instant::now();
        assert!(notifications.allow(&one, "a", start, Quiet::Limited));
        assert!(!notifications.allow(&one, "a", start + Duration::from_secs(1), Quiet::Limited));
        // Refused messages do not push the end of the wait back.
        assert!(!notifications.allow(&one, "a", start + Duration::from_secs(599), Quiet::Limited));
        assert!(notifications.allow(&one, "a", start + THROTTLE_WINDOW, Quiet::Limited));
        assert!(!notifications.allow(&one, "a", start + THROTTLE_WINDOW, Quiet::Limited));
    }

    #[test]
    fn a_burst_of_messages_notifies_once() {
        let notifications = Notifications::default();
        let one = account("1");
        let start = Instant::now();
        assert!(notifications.allow(&one, "a", start, Quiet::Burst));
        assert!(!notifications.allow(&one, "a", start + Duration::from_secs(1), Quiet::Burst));
        // Refused messages do not push the end of the wait back.
        assert!(!notifications.allow(&one, "a", start + Duration::from_secs(4), Quiet::Burst));
        assert!(notifications.allow(&one, "a", start + BURST_WINDOW, Quiet::Burst));
        // Another chat's burst is its own.
        assert!(notifications.allow(&one, "b", start + BURST_WINDOW, Quiet::Burst));
    }

    #[test]
    fn a_limited_chat_waits_longer_than_a_burst() {
        let notifications = Notifications::default();
        let one = account("1");
        let start = Instant::now();
        assert!(notifications.allow(&one, "a", start, Quiet::Burst));
        assert!(!notifications.allow(&one, "a", start + BURST_WINDOW, Quiet::Limited));
        assert!(notifications.allow(&one, "a", start + BURST_WINDOW, Quiet::Burst));
    }

    #[test]
    fn a_wait_past_the_longest_window_is_forgotten() {
        let notifications = Notifications::default();
        let one = account("1");
        let start = Instant::now();
        assert!(notifications.allow(&one, "a", start, Quiet::Burst));
        assert!(notifications.allow(&one, "b", start + Duration::from_secs(1), Quiet::Limited));
        assert!(notifications.allow(&one, "c", start + THROTTLE_WINDOW, Quiet::Burst));
        let throttle = notifications.throttle.lock().unwrap();
        assert!(!throttle.contains_key(&("1".into(), "a".into())));
        assert!(throttle.contains_key(&("1".into(), "b".into())));
        assert!(throttle.contains_key(&("1".into(), "c".into())));
    }

    #[test]
    fn a_notification_that_was_not_shown_does_not_start_the_wait() {
        let notifications = Notifications::default();
        let one = account("1");
        let start = Instant::now();
        assert!(notifications.allow(&one, "a", start, Quiet::Limited));
        let undo = notifications.undo_throttle(&one, "a");
        undo();
        assert!(notifications.allow(&one, "a", start, Quiet::Limited));

        // A wait that has since been replaced is left alone.
        let undo = notifications.undo_throttle(&one, "a");
        notifications.reset_throttle(&one, "a");
        let later = start + THROTTLE_WINDOW;
        assert!(notifications.allow(&one, "a", later, Quiet::Limited));
        undo();
        assert!(!notifications.allow(&one, "a", later, Quiet::Limited));
    }

    #[test]
    fn unlimited_chats_always_notify_and_leave_no_state() {
        let notifications = Notifications::default();
        let one = account("1");
        let start = Instant::now();
        assert!(notifications.allow(&one, "a", start, Quiet::Never));
        assert!(notifications.allow(&one, "a", start, Quiet::Never));
        assert!(notifications.throttle.lock().unwrap().is_empty());
    }

    #[test]
    fn opening_a_chat_lets_its_next_message_notify() {
        let notifications = Notifications::default();
        let one = account("1");
        let start = Instant::now();
        assert!(notifications.allow(&one, "a", start, Quiet::Limited));
        assert!(notifications.allow(&one, "b", start, Quiet::Limited));
        notifications.reset_throttle(&one, "a");
        assert!(notifications.allow(&one, "a", start, Quiet::Limited));
        assert!(!notifications.allow(&one, "b", start, Quiet::Limited));
    }

    #[test]
    fn the_wait_is_kept_per_account_and_chat() {
        let mut notifications = Notifications::default();
        let start = Instant::now();
        assert!(notifications.allow(&account("1"), "a", start, Quiet::Limited));
        assert!(notifications.allow(&account("2"), "a", start, Quiet::Limited));
        assert!(notifications.allow(&account("1"), "b", start, Quiet::Limited));
        assert!(!notifications.allow(&account("1"), "a", start, Quiet::Limited));
        notifications.clear_account(&account("1"));
        assert!(notifications.allow(&account("1"), "a", start, Quiet::Limited));
        assert!(!notifications.allow(&account("2"), "a", start, Quiet::Limited));
        // Locking the app closes notifications but keeps the waits.
        notifications.clear_all();
        assert!(!notifications.allow(&account("2"), "a", start, Quiet::Limited));
    }

    #[test]
    fn expired_notifications_do_not_accumulate() {
        let mut notifications = Notifications::default();
        drop(notifications.register(&account("1"), "a"));
        let _next = notifications.register(&account("1"), "b");
        assert!(
            !notifications
                .pending
                .contains_key(&("1".into(), "a".into()))
        );
    }

    #[test]
    fn the_oldest_waiting_notification_is_released_without_closing_it() {
        use tokio::sync::oneshot::error::TryRecvError;
        let mut notifications = Notifications::default();
        let mut waiting: Vec<_> = (0..WAITING_LIMIT)
            .map(|index| notifications.register(&account("1"), &format!("chat {}", index % 3)))
            .collect();
        let mut newest = notifications.register(&account("1"), "chat 0");
        assert_eq!(waiting[0].try_recv(), Ok(Stop::Release));
        for later in &mut waiting[1..] {
            assert_eq!(later.try_recv(), Err(TryRecvError::Empty));
        }
        assert_eq!(newest.try_recv(), Err(TryRecvError::Empty));
        let count: usize = notifications.pending.values().map(Vec::len).sum();
        assert_eq!(count, WAITING_LIMIT);

        // Reading a chat still closes what is left of it.
        notifications.clear(&account("1"), "chat 0");
        assert_eq!(newest.try_recv(), Ok(Stop::Close));
        assert_eq!(waiting[3].try_recv(), Ok(Stop::Close));
        assert_eq!(waiting[1].try_recv(), Err(TryRecvError::Empty));
    }

    /// A burst past the limit releases notifications that have not appeared
    /// yet: they are still shown, only not waited on. A read chat's are not.
    #[test]
    fn a_notification_released_before_it_appears_is_still_shown() {
        let mut notifications = Notifications::default();
        let one = account("1");
        let mut first = notifications.register(&one, "a");
        let mut read = notifications.register(&one, "b");
        let _waiting: Vec<_> = (0..WAITING_LIMIT - 1)
            .map(|index| notifications.register(&one, &format!("chat {index}")))
            .collect();
        notifications.clear(&one, "b");
        assert_eq!(before_showing(&mut first), Some(false));
        assert_eq!(before_showing(&mut read), None);
        let mut fresh = notifications.register(&one, "c");
        assert_eq!(before_showing(&mut fresh), Some(true));
    }

    #[test]
    fn finished_notifications_do_not_count_against_the_limit() {
        let mut notifications = Notifications::default();
        for index in 0..WAITING_LIMIT * 2 {
            drop(notifications.register(&account("1"), &format!("chat {index}")));
        }
        let mut waiting: Vec<_> = (0..WAITING_LIMIT)
            .map(|index| notifications.register(&account("1"), &format!("chat {index}")))
            .collect();
        for receiver in &mut waiting {
            assert_eq!(
                receiver.try_recv(),
                Err(tokio::sync::oneshot::error::TryRecvError::Empty)
            );
        }
    }

    /// Shows a test notification with an optional cached picture:
    /// `cargo test --all-features shows_one -- --ignored --nocapture`.
    #[test]
    #[ignore = "shows a real notification"]
    fn shows_one_on_this_desktop() {
        let picture = std::fs::read_dir(crate::paths::AppDirs::discover().avatar_cache_dir())
            .ok()
            .and_then(|entries| entries.flatten().map(|entry| entry.path()).next());
        let mut notifications = Notifications::default();
        notifications.show(
            crate::i18n::Locale::default(),
            "Ada Lovelace".into(),
            "A test from ZapFast, with a picture".into(),
            picture,
            NotificationSound::System,
            NotificationTarget {
                account: crate::model::AccountId::first(),
                chat: "test".into(),
                message: Some("test-message".into()),
            },
            Default::default(),
            || {},
            false,
            super::Extras::default(),
        );
        std::thread::sleep(std::time::Duration::from_secs(2));
    }

    #[test]
    fn a_click_carries_its_activation_token_without_showing_it() {
        let target = NotificationTarget {
            account: crate::model::AccountId::first(),
            chat: "1@s.whatsapp.net".into(),
            message: Some("m1".into()),
        };
        let click = Click::new(target.clone(), Some("gnome-shell/ZapFast/42".into()));
        assert_eq!(click.target, target);
        assert_eq!(
            click.activation,
            Some(ActivationToken::new("gnome-shell/ZapFast/42".into()))
        );
        assert!(
            !format!("{click:?}").contains("gnome-shell"),
            "the token is never logged"
        );
        assert_eq!(
            Click::new(target.clone(), Some(String::new())).activation,
            None
        );
        assert_eq!(Click::from(target).activation, None);
    }

    #[test]
    fn reading_one_account_leaves_the_same_chat_on_another() {
        let mut notifications = Notifications::default();
        let first = account("1");
        let second = account("2");
        let mut theirs = notifications.register(&second, "shared");
        notifications.clear(&first, "shared");
        assert_eq!(
            theirs.try_recv(),
            Err(tokio::sync::oneshot::error::TryRecvError::Empty)
        );
        notifications.clear(&second, "shared");
        assert_eq!(theirs.try_recv(), Ok(Stop::Close));
    }

    #[test]
    fn a_hidden_notification_says_new_message_in_every_language() {
        use crate::i18n::Locale;
        for (locale, body) in [
            (Locale::English, "New message"),
            (Locale::PortugueseBrazil, "Nova mensagem"),
            (Locale::PortuguesePortugal, "Nova mensagem"),
            (Locale::German, "Neue Nachricht"),
            (Locale::Spanish, "Mensaje nuevo"),
            (Locale::Italian, "Nuovo messaggio"),
            (Locale::French, "Nouveau message"),
            (Locale::Russian, "Новое сообщение"),
            (Locale::ChineseSimplified, "新消息"),
            (Locale::ChineseTraditional, "新訊息"),
            (Locale::Turkish, "Yeni mesaj"),
            (Locale::Indonesian, "Pesan baru"),
        ] {
            assert_eq!(locked_lines(locale).1, body, "{locale:?}");
        }
    }

    #[test]
    fn a_group_names_the_sender_and_a_chat_does_not() {
        assert_eq!(
            lines(
                crate::i18n::Locale::default(),
                "Rust Berlin",
                true,
                "Mira",
                "Save me a seat",
                None,
            ),
            ("Rust Berlin".to_owned(), "Mira: Save me a seat".to_owned())
        );
        assert_eq!(
            lines(
                crate::i18n::Locale::default(),
                "Ada Lovelace",
                false,
                "Ada Lovelace",
                "Photo",
                Some("Work"),
            )
            .0,
            "Ada Lovelace · Work"
        );
        assert_eq!(
            lines(
                crate::i18n::Locale::default(),
                "Ada Lovelace",
                false,
                "Ada Lovelace",
                "Photo",
                None,
            ),
            ("Ada Lovelace".to_owned(), "Photo".to_owned())
        );
    }

    /// A name is put in as it is, even when it reads like a placeholder of
    /// the text around it.
    #[test]
    fn a_name_that_reads_like_a_placeholder_is_put_in_as_it_is() {
        assert_eq!(
            lines(
                crate::i18n::Locale::default(),
                "{account}",
                true,
                "{summary}",
                "Hello",
                Some("Work"),
            ),
            ("{account} · Work".to_owned(), "{summary}: Hello".to_owned())
        );
    }
}
