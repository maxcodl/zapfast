//! The themes ZapFast ships: five of its own, and the palettes it shares with
//! Spotifast with every colour ZapFast has.
//!
//! They become ordinary files in the themes folder, which are the reader's
//! from then on: one they changed is never rewritten, and one they deleted
//! stays deleted.

use std::collections::BTreeSet;
use std::io;
use std::path::Path;

use fastframe_theme::presets;

use super::{CustomTheme, Palette};

macro_rules! theme {
    ($file:literal) => {
        ($file, include_str!(concat!("../../assets/themes/", $file)))
    };
}

/// ZapFast's own.
const OWN: [(&str, &str); 5] = [
    theme!("citron.json"),
    theme!("espresso.json"),
    theme!("evergreen.json"),
    theme!("sagebrush.json"),
    theme!("verdigris.json"),
];

/// The shared ones. fastframe-theme installs them with fewer colours.
const SHARED: [(&str, &str); 12] = [
    theme!("Alucard.json"),
    theme!("Catppuccin Frappe.json"),
    theme!("Catppuccin Latte.json"),
    theme!("Catppuccin Macchiato.json"),
    theme!("Catppuccin.json"),
    theme!("Dracula.json"),
    theme!("Nord.json"),
    theme!("Ristretto.json"),
    theme!("Rose Pine Dawn.json"),
    theme!("Rose Pine Moon.json"),
    theme!("Rose Pine.json"),
    theme!("Tokyo Night.json"),
];

/// Lists our own themes already installed in the folder, as
/// `presets::INSTALLED` lists the shared ones.
const INSTALLED: &str = ".installed-zapfast-themes";

/// Every shipped theme, as it is installed.
pub fn themes() -> impl Iterator<Item = CustomTheme> {
    OWN.into_iter()
        .chain(SHARED)
        .map(|(filename, text)| CustomTheme {
            filename: filename.into(),
            palette: fastframe_theme::parse_palette::<Palette>(text)
                .unwrap_or_else(|error| panic!("the shipped theme {filename}: {error}")),
        })
}

fn listed(record: &Path) -> BTreeSet<String> {
    std::fs::read_to_string(record)
        .map(|text| text.lines().map(str::to_owned).collect())
        .unwrap_or_default()
}

/// Installs the shipped themes into `folder`. Runs before fastframe-theme
/// installs the shared ones, which leaves a file already there alone.
pub fn install(folder: &Path) -> io::Result<()> {
    std::fs::create_dir_all(folder)?;
    let absent = |name: &str| std::fs::symlink_metadata(folder.join(name)).is_err();
    let record = folder.join(INSTALLED);
    let mut installed = listed(&record);
    let before = installed.len();
    for (name, text) in OWN {
        if installed.insert(name.to_owned()) && absent(name) {
            std::fs::write(folder.join(name), text)?;
        }
    }
    if installed.len() != before {
        let names: String = installed.iter().map(|name| format!("{name}\n")).collect();
        std::fs::write(&record, names)?;
    }
    let shared = listed(&folder.join(presets::INSTALLED));
    for (name, text) in SHARED {
        let new = absent(name) && !shared.contains(name);
        if new || is_as_first_shipped(folder, name) {
            std::fs::write(folder.join(name), text)?;
        }
    }
    Ok(())
}

/// Whether the shared theme `name` is still the file fastframe-theme wrote,
/// without the colours only ZapFast has.
fn is_as_first_shipped(folder: &Path, name: &str) -> bool {
    let path = folder.join(name);
    std::fs::symlink_metadata(&path).is_ok_and(|file| file.is_file())
        && std::fs::read_to_string(&path).is_ok_and(|text| {
            presets::FILES
                .iter()
                .any(|(file, first)| *file == name && first.lines().eq(text.lines()))
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(name: &str) -> &'static str {
        OWN.iter()
            .chain(&SHARED)
            .find(|(file, _)| *file == name)
            .unwrap()
            .1
    }

    #[test]
    fn every_theme_reads_and_the_shared_ones_keep_their_colours() {
        assert_eq!(themes().count(), OWN.len() + SHARED.len());
        assert_eq!(SHARED.len(), presets::FILES.len());
        for theme in super::super::presets() {
            let ours = themes().find(|ours| ours.filename == theme.filename);
            let (ours, first) = (ours.unwrap().palette, theme.palette);
            assert_eq!(ours.window, first.window, "{}", theme.filename);
            assert_eq!(ours.accent, first.accent, "{}", theme.filename);
            assert_eq!(ours.bubble_out, first.bubble_out, "{}", theme.filename);
            assert_ne!(
                ours.heard(),
                ours.unheard(ours.accent),
                "{}: a heard voice message looks different",
                theme.filename
            );
        }
    }

    #[test]
    fn a_new_folder_gets_them_all_once() {
        let folder = tempfile::tempdir().unwrap();
        install(folder.path()).unwrap();
        presets::install(folder.path()).unwrap();
        let read = |name: &str| std::fs::read_to_string(folder.path().join(name));
        for name in ["citron.json", "Nord.json"] {
            assert_eq!(read(name).unwrap(), text(name));
            // Deleted, it stays deleted.
            std::fs::remove_file(folder.path().join(name)).unwrap();
        }
        install(folder.path()).unwrap();
        presets::install(folder.path()).unwrap();
        assert!(read("citron.json").is_err());
        assert!(read("Nord.json").is_err());
    }

    #[test]
    fn only_untouched_themes_gain_the_new_colours() {
        let folder = tempfile::tempdir().unwrap();
        presets::install(folder.path()).unwrap();
        let path = |name: &str| folder.path().join(name);
        std::fs::write(path("Dracula.json"), "mine").unwrap();
        std::fs::write(path("citron.json"), "mine too").unwrap();
        install(folder.path()).unwrap();
        let read = |name: &str| std::fs::read_to_string(path(name)).unwrap();
        assert_eq!(read("Nord.json"), text("Nord.json"));
        assert_eq!(read("Dracula.json"), "mine");
        assert_eq!(read("citron.json"), "mine too");
        assert_eq!(read("verdigris.json"), text("verdigris.json"));
    }
}
