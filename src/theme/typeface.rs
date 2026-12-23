//! The typefaces offered in Settings, Appearance, Font: the platform's own,
//! the bundled ones, popular ones installed on this computer, and font files
//! the person imported.

use std::collections::{BTreeMap, btree_map::Entry};
use std::path::{Path, PathBuf};
use std::sync::{Arc, LazyLock};

use egui::{FontData, FontDefinitions};
use fastframe_fonts::{FontError, FontSetup, LocalFont, Primary, Weight};

use crate::settings::FontChoice;

/// Nunito, variable from 200 to 1000 (OFL, see `assets/fonts`).
const NUNITO: &[u8] = include_bytes!("../../assets/fonts/Nunito.ttf");

/// The weights Nunito Bold draws ours with: heavier throughout, and still
/// apart from each other.
const HEAVY: [f32; 4] = [700.0, 700.0, 800.0, 900.0];

/// Popular typefaces to offer where they are installed, by their file.
const POPULAR: [(&str, &str); 9] = [
    ("Arial", "arial.ttf"),
    ("Calibri", "calibri.ttf"),
    ("Candara", "Candara.ttf"),
    ("Comic Sans MS", "comic.ttf"),
    ("Corbel", "corbel.ttf"),
    ("Georgia", "georgia.ttf"),
    ("Tahoma", "tahoma.ttf"),
    ("Trebuchet MS", "trebuc.ttf"),
    ("Verdana", "verdana.ttf"),
];

/// The endings of the font files that can be imported.
pub const EXTENSIONS: [&str; 4] = ["ttf", "otf", "ttc", "otc"];

/// A typeface read and checked, ready to lead the interface's families.
pub struct Typeface {
    regular: LocalFont,
    /// A static typeface's bold, from a file of its own.
    bold: Option<LocalFont>,
    weights: Option<[f32; 4]>,
}

impl Typeface {
    /// Reads `choice`, with imported files in `folder`. `None` for the
    /// typefaces the font setup brings itself.
    pub fn load(choice: &FontChoice, folder: &Path) -> Result<Option<Self>, FontError> {
        match choice {
            FontChoice::System | FontChoice::Inter => Ok(None),
            FontChoice::Nunito | FontChoice::NunitoBold => Ok(Some(Self {
                regular: LocalFont::from_bytes(NUNITO.to_vec(), 0)?,
                bold: None,
                weights: (*choice == FontChoice::NunitoBold).then_some(HEAVY),
            })),
            FontChoice::Installed(name) => {
                let path = installed()
                    .iter()
                    .find(|(installed, _)| installed == name)
                    .map(|(_, path)| path.as_path())
                    .ok_or(FontError::NotAFile)?;
                Self::read(path).map(Some)
            }
            FontChoice::File(name) => Self::read(&folder.join(name)).map(Some),
        }
    }

    fn read(path: &Path) -> Result<Self, FontError> {
        Ok(Self {
            regular: LocalFont::load(path, 0)?,
            // Without its bold, the regular one serves at every weight.
            bold: bold_beside(path).and_then(|bold| LocalFont::load(bold, 0).ok()),
            weights: None,
        })
    }

    /// The interface's fonts led by this typeface, `behind` it drawing what
    /// it lacks.
    pub fn definitions(&self, behind: Primary) -> FontDefinitions {
        let led = |font: &LocalFont| {
            FontSetup::default()
                .primary(behind)
                .local_font(font.clone())
        };
        let mut fonts = led(&self.regular).definitions();
        if let Some(bold) = &self.bold {
            let bold = led(bold).system_fallbacks(false).definitions();
            for weight in [Weight::SemiBold, Weight::Bold] {
                if let Some((key, data)) = leader(&bold, weight) {
                    fonts.font_data.insert(key, data);
                }
            }
        }
        if let Some(weights) = self.weights {
            for (weight, value) in Weight::ALL.into_iter().zip(weights) {
                if let Some((key, data)) = leader(&fonts, weight) {
                    let mut data = (*data).clone();
                    data.tweak.coords =
                        egui::epaint::text::VariationCoords::new([(b"wght", value)]);
                    fonts.font_data.insert(key, Arc::new(data));
                }
            }
        }
        fonts
    }
}

/// The face that leads `weight`'s family, with its key.
fn leader(fonts: &FontDefinitions, weight: Weight) -> Option<(String, Arc<FontData>)> {
    let key = fonts.families.get(&weight.family())?.first()?;
    Some((key.clone(), Arc::clone(fonts.font_data.get(key)?)))
}

/// Puts the capitals of each family's leading face in the middle of its
/// lines, keeping the lines' height. Typefaces differ in the room they leave
/// above and below (Calibri's capitals sit 2.6 points high in a message), and
/// the layouts centre lines beside icons and in controls. Changing the face's
/// own measures moves its baseline, so whatever stands on it follows.
pub fn centre_capitals(fonts: &mut FontDefinitions) {
    let mut centred: BTreeMap<*const u8, FontData> = BTreeMap::new();
    for (family, keys) in &fonts.families {
        let Some(key) = keys.first() else { continue };
        if *family == egui::FontFamily::Monospace {
            continue;
        }
        let Some(data) = fonts.font_data.get_mut(key) else {
            continue;
        };
        let bytes = (*data.font).as_ref();
        // The weights share one file, so its changed copy is shared too.
        let mut face = match centred.entry(bytes.as_ptr()) {
            Entry::Occupied(copy) => copy.get().clone(),
            Entry::Vacant(place) => {
                let Some(bytes) = with_capitals_centred(bytes, data.index) else {
                    continue;
                };
                place.insert(FontData::from_owned(bytes)).clone()
            }
        };
        face.index = data.index;
        face.tweak = data.tweak.clone();
        *data = Arc::new(face);
    }
}

/// The font file `bytes` with the ascent and descent of its face `index`
/// shared out evenly around its capitals. `None` where they already are, or
/// where the file does not say how tall its capitals stand.
fn with_capitals_centred(bytes: &[u8], index: u32) -> Option<Vec<u8>> {
    use skrifa::MetadataProvider as _;
    let face = skrifa::FontRef::from_index(bytes, index).ok()?;
    let metrics = face.metrics(
        skrifa::instance::Size::unscaled(),
        skrifa::instance::LocationRef::default(),
    );
    let capitals = metrics.cap_height.filter(|height| *height > 0.0)?;
    let line = metrics.ascent - metrics.descent + metrics.leading;
    let ascent = (line + capitals) / 2.0;
    if (metrics.ascent - ascent).abs() < f32::from(metrics.units_per_em) / 100.0 {
        return None;
    }
    let ascent = ascent.round() as i16;
    let descent = ascent - line.round() as i16;
    let table = |tag: &[u8; 4]| {
        let record = face
            .table_directory
            .table_records()
            .iter()
            .find(|record| record.tag() == skrifa::Tag::new(tag))?;
        Some(record.offset() as usize)
    };
    // The line's measures in `hhea`, and in `OS/2`, which a face may ask to
    // be read instead: ascent, descent and gap, each two bytes.
    let places = [table(b"hhea")? + 4, table(b"OS/2")? + 68];
    let mut bytes = bytes.to_vec();
    for place in places {
        for (nth, value) in [ascent, descent, 0].into_iter().enumerate() {
            let at = place + nth * 2;
            bytes
                .get_mut(at..at + 2)?
                .copy_from_slice(&value.to_be_bytes());
        }
    }
    Some(bytes)
}

/// The popular typefaces installed here, looked for once.
fn installed() -> &'static [(&'static str, PathBuf)] {
    static INSTALLED: LazyLock<Vec<(&'static str, PathBuf)>> = LazyLock::new(|| {
        let folders = fastframe_fonts::system::font_directories();
        POPULAR
            .into_iter()
            .filter_map(|(name, file)| {
                let path = folders
                    .iter()
                    .map(|folder| folder.join(file))
                    .find(|path| path.is_file())?;
                Some((name, path))
            })
            .collect()
    });
    &INSTALLED
}

/// Every typeface to offer, with the files imported to `folder` last.
pub fn choices(folder: &Path) -> Vec<FontChoice> {
    let mut choices = vec![
        FontChoice::System,
        FontChoice::Inter,
        FontChoice::Nunito,
        FontChoice::NunitoBold,
    ];
    choices.extend(
        installed()
            .iter()
            .map(|(name, _)| FontChoice::Installed((*name).to_owned())),
    );
    let mut files: Vec<String> = std::fs::read_dir(folder)
        .into_iter()
        .flatten()
        .filter_map(|entry| entry.ok()?.file_name().into_string().ok())
        .filter(|name| is_font(Path::new(name)))
        .collect();
    files.sort_by_key(|name| name.to_lowercase());
    choices.extend(files.into_iter().map(FontChoice::File));
    choices
}

fn is_font(path: &Path) -> bool {
    path.extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| {
            EXTENSIONS
                .iter()
                .any(|known| known.eq_ignore_ascii_case(extension))
        })
}

/// The bold of the typeface in `path`, where it is a file beside it: named
/// as its makers do (`Nunito-Regular`, `Nunito-Bold`) or as Windows does
/// (`calibri`, `calibrib`).
fn bold_beside(path: &Path) -> Option<PathBuf> {
    let stem = path.file_stem()?.to_str()?;
    let extension = path.extension()?.to_str()?;
    let base = stem.strip_suffix("-Regular").unwrap_or(stem);
    ["-Bold", " Bold", "b", "bd"]
        .into_iter()
        .map(|bold| path.with_file_name(format!("{base}{bold}.{extension}")))
        .find(|path| path.is_file())
}

/// Copies the font file `from`, and its bold where there is one beside it,
/// into `folder`, once it is known to draw the interface.
pub fn import(from: &Path, folder: &Path) -> Result<FontChoice, FontError> {
    LocalFont::load(from, 0)?;
    let name = from
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or(FontError::NotAFile)?;
    std::fs::create_dir_all(folder).map_err(FontError::Io)?;
    for path in std::iter::once(from.to_path_buf()).chain(bold_beside(from)) {
        let to = folder.join(path.file_name().ok_or(FontError::NotAFile)?);
        // Copying a file already imported onto itself would empty it.
        if to != path {
            std::fs::copy(&path, to).map_err(FontError::Io)?;
        }
    }
    Ok(FontChoice::File(name.to_owned()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn weight_of(fonts: &FontDefinitions, weight: Weight) -> egui::epaint::text::VariationCoords {
        leader(fonts, weight).unwrap().1.tweak.coords.clone()
    }

    fn bytes(fonts: &FontDefinitions, weight: Weight) -> Vec<u8> {
        let (_, data) = leader(fonts, weight).unwrap();
        (*data.font).as_ref().to_vec()
    }

    #[test]
    fn nunito_leads_every_weight_and_its_bold_is_heavier() {
        let fonts = |choice| {
            Typeface::load(&choice, Path::new(""))
                .unwrap()
                .unwrap()
                .definitions(Primary::Inter)
        };
        let (plain, bold) = (fonts(FontChoice::Nunito), fonts(FontChoice::NunitoBold));
        for (weight, heavy) in Weight::ALL.into_iter().zip(HEAVY) {
            let coords = |value| egui::epaint::text::VariationCoords::new([(b"wght", value)]);
            assert_eq!(bytes(&plain, weight), NUNITO);
            assert_eq!(weight_of(&plain, weight), coords(weight.value()));
            assert_eq!(weight_of(&bold, weight), coords(heavy));
        }
    }

    /// Capitals sit in the middle of a line in every typeface offered here,
    /// and its lines stay as tall.
    #[test]
    fn capitals_are_centred_in_every_typeface() {
        // Nunito with its letters moved high, as Calibri's are.
        let folder = tempfile::tempdir().unwrap();
        let mut high = NUNITO.to_vec();
        let os2 = high.windows(4).position(|tag| tag == b"OS/2").unwrap();
        let at = u32::from_be_bytes(high[os2 + 8..os2 + 12].try_into().unwrap()) as usize + 68;
        high[at..at + 6].copy_from_slice(&[750_i16, -250, 364].map(i16::to_be_bytes).concat());
        std::fs::write(folder.path().join("High.ttf"), high).unwrap();
        for choice in choices(folder.path()) {
            let before = match Typeface::load(&choice, folder.path()).unwrap() {
                Some(face) => face.definitions(Primary::Inter),
                None if choice == FontChoice::Inter => {
                    FontSetup::default().primary(Primary::Inter).definitions()
                }
                None => FontSetup::default().definitions(),
            };
            let mut after = before.clone();
            centre_capitals(&mut after);
            let line = |fonts: &FontDefinitions, weight| {
                use skrifa::MetadataProvider as _;
                let bytes = bytes(fonts, weight);
                let index = leader(fonts, weight).unwrap().1.index;
                let metrics = skrifa::FontRef::from_index(&bytes, index).unwrap().metrics(
                    skrifa::instance::Size::new(100.0),
                    skrifa::instance::LocationRef::default(),
                );
                let height = metrics.ascent - metrics.descent + metrics.leading;
                let low = |capitals: f32| metrics.ascent - capitals / 2.0 - height / 2.0;
                (height, metrics.cap_height.map(low))
            };
            for weight in Weight::ALL {
                let (tall, stated) = line(&before, weight);
                if stated.is_none() {
                    // Some Linux systems' own font: it is left as it is.
                    assert!(bytes(&after, weight) == bytes(&before, weight));
                    continue;
                }
                let (height, low) = line(&after, weight);
                let low = low.unwrap();
                assert!((height - tall).abs() < 0.2, "{choice:?}: {tall}, {height}");
                assert!(low.abs() <= 1.0, "{choice:?}: {low} of 100 low");
            }
        }
    }

    /// An imported file is copied with its bold, offered by its name, and
    /// draws headings in that bold. Something else is refused, and nothing
    /// is copied.
    #[test]
    fn a_font_file_is_imported_with_its_bold() {
        let directory = tempfile::tempdir().unwrap();
        let (from, folder) = (
            directory.path().join("from"),
            directory.path().join("fonts"),
        );
        std::fs::create_dir_all(&from).unwrap();
        std::fs::write(from.join("Mine-Regular.ttf"), NUNITO).unwrap();
        std::fs::write(from.join("Mine-Bold.ttf"), fastframe_fonts::INTER).unwrap();
        std::fs::write(from.join("Broken.ttf"), b"not a font").unwrap();
        assert!(import(&from.join("Broken.ttf"), &folder).is_err());
        assert!(!folder.exists());

        let choice = import(&from.join("Mine-Regular.ttf"), &folder).unwrap();
        assert_eq!(choice, FontChoice::File("Mine-Regular.ttf".into()));
        assert_eq!(choice.label(), "Mine-Regular");
        assert!(choices(&folder).contains(&choice));
        // Importing it again from where it now is leaves it whole.
        import(&folder.join("Mine-Regular.ttf"), &folder).unwrap();
        let fonts = Typeface::load(&choice, &folder)
            .unwrap()
            .unwrap()
            .definitions(Primary::Inter);
        let drawn = |weight| bytes(&fonts, weight).len();
        assert_eq!(drawn(Weight::Regular), NUNITO.len());
        assert_eq!(drawn(Weight::Bold), fastframe_fonts::INTER.len());
    }
}
