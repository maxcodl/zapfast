//! The icon packs, and the person's own SVG in place of any icon, opened from
//! Settings, Appearance, Icons.

use egui::{Align, Color32, Layout, Rect, Sense, Stroke, Vec2, vec2};

use super::widgets;
use crate::app::App;
use crate::bidi::{PainterExt as _, ResponseExt as _};
use crate::i18n::gettext;
use crate::model::Action;
use crate::settings::IconPack;
use crate::theme::{self, Icon, icons};

/// The icons a pack's card shows.
const SAMPLES: [Icon; 6] = [
    Icon::MessageCircle,
    Icon::Phone,
    Icon::Bell,
    Icon::Camera,
    Icon::Heart,
    Icon::Settings,
];
const GAP: f32 = 8.0;
const CARD_HEIGHT: f32 = 64.0;
const CELL: f32 = 40.0;

pub fn show(app: &mut App, ui: &mut egui::Ui) {
    let palette = app.palette;
    let locale = app.locale;
    ui.horizontal(|ui| {
        theme::text(
            ui,
            gettext(locale, "Icons"),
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
    let height = widgets::dialog_scroll_height(ui);
    egui::ScrollArea::vertical()
        .id_salt("icons")
        .max_height(height)
        .min_scrolled_height(height)
        .auto_shrink([false, true])
        .show(ui, |ui| {
            packs(app, ui);
            ui.add_space(8.0);
            own_icons(app, ui);
        });
}

/// `count` equal columns of the width at hand, each at least `least` wide.
fn columns(ui: &egui::Ui, least: f32) -> (usize, f32) {
    let width = ui.available_width();
    let count = (((width + GAP) / (least + GAP)) as usize).max(1);
    (count, (width + GAP) / count as f32 - GAP)
}

fn packs(app: &mut App, ui: &mut egui::Ui) {
    let palette = app.palette;
    ui.spacing_mut().item_spacing = Vec2::splat(GAP);
    let (count, width) = columns(ui, 164.0);
    for row in IconPack::ALL.chunks(count) {
        ui.horizontal(|ui| {
            for pack in row {
                let chosen = app.settings.icon_pack == *pack;
                let label = pack.label(app.locale);
                let (rect, response) =
                    ui.allocate_exact_size(vec2(width, CARD_HEIGHT), Sense::click());
                theme::reveal_focus(&response);
                response.widget_info(|| {
                    egui::WidgetInfo::selected(
                        egui::Role::RadioButton,
                        ui.is_enabled(),
                        chosen,
                        label.as_ref(),
                    )
                });
                if ui.is_rect_visible(rect) {
                    let stroke = if chosen {
                        Stroke::new(2.0, palette.accent)
                    } else {
                        Stroke::new(1.0, palette.outline)
                    };
                    let fill = if response.hovered() {
                        palette.surface_hover
                    } else {
                        Color32::TRANSPARENT
                    };
                    ui.painter().rect(
                        rect,
                        palette.rounded(f32::from(theme::RADIUS)),
                        fill,
                        stroke,
                        egui::StrokeKind::Inside,
                    );
                    ui.painter().bidi_text(
                        rect.left_top() + vec2(12.0, 19.0),
                        egui::Align2::LEFT_CENTER,
                        &label,
                        theme::medium(13.0),
                        palette.text,
                    );
                    let step = (width - 24.0 - 18.0) / (SAMPLES.len() - 1) as f32;
                    for (index, icon) in SAMPLES.into_iter().enumerate() {
                        let at = rect.left_top() + vec2(21.0 + index as f32 * step, 44.0);
                        icons::sample(*pack, icon, palette.text, 18.0)
                            .paint_at(ui, Rect::from_center_size(at, Vec2::splat(18.0)));
                    }
                }
                if response.clicked() {
                    app.actions.push(Action::SetIconPack(*pack));
                }
            }
        });
    }
}

/// Every icon in the app: a click picks one, and the row above changes it.
fn own_icons(app: &mut App, ui: &mut egui::Ui) {
    let palette = app.palette;
    let locale = app.locale;
    let picked_id = egui::Id::unique("picked-icon");
    let picked = ui
        .data(|data| data.get_temp::<Option<Icon>>(picked_id))
        .flatten();
    let own = &app.own_icons;
    theme::text(
        ui,
        gettext(locale, "Your own icons"),
        theme::semibold(14.0),
        palette.text,
    );
    theme::paragraph(
        ui,
        gettext(
            locale,
            "Click an icon to put your own SVG in its place. Several files at once go by their names, as in send.svg. Icons take the theme's colours.",
        ),
        theme::regular(12.5),
        palette.secondary,
    );
    ui.horizontal(|ui| match picked {
        Some(icon) => {
            let (rect, _) = ui.allocate_exact_size(Vec2::splat(32.0), Sense::hover());
            theme::paint_icon(ui, icon, rect, 24.0, palette.text);
            let choose = gettext(locale, "Choose SVG…");
            if theme::soft_button(ui, &palette, None, &choose, false).clicked() {
                app.actions.push(Action::ImportIcon(icon));
            }
            if own.contains(icons::name(icon)) {
                let reset = gettext(locale, "Reset");
                if theme::soft_button(ui, &palette, None, &reset, false).clicked() {
                    app.actions.push(Action::ResetIcons(Some(icon)));
                }
            }
            theme::text(
                ui,
                icons::name(icon),
                theme::regular(13.0),
                palette.secondary,
            );
        }
        None => {
            let several = gettext(locale, "Import SVG files…");
            if theme::soft_button(ui, &palette, None, &several, false).clicked() {
                app.actions.push(Action::ImportIcons);
            }
            if !own.is_empty() {
                let reset = gettext(locale, "Reset all");
                if theme::soft_button(ui, &palette, None, &reset, false).clicked() {
                    app.actions.push(Action::ResetIcons(None));
                }
            }
        }
    });
    let (count, width) = columns(ui, CELL);
    for row in Icon::ALL.chunks(count) {
        ui.horizontal(|ui| {
            for icon in row {
                let name = icons::name(*icon);
                let chosen = picked == Some(*icon);
                let (rect, response) = ui.allocate_exact_size(vec2(width, CELL), Sense::click());
                theme::reveal_focus(&response);
                response.widget_info(|| {
                    egui::WidgetInfo::selected(egui::Role::Button, ui.is_enabled(), chosen, name)
                });
                if ui.is_rect_visible(rect) {
                    let plate = Rect::from_center_size(rect.center(), Vec2::splat(CELL));
                    let rounding = palette.rounded(f32::from(theme::RADIUS));
                    if chosen {
                        ui.painter().rect_filled(plate, rounding, palette.accent);
                    } else if response.hovered() {
                        ui.painter()
                            .rect_filled(plate, rounding, palette.surface_hover);
                    }
                    let color = if chosen {
                        palette.on_accent
                    } else if own.contains(name) {
                        palette.accent
                    } else {
                        palette.text
                    };
                    theme::paint_icon(ui, *icon, plate, 20.0, color);
                }
                if response.bidi_hover_text(name).clicked() {
                    ui.data_mut(|data| {
                        // A second click lets it go, back to every icon.
                        data.insert_temp(picked_id, (!chosen).then_some(*icon));
                    });
                }
            }
        });
    }
}
