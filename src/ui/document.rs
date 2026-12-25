//! A document from a chat read inside the app: a PDF's pages, or the text,
//! tables and sheets of a Word, Excel or PowerPoint file. Everything stays on
//! this computer.

use std::path::PathBuf;
use std::sync::mpsc::{Receiver, TryRecvError};

use egui::text::{LayoutJob, TextFormat};
use egui::{Align, Color32, Layout, Margin, Rect, Sense, Stroke, Vec2, pos2, vec2};

use super::widgets;
use crate::app::App;
use crate::bidi::PainterExt as _;
use crate::i18n::{Locale, gettext};
use crate::model::{Action, Dialog};
use crate::office::blocks::{self, Block, Inline};
use crate::office::{self, Kind, Opened, Package, Picture, Sheet, column_name};
use crate::pdf::{self, Failure, Load, Viewer};
use crate::theme::{self, Icon, Palette};

const HEADER: f32 = 56.0;
const MARGIN: f32 = 18.0;
/// The widest an Office file's text runs, for a readable line.
const TEXT_WIDTH: f32 = 760.0;
const ROW_HEIGHT: f32 = 24.0;
const NUMBER_WIDTH: f32 = 52.0;

/// The document the window shows.
#[derive(Default)]
pub enum State {
    #[default]
    Closed,
    Pdf {
        viewer: Box<Viewer>,
        /// The zoom the pages were last laid out at.
        zoom: f32,
    },
    Office {
        path: PathBuf,
        title: String,
        reading: Receiver<std::io::Result<Opened>>,
        opened: Option<Result<Opened, ()>>,
        sheet: usize,
    },
}

/// Whether a file by this name or type is read here.
pub fn readable(name: &str, mime: &str) -> bool {
    mime.eq_ignore_ascii_case("application/pdf")
        || name.to_ascii_lowercase().ends_with(".pdf")
        || office::kind_of(name, mime).is_some()
}

impl State {
    /// Starts reading `path` off the interface thread; `None` when it is not
    /// a document read here, or is too large.
    pub fn open(
        path: PathBuf,
        title: String,
        chat: String,
        message: String,
        ctx: &egui::Context,
    ) -> Option<Self> {
        let title = if title.trim().is_empty() {
            path.file_name()?.to_string_lossy().into_owned()
        } else {
            title
        };
        if pdf::sniff(&path) {
            return Viewer::open(path, title, chat, message, ctx)
                .ok()
                .map(|viewer| State::Pdf {
                    viewer: Box::new(viewer),
                    zoom: 1.0,
                });
        }
        let kind =
            office::kind_of(&title, "").or_else(|| office::kind_of(&path.to_string_lossy(), ""))?;
        if std::fs::metadata(&path).ok()?.len() > office::MAX_FILE_BYTES {
            return None;
        }
        let (sender, reading) = std::sync::mpsc::channel();
        let (file, wake) = (path.clone(), ctx.clone());
        std::thread::Builder::new()
            .name("office-read".into())
            .spawn(move || {
                // A crafted file that trips the reader ends its thread: the
                // window then says the file cannot be shown.
                let _ = sender.send(read(&file, kind));
                wake.request_repaint();
            })
            .ok()?;
        Some(State::Office {
            path,
            title,
            reading,
            opened: None,
            sheet: 0,
        })
    }

    fn title(&self) -> &str {
        match self {
            State::Closed => "",
            State::Pdf { viewer, .. } => &viewer.title,
            State::Office { title, .. } => title,
        }
    }

    fn path(&self) -> Option<PathBuf> {
        match self {
            State::Closed => None,
            State::Pdf { viewer, .. } => Some(viewer.path.clone()),
            State::Office { path, .. } => Some(path.clone()),
        }
    }
}

fn read(path: &std::path::Path, kind: Kind) -> std::io::Result<Opened> {
    std::panic::catch_unwind(|| office::open(path, kind))
        .unwrap_or_else(|_| Err(std::io::Error::other("the reader failed")))
}

/// Lets the document go, with its pages and pictures, once the window closed.
pub fn release(app: &mut App) {
    if app.dialog != Some(Dialog::Document) && !matches!(app.document, State::Closed) {
        app.document = State::Closed;
    }
}

/// The window's size: most of the app's.
pub fn size(ctx: &egui::Context) -> Vec2 {
    let window = ctx.content_rect().size();
    vec2(
        (window.x - 48.0).clamp(200.0, 1100.0),
        (window.y - 48.0).max(200.0),
    )
}

pub fn show(app: &mut App, ui: &mut egui::Ui) {
    let palette = app.palette;
    let locale = app.locale;
    ui.set_height(size(ui.ctx()).y);
    ui.spacing_mut().item_spacing.y = 0.0;
    let mut document = std::mem::take(&mut app.document);
    header(app, ui, &mut document);
    ui.painter().hline(
        ui.max_rect().x_range(),
        ui.cursor().top(),
        Stroke::new(1.0, palette.outline),
    );
    match &mut document {
        State::Closed => {}
        State::Pdf { viewer, zoom } => match viewer.load {
            Load::Failed(failure) => refused(ui, &palette, locale, failure == Failure::Locked),
            Load::Opening => {
                waiting(ui, &palette);
                let now = ui.input(|input| input.time);
                viewer.exchange(ui.ctx(), &[], 0..0, 0, now);
            }
            Load::Ready(_) => pages(ui, viewer, zoom, &palette, locale),
        },
        State::Office {
            reading,
            opened,
            sheet,
            ..
        } => {
            if opened.is_none() {
                match reading.try_recv() {
                    Ok(result) => *opened = Some(result.map_err(|_| ())),
                    Err(TryRecvError::Disconnected) => *opened = Some(Err(())),
                    Err(TryRecvError::Empty) => {}
                }
            }
            match opened {
                None => waiting(ui, &palette),
                Some(Err(())) => refused(ui, &palette, locale, false),
                Some(Ok(opened)) => office_file(ui, opened, sheet, &palette, locale),
            }
        }
    }
    app.document = document;
}

/// The file's name, then what its kind can do, and close.
fn header(app: &mut App, ui: &mut egui::Ui, document: &mut State) {
    let palette = app.palette;
    let locale = app.locale;
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), HEADER), Sense::hover());
    let mut bar = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(rect.shrink2(vec2(MARGIN, 0.0)))
            .layout(Layout::right_to_left(Align::Center)),
    );
    bar.spacing_mut().item_spacing.x = 6.0;
    let button = |ui: &mut egui::Ui, icon, label: &'static str| {
        let label = gettext(locale, label);
        theme::icon_button(ui, icon, 18.0, palette.secondary, palette.text, &label).clicked()
    };
    if button(&mut bar, Icon::X, "Close") {
        app.actions.push(Action::CloseDialog);
    }
    if button(&mut bar, Icon::ExternalLink, "Open in another app")
        && let Some(path) = document.path()
    {
        app.actions.push(Action::OpenFile(path));
    }
    if let State::Pdf { viewer, .. } = document
        && !matches!(viewer.load, Load::Failed(_))
    {
        let now = bar.input(|input| input.time);
        if button(&mut bar, Icon::Plus, "Zoom in") {
            viewer.set_zoom(viewer.zoom * pdf::ZOOM_STEP, now);
        }
        if button(&mut bar, Icon::Minus, "Zoom out") {
            viewer.set_zoom(viewer.zoom / pdf::ZOOM_STEP, now);
        }
        search(&mut bar, viewer, &palette, locale);
    }
    let width = bar.available_width() - 8.0;
    if width > 40.0 {
        let title = widgets::line(
            ui,
            document.title(),
            theme::medium(15.0),
            palette.text,
            width,
            1,
        );
        title.paint(
            ui,
            pos2(rect.left() + MARGIN, rect.center().y - title.size().y / 2.0),
            palette.text,
        );
    }
}

/// The search field with its matches, right to left. Enter goes to the next.
fn search(ui: &mut egui::Ui, viewer: &mut Viewer, palette: &Palette, locale: Locale) {
    let mut step = None;
    if !viewer.search.hits.is_empty() {
        for (icon, label, back) in [
            (Icon::ChevronDown, "Next match", false),
            (Icon::ChevronUp, "Previous match", true),
        ] {
            let label = gettext(locale, label);
            if theme::icon_button(ui, icon, 18.0, palette.secondary, palette.text, &label).clicked()
            {
                step = Some(back);
            }
        }
        theme::text(
            ui,
            format!("{}/{}", viewer.search.current + 1, viewer.search.hits.len()),
            theme::regular(12.5),
            palette.secondary,
        );
    }
    let width = (ui.available_width() * 0.4).clamp(0.0, 220.0);
    if width < 90.0 {
        return;
    }
    let id = egui::Id::unique("document-search");
    let response = widgets::search_field(
        ui,
        locale,
        palette,
        id,
        &mut viewer.search.query,
        &gettext(locale, "Search"),
        width,
    );
    if response.changed() {
        viewer.search.open = true;
        viewer.start_text();
    }
    if response.lost_focus() && ui.input(|input| input.key_pressed(egui::Key::Enter)) {
        step = Some(ui.input(|input| input.modifiers.shift));
        response.request_focus();
    }
    if viewer.search.open && viewer.recount() {
        viewer.reveal_current();
    }
    if let Some(back) = step
        && !viewer.search.hits.is_empty()
    {
        viewer.step_hit(back);
        viewer.reveal_current();
    }
}

fn waiting(ui: &mut egui::Ui, palette: &Palette) {
    let rect = ui.available_rect_before_wrap();
    theme::paint_spinner(ui, rect, 28.0, palette.secondary);
}

fn refused(ui: &mut egui::Ui, palette: &Palette, locale: Locale, locked: bool) {
    ui.add_space(ui.available_height() * 0.4);
    ui.vertical_centered(|ui| {
        theme::text(
            ui,
            if locked {
                gettext(locale, "This file is protected with a password.")
            } else {
                gettext(locale, "This file can't be shown here.")
            },
            theme::semibold(15.0),
            palette.text,
        );
        ui.add_space(6.0);
        theme::text(
            ui,
            gettext(locale, "Open it in another app to read it."),
            theme::regular(13.5),
            palette.secondary,
        );
    });
}

/// A PDF's pages, one under another. Only those near the screen are rendered.
fn pages(
    ui: &mut egui::Ui,
    viewer: &mut Viewer,
    laid_out: &mut f32,
    palette: &Palette,
    locale: Locale,
) {
    let area = ui.available_rect_before_wrap();
    let now = ui.input(|input| input.time);
    // Ctrl with the wheel, and a pinch.
    let factor = ui.input(|input| input.zoom_delta());
    if factor != 1.0 && ui.rect_contains_pointer(area) {
        viewer.set_zoom(viewer.zoom * factor, now);
    }
    let sizes = viewer.pages().to_vec();
    let layout = pdf::Layout::new(&sizes, area.width(), viewer.zoom, 0.0);
    let most = (layout.size - area.size()).max(Vec2::ZERO);
    let mut offset = viewer.restore.take();
    if *laid_out != viewer.zoom {
        // What was in the middle stays there.
        let half = area.size() / 2.0;
        offset = Some((viewer.offset + half) * (viewer.zoom / *laid_out) - half);
        *laid_out = viewer.zoom;
    }
    if let Some((page, fraction)) = viewer.scroll_to.take()
        && page < sizes.len()
    {
        let rect = layout.page_rect(&sizes, page);
        let y = rect.top() + rect.height() * fraction - area.height() * 0.35;
        offset = Some(vec2(viewer.offset.x, y));
    }
    let mut scroll = egui::ScrollArea::both()
        .id_salt("document-pages")
        .auto_shrink(false);
    if let Some(offset) = offset {
        scroll = scroll.scroll_offset(offset.clamp(Vec2::ZERO, most));
    }
    let ppp = ui.ctx().pixels_per_point();
    let max_side = ui.ctx().input(|input| input.max_texture_side);
    let output = scroll.show_viewport(ui, |ui, view| {
        ui.set_min_size(layout.size);
        let origin = ui.max_rect().min.to_vec2();
        let visible = layout.visible(&sizes, view.top(), view.bottom());
        let middle = layout.page_at(view.center().y);
        for page in visible.clone() {
            let rect = layout.page_rect(&sizes, page).translate(origin);
            // Paper is white in every theme, as the file draws on it.
            ui.painter().rect_filled(rect, 3.0, Color32::WHITE);
            match viewer.texture(page) {
                Some(held) => egui::Image::from_texture((held.texture.id(), rect.size()))
                    .corner_radius(3.0)
                    .paint_at(ui, rect),
                None if viewer.page_failed(page) => {
                    ui.painter().bidi_text(
                        rect.center(),
                        egui::Align2::CENTER_CENTER,
                        gettext(locale, "This page could not be shown"),
                        theme::regular(13.0),
                        Color32::DARK_GRAY,
                    );
                }
                None => theme::paint_spinner(ui, rect, 20.0, Color32::GRAY),
            }
        }
        for (index, hit) in viewer.search.hits.iter().enumerate() {
            if !visible.contains(&hit.page) || viewer.search.query.trim().is_empty() {
                continue;
            }
            let page = layout.page_rect(&sizes, hit.page).translate(origin);
            let strength = if index == viewer.search.current {
                0.5
            } else {
                0.22
            };
            for rect in &hit.rects {
                let min = page.min + rect.min.to_vec2() * page.size();
                let max = page.min + rect.max.to_vec2() * page.size();
                ui.painter().rect_filled(
                    Rect::from_min_max(min, max),
                    2.0,
                    palette.accent.gamma_multiply(strength),
                );
            }
        }
        let wanted = pdf::wanted_pages(visible.clone(), sizes.len(), middle, |page| {
            let points = sizes[page].x * layout.scale;
            pdf::render_width(points, ppp, sizes[page].y / sizes[page].x, max_side)
        });
        (visible, middle, wanted)
    });
    viewer.offset = output.state.clamped_offset();
    let (visible, middle, wanted) = output.inner;
    viewer.exchange(ui.ctx(), &wanted, visible, middle, now);
}

fn office_file(
    ui: &mut egui::Ui,
    opened: &Opened,
    chosen: &mut usize,
    palette: &Palette,
    locale: Locale,
) {
    let sheets: Vec<&Sheet> = opened
        .document
        .blocks
        .iter()
        .filter_map(|block| match block {
            Block::Sheet(sheet) => Some(sheet.as_ref()),
            _ => None,
        })
        .collect();
    if let Some(sheet) = sheets.get(*chosen).or(sheets.first()) {
        if sheets.len() > 1 {
            egui::ScrollArea::horizontal()
                .id_salt("document-sheets")
                .show(ui, |ui| {
                    egui::Frame::new()
                        .inner_margin(Margin::symmetric(MARGIN as i8, 8))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                for (index, sheet) in sheets.iter().enumerate() {
                                    let on = index == *chosen;
                                    if theme::soft_button(ui, palette, None, &sheet.name, on)
                                        .clicked()
                                    {
                                        *chosen = index;
                                    }
                                }
                            });
                        });
                });
        }
        grid(ui, sheet, *chosen, palette);
        return;
    }
    egui::ScrollArea::vertical()
        .id_salt("document-text")
        .auto_shrink(false)
        .show(ui, |ui| {
            let side = ((ui.available_width() - TEXT_WIDTH) / 2.0).max(MARGIN);
            egui::Frame::new()
                .inner_margin(Margin::symmetric(side as i8, MARGIN as i8))
                .show(ui, |ui| {
                    ui.spacing_mut().item_spacing.y = 10.0;
                    if opened.document.blocks.is_empty() {
                        theme::text(
                            ui,
                            gettext(locale, "This file has no text."),
                            theme::regular(14.0),
                            palette.secondary,
                        );
                    }
                    for (index, block) in opened.document.blocks.iter().enumerate() {
                        ui.push_id(index, |ui| draw(ui, block, &opened.package, palette));
                    }
                });
        });
}

/// `text` laid out at `size`, selectable.
fn styled(ui: &mut egui::Ui, text: &Inline, size: f32, strong: bool, palette: &Palette) {
    let mut job = LayoutJob::default();
    for run in &text.runs {
        let color = if run.style.link.is_some() {
            palette.accent
        } else {
            palette.text
        };
        job.append(
            &text.text[run.range.clone()],
            0.0,
            TextFormat {
                font_id: if strong || run.style.strong {
                    theme::semibold(size)
                } else {
                    theme::regular(size)
                },
                color,
                italics: run.style.emphasis,
                strikethrough: if run.style.strike {
                    Stroke::new(1.0, color)
                } else {
                    Stroke::NONE
                },
                line_height: Some(size * 1.45),
                ..Default::default()
            },
        );
    }
    ui.add(crate::bidi::label_widget(ui, job, egui::TextWrapMode::Wrap).selectable(true));
}

fn draw(ui: &mut egui::Ui, block: &Block, package: &Package, palette: &Palette) {
    match block {
        Block::Heading { level, text, .. } => {
            let size = [24.0, 20.0, 17.0][usize::from(level.clamp(&1, &3) - 1)];
            ui.add_space(6.0);
            styled(ui, text, size, true, palette);
        }
        Block::Paragraph(text) => styled(ui, text, 14.5, false, palette),
        Block::Rule => {
            let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 9.0), Sense::hover());
            ui.painter().hline(
                rect.x_range(),
                rect.center().y,
                Stroke::new(1.0, palette.outline),
            );
        }
        Block::List { start, items } => {
            for (index, item) in items.iter().enumerate() {
                ui.push_id(index, |ui| {
                    list_item(ui, *start, index, item, package, palette)
                });
            }
        }
        Block::Table { head, rows, .. } => table(ui, head, rows, palette),
        Block::Images(images) => {
            for image in images {
                picture(ui, image, package, palette);
            }
        }
        Block::Sheet(_) => {}
    }
}

fn list_item(
    ui: &mut egui::Ui,
    start: Option<u64>,
    index: usize,
    item: &blocks::Item,
    package: &Package,
    palette: &Palette,
) {
    let mark = start.map_or("•".to_owned(), |start| {
        format!("{}.", start + index as u64)
    });
    ui.horizontal_top(|ui| {
        ui.allocate_ui_with_layout(vec2(28.0, 20.0), Layout::right_to_left(Align::Min), |ui| {
            theme::text(ui, mark, theme::regular(14.5), palette.secondary);
        });
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 6.0;
            for (index, block) in item.blocks.iter().enumerate() {
                ui.push_id(index, |ui| draw(ui, block, package, palette));
            }
        });
    });
}

/// A table with equal columns, scrolled sideways once they get too narrow.
fn table(ui: &mut egui::Ui, head: &[Inline], rows: &[Vec<Inline>], palette: &Palette) {
    let columns = rows
        .iter()
        .map(Vec::len)
        .chain([head.len()])
        .max()
        .unwrap_or(0);
    if columns == 0 {
        return;
    }
    let width = (ui.available_width() / columns as f32 - 13.0).max(90.0);
    egui::ScrollArea::horizontal()
        .id_salt("document-table")
        .show(ui, |ui| {
            egui::Grid::new("document-table-cells")
                .spacing(vec2(12.0, 8.0))
                .min_col_width(width)
                .max_col_width(width)
                .show(ui, |ui| {
                    let head = (!head.iter().all(Inline::is_blank)).then_some(head);
                    for (row, strong) in head
                        .into_iter()
                        .map(|head| (head, true))
                        .chain(rows.iter().map(|row| (row.as_slice(), false)))
                    {
                        for cell in row {
                            ui.vertical(|ui| styled(ui, cell, 13.5, strong, palette));
                        }
                        ui.end_row();
                    }
                });
        });
}

fn picture(ui: &mut egui::Ui, image: &blocks::Image, package: &Package, palette: &Palette) {
    let [width, height] = image.size.unwrap_or([320.0, 200.0]);
    let scale = (ui.available_width() / width.max(1.0)).min(1.0);
    let (rect, _) = ui.allocate_exact_size(vec2(width, height) * scale, Sense::hover());
    if !ui.is_rect_visible(rect) {
        return;
    }
    match package.picture(ui.ctx(), &image.src) {
        Picture::Ready(path) => egui::Image::from_uri(crate::util::image_uri(&path))
            .show_loading_spinner(false)
            .paint_at(ui, rect),
        Picture::Pending => theme::paint_spinner(ui, rect, 20.0, palette.secondary),
        Picture::Missing => {
            ui.painter().rect_filled(rect, 6.0, palette.surface);
        }
    }
}

/// A sheet's cells, of which only the rows and columns on screen are drawn.
fn grid(ui: &mut egui::Ui, sheet: &Sheet, chosen: usize, palette: &Palette) {
    let mut lefts = vec![NUMBER_WIDTH];
    for width in &sheet.columns {
        lefts.push(lefts.last().copied().unwrap_or_default() + width);
    }
    let total = vec2(
        lefts.last().copied().unwrap_or_default(),
        (sheet.rows() + 1) as f32 * ROW_HEIGHT,
    );
    egui::ScrollArea::both()
        .id_salt(("document-sheet", chosen))
        .auto_shrink(false)
        .show_viewport(ui, |ui, view| {
            ui.set_min_size(total);
            let origin = ui.max_rect().min;
            let line = Stroke::new(1.0, palette.outline);
            let painter = ui.painter().clone();
            let write = |rect: Rect, text: &str, number: bool, strong: bool| {
                let inner = rect.shrink2(vec2(6.0, 0.0));
                let color = if strong {
                    palette.secondary
                } else {
                    palette.text
                };
                let mut job = LayoutJob::simple_singleline(
                    text.lines().next().unwrap_or_default().to_owned(),
                    theme::regular(13.0),
                    color,
                );
                job.wrap = egui::text::TextWrapping::truncate_at_width(inner.width().max(1.0));
                let galley = painter.bidi_layout_job(job);
                let x = if number {
                    inner.right() - galley.size().x
                } else {
                    inner.left()
                };
                painter.galley(
                    pos2(x, rect.center().y - galley.size().y / 2.0),
                    galley,
                    color,
                );
            };
            let place = |row: usize, column: usize| {
                Rect::from_min_max(
                    origin + vec2(lefts[column], row as f32 * ROW_HEIGHT),
                    origin + vec2(lefts[column + 1], (row + 1) as f32 * ROW_HEIGHT),
                )
            };
            let first = (view.top() / ROW_HEIGHT) as usize;
            let last = ((view.bottom() / ROW_HEIGHT) as usize + 1).min(sheet.rows() + 1);
            let from = lefts
                .partition_point(|x| *x <= view.left())
                .saturating_sub(1);
            let to = lefts
                .partition_point(|x| *x < view.right())
                .min(sheet.columns.len());
            for row in first.max(1)..last {
                for cell in sheet.row(row - 1) {
                    let column = usize::from(cell.column);
                    if (from..to).contains(&column) {
                        let (text, number) = sheet.display(*cell);
                        write(place(row, column), &text, number, false);
                    }
                }
                let y = origin.y + (row + 1) as f32 * ROW_HEIGHT;
                painter.hline(ui.clip_rect().x_range(), y, line);
            }
            for left in &lefts[from.min(lefts.len())..=to.min(lefts.len() - 1)] {
                painter.vline(origin.x + left, ui.clip_rect().y_range(), line);
            }
            // The letters stay at the top and the numbers at the side.
            let corner = origin + view.min.to_vec2();
            let top = Rect::from_min_size(corner, vec2(view.width(), ROW_HEIGHT));
            let side = Rect::from_min_size(corner, vec2(NUMBER_WIDTH, view.height()));
            painter.rect_filled(side, 0.0, palette.surface);
            for row in first.max(1)..last {
                let y = origin.y + row as f32 * ROW_HEIGHT;
                let rect = Rect::from_min_size(pos2(corner.x, y), vec2(NUMBER_WIDTH, ROW_HEIGHT));
                write(rect, &sheet.number(row - 1).to_string(), true, true);
            }
            painter.rect_filled(top, 0.0, palette.surface);
            for column in from..to {
                let rect = place(0, column);
                let rect = Rect::from_min_size(pos2(rect.left(), corner.y), rect.size());
                write(rect, &column_name(column), false, true);
            }
            let end = Rect::from_min_size(corner, vec2(NUMBER_WIDTH, ROW_HEIGHT));
            painter.rect_filled(end, 0.0, palette.surface);
        });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn opened(name: &str, bytes: &[u8]) -> (tempfile::TempDir, Option<State>) {
        let folder = tempfile::tempdir().expect("a folder");
        let path = folder.path().join(name);
        std::fs::write(&path, bytes).expect("written");
        let ctx = egui::Context::default();
        let state = State::open(path, name.into(), "chat".into(), "id".into(), &ctx);
        (folder, state)
    }

    #[test]
    fn a_file_opens_here_by_what_it_is_and_others_go_to_their_app() {
        let (_folder, state) = opened("a.pdf", &pdf::demo_document());
        assert!(matches!(state, Some(State::Pdf { .. })));
        // A name alone does not make a PDF of it.
        let (_folder, state) = opened("fake.pdf", b"MZ not a document");
        assert!(state.is_none());
        let (_folder, state) = opened("a.zip", b"PK");
        assert!(state.is_none());
        assert!(readable("Budget.XLSX", ""));
        assert!(readable("file", "application/pdf"));
        assert!(!readable("setup.exe", ""));
    }

    #[test]
    fn a_damaged_office_file_is_an_error_and_a_sound_one_reads() {
        for (bytes, reads) in [(office::demo_word(), true), (b"PK broken".to_vec(), false)] {
            let (_folder, state) = opened("notes.docx", &bytes);
            let Some(State::Office { reading, .. }) = state else {
                panic!("read as a Word file");
            };
            let result = reading
                .recv_timeout(std::time::Duration::from_secs(20))
                .expect("an answer");
            assert_eq!(result.is_ok(), reads);
        }
    }
}
