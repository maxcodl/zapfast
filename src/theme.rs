//! Colors, typography, icons, and base widgets.
//!
//! The UI uses Inter's font weights and Lucide icons. [`Palette`] holds all
//! light and dark theme colors.

pub mod icons;
pub mod shipped;
pub mod typeface;

use crate::bidi::{PainterExt as _, ResponseExt as _};
use egui::{Color32, CornerRadius, Response, Sense, Stroke, Vec2};

/// A local JSON palette, known by its filename in the themes directory.
pub type CustomTheme = fastframe_theme::CustomTheme<Palette>;

/// The palettes Settings offers: local files, the shared presets, and on
/// Linux the live Omarchy palette.
pub type Catalog = fastframe_theme::Catalog<Palette>;

/// What a normal launch adds to the catalogue. Demos and tests leave it out
/// and stay isolated from the desktop and its files.
pub const DESKTOP_THEMES: fastframe_theme::DesktopThemes = fastframe_theme::DesktopThemes {
    slug: "zapfast",
    omarchy_template: include_str!("../contrib/omarchy/zapfast.json.tpl"),
    // Every template ZapFast shipped before, so an untouched copy installed
    // by an older release is replaced with the current one.
    omarchy_previous_templates: &[include_str!(
        "../contrib/omarchy/previous/zapfast-1.json.tpl"
    )],
    presets: true,
};

/// The shared palettes, as ZapFast reads them.
pub fn presets() -> impl Iterator<Item = CustomTheme> {
    fastframe_theme::presets::themes::<Palette>()
}

#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Palette {
    #[serde(skip)]
    pub shape: Shape,
    /// Missing from palettes cached in settings by older versions.
    #[serde(default)]
    pub details: Details,
    pub dark: bool,
    pub window: Color32,
    pub panel: Color32,
    pub surface: Color32,
    pub surface_hover: Color32,
    pub surface_active: Color32,
    pub outline: Color32,
    pub text: Color32,
    pub secondary: Color32,
    pub dim: Color32,
    pub accent: Color32,
    pub accent_hover: Color32,
    pub on_accent: Color32,
    pub danger: Color32,
    pub warning: Color32,
    pub overlay: Color32,
    pub shadow: Color32,
    /// Conversation background behind message bubbles.
    pub chat: Color32,
    /// Incoming message bubble.
    pub bubble_in: Color32,
    /// Outgoing message bubble.
    pub bubble_out: Color32,
    pub link: Color32,
    /// Read-receipt blue.
    pub read: Color32,
    /// The outline around focused controls and the field being typed in.
    /// Unset, it follows `accent`; read it through [`Palette::focus`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub focus: Option<Color32>,
    /// How message bubbles are shaped. Neither palette files nor the copy
    /// of a palette cached in settings can set it, so custom themes keep
    /// WhatsApp's: only the built-in Messages palettes choose another.
    #[serde(skip)]
    pub bubbles: BubbleStyle,
}

/// Colours a theme may set for one detail each. Unset, a detail is drawn with
/// the colour its method on [`Palette`] works out from the others.
#[derive(Clone, Copy, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Details {
    pub edge: Option<Color32>,
    pub heard: Option<Color32>,
    pub spotlight: Option<Color32>,
    pub close: Option<Color32>,
    pub unheard: Option<Color32>,
    pub voice_bars: Option<Color32>,
    pub hd: Option<Color32>,
    pub hd_text: Option<Color32>,
    pub reply: Option<Color32>,
    pub unread: Option<Color32>,
    pub preview_icon: Option<Color32>,
    pub doodles: Option<Color32>,
    pub status: Option<Color32>,
}

/// The shape of message bubbles.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum BubbleStyle {
    /// Softly rounded, lifted by a shadow, with a tail at the top of a run.
    #[default]
    WhatsApp,
    /// As macOS Messages draws them: rounder, flat, with a curled tail under
    /// the last message of a run.
    Messages,
    /// Rounder than WhatsApp's, with a softer shadow and no tail. Nothing
    /// chooses it now: see [`Palette::softened`].
    Soft,
}

/// Up to twice as round as drawn by default.
pub const MAX_ROUNDNESS: u8 = 200;
/// The roundest corner of a square sticker, in points.
pub const MAX_STICKER_CORNER: u8 = 60;

/// What the person chose about shapes, carried with the colours to whatever
/// is drawn with them. No part of a theme file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Shape {
    /// The faint light along the top of raised surfaces.
    pub edge_lines: bool,
    /// Corner radii, in percent of their default.
    pub roundness: u8,
    /// The corner radius of square stickers, in points.
    pub sticker_corner: u8,
}

impl Default for Shape {
    fn default() -> Self {
        Self {
            edge_lines: true,
            roundness: 100,
            sticker_corner: 12,
        }
    }
}

impl Palette {
    /// A corner radius of `radius` points by default, as round as chosen.
    pub fn rounded(&self, radius: f32) -> f32 {
        radius * f32::from(self.shape.roundness) / 100.0
    }

    pub fn dark() -> Self {
        Self {
            shape: Shape::default(),
            details: Details::default(),
            dark: true,
            window: Color32::from_rgb(0x0b, 0x14, 0x1a),
            panel: Color32::from_rgb(0x11, 0x1b, 0x21),
            surface: Color32::from_rgb(0x20, 0x2c, 0x33),
            surface_hover: Color32::from_rgb(0x2a, 0x39, 0x42),
            surface_active: Color32::from_rgb(0x35, 0x44, 0x4d),
            outline: Color32::from_rgb(0x22, 0x2d, 0x34),
            text: Color32::from_rgb(0xe9, 0xed, 0xef),
            // Secondary and dim text reach WCAG AA (4.5:1) on the window,
            // panel, surface, and menu colours.
            secondary: Color32::from_rgb(0x97, 0xa5, 0xae),
            dim: Color32::from_rgb(0x8a, 0x98, 0x9f),
            accent: Color32::from_rgb(0x00, 0xa8, 0x84),
            accent_hover: Color32::from_rgb(0x06, 0xcf, 0x9c),
            on_accent: Color32::from_rgb(0x0b, 0x14, 0x1a),
            danger: Color32::from_rgb(0xf1, 0x5c, 0x6d),
            warning: Color32::from_rgb(0xff, 0xd2, 0x79),
            overlay: Color32::from_rgb(0x23, 0x31, 0x38),
            shadow: Color32::from_black_alpha(140),
            chat: Color32::from_rgb(0x0b, 0x14, 0x1a),
            bubble_in: Color32::from_rgb(0x20, 0x2c, 0x33),
            bubble_out: Color32::from_rgb(0x00, 0x5c, 0x4b),
            link: Color32::from_rgb(0x53, 0xbd, 0xeb),
            read: Color32::from_rgb(0x53, 0xbd, 0xeb),
            focus: None,
            bubbles: BubbleStyle::WhatsApp,
        }
    }

    /// A dark theme in the neutral greys of macOS, with bubbles shaped and
    /// coloured as a default Mac's Messages draws them: others' in its grey,
    /// yours in iMessage blue with white text, shaded down the view. The
    /// accent is the system blue, as on the Mac.
    pub fn messages() -> Self {
        Self {
            shape: Shape::default(),
            details: Details::default(),
            dark: true,
            window: Color32::from_rgb(0x1e, 0x1e, 0x1e),
            panel: Color32::from_rgb(0x26, 0x26, 0x27),
            surface: Color32::from_rgb(0x32, 0x32, 0x34),
            surface_hover: Color32::from_rgb(0x3a, 0x3a, 0x3c),
            surface_active: Color32::from_rgb(0x46, 0x46, 0x49),
            outline: Color32::from_rgb(0x38, 0x38, 0x3a),
            text: Color32::from_rgb(0xf5, 0xf5, 0xf7),
            secondary: Color32::from_rgb(0xae, 0xae, 0xb2),
            dim: Color32::from_rgb(0xa4, 0xa4, 0xa9),
            // `NSColor.systemBlue` in Dark Aqua, lightening on hover to
            // Messages' own lighter blue, white on it as on the Mac.
            accent: Color32::from_rgb(0x00, 0x91, 0xff),
            accent_hover: Color32::from_rgb(0x40, 0x9c, 0xff),
            on_accent: Color32::WHITE,
            danger: Color32::from_rgb(0xff, 0x45, 0x3a),
            warning: Color32::from_rgb(0xff, 0xd6, 0x0a),
            overlay: Color32::from_rgb(0x2c, 0x2c, 0x2e),
            shadow: Color32::from_black_alpha(150),
            chat: Color32::from_rgb(0x1e, 0x1e, 0x1e),
            bubble_in: MESSAGES_GRAY_DARK,
            bubble_out: MESSAGES_BLUE_DARK[0],
            link: Color32::from_rgb(0x64, 0xd2, 0xff),
            read: Color32::from_rgb(0x64, 0xd2, 0xff),
            focus: None,
            bubbles: BubbleStyle::Messages,
        }
    }

    /// The Messages theme in macOS's light greys, with Messages' light grey
    /// and its light iMessage blue, white text on it.
    pub fn messages_light() -> Self {
        Self {
            shape: Shape::default(),
            details: Details::default(),
            dark: false,
            window: Color32::WHITE,
            panel: Color32::from_rgb(0xf2, 0xf2, 0xf4),
            surface: Color32::from_rgb(0xe8, 0xe8, 0xea),
            surface_hover: Color32::from_rgb(0xde, 0xde, 0xe0),
            surface_active: Color32::from_rgb(0xd1, 0xd1, 0xd6),
            outline: Color32::from_rgb(0xd8, 0xd8, 0xdc),
            text: Color32::from_rgb(0x1d, 0x1d, 0x1f),
            secondary: Color32::from_rgb(0x5e, 0x5e, 0x63),
            dim: Color32::from_rgb(0x64, 0x64, 0x69),
            // `NSColor.systemBlue` in Aqua, deepening on hover to the
            // Mac's own deeper blue, `NSColor.linkColor`.
            accent: Color32::from_rgb(0x00, 0x88, 0xff),
            accent_hover: Color32::from_rgb(0x00, 0x68, 0xda),
            on_accent: Color32::WHITE,
            danger: Color32::from_rgb(0xd7, 0x00, 0x15),
            warning: Color32::from_rgb(0xa0, 0x5a, 0x00),
            overlay: Color32::WHITE,
            shadow: Color32::from_black_alpha(LIGHT_SHADOW_ALPHA),
            chat: Color32::WHITE,
            bubble_in: MESSAGES_GRAY_LIGHT,
            bubble_out: MESSAGES_BLUE_LIGHT[0],
            link: Color32::from_rgb(0x00, 0x66, 0xcc),
            read: Color32::from_rgb(0x00, 0x66, 0xcc),
            focus: None,
            bubbles: BubbleStyle::Messages,
        }
    }

    pub fn light() -> Self {
        Self {
            shape: Shape::default(),
            details: Details::default(),
            dark: false,
            window: Color32::from_rgb(0xf0, 0xf2, 0xf5),
            panel: Color32::from_rgb(0xff, 0xff, 0xff),
            surface: Color32::from_rgb(0xf0, 0xf2, 0xf5),
            surface_hover: Color32::from_rgb(0xe6, 0xe9, 0xec),
            surface_active: Color32::from_rgb(0xd9, 0xdd, 0xe1),
            outline: Color32::from_rgb(0xe9, 0xed, 0xef),
            text: Color32::from_rgb(0x11, 0x1b, 0x21),
            // Secondary and dim text reach WCAG AA (4.5:1) on the window,
            // panel, surface, chat, and menu colours. The accent is the green
            // WhatsApp uses in its light theme, readable as text on white and
            // under white button labels.
            secondary: Color32::from_rgb(0x51, 0x5f, 0x67),
            dim: Color32::from_rgb(0x63, 0x6b, 0x72),
            accent: Color32::from_rgb(0x00, 0x80, 0x69),
            accent_hover: Color32::from_rgb(0x00, 0x6e, 0x5a),
            on_accent: Color32::WHITE,
            danger: Color32::from_rgb(0xea, 0x00, 0x38),
            warning: Color32::from_rgb(0xa0, 0x6b, 0x00),
            overlay: Color32::from_rgb(0xff, 0xff, 0xff),
            shadow: Color32::from_black_alpha(LIGHT_SHADOW_ALPHA),
            chat: Color32::from_rgb(0xef, 0xea, 0xe2),
            bubble_in: Color32::from_rgb(0xff, 0xff, 0xff),
            bubble_out: Color32::from_rgb(0xd9, 0xfd, 0xd3),
            link: Color32::from_rgb(0x02, 0x7e, 0xb5),
            // The lighter blue vanished on the green outgoing bubble.
            read: Color32::from_rgb(0x02, 0x7e, 0xb5),
            focus: None,
            bubbles: BubbleStyle::WhatsApp,
        }
    }

    /// The palette as the window draws it: WhatsApp-style bubbles are Soft.
    pub fn softened(self) -> Self {
        Self {
            bubbles: match self.bubbles {
                BubbleStyle::WhatsApp => BubbleStyle::Soft,
                other => other,
            },
            ..self
        }
    }

    /// The two ends of the gradient your own bubbles run through in the
    /// Messages style, top of the view to bottom: ChatKit draws them with a
    /// dynamic gradient (`CKUIBehavior.shouldUseDynamicGradient`, on for the
    /// Mac). [`Palette::bubble_out`] is the top, the lighter end, against
    /// which the text on the bubble is checked. `None` elsewhere.
    pub fn bubble_out_gradient(&self) -> Option<(Color32, Color32)> {
        (self.bubbles == BubbleStyle::Messages).then(|| {
            let [_, bottom] = if self.dark {
                MESSAGES_BLUE_DARK
            } else {
                MESSAGES_BLUE_LIGHT
            };
            (self.bubble_out, bottom)
        })
    }

    /// Whether this is the Messages theme's glass: a frosted header, glass
    /// pills and tints, on every platform. Whether the desktop also shows
    /// through the window is [`crate::backdrop::active`].
    pub fn vibrant(&self) -> bool {
        self.bubbles == BubbleStyle::Messages
    }

    /// The chat list's background. Over a window's material it only darkens
    /// it a little; without one, it is the panel's own colour.
    pub fn sidebar(&self) -> Color32 {
        if self.vibrant() && crate::backdrop::active() {
            self.panel.gamma_multiply(SIDEBAR_TINT)
        } else {
            self.panel
        }
    }

    /// The navigation rail's background: the chat list's, one shade darker,
    /// so the two read as separate columns without a line between them. A
    /// translucent sidebar darkens the same way, with a little more of it
    /// opaque.
    pub fn rail(&self) -> Color32 {
        let sidebar = self.sidebar();
        let shade = if self.dark {
            DARK_RAIL_SHADE
        } else {
            RAIL_SHADE
        };
        let keep = 1.0 - shade;
        let channel = |value: u8| (f32::from(value) * keep).round() as u8;
        Color32::from_rgba_premultiplied(
            channel(sidebar.r()),
            channel(sidebar.g()),
            channel(sidebar.b()),
            (f32::from(sidebar.a()) + (255.0 - f32::from(sidebar.a())) * shade).round() as u8,
        )
    }

    /// The conversation's background on a vibrant theme: mostly `color`,
    /// with a little of the material behind the window showing through.
    pub fn vibrant_chat(&self, color: Color32) -> Color32 {
        color.gamma_multiply(CHAT_TINT)
    }

    /// The veil of a vibrant header over the frosted messages under it, a
    /// light one: its name and buttons sit on pills of their own.
    pub fn vibrant_header(&self, color: Color32) -> Color32 {
        // A light veil over dark content reads as fog where a dark one
        // reads as shade, so the light palette's is thinner.
        color.gamma_multiply(if self.dark {
            HEADER_TINT
        } else {
            LIGHT_HEADER_TINT
        })
    }

    /// A glass pill under a vibrant header's name or buttons: much more of
    /// `color` than the veil, so text on it reads over any picture.
    pub fn vibrant_pill(&self, color: Color32) -> Color32 {
        // White glass reads as an opaque box well before dark glass does.
        color.gamma_multiply(if self.dark {
            PILL_TINT
        } else {
            LIGHT_PILL_TINT
        })
    }

    /// A see-through tint of the text colour, for surfaces over a vibrant
    /// window's material: white in a dark palette and black in a light one,
    /// `strength` of the way to opaque, so the blur shows through.
    pub fn tint(&self, strength: f32) -> Color32 {
        let [r, g, b, _] = self.text.to_srgba_unmultiplied();
        Color32::from_rgba_unmultiplied(r, g, b, (strength * 255.0).round() as u8)
    }

    /// Glass: what floats over a vibrant conversation, such as the header's
    /// pills, the composer and the day chips.
    pub fn glass(&self) -> Color32 {
        self.vibrant_pill(self.chat)
    }

    /// The faint edge around glass.
    pub fn glass_edge(&self) -> Stroke {
        Stroke::new(1.0, self.text.gamma_multiply(0.08))
    }

    /// The colour of focus outlines: the theme's `focus`, or its accent.
    pub fn focus(&self) -> Color32 {
        self.focus.unwrap_or(self.accent)
    }

    /// The ring around a focused control filled with `fill`. On an accent
    /// fill, such as a primary button, any focus colour could vanish into
    /// it, so the ring takes the colour drawn on the accent instead.
    pub fn focus_ring(&self, fill: Color32) -> Color32 {
        if fill == self.accent {
            self.on_accent
        } else {
            self.focus()
        }
    }

    /// The palette for a message bubble's contents. Secondary and dim text,
    /// and the read ticks, move toward the text colour just far enough to
    /// stay readable on the bubble: a grey that reads on the panel can vanish
    /// on the outgoing bubble. Works for custom themes as well.
    pub fn on_bubble(&self, own: bool) -> Self {
        let fill = if own { self.bubble_out } else { self.bubble_in };
        // Buttons and icons inside a bubble tint it with the accent, which in
        // Messages is the bubble's own blue: draw them white on your own.
        let own_messages = own && self.bubbles == BubbleStyle::Messages;
        // Light Messages draws your own bubble saturated, with white on it.
        if own_messages && !self.dark {
            let soft = Color32::WHITE.lerp_to_gamma(fill, 0.2);
            return Self {
                text: Color32::WHITE,
                secondary: readable_on(fill, soft, Color32::WHITE, 4.5),
                dim: readable_on(fill, soft, Color32::WHITE, 4.5),
                link: Color32::WHITE,
                read: Color32::WHITE,
                // Cards inside the bubble wash it with the window colour,
                // and buttons tint it with the accent: darker blue and white
                // keep both visible under white text.
                window: fill.lerp_to_gamma(Color32::BLACK, 0.55),
                accent: Color32::WHITE,
                accent_hover: Color32::WHITE,
                on_accent: fill,
                ..*self
            };
        }
        let (accent, on_accent) = if own_messages {
            (Color32::WHITE, fill)
        } else {
            (self.accent, self.on_accent)
        };
        Self {
            secondary: readable_on(fill, self.secondary, self.text, 4.5),
            dim: readable_on(fill, self.dim, self.text, 4.5),
            // Icons need 3:1 (WCAG 1.4.11).
            read: readable_on(fill, self.read, self.text, 3.0),
            details: Details {
                heard: self
                    .details
                    .heard
                    .map(|heard| readable_on(fill, heard, self.text, 3.0)),
                unheard: self
                    .details
                    .unheard
                    .map(|unheard| readable_on(fill, unheard, self.text, 3.0)),
                ..self.details
            },
            accent,
            accent_hover: if own_messages {
                accent
            } else {
                self.accent_hover
            },
            on_accent,
            // The palette's cyan all but vanishes on the blue; white, as in
            // the light palette and in Messages, stands out.
            link: if own_messages {
                Color32::WHITE
            } else {
                self.link
            },
            ..*self
        }
    }

    /// The soft shadow that lifts message bubbles and date chips off the
    /// wallpaper: two points down with a short blur, a little denser than
    /// the palette's own shadow colour, so custom themes steer it. A shadow
    /// alone barely darkens a dark chat; [`Palette::raised_edge`] lights
    /// the top as well.
    pub fn bubble_shadow(&self) -> egui::epaint::Shadow {
        egui::epaint::Shadow {
            offset: [0, 2],
            blur: 6,
            spread: 0,
            color: denser(self.lift_shadow(), SHADOW_DENSITY),
        }
    }

    /// The shadow under a surface that floats over the window for a moment:
    /// menus, toasts, the emoji picker, and egui's own popups.
    pub fn float_shadow(&self) -> egui::epaint::Shadow {
        egui::epaint::Shadow {
            offset: [0, 6],
            blur: 20,
            spread: 0,
            color: self.shadow,
        }
    }

    /// The deeper shadow under a modal surface that holds the window until
    /// it closes: dialogs, the update dialog, and the image preview.
    pub fn modal_shadow(&self) -> egui::epaint::Shadow {
        egui::epaint::Shadow {
            offset: [0, 12],
            blur: 40,
            spread: 0,
            color: self.shadow,
        }
    }

    /// The palette's shadow colour, no heavier than the light theme's: a
    /// dark palette's own shadow is meant for popups and menus, and under
    /// every bubble it weighed on an otherwise flat theme.
    pub fn lift_shadow(&self) -> Color32 {
        let [r, g, b, a] = self.shadow.to_srgba_unmultiplied();
        Color32::from_rgba_unmultiplied(r, g, b, a.min(LIGHT_SHADOW_ALPHA))
    }

    /// The faint light along the top edge of a raised surface of colour
    /// `fill`. In a dark theme the fill moves a little toward the text
    /// colour, so it follows every dark palette, mid-dark ones included; in
    /// a light one, where the text is dark, it moves toward white instead,
    /// which shows on tinted surfaces and vanishes on white ones.
    pub fn raised_edge(&self, fill: Color32) -> Color32 {
        if !self.shape.edge_lines {
            return fill;
        }
        if let Some(edge) = self.details.edge {
            return edge;
        }
        if self.dark {
            fill.lerp_to_gamma(self.text, DARK_EDGE_TINT)
        } else {
            fill.lerp_to_gamma(Color32::WHITE, LIGHT_EDGE_TINT)
        }
    }

    /// A voice message that was heard: the read ticks' colour.
    pub fn heard(&self) -> Color32 {
        self.details.heard.unwrap_or(self.read)
    }

    /// A voice message nobody has heard yet, or `fallback` where the theme
    /// names no colour for it.
    pub fn unheard(&self, fallback: Color32) -> Color32 {
        self.details.unheard.unwrap_or(fallback)
    }

    /// The bars of a voice message that are not played yet.
    pub fn voice_bars(&self) -> Color32 {
        self.details
            .voice_bars
            .unwrap_or_else(|| self.secondary.gamma_multiply(0.45))
    }

    /// The HD mark on a picture, and its letters. It lies on photos, which
    /// no palette colours, so by default it is white on dark in every theme.
    pub fn hd(&self) -> (Color32, Color32) {
        (
            self.details.hd.unwrap_or(Color32::from_black_alpha(140)),
            self.details.hd_text.unwrap_or(Color32::WHITE),
        )
    }

    /// The box around a quoted message.
    pub fn reply(&self) -> Color32 {
        self.details
            .reply
            .unwrap_or_else(|| self.window.gamma_multiply(0.35))
    }

    /// An unread count and what is written on it. A muted chat's stays dim.
    pub fn unread(&self, muted: bool) -> (Color32, Color32) {
        match self.details.unread {
            _ if muted => (self.dim, self.on_accent),
            Some(fill) => (fill, self.most_readable_on(fill)),
            None => (self.accent, self.on_accent),
        }
    }

    /// What a status's picture or video lies on, the chat background unless
    /// the theme names a colour, and a palette whose text reads there.
    pub fn status(&self) -> (Color32, Self) {
        let fill = self.details.status.unwrap_or(self.chat);
        let palette = if contrast(self.text, fill) >= 4.5 {
            *self
        } else if self.dark {
            Self::light()
        } else {
            Self::dark()
        };
        (fill, palette)
    }

    /// The window's or the text's colour, whichever reads best on `fill`.
    fn most_readable_on(&self, fill: Color32) -> Color32 {
        if contrast(self.window, fill) >= contrast(self.text, fill) {
            self.window
        } else {
            self.text
        }
    }

    /// The light under the pointer on a chat row, at its brightest.
    pub fn spotlight(&self) -> Color32 {
        self.details
            .spotlight
            .unwrap_or_else(|| self.text.gamma_multiply(0.07))
    }

    /// The window's Close button under the pointer, and its icon there.
    pub fn close(&self) -> (Color32, Color32) {
        let fill = self.details.close.unwrap_or(self.danger);
        (fill, self.most_readable_on(fill))
    }

    /// Group-sender color derived from the avatar hue.
    pub fn sender(&self, hue: f32) -> Color32 {
        if self.dark {
            hsl(hue, 0.6, 0.68)
        } else {
            hsl(hue, 0.65, 0.38)
        }
    }

    /// Avatar background derived from the chat hue.
    pub fn avatar(&self, hue: f32) -> Color32 {
        let (saturation, lightness) = if self.dark {
            (0.38, 0.42)
        } else {
            (0.45, 0.62)
        };
        hsl(hue, saturation, lightness)
    }
}

impl fastframe_theme::Palette for Palette {
    fn base(base: fastframe_theme::Base) -> Self {
        match base {
            fastframe_theme::Base::Dark => Self::dark(),
            fastframe_theme::Base::Light => Self::light(),
        }
    }

    fn set(&mut self, name: &str, color: Color32) -> bool {
        match name {
            "window" => self.window = color,
            "panel" => self.panel = color,
            "surface" => self.surface = color,
            "surface_hover" => self.surface_hover = color,
            "surface_active" => self.surface_active = color,
            "outline" => self.outline = color,
            "text" => self.text = color,
            "secondary" => self.secondary = color,
            "dim" => self.dim = color,
            "accent" => self.accent = color,
            "accent_hover" => self.accent_hover = color,
            "on_accent" => self.on_accent = color,
            "danger" => self.danger = color,
            "warning" => self.warning = color,
            "overlay" => self.overlay = color,
            "shadow" => self.shadow = color,
            "chat" => self.chat = color,
            "bubble_in" => self.bubble_in = color,
            "bubble_out" => self.bubble_out = color,
            "link" => self.link = color,
            "read" => self.read = color,
            "edge" => self.details.edge = Some(color),
            "heard" => self.details.heard = Some(color),
            "spotlight" => self.details.spotlight = Some(color),
            "close" => self.details.close = Some(color),
            "unheard" => self.details.unheard = Some(color),
            "voice_bars" => self.details.voice_bars = Some(color),
            "hd" => self.details.hd = Some(color),
            "hd_text" => self.details.hd_text = Some(color),
            "reply" => self.details.reply = Some(color),
            "unread" => self.details.unread = Some(color),
            "preview_icon" => self.details.preview_icon = Some(color),
            "doodles" => self.details.doodles = Some(color),
            "status" => self.details.status = Some(color),
            "focus" => self.focus = Some(color),
            _ => return false,
        }
        true
    }

    /// Spotifast palettes share the sixteen interface colours. Derive the
    /// chat-only colours when importing one, while keeping explicit ZapFast
    /// overrides.
    fn derive(&mut self, given: &std::collections::BTreeSet<&str>) {
        if given.contains("window") && !given.contains("chat") {
            self.chat = self.window;
        }
        // Bubbles stand a little further from the chat than the interface's
        // surfaces do, keeping text on them at 4.5:1 in every shared palette.
        if given.contains("surface") && !given.contains("bubble_in") {
            self.bubble_in = self.surface.lerp_to_gamma(self.text, 0.05);
        }
        if given.contains("accent") {
            if !given.contains("bubble_out") {
                // Less of the accent where that much would leave the text
                // under 4.5:1 (Catppuccin Frappe's mauve).
                let mut tint = 0.24;
                self.bubble_out = self.surface.lerp_to_gamma(self.accent, tint);
                while tint > 0.1 && contrast(self.text, self.bubble_out) < 4.5 {
                    tint -= 0.02;
                    self.bubble_out = self.surface.lerp_to_gamma(self.accent, tint);
                }
            }
            if !given.contains("link") {
                self.link = self.accent;
            }
            if !given.contains("read") {
                self.read = self.accent;
            }
        }
        if given.contains("panel") && !given.contains("overlay") {
            self.overlay = self.panel;
        }
    }
}

/// How strong the tint of a field over a vibrant window is, and of a row
/// under the pointer and a selected one.
pub const TINT_FIELD: f32 = 0.08;
pub const TINT_HOVER: f32 = 0.06;
pub const TINT_SELECTED: f32 = 0.12;
// Messages' balloon colours, as ChatKit's asset catalogue defines them
// (`/System/iOSSupport/System/Library/PrivateFrameworks/ChatKit.framework/
// Resources/Assets.car`, macOS 27 build 26A428, `assetutil --info`) and
// `CKUITheme` resolves them for light and dark. Others' balloons are
// `gray_balloonColors`, flat. Your own are iMessage blue, `blue_balloonColors`
// (`CKBlueBalloonColor0` to `CKBlueBalloonColor1`) in their default
// appearances, as a Mac with default settings draws them. White text on
// them is Apple's choice and falls short of WCAG AA (about 1.9:1 at the
// light top, 3.3:1 at the dark bottom); see `own_messages_bubbles_follow_apple`.
/// Messages' grey for others' balloons in the light appearance.
pub const MESSAGES_GRAY_LIGHT: Color32 = Color32::from_rgb(0xe9, 0xe9, 0xeb);
/// Messages' grey for others' balloons in the dark appearance.
pub const MESSAGES_GRAY_DARK: Color32 = Color32::from_rgb(0x3b, 0x3b, 0x3d);
/// iMessage blue, top and bottom, in the light appearance.
pub const MESSAGES_BLUE_LIGHT: [Color32; 2] = [
    Color32::from_rgb(0x5a, 0xc8, 0xfa),
    Color32::from_rgb(0x00, 0x88, 0xff),
];
/// iMessage blue, top and bottom, in the dark appearance.
pub const MESSAGES_BLUE_DARK: [Color32; 2] = [
    Color32::from_rgb(0x40, 0x9c, 0xff),
    Color32::from_rgb(0x00, 0x91, 0xff),
];

/// How opaque a vibrant theme's header is over the messages under it.
const HEADER_TINT: f32 = 0.3;
/// The same in a light palette, where a veil over dark content reads as fog.
const LIGHT_HEADER_TINT: f32 = 0.2;
/// How opaque the glass pills under a vibrant header's name and buttons are.
const PILL_TINT: f32 = 0.72;
/// The same in a light palette.
const LIGHT_PILL_TINT: f32 = 0.5;
/// How opaque a vibrant theme's conversation background is.
const CHAT_TINT: f32 = 0.82;
/// How much of the panel colour tints a vibrant sidebar.
const SIDEBAR_TINT: f32 = 0.35;
/// How much black the rail lays over the chat list's colour in a light
/// palette.
const RAIL_SHADE: f32 = 0.05;
/// The same in a dark palette, whose panel is already near black.
const DARK_RAIL_SHADE: f32 = 0.22;
/// How much denser than the palette's shadow colour a bubble's shadow is.
const SHADOW_DENSITY: f32 = 1.04;
/// How far a dark theme's raised edge moves from the surface toward the text.
const DARK_EDGE_TINT: f32 = 0.128;
/// The light palette's shadow opacity, the most a raised surface casts.
const LIGHT_SHADOW_ALPHA: u8 = 50;
/// How far a light theme's raised edge moves from the surface toward white.
const LIGHT_EDGE_TINT: f32 = 0.48;
/// How thick the raised edge is, in points.
pub const RAISED_EDGE: f32 = 1.0;

/// `color` with its opacity scaled by `factor`, up to opaque.
fn denser(color: Color32, factor: f32) -> Color32 {
    let [r, g, b, a] = color.to_srgba_unmultiplied();
    let alpha = (f32::from(a) * factor).round().clamp(0.0, 255.0) as u8;
    Color32::from_rgba_unmultiplied(r, g, b, alpha)
}

/// Converts HSL to color bytes for non-egui drawing.
pub fn hsl_rgb(hue: f32, saturation: f32, lightness: f32) -> [u8; 3] {
    let color = hsl(hue, saturation, lightness);
    [color.r(), color.g(), color.b()]
}

fn hsl(hue: f32, saturation: f32, lightness: f32) -> Color32 {
    let chroma = (1.0 - (2.0 * lightness - 1.0).abs()) * saturation;
    let sector = hue / 60.0;
    let x = chroma * (1.0 - (sector % 2.0 - 1.0).abs());
    let (r, g, b) = match sector as u32 {
        0 => (chroma, x, 0.0),
        1 => (x, chroma, 0.0),
        2 => (0.0, chroma, x),
        3 => (0.0, x, chroma),
        4 => (x, 0.0, chroma),
        _ => (chroma, 0.0, x),
    };
    let m = lightness - chroma / 2.0;
    let channel = |value: f32| ((value + m) * 255.0).round().clamp(0.0, 255.0) as u8;
    Color32::from_rgb(channel(r), channel(g), channel(b))
}

pub const RADIUS: u8 = 8;
pub const RADIUS_SMALL: u8 = 4;
pub const FOCUS_STROKE_WIDTH: f32 = 1.0;
pub const ROW_HEIGHT: f32 = 68.0;
pub const TOP_BAR_HEIGHT: f32 = 60.0;

pub fn regular(size: f32) -> egui::FontId {
    fastframe_fonts::Weight::Regular.font_id(size)
}

pub fn medium(size: f32) -> egui::FontId {
    fastframe_fonts::Weight::Medium.font_id(size)
}

pub fn semibold(size: f32) -> egui::FontId {
    fastframe_fonts::Weight::SemiBold.font_id(size)
}

pub fn bold(size: f32) -> egui::FontId {
    fastframe_fonts::Weight::Bold.font_id(size)
}

/// The face for counting timers (recording, playback positions): Inter at
/// `weight`, whose figures are all one width, so a timer does not shift as
/// it counts. San Francisco and Segoe UI draw proportional figures.
pub fn tabular(weight: fastframe_fonts::Weight, size: f32) -> egui::FontId {
    egui::FontId::new(size, tabular_family(weight))
}

fn tabular_family(weight: fastframe_fonts::Weight) -> egui::FontFamily {
    egui::FontFamily::Name(format!("zapfast-tabular-{}", weight.name()).into())
}

/// Installs fonts, icons, and base style.
pub fn install(ctx: &egui::Context) {
    install_fonts(ctx);
    // A size-bounded image loader on top of egui_extras', so a received
    // thumbnail or photo declaring absurd dimensions cannot allocate past a
    // ceiling (a zero-click DoS otherwise); see `crate::bounded_image`.
    crate::bounded_image::install(ctx);
    // Served by a loader that never forgets them, so `reduce_texture_memory`
    // below cannot leave an icon drawn at two sizes without bytes.
    fastframe_icons::install::<Icon>(ctx);
    // The drawn caption buttons' fallback glyphs.
    fastframe_titlebar::install(ctx);
    // Drop the raw bytes and the decoded pixels once a texture is on the GPU.
    // egui keeps all three copies of every image otherwise, and only ever
    // evicts the textures of SVGs.
    ctx.options_mut(|options| options.reduce_texture_memory = true);
}

/// Applies the palette to egui widgets.
pub fn apply(ctx: &egui::Context, palette: &Palette) {
    let mut style = (*ctx.global_style()).clone();
    let visuals = &mut style.visuals;
    *visuals = if palette.dark {
        egui::Visuals::dark()
    } else {
        egui::Visuals::light()
    };
    visuals.dark_mode = palette.dark;
    // Hinting, sub-pixel positions and glyph coverage as the desktop draws
    // them. On Linux coverage stays linear in both themes, as FreeType and
    // cairo draw it; egui's dark curve (2c - c²) made text heavier than GTK's.
    text_rendering().apply_to_visuals(visuals);
    visuals.panel_fill = palette.panel;
    visuals.window_fill = palette.overlay;
    visuals.extreme_bg_color = palette.surface;
    visuals.faint_bg_color = palette.surface;
    visuals.code.bg_color = palette.surface;
    visuals.override_text_color = Some(palette.text);
    visuals.weak_text_color = Some(palette.secondary);
    visuals.hyperlink_color = palette.link;
    visuals.selection.bg_fill = palette.accent.gamma_multiply(0.35);
    // Zero points wide: egui outlines a focused text field with it, however
    // the field was reached. `ui::focus_ring` draws the one outline, after
    // keyboard navigation; the colour still marks selected text and buttons.
    visuals.selection.stroke = Stroke::new(0.0, palette.focus());
    visuals.window_stroke = Stroke::new(1.0, palette.outline);
    visuals.window_corner_radius = CornerRadius::same(RADIUS + 2);
    visuals.menu_corner_radius = CornerRadius::same(RADIUS);
    visuals.window_shadow = palette.modal_shadow();
    visuals.popup_shadow = palette.float_shadow();
    let corner = CornerRadius::same(RADIUS_SMALL + 2);
    for widget in [
        &mut visuals.widgets.inactive,
        &mut visuals.widgets.hovered,
        &mut visuals.widgets.active,
        &mut visuals.widgets.open,
    ] {
        widget.corner_radius = corner;
        widget.bg_stroke = Stroke::NONE;
        widget.fg_stroke = Stroke::new(1.0, palette.text);
        widget.expansion = 0.0;
    }
    visuals.widgets.noninteractive.corner_radius = corner;
    visuals.widgets.noninteractive.bg_fill = palette.panel;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, palette.outline);
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, palette.text);
    visuals.widgets.inactive.bg_fill = palette.surface;
    visuals.widgets.inactive.weak_bg_fill = palette.surface;
    visuals.widgets.hovered.bg_fill = palette.surface_hover;
    visuals.widgets.hovered.weak_bg_fill = palette.surface_hover;
    visuals.widgets.active.bg_fill = palette.surface_active;
    visuals.widgets.active.weak_bg_fill = palette.surface_active;
    visuals.widgets.open.bg_fill = palette.surface_hover;
    visuals.widgets.open.weak_bg_fill = palette.surface_hover;
    visuals.text_cursor.stroke = Stroke::new(2.0, palette.accent);
    visuals.grid.striped = false;
    visuals.table.striped = false;
    visuals.slider_trailing_fill = true;
    visuals.handle_shape = egui::style::HandleShape::Circle;

    use egui::FontFamily::{Monospace, Proportional};
    use egui::{FontId, TextStyle};
    style.text_styles = [
        (TextStyle::Small, FontId::new(11.5, Proportional)),
        (TextStyle::Body, FontId::new(14.0, Proportional)),
        (TextStyle::Button, FontId::new(14.0, Proportional)),
        (TextStyle::Heading, FontId::new(22.0, Proportional)),
        (TextStyle::Monospace, FontId::new(13.0, Monospace)),
    ]
    .into();
    style.spacing.item_spacing = Vec2::new(8.0, 6.0);
    style.spacing.button_padding = Vec2::new(12.0, 6.0);
    style.spacing.interact_size = Vec2::new(40.0, 28.0);
    style.spacing.menu_margin = egui::Margin::same(6);
    style.spacing.window_margin = egui::Margin::same(16);
    style.spacing.scroll = egui::style::ScrollStyle {
        bar_width: 8.0,
        floating_width: 6.0,
        floating_allocated_width: 0.0,
        handle_min_length: 28.0,
        bar_inner_margin: 3.0,
        bar_outer_margin: 2.0,
        dormant_background_opacity: 0.0,
        dormant_handle_opacity: 0.0,
        active_background_opacity: 0.0,
        active_handle_opacity: 0.55,
        interact_handle_opacity: 0.85,
        foreground_color: true,
        ..egui::style::ScrollStyle::floating()
    };
    style.interaction.selectable_labels = false;
    style.interaction.tooltip_delay = 0.4;
    style.animation_time = 0.12;
    style.url_in_tooltip = false;
    ctx.set_global_style(style);
    // Blink at the system's rate, or not at all where it says so, after the
    // style is in place so its answer cannot be overwritten by it.
    crate::caret::follow_system(ctx);
    crate::ui::look::install(ctx, palette);
}

/// The chosen typeface (Settings, Appearance, Font), with its file read.
static CHOSEN: std::sync::Mutex<Option<Chosen>> = std::sync::Mutex::new(None);

struct Chosen {
    font: crate::settings::FontChoice,
    face: Option<typeface::Typeface>,
}

fn chosen() -> std::sync::MutexGuard<'static, Option<Chosen>> {
    CHOSEN
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// Chooses the interface's typeface and installs it, with imported files in
/// `folder`. Call it before [`install`] with the saved choice, and again when
/// the choice changes. A file that cannot be used leaves the last typeface.
pub fn set_font(
    ctx: &egui::Context,
    font: &crate::settings::FontChoice,
    folder: &std::path::Path,
) -> Result<(), fastframe_fonts::FontError> {
    let known = match chosen().as_ref() {
        Some(chosen) => chosen.font == *font,
        None => *font == crate::settings::FontChoice::System,
    };
    if !known {
        let face = typeface::Typeface::load(font, folder)?;
        *chosen() = Some(Chosen {
            font: font.clone(),
            face,
        });
        install_fonts(ctx);
    }
    Ok(())
}

/// Whether Inter is the chosen typeface.
#[cfg(test)]
pub fn inter_chosen() -> bool {
    chosen()
        .as_ref()
        .is_some_and(|chosen| chosen.font == crate::settings::FontChoice::Inter)
}

/// The chosen interface font at four weights (the platform's, or Inter
/// where there is none), egui's own fonts behind it, and installed fonts
/// for the scripts it lacks, hinted as the desktop asks. Inter also draws
/// the [`tabular`] timers. Tests always draw with Inter, so layouts do not
/// depend on the machine.
fn install_fonts(ctx: &egui::Context) {
    use fastframe_fonts::Primary;
    let chosen = chosen();
    let chosen = chosen.as_ref().filter(|_| !cfg!(test));
    let inter = chosen.is_some_and(|chosen| chosen.font == crate::settings::FontChoice::Inter);
    let primary = if cfg!(test) || inter {
        Primary::Inter
    } else {
        Primary::System
    };
    let mut fonts = match chosen.and_then(|chosen| chosen.face.as_ref()) {
        Some(face) => face.definitions(primary),
        None => fastframe_fonts::FontSetup::default()
            .primary(primary)
            .definitions(),
    };
    typeface::centre_capitals(&mut fonts);
    add_tabular(&mut fonts);
    text_rendering().apply_to(&mut fonts);
    ctx.set_fonts(fonts);
    crate::markup::fonts_changed(ctx);
}

/// Registers Inter at each weight as the [`tabular`] families, each falling
/// back like the interface family of the same weight.
fn add_tabular(fonts: &mut egui::FontDefinitions) {
    use fastframe_fonts::Weight;
    for weight in Weight::ALL {
        let name = format!("zapfast-tabular-{}", weight.name());
        let mut data = egui::FontData::from_static(fastframe_fonts::INTER);
        data.tweak.coords = egui::epaint::text::VariationCoords::new([(b"wght", weight.value())]);
        fonts
            .font_data
            .insert(name.clone(), std::sync::Arc::new(data));
        let mut family = vec![name];
        if let Some(behind) = fonts.families.get(&weight.family()) {
            family.extend(behind.iter().cloned());
        }
        fonts.families.insert(tabular_family(weight), family);
    }
}

/// The desktop's text rendering: read once, on the first window, and kept
/// current by [`follow_text_rendering`].
static TEXT_RENDERING: std::sync::Mutex<Option<fastframe_text::TextRendering>> =
    std::sync::Mutex::new(None);

/// Set when the desktop's text rendering changed and no window has applied
/// it yet.
static TEXT_RENDERING_CHANGED: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);

/// How the desktop draws text. The first call reads its settings, which can
/// block for about a second on Linux when the desktop portal does not answer;
/// tests use the platform's defaults, so the machine does not decide them.
pub fn text_rendering() -> fastframe_text::TextRendering {
    *TEXT_RENDERING
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .get_or_insert_with(|| {
            if cfg!(test) {
                fastframe_text::TextRendering::platform_default()
            } else {
                fastframe_text::detect()
            }
        })
}

/// Follows changes to the desktop's font settings (the desktop portal on
/// Linux) and calls `wake` so a window picks them up through
/// [`apply_text_rendering_change`]. Elsewhere, and without a portal, the
/// settings read at start stay.
pub fn follow_text_rendering(wake: impl Fn() + Send + 'static) {
    let current = text_rendering();
    let watched = fastframe_text::watch::watch(current, move |rendering| {
        *TEXT_RENDERING
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = Some(rendering);
        TEXT_RENDERING_CHANGED.store(true, std::sync::atomic::Ordering::Release);
        wake();
    });
    if let Err(error) = watched {
        log::debug!("not following the desktop's font settings: {error}");
    }
}

/// Reinstalls the fonts when the desktop's text rendering changed since the
/// last call. Returns whether it did, so the caller reapplies its visuals.
pub fn apply_text_rendering_change(ctx: &egui::Context) -> bool {
    let changed = TEXT_RENDERING_CHANGED.swap(false, std::sync::atomic::Ordering::AcqRel);
    if changed {
        install_fonts(ctx);
    }
    changed
}

fastframe_icons::icons! {
    /// Every icon the interface draws. Icons Spotifast ships too come from
    /// fastframe-icons (`lucide`); the rest are ZapFast's own files.
    pub enum Icon {
        prefix: "zapfast-icon-",
        directory: "../assets/icons/",
        Archive => "archive",
        ArrowDown => "arrow-down",
        ArrowLeft => lucide "arrow-left",
        ArrowRight => "arrow-right",
        ArrowUpRight => "arrow-up-right",
        AtSign => "at-sign",
        Ban => "ban",
        Bell => "bell",
        BellOff => "bell-off",
        Calendar => "calendar",
        Camera => "camera",
        Check => lucide "check",
        CheckCheck => "check-check",
        ChevronDown => lucide "chevron-down",
        ChevronLeft => lucide "chevron-left",
        ChevronRight => lucide "chevron-right",
        ChevronUp => lucide "chevron-up",
        ListChecks => "list-checks",
        CircleAlert => lucide "circle-alert",
        CircleCheck => lucide "circle-check",
        CircleDashed => "circle-dashed",
        CircleX => lucide "circle-x",
        Clock => lucide "clock",
        Contact => "contact",
        Copy => lucide "copy",
        Crop => "crop",
        Download => "download",
        Timer => "timer",
        Ellipsis => lucide "ellipsis",
        Eraser => "eraser",
        ExternalLink => lucide "external-link",
        Eye => lucide "eye",
        EyeOff => lucide "eye-off",
        FileText => "file-text",
        Forward => "forward",
        /// Lucide's `reply-all`, mirrored: the action, told apart from Reply.
        ForwardAll => "forward-all",
        Gif => "gif",
        Grid => "grid-3x3",
        Heart => "heart",
        Highlighter => "highlighter",
        Image => "image",
        Images => "images",
        Inbox => "inbox",
        Info => lucide "info",
        Keyboard => "keyboard",
        Link => "link",
        Lock => lucide "lock",
        LockOpen => "lock-open",
        LogOut => lucide "log-out",
        MapPin => "map-pin",
        Maximize => lucide "maximize-2",
        MessageCircle => "message-circle",
        Mic => lucide "mic",
        MicFill => "mic-fill",
        MicOff => "mic-off",
        Minimize => lucide "minimize-2",
        Minus => lucide "minus",
        Monitor => lucide "monitor",
        Moon => lucide "moon",
        Music => "music",
        PanelLeft => lucide "panel-left",
        Paperclip => "paperclip",
        Pause => lucide "pause",
        Pencil => lucide "pencil",
        Phone => "phone",
        PhoneIncoming => "phone-incoming",
        PhoneMissed => "phone-missed",
        PhoneOff => "phone-off",
        PhoneOutgoing => "phone-outgoing",
        PhonePlus => "phone-plus",
        Pin => lucide "pin",
        PinOff => lucide "pin-off",
        Play => lucide "play",
        PlayFill => "play-fill",
        Plus => lucide "plus",
        QrCode => "qr-code",
        Redo => "redo-2",
        Refresh => lucide "refresh-cw",
        RotateLeft => "rotate-ccw",
        RotateRight => "rotate-cw",
        Reply => "reply",
        Search => lucide "search",
        Sort => "sort",
        Send => "send",
        Settings => lucide "settings",
        Shield => "shield",
        ShieldOff => "shield-off",
        Smartphone => lucide "smartphone",
        Smile => "smile",
        Square => lucide "square",
        SquarePen => lucide "square-pen",
        Star => "star",
        StarFill => "star-fill",
        StarOff => "star-off",
        Sticker => "sticker",
        Sun => lucide "sun",
        Tag => "tag",
        Trash => lucide "trash-2",
        // Apart from the common icons they start as, so they change alone.
        Deleted => "deleted",
        WindowMinimize => "window-minimize",
        WindowMaximize => "window-maximize",
        WindowRestore => "window-restore",
        WindowClose => "window-close",
        Undo => "undo-2",
        User => lucide "user",
        UserMinus => "user-minus",
        UserPlus => "user-plus",
        Users => lucide "users",
        Video => "video",
        VideoOff => "video-off",
        ViewOnce => "view-once",
        Volume2 => lucide "volume-2",
        VolumeX => lucide "volume-x",
        WifiOff => "wifi-off",
        X => lucide "x",
    }
}

/// A static icon.
pub fn icon(ui: &mut egui::Ui, icon: Icon, size: f32, color: Color32) -> Response {
    ui.add(icon.image(color, size))
}

/// Paints a centered icon in `rect` without allocating space.
pub fn paint_icon(ui: &egui::Ui, icon: Icon, rect: egui::Rect, size: f32, color: Color32) {
    let icon_rect = egui::Rect::from_center_size(rect.center(), Vec2::splat(size));
    icon.image(color, size).paint_at(ui, icon_rect);
}

/// How far a button shrinks while it is held.
const PRESSED: f32 = 0.95;

/// Draws a button that shrinks around its centre while the pointer holds it.
/// Only what it painted moves: its place, its click area and its id stay.
pub fn pressable(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui) -> Response) -> Response {
    crate::motion::painted(ui, add, |ui, response| {
        let held = response.is_pointer_button_down_on();
        let scale = crate::motion::glide(
            ui.ctx(),
            response.id.with("press"),
            if held { PRESSED } else { 1.0 },
        );
        egui::emath::TSTransform::new(response.rect.center().to_vec2() * (1.0 - scale), scale)
    })
}

/// The room an icon button keeps around its icon: one is this much wider
/// than its icon.
pub const ICON_BUTTON_PAD: f32 = 12.0;

/// Frameless icon button with hover color: fastframe-ui's button drawn
/// with its [`FramelessIcon`](fastframe_ui::button_styles::FramelessIcon)
/// style, named for screen readers by its tooltip.
pub fn icon_button(
    ui: &mut egui::Ui,
    icon: Icon,
    size: f32,
    color: Color32,
    hover: Color32,
    tooltip: &str,
) -> Response {
    let style = fastframe_ui::button_styles::FramelessIcon { color, hover };
    let button = fastframe_ui::Button::icon_only(icon.image(color, size))
        .style(&style)
        .icon_size(size)
        // An icon-only button has no name of its own: the tooltip is
        // its name.
        .accessibility_label(tooltip);
    let response = pressable(ui, |ui| ui.add(button));
    reveal_focus(&response);
    #[cfg(any(test, feature = "demo"))]
    crate::ui::focus::name_button(ui.ctx(), tooltip, response.id);
    if tooltip.is_empty() {
        response
    } else {
        response.bidi_hover_text(tooltip)
    }
}

/// A [`circle_button`]'s icon, as a share of its diameter.
pub const CIRCLE_ICON: f32 = 0.46;

/// [`circle_button`]'s look: its icon on a disc. The disc is a circle, not
/// the button's own rectangle rounded all the way: at a fractional zoom that
/// one's corners meet a rounding error apart, which epaint's check for
/// doubled points misses, and see-through fills showed the seam as thin
/// diagonal lines across the disc.
struct Disc {
    fill: Color32,
    hover: Color32,
    icon: Color32,
}

impl fastframe_ui::ButtonStyle for Disc {
    fn paint(&self, ui: &egui::Ui, button: &fastframe_ui::ButtonConfiguration<'_>) {
        let state = button.state;
        let fill = if state.enabled && (state.hovered || state.pressed) {
            self.hover
        } else {
            self.fill
        };
        let opacity = if state.enabled { 1.0 } else { 0.5 };
        button.painter().circle_filled(
            button.rect.center(),
            button.rect.height() / 2.0,
            fill.gamma_multiply(opacity),
        );
        button.paint_content(ui, self.icon.gamma_multiply(opacity), false);
        button.paint_focus_ring(button.tokens(), button.corner_radius);
    }
}

/// Round filled icon button: fastframe-ui's button in its own colours,
/// as round as it is tall, named for screen readers by its tooltip.
pub fn circle_button(
    ui: &mut egui::Ui,
    icon: Icon,
    diameter: f32,
    fill: Color32,
    fill_hover: Color32,
    icon_color: Color32,
    tooltip: &str,
) -> Response {
    let icon_size = diameter * CIRCLE_ICON;
    let style = Disc {
        fill,
        hover: fill_hover,
        icon: icon_color,
    };
    let button = fastframe_ui::Button::icon_only(icon.image(icon_color, icon_size))
        .style(&style)
        .height(diameter)
        .icon_size(icon_size)
        .accessibility_label(tooltip);
    let response = pressable(ui, |ui| ui.add(button));
    reveal_focus(&response);
    focus_outline_on_fill(ui, response.id, response.rect, diameter / 2.0, fill);
    #[cfg(any(test, feature = "demo"))]
    crate::ui::focus::name_button(ui.ctx(), tooltip, response.id);
    if tooltip.is_empty() {
        response
    } else {
        response.bidi_hover_text(tooltip)
    }
}

/// Draws the app's mark as it ships: the lit disc and the ink bubble of
/// `packaging/icons/zapfast.svg`, rendered once per pixel size.
pub fn mark(ui: &egui::Ui, center: egui::Pos2, diameter: f32) {
    app_icon(ui, crate::app_icon::AppIcon::worn(), center, diameter);
}

/// Draws one of the app's icons, as [`mark`] draws the one it wears.
pub fn app_icon(ui: &egui::Ui, icon: crate::app_icon::AppIcon, center: egui::Pos2, diameter: f32) {
    let ctx = ui.ctx();
    let pixels = (diameter * ctx.pixels_per_point()).round().max(1.0) as usize;
    let id = egui::Id::unique(("zapfast-mark", icon, pixels));
    let texture = match ctx.data_mut(|data| data.get_temp::<egui::TextureHandle>(id)) {
        Some(texture) => texture,
        None => {
            let rgba = crate::util::icon_rgba(icon, pixels);
            let image = egui::ColorImage::from_rgba_unmultiplied([pixels, pixels], &rgba);
            let texture = ctx.load_texture(
                format!("zapfast-mark-{icon:?}-{pixels}"),
                image,
                egui::TextureOptions::LINEAR,
            );
            ctx.data_mut(|data| data.insert_temp(id, texture.clone()));
            texture
        }
    };
    let rect = egui::Rect::from_center_size(center, Vec2::splat(diameter));
    let uv = egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0));
    ui.painter().image(texture.id(), rect, uv, Color32::WHITE);
}

/// Draws the logo's shape in two flat colours, for the empty conversation's
/// faint watermark.
pub fn logo(ui: &egui::Ui, center: egui::Pos2, diameter: f32, disc: Color32, glyph: Color32) {
    ui.painter().circle_filled(center, diameter / 2.0, disc);
    // Match `packaging/icons/zapfast-small.svg`: the bubble sits a little
    // right of and above the centre, where its tail balances it.
    let icon_size = diameter * 0.674;
    let icon_rect = egui::Rect::from_center_size(
        center + Vec2::new(diameter * 0.009, -diameter * 0.009),
        Vec2::splat(icon_size),
    );
    Icon::MessageCircle
        .image(glyph, icon_size)
        .paint_at(ui, icon_rect);
}

/// A pill-shaped text button: filled for the primary action, outlined
/// otherwise. fastframe-ui's button, which the look draws as a pill.
pub fn pill_button(ui: &mut egui::Ui, palette: &Palette, label: &str, primary: bool) -> Response {
    pill_button_with_size(ui, palette, label, primary, fastframe_ui::Size::Large)
}

pub(crate) fn pill_button_with_size(
    ui: &mut egui::Ui,
    palette: &Palette,
    label: &str,
    primary: bool,
    size: fastframe_ui::Size,
) -> Response {
    let role = if primary {
        fastframe_ui::ButtonRole::Primary
    } else {
        fastframe_ui::ButtonRole::Normal
    };
    let button = fastframe_ui::Button::new(label).role(role).size(size);
    let response = pressable(ui, |ui| ui.add(button));
    reveal_focus(&response);
    focus_outline_on_fill(
        ui,
        response.id,
        response.rect,
        response.rect.height() / 2.0,
        if primary {
            palette.accent
        } else {
            Color32::TRANSPARENT
        },
    );
    response
}

/// Subtle button with an optional icon and label: fastframe-ui's ghost
/// button, which the look draws on the surface colour.
pub fn soft_button(
    ui: &mut egui::Ui,
    palette: &Palette,
    icon: Option<Icon>,
    label: &str,
    active: bool,
) -> Response {
    let mut button = fastframe_ui::Button::new(label)
        .style(&fastframe_ui::button_styles::Ghost)
        .size(fastframe_ui::Size::Medium)
        .selected(active);
    if let Some(icon) = icon {
        button = button
            .icon(icon.image(palette.text, SOFT_ICON))
            .icon_size(SOFT_ICON);
    }
    let response = pressable(ui, |ui| ui.add(button));
    reveal_focus(&response);
    // A filter that is off says so, which fastframe's button leaves unsaid.
    response.widget_info(|| {
        egui::WidgetInfo::selected(egui::Role::Button, ui.is_enabled(), active, label)
    });
    focus_outline(ui, response.id, response.rect, response.rect.height() / 2.0);
    response
}

/// The icon in a [`soft_button`].
const SOFT_ICON: f32 = 15.0;

/// Calculates [`soft_button`] width before layout.
pub fn soft_button_width(ui: &egui::Ui, label: &str, icon: bool) -> f32 {
    let galley = ui
        .painter()
        .bidi_layout_no_wrap(label.to_owned(), medium(13.0), Color32::WHITE);
    let icon_width = if icon { SOFT_ICON + 6.0 } else { 0.0 };
    (galley.size().x + icon_width + 24.0).ceil()
}

/// Whether focus last moved by keyboard, like the web's `:focus-visible`.
pub fn keyboard_focus_id() -> egui::Id {
    egui::Id::unique("keyboard-focus")
}

/// The visible control may be larger than its text editor, or circular rather
/// than rectangular. Keep its outline geometry with the current frame only.
#[derive(Clone, Copy, Debug)]
pub struct FocusOutline {
    pub rect: egui::Rect,
    pub radius: f32,
    pub clip: egui::Rect,
    pub frame: u64,
    pub fill: Color32,
}

pub fn focus_outline(ui: &egui::Ui, id: egui::Id, rect: egui::Rect, radius: f32) {
    focus_outline_on_fill(ui, id, rect, radius, Color32::TRANSPARENT);
}

pub fn focus_outline_on_fill(
    ui: &egui::Ui,
    id: egui::Id,
    rect: egui::Rect,
    radius: f32,
    fill: Color32,
) {
    let outline = FocusOutline {
        rect,
        radius,
        clip: ui.clip_rect(),
        frame: ui.ctx().cumulative_frame_nr(),
        fill,
    };
    ui.ctx()
        .data_mut(|data| data.insert_temp(id.with("focus-outline"), outline));
}

/// Leaves the focused widget to show its focus itself when it lies in
/// `ui`'s layer, as a fastframe-ui menu's rows do by their highlight: the
/// central ring then skips it.
pub fn no_focus_ring_in_layer(ui: &egui::Ui) {
    let ctx = ui.ctx();
    let Some(id) = ctx.memory(|memory| memory.focused()) else {
        return;
    };
    if ctx
        .read_response(id)
        .is_some_and(|response| response.layer_id == ui.layer_id())
    {
        focus_outline(ui, id, egui::Rect::NOTHING, 0.0);
    }
}

/// Scrolls a widget that keyboard focus reached into view. egui does not do
/// this itself, and a scroll target only counts when set while the widget's
/// scroll area is being laid out, so each focusable widget calls this.
pub fn reveal_focus(response: &Response) {
    reveal_focus_aligned(response, None);
}

/// [`reveal_focus`] for a widget in `ui`'s scroll area that may be too short
/// for the margin egui keeps around a scroll target (ours, and the item
/// spacing at each end): there egui would line the margin up with the top
/// and leave the widget's foot cut off, so the widget is centred instead.
pub fn reveal_focus_in(ui: &egui::Ui, response: &Response) {
    let margin = 2.0 * (FOCUS_SCROLL_MARGIN + ui.spacing().item_spacing.y);
    let short = response.rect.height() + margin > ui.clip_rect().height();
    reveal_focus_aligned(response, short.then_some(egui::Align::Center));
}

/// Room kept around a widget [`reveal_focus`] scrolls into view.
const FOCUS_SCROLL_MARGIN: f32 = 4.0;

fn reveal_focus_aligned(response: &Response, align: Option<egui::Align>) {
    let keyboard = response
        .ctx
        .data(|data| data.get_temp::<bool>(keyboard_focus_id()).unwrap_or(false));
    // Once per focus change: scrolling again before the first scroll lands
    // would overshoot.
    if keyboard && response.gained_focus() && response.interact_rect != response.rect {
        // Jump rather than glide: the focus should be visible at once.
        // A small margin avoids subpixel clipping when scroll offsets round to
        // device pixels, and leaves room for the focus stroke.
        let mut target = response.clone();
        target.rect = target.rect.expand(FOCUS_SCROLL_MARGIN);
        target.scroll_to_me_animation(align, egui::style::ScrollAnimation::none());
    }
}

/// Animated busy indicator: fastframe-ui's stepped spinner, one spoke lit
/// with the others fading behind it, ten frames a second.
pub fn spinner(ui: &mut egui::Ui, size: f32, color: Color32) -> Response {
    progress(ui, size, None, color)
}

/// Paints a centered spinner `size` points across in `rect` without
/// allocating space: fastframe-ui's stepped spinner.
pub fn paint_spinner(ui: &egui::Ui, rect: egui::Rect, size: f32, color: Color32) {
    paint_progress(ui, rect, size, None, color);
}

/// A ring `size` points across in the middle of `rect`, filled to
/// `fraction` of the way round, or a stepped spinner while how far it has
/// got is unknown, painted without allocating space: fastframe-ui's
/// progress circle.
pub fn paint_progress(
    ui: &egui::Ui,
    rect: egui::Rect,
    size: f32,
    fraction: Option<f32>,
    color: Color32,
) {
    let ring = egui::Rect::from_center_size(rect.center(), Vec2::splat(size));
    fastframe_ui::Progress::new()
        .style(&fastframe_ui::progress_styles::Circular)
        .value(fraction.map(|fraction| fraction * 100.0))
        .color(color)
        .paint_at(ui, ring);
}

/// A ring `size` points across filled to `fraction`, or a [`spinner`] while
/// how far it has got is unknown: fastframe-ui's progress circle in space
/// of its own.
pub fn progress(ui: &mut egui::Ui, size: f32, fraction: Option<f32>, color: Color32) -> Response {
    ui.add(
        fastframe_ui::Progress::new()
            .style(&fastframe_ui::progress_styles::Circular)
            .value(fraction.map(|fraction| fraction * 100.0))
            .width(size)
            .color(color),
    )
}

/// Truncated single-line text.
pub fn text(
    ui: &mut egui::Ui,
    text: impl Into<String>,
    font: egui::FontId,
    color: Color32,
) -> Response {
    ui.add(
        crate::bidi::label_widget(
            ui,
            egui::RichText::new(text).font(font).color(color),
            egui::TextWrapMode::Truncate,
        )
        .selectable(false),
    )
}

/// Selectable text label.
pub fn selectable_text(
    ui: &mut egui::Ui,
    text: impl Into<String>,
    font: egui::FontId,
    color: Color32,
) -> Response {
    ui.add(
        crate::bidi::label_widget(
            ui,
            egui::RichText::new(text).font(font).color(color),
            ui.wrap_mode(),
        )
        .selectable(true),
    )
}

/// Wrapping text label.
pub fn paragraph(
    ui: &mut egui::Ui,
    text: impl Into<String>,
    font: egui::FontId,
    color: Color32,
) -> Response {
    ui.add(
        crate::bidi::label_widget(
            ui,
            egui::RichText::new(text).font(font).color(color),
            egui::TextWrapMode::Wrap,
        )
        .selectable(false),
    )
}

/// Clickable single-line text with a hover underline.
pub fn link(
    ui: &mut egui::Ui,
    text: impl Into<String>,
    font: egui::FontId,
    color: Color32,
) -> Response {
    let response = ui.add(
        crate::bidi::label_widget(
            ui,
            egui::RichText::new(text).font(font).color(color),
            egui::TextWrapMode::Truncate,
        )
        .selectable(false)
        .sense(Sense::click()),
    );
    if response.hovered() {
        let rect = response.rect;
        ui.painter()
            .hline(rect.x_range(), rect.bottom() - 1.0, Stroke::new(1.0, color));
    }
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

pub fn section_title(ui: &mut egui::Ui, palette: &Palette, label: &str) -> Response {
    text(ui, label, bold(17.0), palette.text)
}

pub fn subtle(ui: &mut egui::Ui, palette: &Palette, label: &str) -> Response {
    text(ui, label, regular(13.0), palette.secondary)
}

/// Mixes two colors; `t = 1` returns `b`.
pub fn blend(a: Color32, b: Color32, t: f32) -> Color32 {
    let mix = |x: u8, y: u8| (f32::from(x) + (f32::from(y) - f32::from(x)) * t).round() as u8;
    Color32::from_rgba_unmultiplied(
        mix(a.r(), b.r()),
        mix(a.g(), b.g()),
        mix(a.b(), b.b()),
        mix(a.a(), b.a()),
    )
}

/// WCAG contrast ratio between two opaque colours, from 1 to 21.
pub fn contrast(a: Color32, b: Color32) -> f32 {
    fn luminance(color: Color32) -> f32 {
        let channel = |value: u8| {
            let value = f32::from(value) / 255.0;
            if value <= 0.040_45 {
                value / 12.92
            } else {
                ((value + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * channel(color.r()) + 0.7152 * channel(color.g()) + 0.0722 * channel(color.b())
    }
    let (a, b) = (luminance(a), luminance(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

/// `color`, blended toward `toward` only as far as needed to reach `target`
/// contrast on `background`.
pub fn readable_on(background: Color32, color: Color32, toward: Color32, target: f32) -> Color32 {
    let mut step = 0.0;
    loop {
        let candidate = blend(color, toward, step);
        if step >= 1.0 || contrast(candidate, background) >= target {
            return candidate;
        }
        step = (step + 0.05_f32).min(1.0);
    }
}

/// Native macOS layout, also selectable in offline layout previews.
pub fn macos_chrome(ctx: &egui::Context) -> bool {
    #[cfg(any(test, feature = "demo"))]
    if ctx.data(|data| {
        data.get_temp::<bool>(egui::Id::unique("macos-preview"))
            .unwrap_or(false)
    }) {
        return true;
    }
    let _ = ctx;
    cfg!(target_os = "macos")
}

#[cfg(any(test, feature = "demo"))]
pub fn preview_macos(ctx: &egui::Context) {
    ctx.data_mut(|data| data.insert_temp(egui::Id::unique("macos-preview"), true));
}

/// Horizontal clearance for the window's buttons at the left of its top
/// edge: the traffic lights on macOS, which do not scale with UI zoom, or the
/// caption buttons ZapFast draws where the desktop puts them on the left.
pub fn traffic_light_inset(ctx: &egui::Context) -> f32 {
    if cfg!(target_os = "macos") {
        fastframe_titlebar::footprint(ctx, TOP_BAR_HEIGHT).left
    } else if macos_chrome(ctx) && !ctx.input(|input| input.viewport().fullscreen.unwrap_or(false))
    {
        // The demo's preview of the macOS layout on other platforms.
        fastframe_titlebar::TRAFFIC_LIGHTS_WIDTH / ctx.zoom_factor()
    } else {
        caption_footprint(ctx).left
    }
}

/// Whether ZapFast draws the window's title bar itself: on Windows and
/// Linux when Settings > Appearance > Custom title bar is on
/// (fastframe-titlebar), or in a layout test's preview of it.
pub fn drawn_titlebar(ctx: &egui::Context) -> bool {
    #[cfg(any(test, feature = "demo"))]
    if ctx.data(|data| {
        data.get_temp::<fastframe_titlebar::Footprint>(titlebar_preview_id())
            .is_some()
    }) {
        return true;
    }
    let _ = ctx;
    fastframe_titlebar::enabled()
}

/// Whether the headers run to the window's top edge and share it with the
/// window's buttons: macOS's hidden title bar, or the one ZapFast draws.
/// Status banners then go under the open chat's header, not across the top.
pub fn chrome_in_headers(ctx: &egui::Context) -> bool {
    macos_chrome(ctx) || drawn_titlebar(ctx)
}

/// The room the caption buttons ZapFast draws take at each end of the top
/// edge, beside a header [`TOP_BAR_HEIGHT`] tall. Zero on macOS (the traffic
/// lights are [`traffic_light_inset`]), under the desktop's own title bar,
/// and in full screen. On macOS in a mirrored interface, the traffic lights':
/// the chat list moves to the right, so the open chat or page reaches the
/// lights' corner and makes room for them as for caption buttons.
pub fn caption_footprint(ctx: &egui::Context) -> fastframe_titlebar::Footprint {
    #[cfg(any(test, feature = "demo"))]
    if let Some(preview) =
        ctx.data(|data| data.get_temp::<fastframe_titlebar::Footprint>(titlebar_preview_id()))
    {
        let fullscreen = ctx.input(|input| input.viewport().fullscreen.unwrap_or(false));
        return if fullscreen {
            fastframe_titlebar::Footprint::default()
        } else {
            preview
        };
    }
    if cfg!(target_os = "macos") {
        if crate::ui::mirror::rtl(ctx) {
            return fastframe_titlebar::footprint(ctx, TOP_BAR_HEIGHT);
        }
        return fastframe_titlebar::Footprint::default();
    }
    fastframe_titlebar::footprint(ctx, TOP_BAR_HEIGHT)
}

#[cfg(any(test, feature = "demo"))]
fn titlebar_preview_id() -> egui::Id {
    egui::Id::unique("titlebar-preview")
}

/// Lays the window out around drawn caption buttons taking `footprint`, for
/// layout tests. The buttons themselves follow the process-wide choice
/// (`fastframe_titlebar::set_enabled`), which tests running side by side
/// must not change, so only the room they take is previewed here; the demo
/// binary's `--demo-titlebar` makes the choice for real.
#[cfg(any(test, feature = "demo"))]
pub fn preview_titlebar(ctx: &egui::Context, footprint: fastframe_titlebar::Footprint) {
    ctx.data_mut(|data| data.insert_temp(titlebar_preview_id(), footprint));
}

/// Traffic-light strip used only while linking, before the chat header exists.
pub fn titlebar_inset(ctx: &egui::Context) -> f32 {
    if macos_chrome(ctx) && !ctx.input(|input| input.viewport().fullscreen.unwrap_or(false)) {
        28.0 / ctx.zoom_factor()
    } else {
        0.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A held button is painted smaller around its centre, keeps its place
    /// and its click, and grows back from wherever a release catches it.
    #[test]
    fn a_held_button_shrinks_only_in_paint() {
        let ctx = egui::Context::default();
        let frame = |time: f64, events: Vec<egui::Event>| {
            let mut drawn = None;
            let mut output = ctx.run_ui(
                egui::RawInput {
                    time: Some(time),
                    events,
                    ..Default::default()
                },
                |ui| {
                    drawn = Some(pressable(ui, |ui| {
                        let (rect, response) =
                            ui.allocate_exact_size(Vec2::splat(40.0), egui::Sense::click());
                        ui.painter()
                            .rect_filled(rect, 0.0, Color32::from_rgb(1, 2, 3));
                        response
                    }));
                },
            );
            output.textures_delta.clear();
            let width = output
                .shapes
                .iter()
                .find_map(|clipped| match &clipped.shape {
                    egui::Shape::Rect(rect) if rect.fill == Color32::from_rgb(1, 2, 3) => {
                        Some(rect.rect.width())
                    }
                    _ => None,
                })
                .expect("the button is painted");
            let response = drawn.expect("the button is drawn");
            (response.rect, response.clicked(), width)
        };
        frame(0.0, vec![]);
        let (place, _, width) = frame(0.1, vec![]);
        assert_eq!(width, 40.0);
        let press = |pressed| egui::Event::PointerButton {
            pos: place.center(),
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        frame(
            0.2,
            vec![egui::Event::PointerMoved(place.center()), press(true)],
        );
        let (rect, _, middle) = frame(0.26, vec![]);
        assert_eq!(rect, place, "only the paint moves");
        assert!(middle < 40.0 && middle > 38.0, "{middle}");
        let (_, clicked, turned) = frame(0.27, vec![press(false)]);
        assert!(clicked, "the click does not wait");
        assert!((turned - middle).abs() < 0.8, "{middle} to {turned}");
        assert_eq!(frame(1.0, vec![]).2, 40.0);
    }

    /// Timers count in Inter's tabular figures whatever face draws the
    /// rest, and fall back like the interface text of their weight.
    #[test]
    fn timers_count_in_figures_of_one_width() {
        use fastframe_fonts::Weight;
        let mut fonts = fastframe_fonts::FontSetup::default().definitions();
        add_tabular(&mut fonts);
        for weight in Weight::ALL {
            let family = &fonts.families[&tabular_family(weight)];
            assert_eq!(family[0], format!("zapfast-tabular-{}", weight.name()));
            assert_eq!(family[1..], fonts.families[&weight.family()][..]);
        }
        let ctx = egui::Context::default();
        ctx.set_fonts(fonts);
        let mut output = ctx.run_ui(egui::RawInput::default(), |_| {});
        output.textures_delta.clear();
        let widths: Vec<f32> = ["0:00", "1:11", "8:48"]
            .into_iter()
            .map(|time| {
                ctx.fonts_mut(|fonts| {
                    fonts
                        .layout_no_wrap(
                            time.into(),
                            tabular(Weight::Medium, 14.0),
                            egui::Color32::WHITE,
                        )
                        .size()
                        .x
                })
            })
            .collect();
        ctx.tex_manager().write().take_delta().clear();
        assert!(
            widths.iter().all(|width| (width - widths[0]).abs() < 0.01),
            "{widths:?}"
        );
    }

    #[test]
    fn a_theme_may_colour_the_details_which_otherwise_follow_its_other_colours() {
        let plain: Palette =
            fastframe_theme::parse_palette(r##"{"colors":{"read":"#112233","danger":"#ff8080"}}"##)
                .unwrap();
        assert_eq!(plain.details, Details::default());
        assert_eq!(plain.heard(), plain.read);
        assert_eq!(plain.close(), (plain.danger, plain.window));
        assert_eq!(plain.spotlight(), plain.text.gamma_multiply(0.07));
        assert_eq!(plain.unheard(plain.accent), plain.accent);
        assert_eq!(plain.voice_bars(), plain.secondary.gamma_multiply(0.45));
        assert_eq!(plain.hd(), (Color32::from_black_alpha(140), Color32::WHITE));
        assert_eq!(plain.reply(), plain.window.gamma_multiply(0.35));
        assert_eq!(plain.unread(false), (plain.accent, plain.on_accent));
        for palette in [Palette::dark(), Palette::light()] {
            let (fill, on_it) = palette.status();
            assert_eq!(fill, palette.chat, "the theme's own background");
            assert!(contrast(fill, on_it.text) >= 4.5, "a caption reads on it");
        }

        let newer: Palette = fastframe_theme::parse_palette(
            r##"{"colors":{"unheard":"#00ff00","voice_bars":"#010101","hd":"#020202","hd_text":"#030303","reply":"#040404","unread":"#ffee00","preview_icon":"#050505","doodles":"#060606"}}"##,
        )
        .unwrap();
        assert_eq!(newer.unheard(newer.accent), Color32::GREEN);
        assert_eq!(newer.voice_bars(), Color32::from_gray(1));
        assert_eq!(newer.hd(), (Color32::from_gray(2), Color32::from_gray(3)));
        assert_eq!(newer.reply(), Color32::from_gray(4));
        let (fill, number) = newer.unread(false);
        assert_eq!(fill, Color32::from_rgb(0xff, 0xee, 0));
        assert!(
            contrast(fill, number) >= 4.5,
            "the count reads on its colour"
        );
        assert_eq!(newer.unread(true), (newer.dim, newer.on_accent));

        let mut own: Palette = fastframe_theme::parse_palette(
            r##"{"colors":{"edge":"#010203","heard":"#ffcc00","spotlight":"#ffffff20","close":"#400000"}}"##,
        )
        .unwrap();
        assert_eq!(own.raised_edge(own.panel), Color32::from_rgb(1, 2, 3));
        assert_eq!(own.heard(), Color32::from_rgb(0xff, 0xcc, 0));
        assert_eq!(own.on_bubble(false).heard(), own.heard(), "reads as it is");
        assert_eq!(own.spotlight(), Color32::from_white_alpha(0x20));
        assert_eq!(own.close(), (Color32::from_rgb(0x40, 0, 0), own.text));
        // The Edge lines setting still turns a theme's own line off.
        own.shape.edge_lines = false;
        assert_eq!(own.raised_edge(own.panel), own.panel);

        // Kept in the copy settings cache, and absent from older ones.
        own.shape = Shape::default();
        let mut cached = serde_json::to_value(own).unwrap();
        assert_eq!(
            serde_json::from_value::<Palette>(cached.clone()).unwrap(),
            own
        );
        cached.as_object_mut().unwrap().remove("details");
        let older: Palette = serde_json::from_value(cached).unwrap();
        assert_eq!(older.details, Details::default());
    }

    #[test]
    fn the_chosen_shape_drops_the_edge_and_scales_the_corners() {
        let mut palette = Palette::dark();
        assert_eq!(palette.rounded(24.0), 24.0, "unchanged by default");
        assert_ne!(palette.raised_edge(palette.panel), palette.panel);
        palette.shape = Shape {
            edge_lines: false,
            roundness: 0,
            ..Shape::default()
        };
        assert_eq!(palette.raised_edge(palette.panel), palette.panel);
        assert_eq!(palette.rounded(24.0), 0.0);
        palette.shape.roundness = 50;
        assert_eq!(palette.rounded(24.0), 12.0);
    }

    #[test]
    fn raised_surfaces_get_a_lit_edge_and_a_denser_shadow() {
        let preset = |name: &str| {
            crate::theme::presets()
                .find(|theme| theme.filename == name)
                .unwrap()
                .palette
        };
        // A mid-dark custom palette follows too.
        let mut mid = Palette::dark();
        mid.chat = Color32::from_rgb(0x3a, 0x3f, 0x4b);
        mid.bubble_in = Color32::from_rgb(0x4c, 0x52, 0x60);
        let palettes = [
            Palette::dark(),
            preset("Catppuccin.json"),
            mid,
            Palette::light(),
            preset("Catppuccin Latte.json"),
        ];
        let luminance = |color: Color32| contrast(color, Color32::BLACK);
        for palette in palettes {
            for fill in [palette.bubble_in, palette.bubble_out, palette.panel] {
                let edge = palette.raised_edge(fill);
                // Lighter than the surface, or the same where it is white.
                assert!(
                    luminance(edge) > luminance(fill) || fill == Color32::WHITE,
                    "{fill:?} -> {edge:?}"
                );
                if palette.dark {
                    // Close to a bubble: a hint, not an outline.
                    if fill != palette.panel {
                        let lift = contrast(edge, palette.chat) / contrast(fill, palette.chat);
                        assert!(lift > 1.05 && lift < 1.6, "{fill:?} -> {edge:?}: {lift}");
                    }
                } else {
                    // Toward white, never toward the dark text.
                    assert_eq!(edge, fill.lerp_to_gamma(Color32::WHITE, LIGHT_EDGE_TINT));
                }
            }
            // The same lift in every theme, as heavy as the light theme's.
            let shadow = palette.bubble_shadow();
            assert_eq!((shadow.offset, shadow.blur), ([0, 2], 6));
            assert_eq!(
                shadow.color,
                Palette::light().bubble_shadow().color,
                "{:?}",
                palette.shadow
            );
        }
    }

    /// The palette decides the theme, and the desktop's rendering its text
    /// options: linear coverage in both themes on Linux, as GTK draws it.
    #[test]
    fn text_follows_the_desktop_rendering_in_both_themes() {
        let rendering = text_rendering();
        for palette in [Palette::dark(), Palette::light()] {
            let ctx = egui::Context::default();
            apply(&ctx, &palette);
            let options = ctx.global_style().visuals.text_options;
            assert_eq!(
                options.color_transfer_function,
                rendering.color_transfer_function(palette.dark),
                "dark: {}",
                palette.dark
            );
            assert_eq!(options.subpixel_binning, rendering.subpixel_positioning);
            #[cfg(target_os = "linux")]
            assert_eq!(
                options.color_transfer_function,
                egui::epaint::FontColorTransferFunction::Off
            );
        }
    }

    fn assert_readable(name: &str, pairs: &[(&str, Color32, Color32)], target: f32) {
        for (what, color, background) in pairs {
            let ratio = contrast(*color, *background);
            assert!(
                ratio >= target,
                "{name}: {what} is {ratio:.2}:1, needs {target}:1"
            );
        }
    }

    /// Secondary and dim carry real content: previews, times, numbers,
    /// hints. They must reach WCAG AA wherever the built-in themes put them.
    #[test]
    fn built_in_text_colours_reach_aa() {
        for (name, p) in [
            ("dark", Palette::dark()),
            ("light", Palette::light()),
            ("messages", Palette::messages()),
            ("messages light", Palette::messages_light()),
        ] {
            let mut pairs = Vec::new();
            for (surface, background) in [
                ("window", p.window),
                ("panel", p.panel),
                ("surface", p.surface),
                ("menu", p.overlay),
            ] {
                pairs.push((
                    "secondary on ".to_owned() + surface,
                    p.secondary,
                    background,
                ));
                pairs.push(("dim on ".to_owned() + surface, p.dim, background));
            }
            // The Messages palettes take the Mac's system blue as their
            // accent, with white labels on it, exactly as macOS draws its
            // own controls; Apple accepts under 4.5:1 there, so they are
            // checked against Apple's colours in `messages_accent_is_apples`
            // instead. Their text colours above still reach AA.
            if p.bubbles != BubbleStyle::Messages {
                pairs.push(("accent text on panel".into(), p.accent, p.panel));
                pairs.push(("button label on accent".into(), p.on_accent, p.accent));
            }
            let pairs: Vec<_> = pairs
                .iter()
                .map(|(what, color, background)| (what.as_str(), *color, *background))
                .collect();
            assert_readable(name, &pairs, 4.5);
        }
        let light = Palette::light();
        assert_readable(
            "light",
            &[
                ("secondary on chat", light.secondary, light.chat),
                ("dim on chat", light.dim, light.chat),
            ],
            4.5,
        );
    }

    /// Links in others' Messages bubbles reach WCAG AA, as does their
    /// secondary text.
    #[test]
    fn links_read_on_messages_bubbles() {
        for palette in [Palette::messages(), Palette::messages_light()] {
            let fill = palette.bubble_in;
            let inside = palette.on_bubble(false);
            for (what, color) in [("link", inside.link), ("secondary", inside.secondary)] {
                let ratio = contrast(color, fill);
                assert!(ratio >= 4.5, "dark {}, {what}: {ratio:.2}:1", palette.dark);
            }
        }
    }

    /// The Messages palettes' accent is the Mac's system blue
    /// (`NSColor.systemBlue`, macOS 27: `#0088FF` in Aqua, `#0091FF` in
    /// Dark Aqua), with white on it, as macOS draws its controls.
    #[test]
    fn messages_accent_is_apples() {
        let light = Palette::messages_light();
        assert_eq!(light.accent, Color32::from_rgb(0x00, 0x88, 0xff));
        assert_eq!(light.on_accent, Color32::WHITE);
        let dark = Palette::messages();
        assert_eq!(dark.accent, Color32::from_rgb(0x00, 0x91, 0xff));
        assert_eq!(dark.on_accent, Color32::WHITE);
    }

    /// Your own Messages bubbles follow a default Mac exactly rather than
    /// WCAG: iMessage blue with white text, links and ticks on it, which
    /// Apple accepts at under 4.5:1 (about 1.9:1 at the light gradient's
    /// cyan top). Their colours are Apple's, and everything on them is
    /// white, the most any colour reaches on that blue.
    #[test]
    fn own_messages_bubbles_follow_apple() {
        for (palette, blue) in [
            (Palette::messages(), MESSAGES_BLUE_DARK),
            (Palette::messages_light(), MESSAGES_BLUE_LIGHT),
        ] {
            assert_eq!(palette.bubble_out_gradient(), Some((blue[0], blue[1])));
            let inside = palette.on_bubble(true);
            let white = |c: Color32| {
                contrast(c, palette.bubble_out)
                    >= contrast(Color32::WHITE, palette.bubble_out) * 0.9
            };
            assert!(white(inside.text), "dark {}: text", palette.dark);
            assert!(white(inside.link), "dark {}: link", palette.dark);
            assert_eq!(inside.accent, Color32::WHITE);
        }
    }

    /// The bubble style never comes from a stored palette, so a cached or
    /// edited one cannot turn a custom theme into the Messages style.
    #[test]
    fn stored_palettes_keep_whatsapp_bubbles() {
        let mut stored = serde_json::to_value(Palette::messages()).unwrap();
        stored["bubbles"] = "messages".into();
        let palette: Palette = serde_json::from_value(stored).unwrap();
        assert_eq!(palette.bubbles, BubbleStyle::WhatsApp);
    }

    /// Bubble contents stay readable for every palette, custom ones included.
    #[test]
    fn bubble_text_is_readable_in_every_palette() {
        let palettes = [
            ("dark", Palette::dark()),
            ("light", Palette::light()),
            ("messages", Palette::messages()),
            ("messages light", Palette::messages_light()),
        ]
        .into_iter()
        .map(|(name, palette)| (name.to_owned(), palette))
        .chain(presets().map(|theme| (theme.filename.clone(), theme.palette)));
        for (name, palette) in palettes {
            for own in [false, true] {
                // Your own Messages bubbles are Apple's white on iMessage
                // blue: see `own_messages_bubbles_follow_apple`.
                if own && palette.bubbles == BubbleStyle::Messages {
                    continue;
                }
                let fill = if own {
                    palette.bubble_out
                } else {
                    palette.bubble_in
                };
                let bubble = palette.on_bubble(own);
                let name = format!("{name}, {} bubble", if own { "own" } else { "their" });
                assert_readable(
                    &name,
                    &[
                        ("text", bubble.text, fill),
                        ("secondary", bubble.secondary, fill),
                        ("dim", bubble.dim, fill),
                    ],
                    4.5,
                );
                assert_readable(&name, &[("read ticks", bubble.read, fill)], 3.0);
            }
        }
    }

    /// WCAG contrast ratio between two opaque colours.
    fn contrast(a: Color32, b: Color32) -> f32 {
        let luminance = |color: Color32| {
            let linear = egui::Rgba::from(color);
            0.2126 * linear.r() + 0.7152 * linear.g() + 0.0722 * linear.b()
        };
        let (light, dark) = {
            let (a, b) = (luminance(a), luminance(b));
            (a.max(b), a.min(b))
        };
        (light + 0.05) / (dark + 0.05)
    }

    #[test]
    fn spotifast_palettes_also_colour_the_conversation() {
        let themes: Vec<_> = presets().collect();
        assert_eq!(themes.len(), 12);
        for theme in themes {
            let palette = theme.palette;
            assert_eq!(palette.chat, palette.window);
            assert_eq!(
                palette.bubble_in,
                palette.surface.lerp_to_gamma(palette.text, 0.05)
            );
            assert_ne!(palette.bubble_out, palette.bubble_in);
            assert_eq!(palette.link, palette.accent);
            // Bubbles stand out from the chat more than surfaces do, and
            // their text stays readable.
            let name = &theme.filename;
            assert!(
                contrast(palette.bubble_in, palette.chat) > contrast(palette.surface, palette.chat),
                "{name}: incoming bubbles stand out"
            );
            assert!(
                contrast(palette.bubble_out, palette.chat) > 1.35,
                "{name}: outgoing bubbles stand out"
            );
            for bubble in [palette.bubble_in, palette.bubble_out] {
                assert!(
                    contrast(palette.text, bubble) >= 4.5,
                    "{name}: text on {bubble:?} is readable"
                );
            }
            assert_eq!(
                palette.dark,
                !matches!(
                    theme.filename.as_str(),
                    "Alucard.json" | "Catppuccin Latte.json" | "Rose Pine Dawn.json"
                )
            );
        }
    }

    #[test]
    fn rose_pine_dawn_hovered_primary_buttons_keep_readable_content() {
        let palette = presets()
            .find(|theme| theme.filename == "Rose Pine Dawn.json")
            .unwrap()
            .palette;
        let ratio = contrast(palette.on_accent, palette.accent_hover);
        assert!(ratio >= 4.5, "hover contrast is only {ratio:.2}:1");
    }

    /// Every colour ZapFast has can be set by name, including the chat
    /// colours Spotifast's palettes lack; explicit ones win over derived ones.
    #[test]
    fn palette_files_set_every_colour_and_keep_explicit_chat_colours() {
        let palette: Palette = fastframe_theme::parse_palette(
            r##"{"base":"light","colors":{"window":"#101010","accent":"#203040","chat":"#010203","bubble_out":"#040506","shadow":"#00000080"}}"##,
        )
        .unwrap();
        assert!(!palette.dark);
        assert_eq!(palette.chat, Color32::from_rgb(1, 2, 3));
        assert_eq!(palette.bubble_out, Color32::from_rgb(4, 5, 6));
        assert_eq!(palette.link, Color32::from_rgb(0x20, 0x30, 0x40));
        assert_eq!(palette.shadow, Color32::from_black_alpha(128));
        assert_eq!(palette.panel, Palette::light().panel);
        for name in [
            "window",
            "panel",
            "surface",
            "surface_hover",
            "surface_active",
            "outline",
            "text",
            "secondary",
            "dim",
            "accent",
            "accent_hover",
            "on_accent",
            "danger",
            "warning",
            "overlay",
            "shadow",
            "chat",
            "bubble_in",
            "bubble_out",
            "link",
            "read",
            "edge",
            "heard",
            "spotlight",
            "close",
            "unheard",
            "voice_bars",
            "hd",
            "hd_text",
            "reply",
            "unread",
            "preview_icon",
            "doodles",
            "status",
            "focus",
        ] {
            let mut palette = Palette::dark();
            assert!(
                fastframe_theme::Palette::set(&mut palette, name, Color32::RED),
                "{name}"
            );
        }
        assert!(
            fastframe_theme::parse_palette::<Palette>(r##"{"colors":{"typo":"#ffffff"}}"##)
                .is_err()
        );
    }

    /// Focus outlines follow the accent unless a theme gives them their own
    /// colour, and palettes cached before `focus` existed still load.
    #[test]
    fn focus_follows_the_accent_unless_a_theme_sets_it() {
        let accent_only: Palette =
            fastframe_theme::parse_palette(r##"{"colors":{"accent":"#203040"}}"##).unwrap();
        assert_eq!(accent_only.focus(), Color32::from_rgb(0x20, 0x30, 0x40));
        let own: Palette = fastframe_theme::parse_palette(
            r##"{"colors":{"accent":"#203040","focus":"#3c3c3c"}}"##,
        )
        .unwrap();
        assert_eq!(own.focus(), Color32::from_rgb(0x3c, 0x3c, 0x3c));
        assert_eq!(own.accent, Color32::from_rgb(0x20, 0x30, 0x40));
        let stored = serde_json::to_value(Palette::dark()).unwrap();
        assert!(stored.get("focus").is_none());
        let cached: Palette = serde_json::from_value(stored).unwrap();
        assert_eq!(cached.focus(), Palette::dark().accent);
        // A primary button keeps a ring that contrasts with its accent fill.
        assert_eq!(own.focus_ring(own.accent), own.on_accent);
        assert_eq!(own.focus_ring(Color32::TRANSPARENT), own.focus());
        let round_trip: Palette =
            serde_json::from_value(serde_json::to_value(own).unwrap()).unwrap();
        assert_eq!(round_trip.focus(), own.focus());
    }

    /// ZapFast's Omarchy template adds the chat colours to the base ones and
    /// renders as Omarchy's own renderer does.
    #[test]
    fn the_omarchy_template_renders_like_omarchy_in_light_and_dark_themes() {
        const TEMPLATE: &str = include_str!("../contrib/omarchy/zapfast.json.tpl");
        for (colors, expected) in [
            (
                include_str!("../tests/fixtures/omarchy/catppuccin.tsv"),
                include_str!("../tests/fixtures/omarchy/catppuccin.json"),
            ),
            (
                include_str!("../tests/fixtures/omarchy/catppuccin-latte.tsv"),
                include_str!("../tests/fixtures/omarchy/catppuccin-latte.json"),
            ),
        ] {
            let actual =
                fastframe_theme::omarchy::render_seed::<Palette>(TEMPLATE, colors).unwrap();
            assert_eq!(
                serde_json::from_str::<serde_json::Value>(&actual).unwrap(),
                serde_json::from_str::<serde_json::Value>(expected).unwrap()
            );
        }
        assert_eq!(DESKTOP_THEMES.omarchy_template, TEMPLATE);
        // A copy of the current template is never taken for an outdated one.
        assert!(
            !DESKTOP_THEMES
                .omarchy_previous_templates
                .contains(&TEMPLATE)
        );
    }

    /// The hook packages install must be the one fastframe-theme describes.
    /// A Windows checkout may turn its line endings into CRLF.
    #[test]
    fn the_shipped_omarchy_hook_has_not_drifted() {
        assert_eq!(
            include_str!("../contrib/omarchy/zapfast-theme").replace("\r\n", "\n"),
            fastframe_theme::omarchy::hook_script("zapfast")
        );
    }

    #[test]
    fn readable_on_leaves_a_readable_colour_alone() {
        let light = Palette::light();
        assert_eq!(
            readable_on(light.bubble_in, light.secondary, light.text, 4.5),
            light.secondary
        );
    }

    #[test]
    fn hsl_hits_the_primaries() {
        assert_eq!(hsl(0.0, 1.0, 0.5), Color32::from_rgb(255, 0, 0));
        assert_eq!(hsl(120.0, 1.0, 0.5), Color32::from_rgb(0, 255, 0));
        assert_eq!(hsl(240.0, 1.0, 0.5), Color32::from_rgb(0, 0, 255));
    }
}
