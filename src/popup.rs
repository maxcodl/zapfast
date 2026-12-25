//! Notification popups in the theme's colours, for Windows, whose own toasts
//! take none. Elsewhere the desktop draws its own.
//!
//! A popup shows only where Windows would show a toast of ours: [`delivery`]
//! asks for the notification switches, Do Not Disturb, the app's banners and
//! full-screen programs first. Anything short of a plain yes goes to Windows,
//! which applies its own rules and exceptions. Each popup lives on the thread
//! that shows it, with its window and message loop, so it needs no ZapFast
//! window and works from the tray.
#![cfg_attr(
    not(windows),
    allow(dead_code, reason = "only Windows' popups use most of it")
)]

use crate::theme::Palette;
use egui::Color32;

/// The theme's colours a popup is drawn in, all opaque.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Look {
    pub card: Color32,
    pub edge: Color32,
    pub text: Color32,
    pub secondary: Color32,
    pub dim: Color32,
    pub accent: Color32,
    pub on_accent: Color32,
    pub danger: Color32,
    pub field: Color32,
    pub avatar: Color32,
}

impl Look {
    pub fn of(palette: &Palette) -> Self {
        let base = over(palette.window, Color32::BLACK);
        let card = over(palette.surface, base);
        Self {
            card,
            edge: over(palette.details.edge.unwrap_or(palette.outline), card),
            text: over(palette.text, card),
            secondary: over(palette.secondary, card),
            dim: over(palette.dim, card),
            accent: over(palette.accent, card),
            on_accent: over(palette.on_accent, card),
            danger: over(palette.danger, card),
            field: over(palette.surface_active, card),
            avatar: over(palette.bubble_out, card),
        }
    }
}

/// `top` as it shows on the opaque `under`.
fn over(top: Color32, under: Color32) -> Color32 {
    let rest = 255 - u16::from(top.a());
    let mix = |top: u8, under: u8| {
        u8::try_from((u16::from(top) + (u16::from(under) * rest + 127) / 255).min(255))
            .unwrap_or(u8::MAX)
    };
    Color32::from_rgb(
        mix(top.r(), under.r()),
        mix(top.g(), under.g()),
        mix(top.b(), under.b()),
    )
}

/// What Windows says about showing a notification of ours now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Rules {
    /// Notifications are on, for the person and for ZapFast.
    enabled: bool,
    /// Do Not Disturb is on; `None` where Windows is too old to say.
    quiet: Option<bool>,
    /// ZapFast's banners are on, apart from the notification centre.
    banners: bool,
    /// A full-screen program or a presentation has the screen, and the person
    /// wants it left alone.
    busy: bool,
}

/// How a notification reaches the person.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Delivery {
    /// In a popup of our own.
    Themed,
    /// Through Windows, which decides whether and how to show it.
    Native,
    /// Straight to the notification centre, with nothing on the screen.
    Listed,
    /// Not at all: notifications are off.
    Off,
}

impl Rules {
    fn delivery(self) -> Delivery {
        if !self.enabled {
            Delivery::Off
        } else if self.busy {
            Delivery::Listed
        } else if self.quiet == Some(false) && self.banners {
            Delivery::Themed
        } else {
            Delivery::Native
        }
    }

    /// Whether ZapFast's own sounds may play: Windows silences only the
    /// sounds toasts play themselves.
    fn sound(self) -> bool {
        self.enabled && self.quiet != Some(true) && !self.busy
    }
}

#[cfg(windows)]
pub use windows_popup::{Card, Outcome, Toast, delivery, may_sound, show, toast};

/// Elsewhere the desktop applies its own rules to what it is handed.
#[cfg(not(windows))]
pub fn may_sound(_quiet_in_full_screen: bool) -> bool {
    true
}

/// Which control of a popup a point is on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Part {
    /// Anywhere else on the card: opens what it announces.
    Card,
    Close,
    Accept,
    Decline,
    Reply,
    Send,
    Read,
    Mute,
}

/// What a popup offers under its text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Row {
    None,
    Call,
    /// A message: Mark as read and Mute, after Reply where the chat takes one.
    Message {
        reply: bool,
    },
    Writing,
}

const WIDTH: f32 = 360.0;
const PAD: f32 = 16.0;
const HEADER: f32 = 40.0;
const AVATAR: f32 = 48.0;
const BUTTON: f32 = 34.0;
const GAP: f32 = 10.0;
const SEND: f32 = 76.0;
/// The body's top, below the title's.
const BODY: f32 = 17.0;
/// Where the text and the picture start beside the avatar.
const BESIDE: f32 = PAD + AVATAR + 14.0;

type Area = [f32; 4];

/// Where a popup's pieces are, in points from the card's corner.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Layout {
    row: Row,
    /// How high the body's lines are.
    text: f32,
    /// The size of the message's own picture, zero without one.
    picture: [f32; 2],
}

impl Layout {
    fn picture(self) -> Area {
        let top = HEADER + AVATAR.max(BODY + self.text) + GAP;
        let [width, height] = self.picture;
        [BESIDE, top, BESIDE + width, top + height]
    }

    /// Where the text and picture end.
    fn contents(self) -> f32 {
        let [_, top, _, bottom] = self.picture();
        if bottom > top { bottom } else { top - GAP }
    }

    fn height(self) -> f32 {
        match self.row {
            Row::None => self.contents() + PAD,
            _ => self.contents() + GAP + BUTTON + PAD,
        }
    }

    /// The controls.
    fn parts(self) -> Vec<(Part, Area)> {
        let top = self.contents() + GAP;
        let row: &[Part] = match self.row {
            Row::None => &[],
            Row::Call => &[Part::Accept, Part::Decline],
            Row::Message { reply: true } => &[Part::Reply, Part::Read, Part::Mute],
            Row::Message { reply: false } => &[Part::Read, Part::Mute],
            Row::Writing => &[Part::Send],
        };
        let start = if self.row == Row::Writing {
            WIDTH - PAD - SEND
        } else {
            PAD
        };
        let count = row.len().max(1) as f32;
        let width = (WIDTH - PAD - start - GAP * (count - 1.0)) / count;
        let mut parts = vec![(Part::Close, [WIDTH - 40.0, 4.0, WIDTH - 6.0, 36.0])];
        parts.extend(row.iter().enumerate().map(|(index, part)| {
            let left = start + index as f32 * (width + GAP);
            (*part, [left, top, left + width, top + BUTTON])
        }));
        parts
    }

    /// The field a reply is typed in.
    fn field(self) -> Area {
        let top = self.contents() + GAP;
        [PAD, top, WIDTH - PAD - SEND - GAP, top + BUTTON]
    }

    fn at(self, x: f32, y: f32) -> Part {
        self.parts()
            .into_iter()
            .find(|(_, [left, top, right, bottom])| {
                x >= *left && x < *right && y >= *top && y < *bottom
            })
            .map_or(Part::Card, |(part, _)| part)
    }
}

/// Text made safe inside a toast's XML, without the control characters XML
/// has no way to hold.
fn escape(text: &str) -> String {
    let mut escaped = String::with_capacity(text.len());
    for character in text.chars() {
        match character {
            '&' => escaped.push_str("&amp;"),
            '<' => escaped.push_str("&lt;"),
            '>' => escaped.push_str("&gt;"),
            '"' => escaped.push_str("&quot;"),
            '\n' | '\t' => escaped.push(character),
            character if character.is_control() => {}
            '\u{fffe}' | '\u{ffff}' => {}
            character => escaped.push(character),
        }
    }
    escaped
}

/// The labels under a notification's text.
pub enum Buttons {
    None,
    /// Accept and Decline; it stays until the call stops ringing.
    Call(String, String),
    Message {
        /// Reply, and Send once it is written.
        reply: Option<(String, String)>,
        read: String,
        mute: String,
    },
}

/// What a toast of Windows' own holds.
pub struct ToastText<'a> {
    pub title: &'a str,
    pub body: &'a str,
    /// The chat's picture.
    pub picture: Option<&'a std::path::Path>,
    /// The message's own.
    pub preview: Option<&'a std::path::Path>,
    pub buttons: &'a Buttons,
    /// Whether Windows plays its notification sound; ZapFast plays the others.
    pub audible: bool,
}

/// The name of a toast's reply field.
const REPLY_FIELD: &str = "text";

fn toast_xml(toast: &ToastText) -> String {
    let image = |path: Option<&std::path::Path>, place: &str| {
        path.and_then(|path| reqwest::Url::from_file_path(path).ok())
            .map(|url| format!("<image {place} src=\"{}\"/>", escape(url.as_str())))
            .unwrap_or_default()
    };
    let picture = image(
        toast.picture,
        "placement=\"appLogoOverride\" hint-crop=\"circle\"",
    );
    let preview = image(toast.preview, "");
    let action = |label: &str, id: &str, more: &str| {
        format!(
            "<action content=\"{}\" arguments=\"{id}\" {more}/>",
            escape(label)
        )
    };
    let (scenario, actions) = match toast.buttons {
        Buttons::None => ("", String::new()),
        Buttons::Call(accept, decline) => (
            " scenario=\"incomingCall\" useButtonStyle=\"true\"",
            action(accept, "accept", "hint-buttonStyle=\"Success\"")
                + &action(decline, "decline", "hint-buttonStyle=\"Critical\""),
        ),
        Buttons::Message { reply, read, mute } => {
            let field = reply.as_ref().map_or_else(String::new, |(hint, send)| {
                format!(
                    "<input id=\"{REPLY_FIELD}\" type=\"text\" placeHolderContent=\"{}\"/>",
                    escape(hint)
                ) + &action(send, "reply", &format!("hint-inputId=\"{REPLY_FIELD}\""))
            });
            (
                "",
                field + &action(read, "read", "") + &action(mute, "mute", ""),
            )
        }
    };
    format!(
        "<toast{scenario}><visual><binding template=\"ToastGeneric\"><text>{}</text><text>{}</text>{picture}{preview}</binding></visual><actions>{actions}</actions><audio silent=\"{}\"/></toast>",
        escape(toast.title),
        escape(toast.body),
        !toast.audible
    )
}

#[cfg(windows)]
mod windows_popup {
    use super::{
        AVATAR, Area, BESIDE, BODY, BUTTON, Buttons, Delivery, HEADER, Layout, Look, PAD, Part,
        REPLY_FIELD, Row, Rules, ToastText, WIDTH,
    };
    use egui::Color32;
    use std::cell::Cell;
    use std::path::{Path, PathBuf};
    use std::sync::Mutex;
    use std::time::{Duration, Instant};
    use windows::Data::Xml::Dom::XmlDocument;
    use windows::Foundation::{IReference, TypedEventHandler};
    use windows::UI::Notifications::{
        NotificationSetting, ToastActivatedEventArgs, ToastDismissalReason, ToastNotification,
        ToastNotificationManager, ToastNotificationMode,
    };
    use windows::Win32::Foundation::{COLORREF, HWND, LPARAM, LRESULT, RECT, WPARAM};
    use windows::Win32::Graphics::Direct2D::Common::{
        D2D_RECT_F, D2D_SIZE_U, D2D1_ALPHA_MODE_IGNORE, D2D1_ALPHA_MODE_PREMULTIPLIED,
        D2D1_COLOR_F, D2D1_PIXEL_FORMAT,
    };
    use windows::Win32::Graphics::Direct2D::{
        D2D1_BITMAP_INTERPOLATION_MODE_LINEAR, D2D1_BITMAP_PROPERTIES, D2D1_DRAW_TEXT_OPTIONS_CLIP,
        D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT, D2D1_FACTORY_TYPE_SINGLE_THREADED,
        D2D1_HWND_RENDER_TARGET_PROPERTIES, D2D1_RENDER_TARGET_PROPERTIES,
        D2D1_RENDER_TARGET_TYPE_SOFTWARE, D2D1_ROUNDED_RECT, D2D1CreateFactory, ID2D1Bitmap,
        ID2D1Factory, ID2D1HwndRenderTarget, ID2D1SolidColorBrush,
    };
    use windows::Win32::Graphics::DirectWrite::{
        DWRITE_FACTORY_TYPE_SHARED, DWRITE_FONT_STRETCH_NORMAL, DWRITE_FONT_STYLE_NORMAL,
        DWRITE_FONT_WEIGHT, DWRITE_FONT_WEIGHT_NORMAL, DWRITE_FONT_WEIGHT_SEMI_BOLD,
        DWRITE_MEASURING_MODE_NATURAL, DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
        DWRITE_TEXT_ALIGNMENT_CENTER, DWRITE_TEXT_METRICS, DWRITE_TRIMMING,
        DWRITE_TRIMMING_GRANULARITY_CHARACTER, DWRITE_WORD_WRAPPING_NO_WRAP, DWriteCreateFactory,
        IDWriteFactory, IDWriteTextFormat,
    };
    use windows::Win32::Graphics::Dwm::{
        DWMWA_BORDER_COLOR, DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND, DwmSetWindowAttribute,
    };
    use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM;
    use windows::Win32::Graphics::Gdi::{
        BeginPaint, CLEARTYPE_QUALITY, CreateFontW, CreateSolidBrush, DEFAULT_CHARSET,
        DeleteObject, EndPaint, FF_DONTCARE, FW_NORMAL, GetMonitorInfoW, HBRUSH, HDC, HFONT,
        InvalidateRect, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromWindow, PAINTSTRUCT,
        SetBkColor, SetTextColor,
    };
    use windows::Win32::Media::Audio::{PlaySoundW, SND_ALIAS, SND_ASYNC, SND_SYSTEM};
    use windows::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows::Win32::System::Registry::{HKEY_CURRENT_USER, RRF_RT_REG_DWORD, RegGetValueW};
    use windows::Win32::UI::Controls::WM_MOUSELEAVE;
    use windows::Win32::UI::HiDpi::GetDpiForWindow;
    use windows::Win32::UI::Input::KeyboardAndMouse::{
        SetFocus, TME_LEAVE, TRACKMOUSEEVENT, TrackMouseEvent, VK_ESCAPE, VK_RETURN,
    };
    use windows::Win32::UI::Shell::{
        QUNS_BUSY, QUNS_PRESENTATION_MODE, QUNS_RUNNING_D3D_FULL_SCREEN,
        SHQueryUserNotificationState,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        CREATESTRUCTW, CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW,
        ES_AUTOHSCROLL, GWL_EXSTYLE, GWL_STYLE, GWLP_USERDATA, GetClassNameW, GetForegroundWindow,
        GetShellWindow, GetWindowLongPtrW, GetWindowRect, GetWindowTextLengthW, GetWindowTextW,
        HMENU, HWND_TOPMOST, IDC_ARROW, LoadCursorW, MA_NOACTIVATE, MSG, MoveWindow,
        MsgWaitForMultipleObjects, PM_REMOVE, PeekMessageW, QS_ALLINPUT, RegisterClassW,
        SPI_GETWORKAREA, SW_SHOWNOACTIVATE, SWP_NOACTIVATE, SWP_SHOWWINDOW,
        SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS, SendMessageW, SetForegroundWindow, SetWindowLongPtrW,
        SetWindowPos, ShowWindow, SystemParametersInfoW, TranslateMessage, WINDOW_EX_STYLE,
        WINDOW_STYLE, WM_CLOSE, WM_CTLCOLOREDIT, WM_ERASEBKGND, WM_KEYDOWN, WM_LBUTTONUP,
        WM_MOUSEACTIVATE, WM_MOUSEMOVE, WM_NCCREATE, WM_PAINT, WM_SETFONT, WNDCLASSW, WS_CAPTION,
        WS_CHILD, WS_CLIPCHILDREN, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP,
        WS_THICKFRAME, WS_VISIBLE,
    };
    use windows::core::{HSTRING, IInspectable, Interface as _, PCWSTR, Ref, Result, w};

    /// How long a message stays, unless the pointer is on it or a reply is
    /// being written.
    const MESSAGE_STAYS: Duration = Duration::from_secs(6);
    /// The space between popups, and from the screen's corner.
    const MARGIN: f32 = 12.0;
    /// Messages stop stacking up here; a call always shows.
    const AT_ONCE: usize = 3;
    /// The body's lines before the rest is cut off: four of them.
    const MOST_TEXT: f32 = 76.0;
    /// The largest a message's picture is drawn.
    const MOST_PICTURE: [f32; 2] = [WIDTH - PAD - BESIDE, 200.0];
    /// The popups on the screen, from the bottom up, each with its height.
    static STACK: Mutex<Vec<(u64, f32)>> = Mutex::new(Vec::new());

    /// Whether the window in front fills its whole screen, as a video or a
    /// game does. A maximized one keeps its frame, and the desktop itself
    /// does not count.
    fn window_fills_screen() -> bool {
        // SAFETY: plain calls; the structures outlive them, and a window gone
        // meanwhile only makes them fail.
        unsafe {
            let window = GetForegroundWindow();
            if window.is_invalid() || window == GetShellWindow() {
                return false;
            }
            let mut class = [0_u16; 16];
            let length = usize::try_from(GetClassNameW(window, &mut class)).unwrap_or(0);
            if String::from_utf16_lossy(&class[..length]) == "WorkerW" {
                return false;
            }
            let framed = WS_CAPTION.0 | WS_THICKFRAME.0;
            let style = GetWindowLongPtrW(window, GWL_STYLE) as u32;
            let mut frame = RECT::default();
            let mut screen = MONITORINFO {
                cbSize: size_of::<MONITORINFO>() as u32,
                ..Default::default()
            };
            let monitor = MonitorFromWindow(window, MONITOR_DEFAULTTONEAREST);
            style & framed != framed
                && GetWindowRect(window, &mut frame).is_ok()
                && GetMonitorInfoW(monitor, &mut screen).as_bool()
                && frame.left <= screen.rcMonitor.left
                && frame.top <= screen.rcMonitor.top
                && frame.right >= screen.rcMonitor.right
                && frame.bottom >= screen.rcMonitor.bottom
        }
    }

    fn rules(quiet_in_full_screen: bool) -> Rules {
        let app = crate::notify::app_id();
        // An app without settings of its own yet has nothing turned off:
        // Windows then answers with an error, not with a setting.
        let enabled = ToastNotificationManager::CreateToastNotifierWithId(&HSTRING::from(app))
            .and_then(|notifier| notifier.Setting())
            .map_or(true, |setting| setting == NotificationSetting::Enabled);
        let quiet = ToastNotificationManager::GetDefault()
            .and_then(|manager| manager.NotificationMode())
            .map(|mode| mode != ToastNotificationMode::Unrestricted)
            .ok();
        // SAFETY: takes nothing and returns a plain value.
        let full_screen = || {
            let state = unsafe { SHQueryUserNotificationState() };
            state.is_ok_and(|state| {
                [
                    QUNS_BUSY,
                    QUNS_RUNNING_D3D_FULL_SCREEN,
                    QUNS_PRESENTATION_MODE,
                ]
                .contains(&state)
            }) || window_fills_screen()
        };
        let busy = quiet_in_full_screen && full_screen();
        Rules {
            enabled,
            quiet,
            banners: banners_on(app),
            busy,
        }
    }

    /// Whether ZapFast's "Show notification banners" is on. Windows offers no
    /// call for it: this is the value its Settings page writes, and it has
    /// none until the switch is first touched.
    fn banners_on(app: &str) -> bool {
        let key = HSTRING::from(format!(
            r"Software\Microsoft\Windows\CurrentVersion\Notifications\Settings\{app}"
        ));
        let mut value = 1_u32;
        let mut size = size_of::<u32>() as u32;
        // SAFETY: the value and its size outlive the call, which writes at
        // most `size` bytes and fails for any other type.
        let read = unsafe {
            RegGetValueW(
                HKEY_CURRENT_USER,
                &key,
                w!("ShowBanner"),
                RRF_RT_REG_DWORD,
                None,
                Some((&raw mut value).cast()),
                Some(&raw mut size),
            )
        };
        read.is_err() || value != 0
    }

    pub fn delivery(quiet_in_full_screen: bool) -> Delivery {
        rules(quiet_in_full_screen).delivery()
    }

    pub fn may_sound(quiet_in_full_screen: bool) -> bool {
        cfg!(test) || rules(quiet_in_full_screen).sound()
    }

    /// What became of a toast.
    #[derive(Clone, Debug, PartialEq, Eq)]
    pub enum ToastEvent {
        /// Clicked: on which button, empty for the toast itself, with what
        /// was typed in its reply field.
        Clicked {
            button: String,
            typed: String,
        },
        Dismissed,
        Failed,
    }

    /// A toast handed to Windows, taken back by [`Toast::hide`].
    pub struct Toast {
        toast: ToastNotification,
        pub events: tokio::sync::mpsc::UnboundedReceiver<ToastEvent>,
    }

    impl Toast {
        pub fn hide(&self) {
            let hidden = ToastNotificationManager::CreateToastNotifierWithId(&HSTRING::from(
                crate::notify::app_id(),
            ))
            .and_then(|notifier| notifier.Hide(&self.toast));
            if let Err(error) = hidden {
                log::debug!("a toast could not be taken back: {error}");
            }
        }
    }

    /// A message's picture as a file toasts can show, which WebP stickers are
    /// not; it goes with the toast.
    pub struct ToastPicture(PathBuf);

    impl ToastPicture {
        pub fn new(source: &Path) -> Option<Self> {
            static MADE: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
            let made = MADE.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            let bytes = std::fs::read(source).ok()?;
            let image = crate::bounded_image::decode_photo(&bytes).ok()?;
            let picture = Self(std::env::temp_dir().join(format!(
                "zapfast-notification-{}-{made}.png",
                std::process::id()
            )));
            let image = if image.width() > 728 || image.height() > 728 {
                image.resize(728, 728, image::imageops::FilterType::Triangle)
            } else {
                image
            };
            image
                .into_rgba8()
                .save_with_format(&picture.0, image::ImageFormat::Png)
                .inspect_err(|error| log::warn!("no picture for a notification: {error}"))
                .ok()?;
            Some(picture)
        }

        pub fn path(&self) -> &Path {
            &self.0
        }
    }

    impl Drop for ToastPicture {
        fn drop(&mut self) {
            let _ = std::fs::remove_file(&self.0);
        }
    }

    /// The notification sound chosen in Windows, for a popup of our own.
    pub fn play_system_sound() {
        // SAFETY: names a sound; it plays on a thread of Windows' own.
        let played = unsafe {
            PlaySoundW(
                w!("Notification.Default"),
                None,
                SND_ALIAS | SND_ASYNC | SND_SYSTEM,
            )
        };
        if !played.as_bool() {
            log::debug!("the system's notification sound did not play");
        }
    }

    /// What was typed in a toast's reply field.
    fn typed(args: &ToastActivatedEventArgs) -> Result<String> {
        let typed = args.UserInput()?.Lookup(&HSTRING::from(REPLY_FIELD))?;
        Ok(typed.cast::<IReference<HSTRING>>()?.Value()?.to_string())
    }

    /// Hands Windows a toast; `listed` puts it only in the notification
    /// centre, behind a popup of our own or a full screen.
    pub fn toast(text: &ToastText, listed: bool) -> Result<Toast> {
        let document = XmlDocument::new()?;
        document.LoadXml(&HSTRING::from(super::toast_xml(text)))?;
        let toast = ToastNotification::CreateToastNotification(&document)?;
        toast.SetSuppressPopup(listed)?;
        let (send, events) = tokio::sync::mpsc::unbounded_channel();
        let clicked = send.clone();
        toast.Activated(&TypedEventHandler::new(
            move |_, args: Ref<'_, IInspectable>| {
                let args = args
                    .as_ref()
                    .and_then(|args| args.cast::<ToastActivatedEventArgs>().ok());
                let button = args
                    .as_ref()
                    .and_then(|args| args.Arguments().ok())
                    .map(|argument| argument.to_string())
                    .unwrap_or_default();
                let typed = args
                    .and_then(|args| typed(&args).ok())
                    .map(|text| text.trim().to_owned())
                    .unwrap_or_default();
                let _ = clicked.send(ToastEvent::Clicked { button, typed });
                Ok(())
            },
        ))?;
        let dismissed = send.clone();
        toast.Dismissed(&TypedEventHandler::new(
            move |_, args: Ref<'_, windows::UI::Notifications::ToastDismissedEventArgs>| {
                // One that timed out waits in the notification centre.
                if args
                    .as_ref()
                    .and_then(|args| args.Reason().ok())
                    .is_some_and(|reason| reason != ToastDismissalReason::TimedOut)
                {
                    let _ = dismissed.send(ToastEvent::Dismissed);
                }
                Ok(())
            },
        ))?;
        toast.Failed(&TypedEventHandler::new(move |_, _| {
            let _ = send.send(ToastEvent::Failed);
            Ok(())
        }))?;
        ToastNotificationManager::CreateToastNotifierWithId(&HSTRING::from(
            crate::notify::app_id(),
        ))?
        .Show(&toast)?;
        Ok(Toast { toast, events })
    }

    pub struct Card {
        /// The message's own picture, shown once its file is there.
        pub preview: crate::notify::Preview,
        pub look: Look,
        pub title: String,
        pub body: String,
        pub picture: Option<PathBuf>,
        /// Whether to stand the title's initials in for a missing picture.
        pub initials: bool,
        pub buttons: Buttons,
        /// Whether it stays until withdrawn.
        pub stays: bool,
    }

    /// How a popup went.
    #[derive(Clone, Debug, PartialEq, Eq)]
    pub enum Outcome {
        Opened,
        Accepted,
        Declined,
        Replied(String),
        Read,
        Muted,
        Closed,
        /// It left by itself.
        Expired,
        /// `withdrawn` said so.
        Withdrawn,
    }

    /// A place in the stack, given back when the popup goes.
    struct Place(u64);

    impl Place {
        fn take(insist: bool) -> Option<Self> {
            let mut stack = STACK.lock().unwrap_or_else(|p| p.into_inner());
            if stack.len() >= AT_ONCE && !insist {
                return None;
            }
            let id = stack.iter().map(|(id, _)| id + 1).max().unwrap_or(0);
            stack.push((id, 0.0));
            Some(Self(id))
        }

        /// Notes how high this popup is and returns how far up it starts.
        fn above(&self, height: f32) -> f32 {
            let mut stack = STACK.lock().unwrap_or_else(|p| p.into_inner());
            let mut below = 0.0;
            for (id, taken) in stack.iter_mut() {
                if *id == self.0 {
                    *taken = height;
                    break;
                }
                below += *taken + MARGIN;
            }
            below
        }
    }

    impl Drop for Place {
        fn drop(&mut self) {
            STACK
                .lock()
                .unwrap_or_else(|p| p.into_inner())
                .retain(|(id, _)| *id != self.0);
        }
    }

    struct Formats {
        small: IDWriteTextFormat,
        title: IDWriteTextFormat,
        body: IDWriteTextFormat,
        button: IDWriteTextFormat,
        initials: IDWriteTextFormat,
    }

    /// What the window procedure draws and records. It only notes what was
    /// clicked; [`show`]'s loop acts on it, so no borrow is held while
    /// Windows calls back in.
    struct State {
        card: Card,
        layout: Cell<Layout>,
        hover: Cell<Option<Part>>,
        clicked: Cell<Option<Part>>,
        scale: Cell<f32>,
        field_brush: Cell<HBRUSH>,
        drawing: std::cell::OnceCell<Drawing>,
    }

    impl State {
        /// Makes room for the message's picture once its file has come.
        fn take_preview(&self) -> bool {
            let path = self
                .card
                .preview
                .lock()
                .unwrap_or_else(|p| p.into_inner())
                .take();
            let picture = path
                .zip(self.drawing.get())
                .and_then(|(path, drawing)| drawing.take_preview(&path, self.scale.get()));
            if let Some(picture) = picture {
                self.layout.set(Layout {
                    picture,
                    ..self.layout.get()
                });
            }
            picture.is_some()
        }
    }

    struct Drawing {
        target: ID2D1HwndRenderTarget,
        write: IDWriteFactory,
        formats: Formats,
        logo: Option<ID2D1Bitmap>,
        picture: Option<ID2D1Bitmap>,
        preview: std::cell::OnceCell<ID2D1Bitmap>,
    }

    fn colour(colour: Color32) -> D2D1_COLOR_F {
        let part = |value: u8| f32::from(value) / 255.0;
        D2D1_COLOR_F {
            r: part(colour.r()),
            g: part(colour.g()),
            b: part(colour.b()),
            a: 1.0,
        }
    }

    fn colorref(colour: Color32) -> COLORREF {
        COLORREF(u32::from_le_bytes([colour.r(), colour.g(), colour.b(), 0]))
    }

    fn rect([left, top, right, bottom]: Area) -> D2D_RECT_F {
        D2D_RECT_F {
            left,
            top,
            right,
            bottom,
        }
    }

    fn format(
        factory: &IDWriteFactory,
        size: f32,
        weight: DWRITE_FONT_WEIGHT,
        centred: bool,
        wraps: bool,
    ) -> Result<IDWriteTextFormat> {
        // SAFETY: plain COM calls on live objects.
        unsafe {
            let format = factory.CreateTextFormat(
                w!("Segoe UI"),
                None,
                weight,
                DWRITE_FONT_STYLE_NORMAL,
                DWRITE_FONT_STRETCH_NORMAL,
                size,
                w!(""),
            )?;
            if centred {
                format.SetTextAlignment(DWRITE_TEXT_ALIGNMENT_CENTER)?;
                format.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER)?;
            }
            if !wraps {
                format.SetWordWrapping(DWRITE_WORD_WRAPPING_NO_WRAP)?;
            }
            let sign = factory.CreateEllipsisTrimmingSign(&format)?;
            format.SetTrimming(
                &DWRITE_TRIMMING {
                    granularity: DWRITE_TRIMMING_GRANULARITY_CHARACTER,
                    ..Default::default()
                },
                &sign,
            )?;
            Ok(format)
        }
    }

    /// A picture as a bitmap of `width` by `height` pixels, its corners
    /// rounded by `radius`: half the side makes a circle.
    fn bitmap(
        target: &ID2D1HwndRenderTarget,
        image: &image::DynamicImage,
        [width, height]: [u32; 2],
        radius: f32,
    ) -> Result<ID2D1Bitmap> {
        let image = image
            .resize_to_fill(width, height, image::imageops::FilterType::Triangle)
            .to_rgba8();
        // How far into a corner's square a pixel is, along one side.
        let into = |at: u32, side: u32| {
            let half = side as f32 / 2.0;
            ((at as f32 + 0.5 - half).abs() - (half - radius)).max(0.0)
        };
        let pixels: Vec<u8> = image
            .enumerate_pixels()
            .flat_map(|(x, y, pixel)| {
                let away = into(x, width).hypot(into(y, height));
                let cover = (radius - away + 0.5).clamp(0.0, 1.0);
                let alpha = f32::from(pixel[3]) / 255.0 * cover;
                let part = |value: u8| (f32::from(value) * alpha).round() as u8;
                [
                    part(pixel[2]),
                    part(pixel[1]),
                    part(pixel[0]),
                    (alpha * 255.0).round() as u8,
                ]
            })
            .collect();
        // SAFETY: `pixels` holds `height` rows of `width * 4` bytes and
        // outlives the call, which copies it.
        unsafe {
            target.CreateBitmap(
                D2D_SIZE_U { width, height },
                Some(pixels.as_ptr().cast()),
                width * 4,
                &D2D1_BITMAP_PROPERTIES {
                    pixelFormat: D2D1_PIXEL_FORMAT {
                        format: DXGI_FORMAT_B8G8R8A8_UNORM,
                        alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
                    },
                    dpiX: 96.0,
                    dpiY: 96.0,
                },
            )
        }
    }

    impl Drawing {
        fn new(window: HWND, card: &Card, scale: f32) -> Result<Self> {
            // SAFETY: the window is live and on this thread; the structures
            // outlive their calls.
            let (target, write, formats) = unsafe {
                let factory: ID2D1Factory =
                    D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None)?;
                // In software: a popup is drawn a few times and must not
                // depend on a graphics device that can be lost.
                let target = factory.CreateHwndRenderTarget(
                    &D2D1_RENDER_TARGET_PROPERTIES {
                        r#type: D2D1_RENDER_TARGET_TYPE_SOFTWARE,
                        pixelFormat: D2D1_PIXEL_FORMAT {
                            format: DXGI_FORMAT_B8G8R8A8_UNORM,
                            alphaMode: D2D1_ALPHA_MODE_IGNORE,
                        },
                        dpiX: 96.0 * scale,
                        dpiY: 96.0 * scale,
                        ..Default::default()
                    },
                    &D2D1_HWND_RENDER_TARGET_PROPERTIES {
                        hwnd: window,
                        // `Window::arrange` gives it the window's.
                        pixelSize: D2D_SIZE_U {
                            width: 1,
                            height: 1,
                        },
                        ..Default::default()
                    },
                )?;
                let write: IDWriteFactory = DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED)?;
                let normal = DWRITE_FONT_WEIGHT_NORMAL;
                let strong = DWRITE_FONT_WEIGHT_SEMI_BOLD;
                let formats = Formats {
                    small: format(&write, 12.0, normal, false, false)?,
                    title: format(&write, 15.0, strong, false, false)?,
                    body: format(&write, 14.0, normal, false, true)?,
                    button: format(&write, 14.0, strong, true, false)?,
                    initials: format(&write, 19.0, strong, true, false)?,
                };
                (target, write, formats)
            };
            let round = |image: &image::DynamicImage, side: f32| {
                let side = (side * scale).round();
                bitmap(&target, image, [side as u32; 2], side / 2.0).ok()
            };
            let logo = round(&crate::notify::mark(), 18.0);
            let picture = card
                .picture
                .as_ref()
                .and_then(|path| std::fs::read(path).ok())
                .and_then(|bytes| crate::bounded_image::decode_photo(&bytes).ok())
                .and_then(|image| round(&image, AVATAR));
            Ok(Self {
                target,
                write,
                formats,
                logo,
                picture,
                preview: std::cell::OnceCell::new(),
            })
        }

        /// How high the body's lines are, up to the most that show.
        fn body_height(&self, card: &Card) -> Result<f32> {
            let text: Vec<u16> = card.body.encode_utf16().collect();
            let mut metrics = DWRITE_TEXT_METRICS::default();
            // SAFETY: the text and metrics outlive their calls.
            unsafe {
                self.write
                    .CreateTextLayout(
                        &text,
                        &self.formats.body,
                        WIDTH - PAD - self.beside(card),
                        MOST_TEXT,
                    )?
                    .GetMetrics(&mut metrics)?;
            }
            Ok(metrics.height.min(MOST_TEXT).ceil())
        }

        /// Where the text starts: beside the avatar, if there is one.
        fn beside(&self, card: &Card) -> f32 {
            if self.picture.is_some() || card.initials {
                BESIDE
            } else {
                PAD
            }
        }

        /// Takes the message's picture and returns its size in points.
        fn take_preview(&self, path: &Path, scale: f32) -> Option<[f32; 2]> {
            let bytes = std::fs::read(path).ok()?;
            let image = crate::bounded_image::decode_photo(&bytes).ok()?;
            let (width, height) = (image.width() as f32, image.height() as f32);
            let shrink = (MOST_PICTURE[0] * scale / width)
                .min(MOST_PICTURE[1] * scale / height)
                .min(1.0);
            let size = [width, height].map(|side| (side * shrink).round().max(1.0));
            let radius = (10.0 * scale).min(size[0] / 2.0).min(size[1] / 2.0);
            let picture = bitmap(&self.target, &image, size.map(|side| side as u32), radius);
            self.preview.set(picture.ok()?).ok()?;
            Some(size.map(|side| side / scale))
        }

        fn brush(&self, fill: Color32) -> Result<ID2D1SolidColorBrush> {
            // SAFETY: a plain COM call on a live target.
            unsafe { self.target.CreateSolidColorBrush(&colour(fill), None) }
        }

        fn text(
            &self,
            text: &str,
            format: &IDWriteTextFormat,
            area: Area,
            fill: Color32,
        ) -> Result<()> {
            let text: Vec<u16> = text.encode_utf16().collect();
            let brush = self.brush(fill)?;
            // SAFETY: called between BeginDraw and EndDraw.
            unsafe {
                self.target.DrawText(
                    &text,
                    format,
                    &rect(area),
                    &brush,
                    D2D1_DRAW_TEXT_OPTIONS_CLIP | D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT,
                    DWRITE_MEASURING_MODE_NATURAL,
                );
            }
            Ok(())
        }

        fn plate(&self, area: Area, radius: f32, fill: Color32) -> Result<()> {
            let brush = self.brush(fill)?;
            let plate = D2D1_ROUNDED_RECT {
                rect: rect(area),
                radiusX: radius,
                radiusY: radius,
            };
            // SAFETY: called between BeginDraw and EndDraw.
            unsafe { self.target.FillRoundedRectangle(&plate, &brush) };
            Ok(())
        }

        fn image(&self, image: &ID2D1Bitmap, area: Area) {
            // SAFETY: called between BeginDraw and EndDraw.
            unsafe {
                self.target.DrawBitmap(
                    image,
                    Some(&rect(area)),
                    1.0,
                    D2D1_BITMAP_INTERPOLATION_MODE_LINEAR,
                    None,
                );
            }
        }

        fn draw(&self, state: &State) -> Result<()> {
            // SAFETY: the calls below draw between this and EndDraw.
            unsafe {
                self.target.BeginDraw();
                self.target.Clear(Some(&colour(state.card.look.card)));
            }
            let drawn = self.contents(state);
            // SAFETY: closes the BeginDraw above, also after an error.
            unsafe { self.target.EndDraw(None, None)? };
            drawn
        }

        fn contents(&self, state: &State) -> Result<()> {
            let (card, look) = (&state.card, &state.card.look);
            let formats = &self.formats;
            if let Some(logo) = &self.logo {
                self.image(logo, [PAD, 11.0, PAD + 18.0, 29.0]);
            }
            self.text(
                "ZapFast",
                &formats.small,
                [PAD + 26.0, 12.0, WIDTH - 48.0, 30.0],
                look.dim,
            )?;
            let circle = [PAD, HEADER, PAD + AVATAR, HEADER + AVATAR];
            if let Some(picture) = &self.picture {
                self.image(picture, circle);
            } else if card.initials {
                self.plate(circle, AVATAR / 2.0, look.avatar)?;
                self.text(
                    &crate::util::initials(&card.title),
                    &formats.initials,
                    circle,
                    look.text,
                )?;
            }
            let (left, right) = (self.beside(card), WIDTH - PAD);
            let layout = state.layout.get();
            self.text(
                &card.title,
                &formats.title,
                [left, HEADER - 4.0, right, HEADER + 17.0],
                look.text,
            )?;
            self.text(
                &card.body,
                &formats.body,
                [left, HEADER + BODY, right, HEADER + BODY + layout.text],
                look.secondary,
            )?;
            if let Some(preview) = self.preview.get() {
                self.image(preview, layout.picture());
            }
            for (part, area) in layout.parts() {
                let hovered = state.hover.get() == Some(part);
                let lit = |fill: Color32| {
                    if hovered {
                        crate::theme::blend(fill, look.text, 0.18)
                    } else {
                        fill
                    }
                };
                let (label, fill, ink) = match (part, &card.buttons) {
                    (Part::Close, _) => {
                        let ink = if hovered { look.text } else { look.secondary };
                        self.text("\u{d7}", &formats.initials, area, ink)?;
                        continue;
                    }
                    (Part::Accept, Buttons::Call(accept, _)) => {
                        (accept, look.accent, look.on_accent)
                    }
                    (Part::Decline, Buttons::Call(_, decline)) => {
                        (decline, look.danger, look.on_accent)
                    }
                    (
                        Part::Reply,
                        Buttons::Message {
                            reply: Some((reply, _)),
                            ..
                        },
                    ) => (reply, look.field, look.accent),
                    (
                        Part::Send,
                        Buttons::Message {
                            reply: Some((_, send)),
                            ..
                        },
                    ) => (send, look.accent, look.on_accent),
                    (Part::Read, Buttons::Message { read, .. }) => (read, look.field, look.text),
                    (Part::Mute, Buttons::Message { mute, .. }) => (mute, look.field, look.text),
                    _ => continue,
                };
                self.plate(area, BUTTON / 2.0, lit(fill))?;
                self.text(label, &formats.button, area, ink)?;
            }
            if layout.row == Row::Writing {
                self.plate(layout.field(), BUTTON / 2.0, look.field)?;
            }
            Ok(())
        }
    }

    /// The state of a popup's window, once it has one.
    ///
    /// # Safety
    /// `window` must be a popup of this thread: [`show`] owns the state and
    /// keeps it until after the window is destroyed.
    unsafe fn state<'a>(window: HWND) -> Option<&'a State> {
        // SAFETY: only `WM_NCCREATE` writes the value, with `show`'s state.
        unsafe { (GetWindowLongPtrW(window, GWLP_USERDATA) as *const State).as_ref() }
    }

    fn point(state: &State, lparam: LPARAM) -> (f32, f32) {
        let [x_low, x_high, y_low, y_high, ..] = lparam.0.to_le_bytes();
        let scale = state.scale.get();
        (
            f32::from(i16::from_le_bytes([x_low, x_high])) / scale,
            f32::from(i16::from_le_bytes([y_low, y_high])) / scale,
        )
    }

    unsafe extern "system" fn procedure(
        window: HWND,
        message: u32,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> LRESULT {
        // SAFETY: Windows calls this with a live window of this thread and
        // the arguments each message documents.
        unsafe {
            if message == WM_NCCREATE {
                let create = &*(lparam.0 as *const CREATESTRUCTW);
                SetWindowLongPtrW(window, GWLP_USERDATA, create.lpCreateParams as isize);
                return DefWindowProcW(window, message, wparam, lparam);
            }
            let Some(state) = state(window) else {
                return DefWindowProcW(window, message, wparam, lparam);
            };
            match message {
                WM_PAINT => {
                    let mut paint = PAINTSTRUCT::default();
                    BeginPaint(window, &mut paint);
                    if let Some(drawing) = state.drawing.get()
                        && let Err(error) = drawing.draw(state)
                    {
                        log::warn!("a popup was not drawn: {error}");
                    }
                    let _ = EndPaint(window, &paint);
                    LRESULT(0)
                }
                WM_ERASEBKGND => LRESULT(1),
                // Clicking a popup leaves the keyboard where it is; only
                // writing a reply takes it.
                WM_MOUSEACTIVATE if state.layout.get().row != Row::Writing => {
                    LRESULT(MA_NOACTIVATE as isize)
                }
                WM_MOUSEMOVE => {
                    let (x, y) = point(state, lparam);
                    let part = state.layout.get().at(x, y);
                    if state.hover.replace(Some(part)).is_none() {
                        let mut track = TRACKMOUSEEVENT {
                            cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
                            dwFlags: TME_LEAVE,
                            hwndTrack: window,
                            dwHoverTime: 0,
                        };
                        let _ = TrackMouseEvent(&mut track);
                    }
                    let _ = InvalidateRect(Some(window), None, false);
                    LRESULT(0)
                }
                WM_MOUSELEAVE => {
                    state.hover.set(None);
                    let _ = InvalidateRect(Some(window), None, false);
                    LRESULT(0)
                }
                WM_LBUTTONUP => {
                    let (x, y) = point(state, lparam);
                    state.clicked.set(Some(state.layout.get().at(x, y)));
                    LRESULT(0)
                }
                WM_CLOSE => {
                    state.clicked.set(Some(Part::Close));
                    LRESULT(0)
                }
                WM_CTLCOLOREDIT => {
                    let context = HDC(wparam.0 as *mut _);
                    SetTextColor(context, colorref(state.card.look.text));
                    SetBkColor(context, colorref(state.card.look.field));
                    LRESULT(state.field_brush.get().0 as isize)
                }
                _ => DefWindowProcW(window, message, wparam, lparam),
            }
        }
    }

    /// The popup's window, with what only its field uses.
    struct Window {
        window: HWND,
        field: Option<HWND>,
        font: HFONT,
        brush: HBRUSH,
        /// How far up it was last put, and how it was laid out.
        arranged: Option<(f32, Layout)>,
    }

    impl Drop for Window {
        fn drop(&mut self) {
            // SAFETY: made on this thread, and dropped before the state the
            // window points at. The field goes with its window, before the
            // font and brush it uses.
            unsafe {
                let _ = DestroyWindow(self.window);
                let _ = DeleteObject(self.font.into());
                let _ = DeleteObject(self.brush.into());
            }
        }
    }

    impl Window {
        fn open(state: &State, place: &Place) -> Result<Self> {
            let class = w!("ZapFastPopup");
            // SAFETY: the class is registered once per process (a second time
            // fails harmlessly), `state` outlives the window (`show` declares
            // it first), and every structure outlives its call.
            unsafe {
                let instance = GetModuleHandleW(None)?.into();
                RegisterClassW(&WNDCLASSW {
                    lpfnWndProc: Some(procedure),
                    hInstance: instance,
                    hCursor: LoadCursorW(None, IDC_ARROW)?,
                    lpszClassName: class,
                    ..Default::default()
                });
                let window = CreateWindowExW(
                    // A tool window stays out of the taskbar and Alt+Tab.
                    WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
                    class,
                    w!("ZapFast"),
                    WS_POPUP | WS_CLIPCHILDREN,
                    0,
                    0,
                    0,
                    0,
                    None,
                    None,
                    Some(instance),
                    Some(std::ptr::from_ref(state).cast()),
                )?;
                let look = &state.card.look;
                let scale = GetDpiForWindow(window).max(96) as f32 / 96.0;
                let mut opened = Self {
                    window,
                    field: None,
                    arranged: None,
                    font: CreateFontW(
                        -(14.0 * scale).round() as i32,
                        0,
                        0,
                        0,
                        FW_NORMAL.0 as i32,
                        0,
                        0,
                        0,
                        DEFAULT_CHARSET,
                        Default::default(),
                        Default::default(),
                        CLEARTYPE_QUALITY,
                        u32::from(FF_DONTCARE.0),
                        w!("Segoe UI"),
                    ),
                    brush: CreateSolidBrush(colorref(look.field)),
                };
                state.scale.set(scale);
                state.field_brush.set(opened.brush);
                // Windows 10 has neither, and shows a square card.
                let corners = DWMWCP_ROUND;
                let _ = DwmSetWindowAttribute(
                    window,
                    DWMWA_WINDOW_CORNER_PREFERENCE,
                    (&raw const corners).cast(),
                    size_of_val(&corners) as u32,
                );
                let edge = colorref(look.edge);
                let _ = DwmSetWindowAttribute(
                    window,
                    DWMWA_BORDER_COLOR,
                    (&raw const edge).cast(),
                    size_of_val(&edge) as u32,
                );
                let drawing = Drawing::new(window, &state.card, scale)?;
                state.layout.set(Layout {
                    text: drawing.body_height(&state.card)?,
                    ..state.layout.get()
                });
                state.drawing.set(drawing).ok();
                // A picture already downloaded is there from the start.
                state.take_preview();
                opened.arrange(state, place)?;
                let _ = ShowWindow(window, SW_SHOWNOACTIVATE);
                Ok(opened)
            }
        }

        /// Sizes the window for what it holds and puts it on top of the
        /// popups below it, whenever either changed.
        fn arrange(&mut self, state: &State, place: &Place) -> Result<()> {
            let layout = state.layout.get();
            let arranged = Some((place.above(layout.height()), layout));
            if self.arranged == arranged {
                return Ok(());
            }
            self.arranged = arranged;
            let scale = state.scale.get();
            let pixels = |points: f32| (points * scale).round() as i32;
            let (width, height) = (pixels(WIDTH), pixels(layout.height()));
            let mut desk = RECT::default();
            // SAFETY: this thread's live windows, and structures that outlive
            // their calls.
            unsafe {
                SystemParametersInfoW(
                    SPI_GETWORKAREA,
                    0,
                    Some((&raw mut desk).cast()),
                    SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
                )?;
                if let Some(drawing) = state.drawing.get() {
                    drawing.target.Resize(&D2D_SIZE_U {
                        width: width.unsigned_abs(),
                        height: height.unsigned_abs(),
                    })?;
                }
                let up = arranged.map_or(0.0, |(above, _)| above) + MARGIN;
                SetWindowPos(
                    self.window,
                    Some(HWND_TOPMOST),
                    desk.right - width - pixels(MARGIN),
                    (desk.bottom - height - pixels(up)).max(desk.top),
                    width,
                    height,
                    SWP_NOACTIVATE | SWP_SHOWWINDOW,
                )?;
                if let Some(field) = self.field {
                    let [left, top, right, _] = layout.field();
                    MoveWindow(
                        field,
                        pixels(left + 14.0),
                        pixels(top + 8.0),
                        pixels(right - left - 28.0),
                        pixels(BUTTON - 15.0),
                        true,
                    )?;
                }
                let _ = InvalidateRect(Some(self.window), None, false);
            }
            Ok(())
        }

        /// Turns the buttons into a field with the keyboard in it.
        fn write(&mut self, state: &State) -> Result<()> {
            let layout = Layout {
                row: Row::Writing,
                ..state.layout.get()
            };
            state.layout.set(layout);
            let scale = state.scale.get();
            let pixels = |points: f32| (points * scale).round() as i32;
            let [left, top, right, _] = layout.field();
            // SAFETY: a child of this thread's live window; the click on
            // Reply lets this process take the foreground.
            unsafe {
                let style = GetWindowLongPtrW(self.window, GWL_EXSTYLE);
                SetWindowLongPtrW(
                    self.window,
                    GWL_EXSTYLE,
                    style & !(WS_EX_NOACTIVATE.0 as isize),
                );
                let field = CreateWindowExW(
                    WINDOW_EX_STYLE(0),
                    w!("EDIT"),
                    PCWSTR::null(),
                    WS_CHILD | WS_VISIBLE | WINDOW_STYLE(ES_AUTOHSCROLL as u32),
                    pixels(left + 14.0),
                    pixels(top + 8.0),
                    pixels(right - left - 28.0),
                    pixels(BUTTON - 15.0),
                    Some(self.window),
                    None::<HMENU>,
                    None,
                    None,
                )?;
                SendMessageW(
                    field,
                    WM_SETFONT,
                    Some(WPARAM(self.font.0 as usize)),
                    Some(LPARAM(1)),
                );
                self.field = Some(field);
                let _ = SetForegroundWindow(self.window);
                let _ = SetFocus(Some(field));
                let _ = InvalidateRect(Some(self.window), None, false);
            }
            Ok(())
        }

        fn written(&self) -> Option<String> {
            let field = self.field?;
            // SAFETY: a live control of this thread; the buffer has room for
            // the text and its terminator.
            let text = unsafe {
                let length = usize::try_from(GetWindowTextLengthW(field)).ok()?;
                let mut buffer = vec![0_u16; length + 1];
                let read = usize::try_from(GetWindowTextW(field, &mut buffer)).ok()?;
                String::from_utf16_lossy(buffer.get(..read)?)
            };
            let text = text.trim();
            (!text.is_empty()).then(|| text.to_owned())
        }
    }

    /// Shows a popup and waits until it is answered, closed, over, or
    /// `withdrawn` says to take it back. `Ok(None)`: the screen already holds
    /// as many as fit.
    pub fn show(card: Card, mut withdrawn: impl FnMut() -> bool) -> Result<Option<Outcome>> {
        let calls = matches!(card.buttons, Buttons::Call(..));
        let Some(place) = Place::take(calls || card.stays) else {
            return Ok(None);
        };
        let stays = card.stays;
        let state = State {
            layout: Cell::new(Layout {
                row: match &card.buttons {
                    Buttons::None => Row::None,
                    Buttons::Call(..) => Row::Call,
                    Buttons::Message { reply, .. } => Row::Message {
                        reply: reply.is_some(),
                    },
                },
                text: 0.0,
                picture: [0.0; 2],
            }),
            card,
            hover: Cell::new(None),
            clicked: Cell::new(None),
            scale: Cell::new(1.0),
            field_brush: Cell::new(HBRUSH::default()),
            drawing: std::cell::OnceCell::new(),
        };
        let mut window = Window::open(&state, &place)?;
        let mut since = Instant::now();
        loop {
            let mut message = MSG::default();
            // SAFETY: this thread's own queue; `message` outlives the calls.
            unsafe {
                MsgWaitForMultipleObjects(None, false, 50, QS_ALLINPUT);
                while PeekMessageW(&mut message, None, 0, 0, PM_REMOVE).as_bool() {
                    if message.message == WM_KEYDOWN && Some(message.hwnd) == window.field {
                        let key = message.wParam.0;
                        if key == usize::from(VK_RETURN.0) {
                            state.clicked.set(Some(Part::Send));
                            continue;
                        }
                        if key == usize::from(VK_ESCAPE.0) {
                            state.clicked.set(Some(Part::Close));
                            continue;
                        }
                    }
                    let _ = TranslateMessage(&message);
                    DispatchMessageW(&message);
                }
            }
            match state.clicked.take() {
                Some(Part::Card) if state.layout.get().row != Row::Writing => {
                    return Ok(Some(Outcome::Opened));
                }
                Some(Part::Close) => return Ok(Some(Outcome::Closed)),
                Some(Part::Accept) => return Ok(Some(Outcome::Accepted)),
                Some(Part::Decline) => return Ok(Some(Outcome::Declined)),
                Some(Part::Read) => return Ok(Some(Outcome::Read)),
                Some(Part::Mute) => return Ok(Some(Outcome::Muted)),
                Some(Part::Reply) => window.write(&state)?,
                Some(Part::Send) => {
                    if let Some(text) = window.written() {
                        return Ok(Some(Outcome::Replied(text)));
                    }
                }
                Some(Part::Card) | None => {}
            }
            if state.take_preview() {
                since = Instant::now();
            }
            window.arrange(&state, &place)?;
            let writing = state.layout.get().row == Row::Writing;
            // A chat read elsewhere does not take a half-written reply away.
            if !writing && withdrawn() {
                return Ok(Some(Outcome::Withdrawn));
            }
            if writing || state.hover.get().is_some() {
                since = Instant::now();
            } else if !stays && since.elapsed() >= MESSAGE_STAYS {
                return Ok(Some(Outcome::Expired));
            }
        }
    }
}

#[cfg(windows)]
pub use windows_popup::{ToastEvent, ToastPicture, play_system_sound};

#[cfg(test)]
mod tests {
    use super::*;

    const OPEN: Rules = Rules {
        enabled: true,
        quiet: Some(false),
        banners: true,
        busy: false,
    };

    #[test]
    fn a_popup_of_ours_shows_only_where_windows_would_show_one() {
        assert_eq!(OPEN.delivery(), Delivery::Themed);
        let off = Rules {
            enabled: false,
            ..OPEN
        };
        assert_eq!(off.delivery(), Delivery::Off);
        for rules in [
            Rules {
                quiet: Some(true),
                ..OPEN
            },
            Rules {
                quiet: None,
                ..OPEN
            },
            Rules {
                banners: false,
                ..OPEN
            },
        ] {
            assert_eq!(rules.delivery(), Delivery::Native, "{rules:?}");
            let watching = Rules {
                busy: true,
                ..rules
            };
            assert_eq!(watching.delivery(), Delivery::Listed, "{watching:?}");
        }
    }

    #[test]
    fn our_sounds_keep_quiet_when_windows_does() {
        assert!(OPEN.sound());
        let silent = [
            Rules {
                enabled: false,
                ..OPEN
            },
            Rules {
                quiet: Some(true),
                ..OPEN
            },
            Rules { busy: true, ..OPEN },
        ];
        assert!(silent.iter().all(|rules| !rules.sound()));
        // The banners' switch says nothing about sounds.
        assert!(
            Rules {
                banners: false,
                ..OPEN
            }
            .sound()
        );
    }

    #[test]
    fn a_popup_takes_the_themes_colours_and_has_no_holes() {
        for palette in [Palette::dark(), Palette::light()] {
            let look = Look::of(&palette);
            assert_eq!(look.accent, palette.accent);
            assert_eq!(look.text, palette.text);
            for colour in [look.card, look.edge, look.field, look.avatar, look.dim] {
                assert_eq!(colour.a(), 255);
            }
        }
        assert_eq!(over(Color32::TRANSPARENT, Color32::RED), Color32::RED);
    }

    #[test]
    fn each_button_is_where_it_is_drawn() {
        let rows = [
            Row::None,
            Row::Call,
            Row::Message { reply: true },
            Row::Message { reply: false },
            Row::Writing,
        ];
        // A short line, and four lines above a picture.
        for (text, picture) in [(19.0, [0.0; 2]), (76.0, [200.0; 2])] {
            for row in rows {
                let layout = Layout { row, text, picture };
                for (part, [left, top, right, bottom]) in layout.parts() {
                    assert_eq!(
                        layout.at(f32::midpoint(left, right), f32::midpoint(top, bottom)),
                        part
                    );
                    assert!(left >= 0.0 && right <= WIDTH && bottom <= layout.height());
                    assert!(part == Part::Close || top >= layout.contents());
                }
                assert_eq!(layout.at(PAD + 60.0, HEADER + 10.0), Part::Card);
                assert!(layout.contents() >= HEADER + BODY + text + picture[1]);
            }
        }
        let writing = Layout {
            row: Row::Writing,
            text: 19.0,
            picture: [0.0; 2],
        };
        let [.., field_right, _] = writing.field();
        let send = writing.parts()[1].1;
        assert!(field_right < send[0], "the field stops before Send");
    }

    /// Shows the real popups, with made-up people, for a look at them:
    /// `ZAPFAST_POPUP_THEME=<palette.json> cargo test popup_preview -- --ignored`.
    #[cfg(windows)]
    #[test]
    #[ignore = "opens windows on the desktop"]
    fn popup_preview() {
        let palette = std::env::var("ZAPFAST_POPUP_THEME").map_or_else(
            |_| Palette::dark(),
            |path| {
                let json: serde_json::Value =
                    serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
                let mut palette = Palette::dark();
                let colour =
                    |name: &str| Color32::from_hex(json["colors"][name].as_str().unwrap()).unwrap();
                palette.window = colour("window");
                palette.surface = colour("surface");
                palette.surface_active = colour("surface_active");
                palette.text = colour("text");
                palette.secondary = colour("secondary");
                palette.dim = colour("dim");
                palette.accent = colour("accent");
                palette.on_accent = colour("on_accent");
                palette.danger = colour("danger");
                palette.bubble_out = colour("bubble_out");
                palette.details.edge = Some(colour("edge"));
                palette
            },
        );
        let look = Look::of(&palette);
        let message = || Buttons::Message {
            reply: Some(("Reply".into(), "Send".into())),
            read: "Mark as read".into(),
            mute: "Mute".into(),
        };
        let popups = [
            (
                "Grace Hopper",
                "Sticker",
                message(),
                std::env::var_os("ZAPFAST_POPUP_PICTURE").map(std::path::PathBuf::from),
            ),
            (
                "Alan Turing",
                "See you at eight? \u{1f389} I will bring the cake, and the other two are coming a little later, once the shop has closed. Shall I also bring something to drink, or do you have enough at home for everyone who said yes?",
                message(),
                None,
            ),
            (
                "Ada Lovelace",
                "Incoming video call",
                Buttons::Call("Accept".into(), "Decline".into()),
                None,
            ),
        ];
        let threads: Vec<_> = popups
            .into_iter()
            .map(|(title, body, buttons, preview)| {
                std::thread::sleep(std::time::Duration::from_millis(400));
                let card = Card {
                    preview: std::sync::Arc::new(std::sync::Mutex::new(preview)),
                    look,
                    title: title.into(),
                    body: body.into(),
                    picture: None,
                    initials: true,
                    buttons,
                    stays: true,
                };
                let until = std::time::Instant::now() + std::time::Duration::from_secs(8);
                std::thread::spawn(move || show(card, || std::time::Instant::now() > until))
            })
            .collect();
        for thread in threads {
            assert!(thread.join().unwrap().unwrap().is_some());
        }
    }

    /// Shows Windows' own popup, with a made-up person, for a look at it.
    #[cfg(windows)]
    #[test]
    #[ignore = "shows a notification on the desktop"]
    fn toast_preview() {
        let picture = std::env::var_os("ZAPFAST_POPUP_PICTURE")
            .and_then(|path| ToastPicture::new(std::path::Path::new(&path)));
        let text = ToastText {
            title: "Grace Hopper",
            body: "Sticker",
            picture: None,
            preview: picture.as_ref().map(ToastPicture::path),
            buttons: &Buttons::Message {
                reply: Some(("Reply".into(), "Send".into())),
                read: "Mark as read".into(),
                mute: "Mute".into(),
            },
            audible: false,
        };
        let toast = toast(&text, false).unwrap();
        std::thread::sleep(std::time::Duration::from_secs(6));
        toast.hide();
    }

    #[test]
    fn a_name_cannot_break_out_of_a_toast() {
        let toast = |title, body, buttons| {
            toast_xml(&ToastText {
                title,
                body,
                picture: None,
                preview: None,
                buttons: &buttons,
                audible: false,
            })
        };
        let xml = toast(
            "<b> & \"Ada\"",
            "a\u{0}\u{7}b",
            Buttons::Call("Yes".into(), "No".into()),
        );
        assert!(xml.contains("&lt;b&gt; &amp; &quot;Ada&quot;"));
        assert!(xml.contains("<text>ab</text>"));
        assert!(xml.contains("scenario=\"incomingCall\""));
        assert!(xml.contains("arguments=\"accept\"") && xml.contains("arguments=\"decline\""));
        let plain = toast("Ada", "Hi", Buttons::None);
        assert!(!plain.contains("scenario") && !plain.contains("<action "));
        let message = |reply| {
            let buttons = Buttons::Message {
                reply,
                read: "Read".into(),
                mute: "Mute".into(),
            };
            toast("Ada", "Hi", buttons)
        };
        let answered = message(Some(("Reply".into(), "Send".into())));
        assert!(
            answered.contains("<input id=\"text\"") && answered.contains("arguments=\"reply\"")
        );
        let marked = message(None);
        assert!(!marked.contains("<input") && !marked.contains("arguments=\"reply\""));
        assert!(marked.contains("arguments=\"read\"") && marked.contains("arguments=\"mute\""));
    }
}
