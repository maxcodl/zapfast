//! Chat themes: a background gradient and matching bubble colours for one
//! conversation. They exist only on this computer; nothing is sent.

use egui::Color32;
use serde::{Deserialize, Serialize};

use crate::theme::{Palette, contrast, readable_on};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ChatTheme {
    Lavender,
    Ocean,
    Forest,
    Sunset,
    Rose,
    Mint,
    Midnight,
    Peach,
    Berry,
    Graphite,
}

impl ChatTheme {
    pub const ALL: [Self; 10] = [
        Self::Lavender,
        Self::Ocean,
        Self::Forest,
        Self::Sunset,
        Self::Rose,
        Self::Mint,
        Self::Midnight,
        Self::Peach,
        Self::Berry,
        Self::Graphite,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Lavender => "Lavender",
            Self::Ocean => "Ocean",
            Self::Forest => "Forest",
            Self::Sunset => "Sunset",
            Self::Rose => "Rose",
            Self::Mint => "Mint",
            Self::Midnight => "Midnight",
            Self::Peach => "Peach",
            Self::Berry => "Berry",
            Self::Graphite => "Graphite",
        }
    }

    /// The hues of the background's top, which your bubbles share, and of
    /// its bottom.
    fn hues(self) -> (Color32, Color32) {
        let rgb = Color32::from_rgb;
        match self {
            Self::Lavender => (rgb(0x7c, 0x5c, 0xe0), rgb(0xd0, 0x6a, 0xc8)),
            Self::Ocean => (rgb(0x1e, 0x88, 0xe5), rgb(0x26, 0xc6, 0xda)),
            Self::Forest => (rgb(0x2e, 0x9d, 0x5b), rgb(0xa3, 0xb1, 0x3a)),
            Self::Sunset => (rgb(0xf0, 0x6a, 0x3c), rgb(0xb0, 0x4a, 0xc0)),
            Self::Rose => (rgb(0xe0, 0x4f, 0x7f), rgb(0xf0, 0x90, 0x90)),
            Self::Mint => (rgb(0x14, 0xa8, 0x98), rgb(0x6f, 0xd0, 0x8c)),
            Self::Midnight => (rgb(0x3d, 0x5a, 0xd0), rgb(0x6a, 0x3f, 0xc0)),
            Self::Peach => (rgb(0xe8, 0x8a, 0x3a), rgb(0xf2, 0xb8, 0x80)),
            Self::Berry => (rgb(0xb0, 0x30, 0x90), rgb(0x50, 0x50, 0xd8)),
            Self::Graphite => (rgb(0x70, 0x78, 0x84), rgb(0x9a, 0xa0, 0xaa)),
        }
    }

    /// The background's colours, top to bottom.
    pub fn background(self, dark: bool) -> (Color32, Color32) {
        let (top, bottom) = self.hues();
        if dark {
            let base = Color32::from_rgb(0x10, 0x11, 0x15);
            (
                base.lerp_to_gamma(top, 0.14),
                base.lerp_to_gamma(bottom, 0.24),
            )
        } else {
            (
                Color32::WHITE.lerp_to_gamma(top, 0.18),
                Color32::WHITE.lerp_to_gamma(bottom, 0.34),
            )
        }
    }

    /// `palette` in this theme's conversation colours. The Messages palettes
    /// keep their own bubbles, whose white text needs their blue.
    pub fn apply(self, palette: &Palette) -> Palette {
        let (chat, _) = self.background(palette.dark);
        if palette.vibrant() {
            return Palette { chat, ..*palette };
        }
        let (hue, _) = self.hues();
        let (base_in, base_out) = if palette.dark {
            (
                Color32::from_rgb(0x26, 0x28, 0x2e).lerp_to_gamma(hue, 0.10),
                hue.lerp_to_gamma(Color32::BLACK, 0.45),
            )
        } else {
            (Color32::WHITE, Color32::WHITE.lerp_to_gamma(hue, 0.32))
        };
        // Any palette's text stays readable on the bubbles.
        let away = if palette.dark {
            Color32::BLACK
        } else {
            Color32::WHITE
        };
        let bubble = |mut fill: Color32| {
            for _ in 0..20 {
                if contrast(palette.text, fill) >= 4.5 {
                    break;
                }
                fill = fill.lerp_to_gamma(away, 0.1);
            }
            fill
        };
        let (bubble_in, bubble_out) = (bubble(base_in), bubble(base_out));
        let link = readable_on(bubble_in, palette.link, palette.text, 4.5);
        Palette {
            chat,
            bubble_in,
            bubble_out,
            link: readable_on(bubble_out, link, palette.text, 4.5),
            ..*palette
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_theme_stays_readable_in_every_palette() {
        let palettes = [Palette::dark(), Palette::light()]
            .into_iter()
            .chain(crate::theme::presets().map(|theme| theme.palette));
        for palette in palettes {
            for theme in ChatTheme::ALL {
                let themed = theme.apply(&palette);
                for own in [true, false] {
                    let fill = if own {
                        themed.bubble_out
                    } else {
                        themed.bubble_in
                    };
                    let on = themed.on_bubble(own);
                    for (name, color) in [
                        ("text", on.text),
                        ("secondary", on.secondary),
                        ("link", on.link),
                    ] {
                        let ratio = contrast(color, fill);
                        assert!(ratio >= 4.5, "{theme:?} own={own} {name}: {ratio}");
                    }
                }
            }
        }
    }

    #[test]
    fn messages_palettes_keep_their_bubbles() {
        let palette = Palette::messages();
        let themed = ChatTheme::Ocean.apply(&palette);
        assert_eq!(themed.bubble_out, palette.bubble_out);
        assert_eq!(themed.bubbles, palette.bubbles);
        assert_ne!(themed.chat, palette.chat);
    }
}
