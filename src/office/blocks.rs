//! A document's contents as plain blocks, which the reader draws.

use std::ops::Range;

/// A run of styled text, as one block lays it out.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Inline {
    pub text: String,
    /// Byte ranges of `text` with their style, in order and without gaps.
    pub runs: Vec<Run>,
    /// Link targets, which runs name by index.
    pub links: Vec<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Run {
    pub range: Range<usize>,
    pub style: Style,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Style {
    pub strong: bool,
    pub emphasis: bool,
    pub strike: bool,
    pub link: Option<usize>,
}

impl Inline {
    pub(crate) fn push(&mut self, text: &str, style: &Style) {
        if text.is_empty() {
            return;
        }
        let start = self.text.len();
        self.text.push_str(text);
        let end = self.text.len();
        match self.runs.last_mut() {
            Some(last) if last.style == *style && last.range.end == start => last.range.end = end,
            _ => self.runs.push(Run {
                range: start..end,
                style: style.clone(),
            }),
        }
    }

    pub fn is_blank(&self) -> bool {
        self.text.trim().is_empty()
    }

    /// The link under byte `at`, if any.
    pub fn link_at(&self, at: usize) -> Option<&str> {
        self.runs
            .iter()
            .find(|run| run.range.contains(&at))
            .and_then(|run| run.style.link)
            .and_then(|index| self.links.get(index))
            .map(String::as_str)
    }

    /// Adds `other` at the end, its runs and links kept.
    pub(crate) fn append(&mut self, other: Inline) {
        let shift = self.text.len();
        let links = self.links.len();
        self.text.push_str(&other.text);
        self.links.extend(other.links);
        for mut run in other.runs {
            run.range = run.range.start + shift..run.range.end + shift;
            if let Some(link) = run.style.link.as_mut() {
                *link += links;
            }
            match self.runs.last_mut() {
                Some(last) if last.style == run.style && last.range.end == run.range.start => {
                    last.range.end = run.range.end;
                }
                _ => self.runs.push(run),
            }
        }
    }

    /// Drops the whitespace a line break or a tag left at either end.
    pub(crate) fn trimmed(mut self) -> Self {
        let end = self.text.trim_end().len();
        self.text.truncate(end);
        self.runs.retain_mut(|run| {
            run.range.end = run.range.end.min(end);
            run.range.start < run.range.end
        });
        let start = self.text.len() - self.text.trim_start().len();
        if start > 0 {
            self.text.drain(..start);
            self.runs.retain_mut(|run| {
                run.range.start = run.range.start.saturating_sub(start);
                run.range.end = run.range.end.saturating_sub(start);
                run.range.start < run.range.end
            });
        }
        self
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Align {
    Left,
    Center,
    Right,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Image {
    pub src: String,
    pub alt: String,
    /// Where a click on it leads, when the image sits in a link (a badge).
    pub link: Option<String>,
    /// Its width and height in points, when the document says (an Office
    /// file does), so its room is kept before it is decoded.
    pub size: Option<[f32; 2]>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Item {
    /// A task list item's box, ticked or not.
    pub task: Option<bool>,
    pub blocks: Vec<Block>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Block {
    Heading {
        level: u8,
        text: Inline,
        anchor: String,
    },
    Paragraph(Inline),
    List {
        start: Option<u64>,
        items: Vec<Item>,
    },
    Table {
        align: Vec<Align>,
        head: Vec<Inline>,
        rows: Vec<Vec<Inline>>,
    },
    Rule,
    /// Images on a line of their own, side by side.
    Images(Vec<Image>),
    /// A spreadsheet's sheet, drawn as a grid one screenful at a time.
    Sheet(std::sync::Arc<super::Sheet>),
}

/// A parsed document: its blocks, and where each anchor (a heading's id, a
/// footnote) leads among the top-level blocks.
#[derive(Clone, Debug, Default)]
pub struct Document {
    pub blocks: Vec<Block>,
    pub anchors: Vec<(String, usize)>,
}

/// GitHub's anchor for a heading: lower case, spaces to hyphens, and
/// punctuation other than hyphens and underscores dropped.
pub fn slug_of(text: &str) -> String {
    text.trim()
        .to_lowercase()
        .chars()
        .filter_map(|c| {
            if c.is_alphanumeric() || c == '-' || c == '_' {
                Some(c)
            } else if c.is_whitespace() {
                Some('-')
            } else {
                None
            }
        })
        .collect()
}
