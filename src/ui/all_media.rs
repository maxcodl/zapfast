//! The media window: the recent pictures and videos, documents and links of
//! every chat in one place, opened from the rail.

use egui::{Align, Align2, Frame, Layout, Margin, Rect, Sense, Stroke, Vec2, pos2, vec2};

use crate::app::App;
use crate::bidi::PainterExt as _;
use crate::model::{Action, ChatMedia, Content, Dialog, MediaTab};
use crate::theme::{self, Icon};

use super::{info, widgets};

/// The width a tile aims for: five across in a full window, as WhatsApp has.
const TILE: f32 = 210.0;
const GAP: f32 = 4.0;
const MARGIN: f32 = 18.0;
const TABS: [MediaTab; 3] = [MediaTab::Media, MediaTab::Docs, MediaTab::Links];

/// What the window lists and how. It starts afresh each time it opens.
#[derive(Default)]
pub struct State {
    pub listing: Option<ChatMedia>,
    pub failed: bool,
    /// The request waited for; an earlier one's answer is ignored.
    pub request: u64,
    pub tab: Option<MediaTab>,
    pub query: String,
    pub searching: bool,
    pub oldest_first: bool,
    /// The texture name of each listed picture, in the listing's order.
    uris: Vec<String>,
}

impl State {
    /// Starts waiting for a listing and returns its request.
    pub fn ask(&mut self) -> u64 {
        self.failed = false;
        self.request += 1;
        self.request
    }

    pub fn answer(&mut self, result: Result<ChatMedia, String>) {
        match result {
            Ok(listing) => {
                self.uris = listing
                    .media
                    .iter()
                    .map(|row| info::thumbnail_uri(&row.chat, &row.id))
                    .collect();
                self.listing = Some(listing);
            }
            Err(_) => self.failed = true,
        }
    }
}

/// Lets the listing and its previews go once the window has closed.
pub fn release(app: &mut App, ctx: &egui::Context) {
    if app.dialog != Some(Dialog::AllMedia) && app.all_media.listing.is_some() {
        for uri in std::mem::take(&mut app.all_media).uris {
            crate::image_cache::forget(ctx, &uri);
        }
    }
}

/// The window's size: most of the app's, no wider than five tiles need.
pub fn size(ctx: &egui::Context) -> Vec2 {
    let window = ctx.content_rect().size();
    vec2(
        (window.x - 48.0).clamp(200.0, 5.0 * TILE + 2.0 * MARGIN),
        (window.y - 72.0).clamp(200.0, 760.0),
    )
}

/// The rows of the open tab to show, by index: those whose sender, chat,
/// file name or link holds the search text, in the chosen order.
fn shown(app: &App, listing: &ChatMedia, tab: MediaTab) -> Vec<usize> {
    let needle = app.all_media.query.trim().to_lowercase();
    let holds = |text: &str| text.to_lowercase().contains(&needle);
    let chat_holds = |chat: &str| holds(&app.display_name(chat));
    let count = match tab {
        MediaTab::Media => listing.media.len(),
        MediaTab::Docs => listing.docs.len(),
        MediaTab::Links => listing.links.len(),
    };
    let mut rows: Vec<usize> = (0..count)
        .filter(|&index| {
            if needle.is_empty() {
                return true;
            }
            match tab {
                MediaTab::Media => {
                    let row = &listing.media[index];
                    chat_holds(&row.chat) || holds(&sender(app, row))
                }
                MediaTab::Docs => {
                    let row = &listing.docs[index];
                    let named = matches!(&row.content, Content::Document { file_name, .. } if holds(file_name));
                    named || chat_holds(&row.chat) || holds(&sender(app, row))
                }
                MediaTab::Links => {
                    let link = &listing.links[index];
                    holds(&link.url)
                        || link.title.as_deref().is_some_and(holds)
                        || chat_holds(&link.chat)
                }
            }
        })
        .collect();
    if app.all_media.oldest_first {
        rows.reverse();
    }
    rows
}

fn sender(app: &App, message: &crate::model::Message) -> String {
    if message.from_me {
        crate::i18n::gettext(app.locale, "You").into_owned()
    } else {
        app.display_name_or(&message.sender, message.sender_name.as_deref())
    }
}

pub fn show(app: &mut App, ui: &mut egui::Ui) {
    let palette = app.palette;
    ui.set_height(size(ui.ctx()).y);
    let tab = app.all_media.tab.unwrap_or(MediaTab::Media);
    header(app, ui, tab);
    // Taken for the frame rather than cloned: the rows only push actions.
    let listing = app.all_media.listing.take();
    let uris = std::mem::take(&mut app.all_media.uris);
    match &listing {
        Some(listing) => {
            let rows = shown(app, listing, tab);
            if rows.is_empty() {
                nothing(app, ui, tab);
            } else {
                match tab {
                    MediaTab::Media => grid(app, ui, listing, &uris, &rows),
                    MediaTab::Docs => docs(app, ui, listing, &rows),
                    MediaTab::Links => links(app, ui, listing, &rows),
                }
            }
        }
        None if app.all_media.failed => {
            ui.add_space(24.0);
            ui.vertical_centered(|ui| {
                theme::text(
                    ui,
                    crate::i18n::gettext(app.locale, "Could not list the media."),
                    theme::regular(13.0),
                    palette.dim,
                );
                if theme::soft_button(
                    ui,
                    &palette,
                    Some(Icon::Refresh),
                    &crate::i18n::gettext(app.locale, "Try again"),
                    false,
                )
                .clicked()
                {
                    app.actions.push(Action::RetryAllMedia);
                }
            });
        }
        None => {
            ui.add_space(48.0);
            ui.vertical_centered(|ui| theme::spinner(ui, 24.0, palette.secondary));
        }
    }
    app.all_media.uris = uris;
    app.all_media.listing = listing;
}

/// The title, the tabs in the window's middle, and search, order and close.
fn header(app: &mut App, ui: &mut egui::Ui, tab: MediaTab) {
    let palette = app.palette;
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 64.0), Sense::hover());
    let inner = rect.shrink2(vec2(MARGIN, 0.0));
    // A window too tight for the title beside the tabs keeps the tabs.
    let roomy = rect.width() >= 760.0;
    if roomy {
        ui.painter().bidi_text(
            pos2(inner.left(), rect.center().y - 1.0),
            Align2::LEFT_BOTTOM,
            crate::i18n::gettext(app.locale, "Media"),
            theme::medium(16.0),
            palette.text,
        );
        ui.painter().bidi_text(
            pos2(inner.left(), rect.center().y + 2.0),
            Align2::LEFT_TOP,
            crate::i18n::gettext(app.locale, "Media from all chats"),
            theme::regular(12.5),
            palette.dim,
        );
    }
    let mut buttons = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(inner)
            .layout(Layout::right_to_left(Align::Center)),
    );
    buttons.spacing_mut().item_spacing.x = 6.0;
    let button = |ui: &mut egui::Ui, icon, on: bool, label: &str| {
        let color = if on {
            palette.accent
        } else {
            palette.secondary
        };
        theme::icon_button(ui, icon, 18.0, color, palette.text, label).clicked()
    };
    if button(
        &mut buttons,
        Icon::X,
        false,
        &crate::i18n::gettext(app.locale, "Close"),
    ) {
        app.actions.push(Action::CloseDialog);
    }
    let order = if app.all_media.oldest_first {
        crate::i18n::gettext(app.locale, "Oldest first")
    } else {
        crate::i18n::gettext(app.locale, "Newest first")
    };
    if button(&mut buttons, Icon::Sort, app.all_media.oldest_first, &order) {
        app.all_media.oldest_first = !app.all_media.oldest_first;
    }
    let search = search_id();
    if button(
        &mut buttons,
        Icon::Search,
        app.all_media.searching,
        &crate::i18n::gettext(app.locale, "Search"),
    ) {
        app.all_media.searching = !app.all_media.searching;
        app.all_media.query.clear();
        if app.all_media.searching {
            ui.memory_mut(|memory| memory.request_focus(search));
        }
    }

    let width = 104.0_f32.min((inner.width() - 120.0) / 3.0);
    let left = if roomy {
        rect.center().x - 1.5 * width
    } else {
        inner.left()
    };
    for (index, choice) in TABS.into_iter().enumerate() {
        let cell = Rect::from_min_size(
            pos2(left + index as f32 * width, rect.top()),
            vec2(width, rect.height()),
        );
        let label = info::tab_label(app, choice);
        let response = ui
            .interact(cell, tab_id(choice), Sense::click())
            .on_hover_cursor(egui::CursorIcon::PointingHand);
        response.widget_info(|| {
            egui::WidgetInfo::selected(egui::Role::Tab, true, choice == tab, &label)
        });
        let color = if choice == tab || response.hovered() {
            palette.text
        } else {
            palette.secondary
        };
        ui.painter().bidi_text(
            cell.center(),
            Align2::CENTER_CENTER,
            &label,
            theme::medium(14.0),
            color,
        );
        theme::focus_outline(ui, response.id, cell.shrink(6.0), 6.0);
        if choice == tab {
            ui.painter().rect_filled(
                Rect::from_min_max(pos2(cell.left(), cell.bottom() - 3.0), cell.max),
                0.0,
                palette.accent,
            );
        }
        if response.clicked() {
            app.all_media.tab = Some(choice);
        }
    }
    ui.painter().hline(
        rect.x_range(),
        rect.bottom(),
        Stroke::new(1.0, palette.outline),
    );
    if app.all_media.searching {
        Frame::new()
            .inner_margin(Margin::symmetric(MARGIN as i8, 8))
            .show(ui, |ui| {
                let hint = crate::i18n::gettext(app.locale, "Search by name, file or link");
                let width = ui.available_width();
                widgets::search_field(
                    ui,
                    app.locale,
                    &palette,
                    search,
                    &mut app.all_media.query,
                    &hint,
                    width,
                );
            });
    }
}

fn nothing(app: &App, ui: &mut egui::Ui, tab: MediaTab) {
    let (icon, title) = if !app.all_media.query.trim().is_empty() {
        (Icon::Search, "No results")
    } else {
        match tab {
            MediaTab::Media => (Icon::Images, "No media"),
            MediaTab::Docs => (Icon::FileText, "No documents"),
            MediaTab::Links => (Icon::ExternalLink, "No links"),
        }
    };
    widgets::empty_state(
        ui,
        &app.palette,
        icon,
        &crate::i18n::gettext(app.locale, title),
        "",
    );
}

/// Square tiles across the whole width. Only the rows on screen are laid
/// out, so only their pictures are decoded or downloaded.
fn grid(app: &mut App, ui: &mut egui::Ui, listing: &ChatMedia, uris: &[String], rows: &[usize]) {
    let width = ui.available_width() - 2.0 * GAP;
    let columns = ((width / TILE).round() as usize).clamp(2, 5);
    let side = (width - (columns - 1) as f32 * GAP) / columns as f32;
    ui.spacing_mut().item_spacing = Vec2::splat(GAP);
    egui::ScrollArea::vertical()
        .id_salt("all-media-grid")
        .auto_shrink([false, false])
        .show_rows(ui, side, rows.len().div_ceil(columns), |ui, range| {
            for line in range {
                ui.horizontal(|ui| {
                    ui.add_space(GAP);
                    for &index in rows.iter().skip(line * columns).take(columns) {
                        let message = &listing.media[index];
                        let (rect, response) =
                            ui.allocate_exact_size(Vec2::splat(side), Sense::click());
                        let name = sender(app, message);
                        info::media_cell(
                            app,
                            ui,
                            rect,
                            response,
                            message,
                            uris.get(index).map(String::as_str),
                            Some(&name),
                            Some(Action::CloseDialog),
                        );
                    }
                });
            }
        });
}

fn docs(app: &mut App, ui: &mut egui::Ui, listing: &ChatMedia, rows: &[usize]) {
    ui.spacing_mut().item_spacing.y = 0.0;
    egui::ScrollArea::vertical()
        .id_salt("all-media-docs")
        .auto_shrink([false, false])
        .show_rows(ui, info::ROW_HEIGHT, rows.len(), |ui, range| {
            for &index in &rows[range] {
                let message = &listing.docs[index];
                let name = sender(app, message);
                info::doc_row(app, ui, message, Some(&name), Some(Action::CloseDialog));
            }
        });
}

fn links(app: &mut App, ui: &mut egui::Ui, listing: &ChatMedia, rows: &[usize]) {
    ui.spacing_mut().item_spacing.y = 0.0;
    egui::ScrollArea::vertical()
        .id_salt("all-media-links")
        .auto_shrink([false, false])
        .show_rows(ui, info::ROW_HEIGHT, rows.len(), |ui, range| {
            for &index in &rows[range] {
                let link = &listing.links[index];
                let name = app.display_name(&link.chat);
                info::link_row(app, ui, link, Some(&name));
            }
        });
}

pub fn tab_id(tab: MediaTab) -> egui::Id {
    egui::Id::unique(("all-media-tab", tab as u8))
}

fn search_id() -> egui::Id {
    egui::Id::unique("all-media-search")
}
