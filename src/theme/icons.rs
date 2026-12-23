//! The icon packs offered in Settings, Appearance, Icons, and the person's
//! own SVG files. Both stand in front of the built-in files by name, so every
//! place that draws an [`Icon`] follows them.

use std::borrow::Cow;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::{Arc, LazyLock, Mutex};

use resvg::{tiny_skia, usvg};

use super::Icon;
use crate::settings::IconPack;

/// The largest SVG file read. Icons take a few hundred bytes.
const LARGEST: u64 = 256 * 1024;
/// The canvas icons are drawn on.
const CANVAS: f32 = 24.0;
/// The most of the canvas an imported drawing fills, as the built-in ones do.
const FILLED: f32 = 22.0;
/// How much heavier or lighter the outlines of a restroked pack are.
const THIN: f32 = 0.7;
const BOLD: f32 = 1.4;

const SAMPLE: &str = "bytes://zapfast-pack-";

type Files = LazyLock<HashMap<String, String>>;

macro_rules! pack {
    ($file:literal) => {
        LazyLock::new(|| {
            serde_json::from_str(include_str!(concat!(
                "../../assets/icons/packs/",
                $file,
                ".json"
            )))
            .expect("a bundled icon pack")
        })
    };
}

static TABLER: Files = pack!("tabler");
static TABLER_FILLED: Files = pack!("tabler-filled");
static PHOSPHOR_BOLD: Files = pack!("phosphor-bold");
static PHOSPHOR_FILLED: Files = pack!("phosphor-fill");
static MATERIAL: Files = pack!("material");
static MATERIAL_BOLD: Files = pack!("material-bold");
static MATERIAL_FILLED: Files = pack!("material-fill");
static FLUENT: Files = pack!("fluent");
static SOLAR: Files = pack!("solar");

/// The name an icon's file has, without its ending.
pub fn name(icon: Icon) -> &'static str {
    let file = icon
        .uri()
        .trim_start_matches("bytes://zapfast-icon-")
        .trim_end_matches(".svg");
    file.strip_prefix("lucide-").unwrap_or(file)
}

/// The name packs know an icon by: the window's buttons and the deleted mark
/// are ZapFast's own, so they borrow a common one.
fn pack_name(icon: Icon) -> &'static str {
    match icon {
        Icon::WindowMinimize => "minus",
        Icon::WindowMaximize => "square",
        Icon::WindowRestore => "copy",
        Icon::WindowClose => "x",
        Icon::Deleted => "trash-2",
        icon => name(icon),
    }
}

/// `pack`'s drawing of `icon`, or `None` where the built-in one stays.
fn drawing(pack: IconPack, icon: Icon) -> Option<Cow<'static, [u8]>> {
    let from = |files: &'static Files| {
        files
            .get(pack_name(icon))
            .map(|svg| Cow::Borrowed(svg.as_bytes()))
    };
    let built_in = |factor| Some(Cow::Owned(restroke(icon.bytes(), factor)));
    match pack {
        IconPack::Default => None,
        IconPack::Thin => built_in(THIN),
        IconPack::Bold => built_in(BOLD),
        IconPack::Tabler => from(&TABLER),
        IconPack::TablerBold => from(&TABLER)
            .map(|svg| Cow::Owned(restroke(&svg, BOLD)))
            .or_else(|| built_in(BOLD)),
        IconPack::TablerFilled => from(&TABLER_FILLED)
            .or_else(|| from(&TABLER))
            .or_else(|| built_in(BOLD)),
        IconPack::PhosphorBold => from(&PHOSPHOR_BOLD).or_else(|| built_in(BOLD)),
        IconPack::PhosphorFilled => from(&PHOSPHOR_FILLED).or_else(|| built_in(BOLD)),
        IconPack::Material => from(&MATERIAL),
        // What a heavy pack lacks comes from our own at a matching weight.
        IconPack::MaterialBold => from(&MATERIAL_BOLD).or_else(|| built_in(BOLD)),
        IconPack::MaterialFilled => from(&MATERIAL_FILLED).or_else(|| built_in(BOLD)),
        IconPack::Fluent => from(&FLUENT).or_else(|| built_in(BOLD)),
        IconPack::Solar => from(&SOLAR).or_else(|| built_in(BOLD)),
    }
}

/// `svg` with every outline `factor` times as wide.
fn restroke(svg: &[u8], factor: f32) -> Vec<u8> {
    const KEY: &str = "stroke-width=\"";
    let svg = String::from_utf8_lossy(svg);
    let mut parts = svg.split(KEY);
    let mut out = parts.next().unwrap_or_default().to_owned();
    for part in parts {
        out.push_str(KEY);
        match part.split_once('"') {
            Some((width, rest)) if width.parse::<f32>().is_ok() => {
                let width = width.parse::<f32>().unwrap_or_default() * factor;
                out.push_str(&format!("{width}\"{rest}"));
            }
            _ => out.push_str(part),
        }
    }
    out.into_bytes()
}

/// Serves the chosen pack and the person's own icons before the built-in
/// loader is asked, which was added earlier.
#[derive(Default)]
struct Loader {
    icons: Mutex<HashMap<&'static str, Arc<[u8]>>>,
}

impl Loader {
    fn icons(&self) -> std::sync::MutexGuard<'_, HashMap<&'static str, Arc<[u8]>>> {
        self.icons
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }
}

impl egui::load::BytesLoader for Loader {
    fn id(&self) -> &str {
        "zapfast-icon-packs"
    }

    fn load(&self, _: &egui::Context, uri: &str) -> egui::load::BytesLoadResult {
        let bytes = match uri.strip_prefix(SAMPLE) {
            Some(sample) => sampled(sample),
            None => self.icons().get(uri).map(|bytes| bytes.to_vec()),
        };
        match bytes {
            Some(bytes) => Ok(egui::load::BytesPoll::Ready {
                size: None,
                bytes: bytes.into(),
                mime: Some("image/svg+xml".to_owned()),
            }),
            None => Err(egui::load::LoadError::NotSupported),
        }
    }

    fn forget(&self, _: &str) {}

    fn forget_all(&self) {}

    fn byte_size(&self) -> usize {
        self.icons().values().map(|bytes| bytes.len()).sum()
    }
}

/// An icon drawn as `pack` has it, whichever pack is in use.
pub fn sample(pack: IconPack, icon: Icon, tint: egui::Color32, size: f32) -> egui::Image<'static> {
    egui::Image::new(format!("{SAMPLE}{}-{}.svg", pack as usize, icon as usize))
        .tint(tint)
        .fit_to_exact_size(egui::Vec2::splat(size))
}

fn sampled(sample: &str) -> Option<Vec<u8>> {
    let (pack, icon) = sample.strip_suffix(".svg")?.split_once('-')?;
    let pack = *IconPack::ALL.get(pack.parse::<usize>().ok()?)?;
    let icon = *Icon::ALL.get(icon.parse::<usize>().ok()?)?;
    Some(drawing(pack, icon).map_or_else(|| icon.bytes().to_vec(), Cow::into_owned))
}

fn loader(ctx: &egui::Context) -> Option<Arc<Loader>> {
    ctx.data(|data| data.get_temp(egui::Id::unique("icon-packs")))
}

/// Draws the interface with `pack` and the icons imported to `folder`.
pub fn apply(ctx: &egui::Context, pack: IconPack, folder: &Path) {
    let loader = loader(ctx).unwrap_or_else(|| {
        let loader = Arc::<Loader>::default();
        ctx.add_bytes_loader(loader.clone());
        ctx.data_mut(|data| data.insert_temp(egui::Id::unique("icon-packs"), loader.clone()));
        loader
    });
    let own = own(folder);
    let icons = Icon::ALL
        .iter()
        .filter_map(|icon| {
            let imported = own
                .contains(name(*icon))
                .then(|| std::fs::read(file(folder, *icon)).ok())
                .flatten()
                .map(Cow::Owned);
            let bytes = imported.or_else(|| drawing(pack, *icon))?;
            Some((icon.uri(), Arc::from(bytes.as_ref())))
        })
        .collect();
    *loader.icons() = icons;
    for icon in Icon::ALL {
        ctx.forget_image(icon.uri());
    }
    ctx.request_repaint();
}

/// Whether a pack or the person changed `icon`.
pub fn is_changed(ctx: &egui::Context, icon: Icon) -> bool {
    loader(ctx).is_some_and(|loader| loader.icons().contains_key(icon.uri()))
}

fn file(folder: &Path, icon: Icon) -> PathBuf {
    folder.join(format!("{}.svg", name(icon)))
}

/// The names of the icons imported to `folder`.
pub fn own(folder: &Path) -> HashSet<String> {
    std::fs::read_dir(folder)
        .into_iter()
        .flatten()
        .filter_map(|entry| {
            let name = entry.ok()?.file_name().into_string().ok()?;
            name.strip_suffix(".svg").map(str::to_owned)
        })
        .collect()
}

/// Copies `from` into `folder` as `icon`, once it is known to draw one.
pub fn import(from: &Path, folder: &Path, icon: Icon) -> std::io::Result<()> {
    if std::fs::metadata(from)?.len() > LARGEST {
        return Err(std::io::ErrorKind::FileTooLarge.into());
    }
    let svg = normalized(&std::fs::read(from)?).ok_or(std::io::ErrorKind::InvalidData)?;
    std::fs::create_dir_all(folder)?;
    std::fs::write(file(folder, icon), svg)
}

/// Takes `icon`'s imported file away; without one, all of them.
pub fn reset(folder: &Path, icon: Option<Icon>) {
    let icons = icon.map_or_else(|| Icon::ALL.to_vec(), |icon| vec![icon]);
    let own = own(folder);
    for icon in icons {
        if own.contains(name(icon))
            && let Err(error) = std::fs::remove_file(file(folder, icon))
        {
            log::warn!("an imported icon could not be removed: {error}");
        }
    }
}

/// `svg` centred on our canvas in plain white, which the interface tints, or
/// `None` when it draws nothing. Only the parsed shapes are written back, so
/// scripts and links in the file are left behind.
fn normalized(svg: &[u8]) -> Option<String> {
    let tree = usvg::Tree::from_data(svg, &usvg::Options::default()).ok()?;
    if !tree.root().has_children() {
        return None;
    }
    let side = tree.size().width().max(tree.size().height());
    let ink = tree.root().abs_stroke_bounding_box();
    let scale = (CANVAS / side).min(FILLED / ink.width().max(ink.height()));
    let middle = |low: f32, high: f32| CANVAS / 2.0 - (low + high) / 2.0 * scale;
    let (x, y) = (
        middle(ink.left(), ink.right()),
        middle(ink.top(), ink.bottom()),
    );
    let written = tree.to_string(&usvg::WriteOptions::default());
    let shapes = written.get(written.find('>')? + 1..written.rfind("</svg>")?)?;
    // The filter keeps the shapes and turns every colour white.
    let out = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" xmlns:xlink=\"http://www.w3.org/1999/xlink\" \
         width=\"24\" height=\"24\" viewBox=\"0 0 24 24\"><defs><filter id=\"zapfast-white\" \
         filterUnits=\"userSpaceOnUse\" x=\"0\" y=\"0\" width=\"24\" height=\"24\"><feColorMatrix \
         values=\"0 0 0 0 1 0 0 0 0 1 0 0 0 0 1 0 0 0 1 0\"/></filter></defs>\
         <g filter=\"url(#zapfast-white)\"><g transform=\"translate({x} {y}) scale({scale})\">\
         {shapes}</g></g></svg>"
    );
    ink_of(out.as_bytes()).is_some().then_some(out)
}

/// Where `svg` leaves ink on a canvas drawn four times as large, and whether
/// all of it is white.
fn ink_of(svg: &[u8]) -> Option<([f32; 4], bool)> {
    const ZOOM: f32 = 4.0;
    let tree = usvg::Tree::from_data(svg, &usvg::Options::default()).ok()?;
    let side = (CANVAS * ZOOM) as u32;
    let mut pixmap = tiny_skia::Pixmap::new(side, side)?;
    let scale = side as f32 / tree.size().width().max(tree.size().height());
    resvg::render(
        &tree,
        tiny_skia::Transform::from_scale(scale, scale),
        &mut pixmap.as_mut(),
    );
    let mut ink: Option<[f32; 4]> = None;
    let mut white = true;
    for (at, pixel) in pixmap.pixels().iter().enumerate() {
        if pixel.alpha() < 128 {
            continue;
        }
        let color = pixel.demultiply();
        white &= color.red().min(color.green()).min(color.blue()) > 250;
        let (x, y) = ((at as u32 % side) as f32, (at as u32 / side) as f32);
        let [left, top, right, bottom] = ink.unwrap_or([x, y, x, y]);
        ink = Some([left.min(x), top.min(y), right.max(x), bottom.max(y)]);
    }
    ink.map(|[left, top, right, bottom]| {
        let ink = [left, top, right + 1.0, bottom + 1.0].map(|edge| edge / ZOOM);
        (ink, white)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A drawing off centre, in two colours, with a script beside it.
    const OFF_CENTRE: &str = "<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 100 50'>\
        <script>alert(1)</script><rect x='2' y='2' width='20' height='10' fill='#f00'/>\
        <rect x='2' y='12' width='20' height='10' fill='#000'/></svg>";

    #[test]
    fn every_pack_draws_every_icon_in_white_inside_its_canvas() {
        for pack in IconPack::ALL {
            for icon in Icon::ALL {
                let Some(svg) = drawing(pack, *icon) else {
                    continue;
                };
                let (ink, white) =
                    ink_of(&svg).unwrap_or_else(|| panic!("{pack:?} {icon:?} draws nothing"));
                assert!(white, "{pack:?} {icon:?} would lose its tint");
                let (x, y) = ((ink[0] + ink[2]) / 2.0, (ink[1] + ink[3]) / 2.0);
                // Pointed shapes look centred a little off their middle.
                let slack = match icon {
                    Icon::Play | Icon::PlayFill | Icon::Send => 2.5,
                    _ => 0.75,
                };
                assert!(
                    (x - 12.0).abs() < slack && (y - 12.0).abs() < slack,
                    "{pack:?} {icon:?} sits at {x} {y}"
                );
            }
        }
    }

    #[test]
    fn names_are_apart_so_one_file_changes_one_icon() {
        let names: HashSet<_> = Icon::ALL.iter().map(|icon| name(*icon)).collect();
        assert_eq!(names.len(), Icon::ALL.len());
    }

    #[test]
    fn an_imported_icon_is_centred_white_and_without_scripts() {
        let svg = normalized(OFF_CENTRE.as_bytes()).expect("a drawing");
        assert!(!svg.contains("script"));
        let (ink, white) = ink_of(svg.as_bytes()).expect("ink");
        assert!(white);
        assert!(((ink[0] + ink[2]) / 2.0 - 12.0).abs() <= 0.25, "{ink:?}");
        assert!(((ink[1] + ink[3]) / 2.0 - 12.0).abs() <= 0.25, "{ink:?}");
    }

    #[test]
    fn a_file_that_draws_nothing_is_refused() {
        for svg in [
            "",
            "not an svg",
            "<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 24 24'/>",
        ] {
            assert_eq!(normalized(svg.as_bytes()), None, "{svg}");
        }
    }

    #[test]
    fn packs_and_own_icons_are_served_and_taken_back() {
        let folder = tempfile::tempdir().expect("a folder");
        let (from, icons) = (folder.path().join("mine.svg"), folder.path().join("icons"));
        std::fs::write(&from, OFF_CENTRE).expect("a file");
        let ctx = egui::Context::default();
        crate::theme::install(&ctx);
        let served = |icon: Icon| match ctx.try_load_bytes(icon.uri()) {
            Ok(egui::load::BytesPoll::Ready { bytes, .. }) => bytes.to_vec(),
            _ => panic!("{icon:?} was not served"),
        };
        apply(&ctx, IconPack::PhosphorBold, &icons);
        assert_ne!(served(Icon::Send), Icon::Send.bytes());
        assert!(is_changed(&ctx, Icon::Send));

        import(&from, &icons, Icon::Send).expect("an import");
        apply(&ctx, IconPack::Default, &icons);
        assert!(served(Icon::Send).starts_with(b"<svg"));
        assert_ne!(served(Icon::Send), Icon::Send.bytes());
        assert_eq!(served(Icon::Bell), Icon::Bell.bytes(), "the others stay");

        reset(&icons, None);
        apply(&ctx, IconPack::Default, &icons);
        assert_eq!(served(Icon::Send), Icon::Send.bytes());
        assert!(!is_changed(&ctx, Icon::Send));
    }
}
