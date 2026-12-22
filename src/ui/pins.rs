//! Every pinned message of a chat in one list, opened from the pin line.

use egui::{Align, Layout, Rect, Sense, pos2, vec2};

use super::widgets;
use crate::app::App;
use crate::i18n::gettext;
use crate::model::Action;
use crate::theme::{self, Icon};

/// Rows of a message's words shown before they are cut.
const TEXT_ROWS: usize = 3;
const PAD: f32 = 10.0;

pub fn show(app: &mut App, ui: &mut egui::Ui, chat: &str) {
    let palette = app.palette;
    let locale = app.locale;
    ui.horizontal(|ui| {
        theme::text(
            ui,
            gettext(locale, "Pinned messages"),
            theme::bold(18.0),
            palette.text,
        );
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if theme::icon_button(
                ui,
                Icon::X,
                18.0,
                palette.secondary,
                palette.text,
                &gettext(locale, "Close"),
            )
            .clicked()
            {
                app.actions.push(Action::CloseDialog);
            }
        });
    });
    let rows = super::conversation::live_pins(
        app.chat_pins.get(chat).map_or(&[][..], Vec::as_slice),
        crate::util::now(),
    );
    if rows.is_empty() {
        theme::text(
            ui,
            gettext(locale, "Nothing is pinned here any more."),
            theme::regular(14.0),
            palette.secondary,
        );
        return;
    }
    let height = widgets::dialog_scroll_height(ui);
    egui::ScrollArea::vertical()
        .id_salt(("pins", chat))
        .max_height(height)
        .min_scrolled_height(height)
        .auto_shrink([false, true])
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 6.0;
            for row in &rows {
                pinned(app, ui, chat, row);
            }
        });
}

/// One pin: who wrote it and when, its words, and a button that unpins it.
/// The rest of the row goes to the message.
fn pinned(app: &mut App, ui: &mut egui::Ui, chat: &str, row: &crate::archive::Pinned) {
    let palette = app.palette;
    let locale = app.locale;
    let sender = app
        .conversations
        .get(chat)
        .and_then(|conversation| conversation.message(&row.id))
        .map(|message| app.display_name_or(&message.sender, message.sender_name.as_deref()));
    let name = if row.from_me {
        gettext(locale, "You").into_owned()
    } else {
        sender.unwrap_or_else(|| app.display_name(chat))
    };
    let heading = format!("{name} · {}", crate::util::chat_stamp(locale, row.sent_at));
    let words = crate::markup::plain(&app.resolve_mention_tokens(&row.text), &[]);
    // Room at the right for the unpin button.
    let width = (ui.available_width() - 2.0 * PAD - 36.0).max(1.0);
    let heading = widgets::line(
        ui,
        &heading,
        theme::medium(12.5),
        palette.secondary,
        width,
        1,
    );
    let words = widgets::line(
        ui,
        &words,
        theme::regular(14.0),
        palette.text,
        width,
        TEXT_ROWS,
    );
    let height = 2.0 * PAD + heading.size().y + 3.0 + words.size().y;
    let (rect, response) =
        ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::click());
    let response = response.on_hover_cursor(egui::CursorIcon::PointingHand);
    response.widget_info(|| {
        egui::WidgetInfo::labeled(egui::Role::Button, true, format!("{name}: {}", row.text))
    });
    ui.painter().rect_filled(
        rect,
        8.0,
        if response.hovered() {
            palette.surface_hover
        } else {
            palette.surface
        },
    );
    theme::focus_outline(ui, response.id, rect, 8.0);
    let left = rect.left() + PAD;
    heading.paint(ui, pos2(left, rect.top() + PAD), palette.secondary);
    let below = rect.top() + PAD + heading.size().y + 3.0;
    words.paint(ui, pos2(left, below), palette.text);
    let button = Rect::from_center_size(
        pos2(rect.right() - PAD - 14.0, rect.center().y),
        vec2(28.0, 28.0),
    );
    let mut side = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(button)
            .layout(Layout::centered_and_justified(egui::Direction::LeftToRight)),
    );
    if theme::icon_button(
        &mut side,
        Icon::X,
        16.0,
        palette.dim,
        palette.text,
        &gettext(locale, "Unpin message"),
    )
    .clicked()
    {
        app.actions.push(Action::SetMessagePinned {
            chat: chat.to_owned(),
            message: row.id.clone(),
            pinned: false,
            secs: 0,
        });
    } else if response.clicked() {
        app.actions.push(Action::OpenMessage {
            chat: chat.to_owned(),
            message: row.id.clone(),
        });
        app.actions.push(Action::CloseDialog);
    }
}
