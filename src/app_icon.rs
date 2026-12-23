//! The app's own icon, which the reader picks: the one ZapFast ships, or a
//! speech bubble on a coloured tile. It is drawn in the window, the taskbar
//! and the tray. The program file and its shortcuts keep the shipped one.

use std::borrow::Cow;
use std::sync::atomic::{AtomicU8, Ordering};

use serde::{Deserialize, Serialize};

/// Which icon the app wears.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AppIcon {
    #[default]
    Original,
    Emerald,
    NightLime,
    Lime,
    Midnight,
    Mint,
    Sky,
    Violet,
    Sunset,
    Paper,
    Gold,
}

/// The icon worn now. The tray draws its icon through a plain function, on a
/// thread of its own.
static WORN: AtomicU8 = AtomicU8::new(0);

impl AppIcon {
    /// In the order they are declared.
    pub const ALL: [Self; 11] = [
        Self::Original,
        Self::Emerald,
        Self::NightLime,
        Self::Lime,
        Self::Midnight,
        Self::Mint,
        Self::Sky,
        Self::Violet,
        Self::Sunset,
        Self::Paper,
        Self::Gold,
    ];

    /// The icon the app wears.
    pub fn worn() -> Self {
        Self::ALL[usize::from(WORN.load(Ordering::Relaxed))]
    }

    /// Makes this the app's icon. Tests share the process, so there it stays.
    pub fn wear(self) {
        if !cfg!(test) {
            WORN.store(self as u8, Ordering::Relaxed);
        }
    }

    pub fn label(self, locale: crate::i18n::Locale) -> Cow<'static, str> {
        use crate::i18n::gettext;
        match self {
            Self::Original => gettext(locale, "Original"),
            Self::Emerald => gettext(locale, "Emerald"),
            Self::NightLime => gettext(locale, "Night lime"),
            Self::Lime => gettext(locale, "Lime"),
            Self::Midnight => gettext(locale, "Midnight"),
            Self::Mint => gettext(locale, "Mint"),
            Self::Sky => gettext(locale, "Sky"),
            Self::Violet => gettext(locale, "Violet"),
            Self::Sunset => gettext(locale, "Sunset"),
            Self::Paper => gettext(locale, "Paper"),
            Self::Gold => gettext(locale, "Gold"),
        }
    }

    /// The tile's colour at its top and bottom, and the bubble's; `None` for
    /// the shipped icon, a drawing of its own.
    fn colours(self) -> Option<[&'static str; 3]> {
        Some(match self {
            Self::Original => return None,
            Self::Emerald => ["#2fe0a5", "#007a5e", "#ffffff"],
            Self::NightLime => ["#26350f", "#0a0f06", "#b4e03a"],
            Self::Lime => ["#d2f55a", "#7fb414", "#141c09"],
            Self::Midnight => ["#2a3138", "#07090a", "#ffffff"],
            Self::Mint => ["#1b2024", "#07090a", "#3fe0ae"],
            Self::Sky => ["#5cc8ff", "#1468d8", "#ffffff"],
            Self::Violet => ["#b48cff", "#5a2fd0", "#ffffff"],
            Self::Sunset => ["#ff9a5a", "#d8336f", "#ffffff"],
            Self::Paper => ["#ffffff", "#dde3e1", "#00a884"],
            Self::Gold => ["#ffd86b", "#e08a12", "#2a1a02"],
        })
    }

    /// The drawing, for a tile of any size.
    pub fn svg(self) -> Option<String> {
        let [top, bottom, bubble] = self.colours()?;
        Some(format!(
            r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 128 128" width="128" height="128">
<defs><linearGradient id="t" x1="0" y1="0" x2="0.35" y2="1"><stop offset="0" stop-color="{top}"/><stop offset="1" stop-color="{bottom}"/></linearGradient></defs>
<path d="M64 4C108 4 124 20 124 64S108 124 64 124 4 108 4 64 20 4 64 4Z" fill="url(#t)"/>
<path d="M64 27C41.9 27 25 42.2 25 62c0 8.2 2.9 15.6 7.8 21.5L29 98.4c-.7 2.8 1.9 5.2 4.6 4.2l15.9-5.400C54 98.9 58.9 99.8 64 99.8c22.1 0 39-15.2 39-37.800S86.1 27 64 27Z" fill="{bubble}"/>
</svg>"##
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every icon is a drawing of its own, at the sizes the window, the
    /// taskbar and the tray ask for.
    #[test]
    fn every_icon_draws_and_differs() {
        for size in [16, 128] {
            let mut seen = Vec::new();
            for (place, icon) in AppIcon::ALL.into_iter().enumerate() {
                assert_eq!(icon as usize, place, "{icon:?} is where it is found");
                let rgba = crate::util::icon_rgba(icon, size);
                assert_eq!(rgba.len(), size * size * 4);
                assert_eq!(rgba[3], 0, "{icon:?} has round corners");
                let middle = (size / 2 * size + size / 2) * 4;
                assert_eq!(rgba[middle + 3], 255, "{icon:?} is solid");
                assert!(!seen.contains(&rgba), "{icon:?} is another's");
                seen.push(rgba);
            }
        }
    }
}
