//! Colour emoji in the platform's own style, from fastframe-emoji: Apple
//! Color Emoji on macOS, Segoe UI Emoji on Windows, the desktop's emoji font
//! on Linux, and the bundled Noto Color Emoji for whatever they lack (the
//! country flags Segoe UI Emoji has none of, or a desktop without an emoji
//! font).
//!
//! Layout replaces each emoji sequence with a transparent placeholder, and
//! its picture is painted over it. New pictures are drawn on a worker
//! thread, so a picker full of unseen emoji never stalls a frame; tests and
//! demo builds draw them inside the frame so every screenshot shows them.
//! These wrappers install ZapFast's choice before the first use.

use egui::text::LayoutJob;
use egui::{Pos2, Rect, TextFormat};

pub use fastframe_emoji::PLACEHOLDER;

/// Noto Color Emoji, behind the platform's font.
const BUNDLED: &[u8] = include_bytes!("../assets/fonts/NotoColorEmoji.ttf");

/// The newest emoji version the bundled font draws in full (Noto Color
/// Emoji 2.057 has Emoji 18.0). Raise it with the font: a test checks that
/// the font draws every emoji up to it.
const BUNDLED_VERSION: emojis::EmojiVersion = emojis::EmojiVersion::new(18, 0);

/// Whether ZapFast offers this emoji in its pickers and completions. The
/// bundled font is asked last on every platform, so an emoji it draws has a
/// picture everywhere; one the `emojis` list knows before the font does
/// would show as an empty box, so it is left out.
pub fn offered(emoji: &emojis::Emoji) -> bool {
    emoji.emoji_version() <= BUNDLED_VERSION
}

/// Every emoji ZapFast offers, in the `emojis` list's order.
pub fn catalogue() -> impl Iterator<Item = &'static emojis::Emoji> + Clone {
    emojis::iter().filter(|emoji| offered(emoji))
}

/// The emoji `text` names, when ZapFast offers it: what a saved recent or
/// frequent emoji is checked against before a picker shows it.
pub fn lookup(text: &str) -> Option<&'static emojis::Emoji> {
    emojis::get(text).filter(|emoji| offered(emoji))
}

fn setup() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        fastframe_emoji::EmojiSetup::default()
            .bundled(BUNDLED)
            .synchronous(cfg!(any(test, feature = "demo")))
            .install();
    });
}

/// Whether a colour emoji font is available.
pub fn available() -> bool {
    setup();
    fastframe_emoji::available()
}

/// Finds and maps the emoji fonts before the first frame needs them.
pub fn warm_up() {
    setup();
    fastframe_emoji::warm_up();
}

/// The egui plugin that colours the emoji in every other text: labels,
/// buttons, menus, tooltips and text fields. It leaves the placeholders
/// `append` lays out and the glyphs `editor_job` hides to the paint calls
/// below, so message bodies keep their selectable, copyable placeholders.
pub fn plugin() -> fastframe_emoji::EmojiPlugin {
    setup();
    fastframe_emoji::EmojiPlugin::default()
}

/// Queues pictures to be drawn off the interface thread before a frame shows
/// them, at the size they have in `font`: the first page of a picker as it
/// opens.
pub fn prewarm<'a>(
    ctx: &egui::Context,
    clusters: impl IntoIterator<Item = &'a str>,
    font: &egui::FontId,
) {
    setup();
    fastframe_emoji::prewarm(ctx, clusters, font);
}

/// `text` with every old symbol that has an emoji picture, such as the plain
/// heart phones send for a status's quick reaction, asking for that picture,
/// as WhatsApp draws them. One that asks to stay text does.
fn pictured(text: &str) -> std::borrow::Cow<'_, str> {
    let symbol = |c: char| ('\u{2600}'..='\u{27BF}').contains(&c);
    if !text.contains(symbol) {
        return text.into();
    }
    let mut out = String::with_capacity(text.len() + 3);
    let mut rest = text.chars().peekable();
    while let Some(c) = rest.next() {
        out.push(c);
        let settled = rest.peek().is_some_and(|next| {
            matches!(
                next,
                '\u{FE0E}' | '\u{FE0F}' | '\u{200D}' | '\u{1F3FB}'..='\u{1F3FF}'
            )
        });
        let mut buffer = [0; 4];
        let alone: &str = c.encode_utf8(&mut buffer);
        if symbol(c)
            && !settled
            && !fastframe_emoji::is_emoji(alone)
            && emojis::get(alone).is_some()
        {
            out.push('\u{FE0F}');
        }
    }
    out.into()
}

/// How many emoji a text holds when it holds nothing else but spaces.
pub fn only_emoji(text: &str) -> Option<usize> {
    fastframe_emoji::only_emoji(&pictured(text))
}

/// Appends text with placeholders and records their emoji sequences.
pub fn append(
    ui: &egui::Ui,
    job: &mut LayoutJob,
    placements: &mut Vec<String>,
    text: &str,
    format: &TextFormat,
) -> usize {
    setup();
    fastframe_emoji::append(ui, job, placements, &pictured(text), format)
}

/// Paints one emoji over `rect`, or its text when no font draws it.
pub fn paint_cluster(ui: &egui::Ui, cluster: &str, rect: Rect) {
    setup();
    fastframe_emoji::paint_cluster(ui, cluster, rect);
}

/// Builds an editor layout without changing character offsets. Emoji glyphs
/// are transparent and returned for painting over.
pub fn editor_job(
    text: &str,
    format: &egui::TextFormat,
) -> (egui::text::LayoutJob, Vec<(usize, usize, String)>) {
    setup();
    fastframe_emoji::editor_job(text, format)
}

/// Paints the emoji over a galley's placeholders.
pub fn paint(ui: &egui::Ui, galley: &egui::Galley, origin: Pos2, placements: &[String]) {
    setup();
    fastframe_emoji::paint(ui, galley, origin, placements);
}

/// How far the first emoji of a line of emoji alone draws right of and below
/// where it looks even: its ink against the line's start and middle. Fonts
/// leave room around a picture, and more of it above than below. Measured
/// once, on a plain face, so faces of every kind keep one line.
pub fn ink_offset(galley: &egui::Galley) -> egui::Vec2 {
    static FACE: std::sync::OnceLock<Option<(egui::Vec2, Rect)>> = std::sync::OnceLock::new();
    setup();
    let face = FACE.get_or_init(|| {
        let picture = fastframe_emoji::get().render("😀", 72)?;
        let [width, _] = picture.size;
        let mut ink = Rect::NOTHING;
        for (index, pixel) in picture.rgba.as_chunks::<4>().0.iter().enumerate() {
            if pixel[3] > 64 {
                let at = egui::pos2((index % width) as f32, (index / width) as f32);
                ink = ink.union(Rect::from_min_size(at, egui::Vec2::splat(1.0)));
            }
        }
        let size = egui::vec2(picture.size[0] as f32, picture.size[1] as f32);
        ink.is_positive().then_some((size, ink))
    });
    let (Some((size, ink)), Some(cell)) = (face, fastframe_emoji::placeholder_rects(galley).next())
    else {
        return egui::Vec2::ZERO;
    };
    // Where `fastframe_emoji::paint` puts a picture in its cell: 1.08 of the
    // height unless too wide, and 0.02 of it under the middle.
    let scale = (cell.width() / size.x).min(cell.height() * 1.08 / size.y);
    let picture = cell.center() + egui::vec2(0.0, cell.height() * 0.02) - *size * scale / 2.0;
    egui::vec2(
        picture.x + ink.left() * scale - cell.left(),
        picture.y + ink.center().y * scale - cell.center().y,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The bundled font alone, as a Mac or Windows machine falls back to it.
    fn bundled() -> fastframe_emoji::Emoji {
        fastframe_emoji::EmojiSetup::default()
            .system(false)
            .bundled(BUNDLED)
            .load()
    }

    #[test]
    fn the_bundled_font_renders_colour_emoji() {
        let picture = bundled().render("\u{1F600}", 72).expect("grinning face");
        assert_eq!(picture.size[1], 72);
        assert!(picture.has_colour());
    }

    #[test]
    fn the_bundled_font_joins_sequences() {
        let emoji = bundled();
        for sequence in ["🇩🇪", "👍🏽", "👨‍👩‍👧", "#️⃣", "🏳️‍🌈"]
        {
            let joined = emoji.render(sequence, 72).expect("a picture");
            let first: String = sequence.chars().take(1).collect();
            assert_ne!(
                Some(joined),
                emoji.render(&first, 72),
                "{sequence} fell back to its first part"
            );
        }
    }

    /// Every emoji a picker offers has the bundled font's own picture: not
    /// nothing, and not the first part of a sequence the font can't join.
    #[test]
    fn the_bundled_font_draws_every_offered_emoji() {
        let emoji = bundled();
        let mut missing = Vec::new();
        for offered in catalogue() {
            let text = offered.as_str();
            let picture = emoji.render(text, 16);
            let parts = text.chars().filter(|c| *c != '\u{FE0F}').count();
            let first: String = text.chars().take(1).collect();
            if picture.is_none() || (parts > 1 && picture == emoji.render(&first, 16)) {
                missing.push(format!("{text} {}", offered.name()));
            }
        }
        assert!(missing.is_empty(), "the bundled font lacks {missing:?}");
    }

    #[test]
    fn the_newest_emoji_are_offered() {
        let newest = lookup("\u{1FAEB}").expect("an Emoji 18.0 face is offered");
        assert_eq!(newest.emoji_version(), BUNDLED_VERSION);
        assert!(lookup("not an emoji").is_none());
    }

    #[test]
    fn placeholders_line_up_with_placements() {
        let mut job = LayoutJob::default();
        let mut placements = Vec::new();
        let ctx = egui::Context::default();
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            append(
                ui,
                &mut job,
                &mut placements,
                "a 😀 b",
                &TextFormat::default(),
            );
        });
        output.textures_delta.clear();
        assert!(available(), "the bundled font is always there");
        assert_eq!(placements, vec!["😀".to_owned()]);
        assert_eq!(job.text.matches(PLACEHOLDER).count(), 1);
    }

    #[test]
    fn an_editor_job_keeps_the_text_and_places_the_emoji() {
        let format =
            egui::TextFormat::simple(egui::FontId::proportional(14.0), egui::Color32::WHITE);
        let text = "hi 😊 and 👍🏽!";
        let (job, clusters) = editor_job(text, &format);
        assert_eq!(job.text, text, "the galley must mirror the buffer");
        assert_eq!(clusters.len(), 2);
        for (start, length, cluster) in &clusters {
            assert_eq!(
                text.chars().skip(*start).take(*length).collect::<String>(),
                *cluster
            );
        }
    }

    #[test]
    fn emoji_only_messages_are_counted() {
        assert_eq!(only_emoji("😂"), Some(1));
        assert_eq!(only_emoji("😂 🙏"), Some(2));
        assert_eq!(only_emoji("ok 😂"), None);
        // The heart as phones send it, without asking for its picture.
        assert_eq!(only_emoji("\u{2764}"), Some(1));
        assert_eq!(pictured("I \u{2764} it"), "I \u{2764}\u{FE0F} it");
        for kept in [
            "\u{2764}\u{FE0E}",
            "\u{2764}\u{FE0F}",
            "done \u{2713}",
            "plain",
        ] {
            assert_eq!(pictured(kept), kept);
        }
    }
}
