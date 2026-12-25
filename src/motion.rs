//! Pacing for decorative animations while a screen reader is attached.
//!
//! On Windows a window that redraws every frame keeps its thread busy
//! drawing or blocked in the vsync swap, and that thread is the only one
//! that can answer the `WM_GETOBJECT` messages a screen reader sends to the
//! window. Each one waits for the next frame, a key press needs many, and
//! NVDA freezes for a second or two per key press while, say, a contact is
//! typing. So while a reader is attached, decorative animations (the
//! highlight of a message jumped to, a scrolling line) draw about ten frames
//! a second. Their phase follows the clock, so they move in steps rather
//! than slow down. Without a reader every request is exactly what it was.
//! Busy indicators (spinners, the typing dots) step ten times a second
//! anyway, on fastframe-ui's `motion::indicator_time`. Video and other
//! content keep their own rate.

// The probe, the step and the pacing are fastframe-ui's, which took them
// from here: `STEP` is about ten frames a second, which leaves the window's
// thread about as free as when idle, and `request_frame_after` asks for a
// frame after a delay, or at least a `STEP` while a screen reader is
// attached.
pub use fastframe_ui::motion::{STEP, request_frame_after, screen_reader_attached};

/// Leave an idle text cursor visible instead of repainting it indefinitely.
const CURSOR_BLINK_IDLE: f64 = 5.0;

#[derive(Clone, Default)]
struct CursorActivity {
    focus: Option<egui::Id>,
    last_input: Option<f64>,
}

impl CursorActivity {
    fn blinking(&mut self, now: f64, focus: Option<egui::Id>, input: bool) -> bool {
        if focus.is_none() {
            self.focus = None;
            self.last_input = None;
            return false;
        }
        if input || self.focus != focus || self.last_input.is_none() {
            self.focus = focus;
            self.last_input = Some(now);
        }
        now - self.last_input.unwrap_or(now) < CURSOR_BLINK_IDLE
    }

    /// How long the idle pause has left, if it is still running.
    fn idle_in(&self, now: f64) -> Option<f64> {
        let left = self.last_input? + CURSOR_BLINK_IDLE - now;
        (left > 0.0).then_some(left)
    }
}

/// Restores the context style after the frame, including on early returns.
pub struct CursorStyleGuard(egui::Context);

impl Drop for CursorStyleGuard {
    fn drop(&mut self) {
        crate::caret::restore_after_idle(&self.0);
    }
}

/// Stop blinking after inactivity, and restart on input or a focus change.
/// The state belongs to the egui context so a replacement window starts fresh.
/// Keep the returned guard alive while drawing, including top-level modals.
pub fn idle_text_cursor(ui: &mut egui::Ui, user_input: bool) -> Option<CursorStyleGuard> {
    // Consume the system's answer here, on the window thread, before the
    // idle pause decides anything.
    crate::caret::apply_cached(ui);
    if !ui.visuals().text_cursor.blink {
        return None;
    }
    let ctx = ui.ctx().clone();
    let (now, window_focused) = ctx.input(|input| (input.time, input.focused));
    let focus = if window_focused {
        ctx.memory(|memory| memory.focused())
    } else {
        None
    };
    let id = egui::Id::unique("idle-text-cursor");
    let mut activity = ctx.data_mut(|data| data.get_temp::<CursorActivity>(id).unwrap_or_default());
    let blink = activity.blinking(now, focus, user_input);
    let idle_in = activity.idle_in(now);
    ctx.data_mut(|data| data.insert_temp(id, activity));
    ui.style_mut().visuals.text_cursor.blink = blink;
    if blink {
        // A system cursor can stay hidden longer than the pause. Ask for the
        // frame that lands the steady cursor when the pause ends.
        if let Some(left) = idle_in {
            ctx.request_repaint_after(std::time::Duration::from_secs_f64(left));
        }
    }
    if !blink && ctx.global_style().visuals.text_cursor.blink {
        ctx.global_style_mut(|style| style.visuals.text_cursor.blink = false);
        Some(CursorStyleGuard(ctx))
    } else {
        None
    }
}

/// Asks for the next frame of a decorative animation: at the next refresh,
/// or a [`STEP`] later while a screen reader is attached.
#[track_caller]
pub fn request_frame(ctx: &egui::Context) {
    if screen_reader_attached(ctx) {
        ctx.request_repaint_after(STEP);
    } else {
        ctx.request_repaint();
    }
}

/// `target`, reached at a steady pace from wherever the value stands, so one
/// that turns back midway goes on from there (an eased curve would jump).
/// Call it every frame the thing it moves is drawn, under a stable id: a
/// value not asked for in the frame before starts at its target, so what
/// comes back into view never flies in from where it was last seen.
pub fn glide(ctx: &egui::Context, id: egui::Id, target: f32) -> f32 {
    let pass = ctx.cumulative_pass_nr();
    let seen = ctx.data_mut(|data| {
        let last = data.get_temp::<u64>(id);
        data.insert_temp(id, pass);
        last
    });
    let seconds = if seen.is_some_and(|last| pass <= last + 1) {
        fastframe_ui::motion::Speed::Quick.seconds_in(ctx)
    } else {
        0.0
    };
    ctx.animate_value_with_time(id, target, seconds)
}

/// How far an icon leans toward the pointer over its button.
const LEAN: f32 = 2.0;

/// Where a button's icon leans while the pointer is over it: up to [`LEAN`]
/// points toward it, and back once it leaves.
pub fn lean(ui: &egui::Ui, response: &egui::Response) -> egui::Vec2 {
    let toward = response
        .hover_pos()
        .filter(|_| !fastframe_ui::motion::reduced_motion(ui))
        .map_or(egui::Vec2::ZERO, |pointer| {
            let away = (pointer - response.rect.center()) / (response.rect.height() / 2.0);
            LEAN * away.clamp(egui::Vec2::splat(-1.0), egui::Vec2::splat(1.0))
        });
    let id = response.id.with("lean");
    egui::vec2(
        glide(ui.ctx(), id.with("x"), toward.x),
        glide(ui.ctx(), id.with("y"), toward.y),
    )
}

/// Draws `add` moved by what `by` makes of its result, once it is drawn.
/// Only what it painted moves: places, click areas and ids stay.
pub fn painted<R>(
    ui: &mut egui::Ui,
    add: impl FnOnce(&mut egui::Ui) -> R,
    by: impl FnOnce(&egui::Ui, &R) -> egui::emath::TSTransform,
) -> R {
    let layer = ui.layer_id();
    let next = |ui: &egui::Ui| {
        ui.ctx().graphics(|graphics| {
            graphics
                .get(layer)
                .map_or(egui::layers::ShapeIdx(0), |list| list.next_idx())
        })
    };
    let start = next(ui);
    let result = add(ui);
    let transform = by(ui, &result);
    if transform != egui::emath::TSTransform::IDENTITY {
        let end = next(ui);
        ui.ctx()
            .graphics_mut(|graphics| graphics.entry(layer).transform_range(start, end, transform));
    }
    result
}

/// Draws `add` moved `down` points and faded to `opacity`, still cut off
/// where it would be at rest.
pub fn drifting<R>(
    ui: &mut egui::Ui,
    down: f32,
    opacity: f32,
    add: impl FnOnce(&mut egui::Ui) -> R,
) -> R {
    gliding(ui, egui::vec2(0.0, down), opacity, add)
}

/// Draws `add` moved by `offset` and faded to `opacity`, still cut off where
/// it would be at rest.
pub fn gliding<R>(
    ui: &mut egui::Ui,
    offset: egui::Vec2,
    opacity: f32,
    add: impl FnOnce(&mut egui::Ui) -> R,
) -> R {
    if offset == egui::Vec2::ZERO && opacity == 1.0 {
        return add(ui);
    }
    let (clip, before) = (ui.clip_rect(), ui.opacity());
    ui.set_clip_rect(clip.translate(-offset));
    // Never quite nothing, which egui would take for hidden.
    ui.multiply_opacity(opacity.max(0.02));
    let result = painted(ui, add, |_, _| {
        egui::emath::TSTransform::from_translation(offset)
    });
    ui.set_clip_rect(clip);
    ui.set_opacity(before);
    result
}

#[cfg(test)]
pub(crate) mod tests {
    use std::time::Duration;

    use super::*;

    /// One pass of `glide` at `time`, and whether it asked for another.
    fn glide_at(ctx: &egui::Context, time: f64, target: Option<f32>) -> (f32, bool) {
        let mut value = f32::NAN;
        let (delay, _) = delay_after(ctx, time, |ui| {
            if let Some(target) = target {
                value = glide(ui.ctx(), egui::Id::unique("glide"), target);
            }
        });
        (value, delay.is_zero())
    }

    #[test]
    fn a_glide_moves_steadily_and_turns_back_from_where_it_stands() {
        let ctx = reading(false);
        assert_eq!(glide_at(&ctx, 1.0, Some(0.0)).0, 0.0);
        glide_at(&ctx, 1.01, Some(1.0));
        let (middle, moving) = glide_at(&ctx, 1.05, Some(1.0));
        assert!(middle > 0.1 && middle < 0.9, "{middle}");
        assert!(moving, "it asks for frames while it moves");
        // The turn: no jump in the frame it happens or in the one after.
        let (turned, _) = glide_at(&ctx, 1.06, Some(0.0));
        assert!((turned - middle).abs() < 0.25, "{middle} to {turned}");
        let (back, _) = glide_at(&ctx, 1.07, Some(0.0));
        assert!(back <= turned && turned - back < 0.25, "{turned} to {back}");
        assert_eq!(glide_at(&ctx, 2.0, Some(0.0)).0, 0.0);
        // egui draws one more frame after the last one asked for.
        let (_, moving) = glide_at(&ctx, 2.1, Some(0.0));
        assert!(!moving, "it rests at its target");
    }

    #[test]
    fn a_glide_that_comes_back_into_view_starts_at_its_target() {
        let ctx = reading(false);
        glide_at(&ctx, 1.0, Some(0.0));
        glide_at(&ctx, 1.1, None);
        glide_at(&ctx, 1.2, None);
        assert_eq!(glide_at(&ctx, 1.3, Some(1.0)).0, 1.0);
    }

    #[test]
    fn idle_cursor_stays_visible_and_resumes_on_input_or_focus_change() {
        let first = egui::Id::unique("first");
        let second = egui::Id::unique("second");
        let mut activity = CursorActivity::default();
        assert!(!activity.blinking(0.0, None, false));
        assert!(activity.blinking(1.0, Some(first), false));
        assert!(activity.blinking(5.9, Some(first), false));
        assert!(!activity.blinking(6.0, Some(first), false));
        assert!(activity.blinking(7.0, Some(first), true));
        assert!(!activity.blinking(12.0, Some(first), false));
        assert!(activity.blinking(12.0, Some(second), false));
        assert!(!activity.blinking(13.0, None, false));
        assert!(activity.blinking(30.0, Some(second), false));
    }

    #[test]
    fn idle_text_field_does_not_keep_requesting_cursor_repaints() {
        let ctx = reading(false);
        let field = egui::Id::unique("idle-field");
        ctx.memory_mut(|memory| memory.request_focus(field));
        let mut text = String::new();
        let mut draw = |ui: &mut egui::Ui| {
            let _cursor_style = idle_text_cursor(ui, false);
            ui.add(egui::TextEdit::singleline(&mut text).id(field));
        };
        // egui styles a widget it has not seen before by its default state
        // and asks for another pass to style it right.
        let _ = delay_after(&ctx, 1.0, &mut draw);
        let _ = delay_after(&ctx, 1.1, &mut draw);
        let (idle, _) = delay_after(&ctx, 7.0, &mut draw);
        assert!(idle > Duration::from_secs(1), "idle redraw in {idle:?}");

        let (active, _) = delay_after(&ctx, 8.0, |ui| {
            let _cursor_style = idle_text_cursor(ui, true);
            ui.add(egui::TextEdit::singleline(&mut text).id(field));
        });
        assert!(active < Duration::from_secs(1), "cursor did not resume");
    }

    #[test]
    fn idle_modal_field_stops_blinking_and_restores_the_context_style() {
        let ctx = reading(false);
        let field = egui::Id::unique("modal-field");
        let mut text = String::new();
        let mut draw = |ui: &mut egui::Ui| {
            let _cursor_style = idle_text_cursor(ui, false);
            egui::Modal::new(egui::Id::unique("modal")).show(ui.ctx(), |ui| {
                ui.add(egui::TextEdit::singleline(&mut text).id(field));
            });
        };
        ctx.memory_mut(|memory| memory.request_focus(field));
        let _ = delay_after(&ctx, 1.0, &mut draw);
        let _ = delay_after(&ctx, 2.0, &mut draw);
        let (idle, _) = delay_after(&ctx, 7.0, &mut draw);
        assert!(idle > Duration::from_secs(1), "modal redraw in {idle:?}");
        assert!(ctx.global_style().visuals.text_cursor.blink);
    }

    /// Runs one pass at `time` and returns how long egui asks the window to
    /// wait before the next one.
    fn delay_after(
        ctx: &egui::Context,
        time: f64,
        draw: impl FnMut(&mut egui::Ui),
    ) -> (Duration, Vec<egui::epaint::ClippedShape>) {
        let mut output = ctx.run_ui(
            egui::RawInput {
                time: Some(time),
                ..Default::default()
            },
            draw,
        );
        output.textures_delta.clear();
        (
            output.viewport_output[&egui::ViewportId::ROOT].repaint_delay,
            output.shapes,
        )
    }

    /// A context with AccessKit on or off, past the passes egui asks for
    /// by itself after starting.
    pub(crate) fn reading(reader: bool) -> egui::Context {
        let ctx = egui::Context::default();
        if reader {
            ctx.enable_accesskit();
        }
        settle(&ctx);
        ctx
    }

    /// Runs empty passes until egui asks for no further frame.
    pub(crate) fn settle(ctx: &egui::Context) {
        for _ in 0..10 {
            let mut output = ctx.run_ui(egui::RawInput::default(), |_| ());
            output.textures_delta.clear();
            if output.viewport_output[&egui::ViewportId::ROOT].repaint_delay == Duration::MAX {
                return;
            }
        }
        panic!("egui kept asking for frames");
    }

    /// A delay of one step: egui waits as long as it is asked to.
    fn is_a_step(delay: Duration) -> bool {
        delay == STEP
    }

    #[test]
    fn the_probe_follows_accesskit_and_adds_no_node() {
        let nodes = |reader: bool, probe: bool| {
            let ctx = reading(reader);
            let mut attached = None;
            let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
                crate::bidi::label(ui, "text");
                if probe {
                    attached = Some(screen_reader_attached(ui.ctx()));
                }
            });
            output.textures_delta.clear();
            let count = output
                .platform_output
                .accesskit_update
                .map(|update| update.nodes.len());
            (attached, count)
        };
        assert_eq!(nodes(false, true), (Some(false), None));
        let (attached, probed) = nodes(true, true);
        assert_eq!(attached, Some(true));
        assert_eq!(probed, nodes(true, false).1);
        assert!(probed.is_some());
    }

    #[test]
    fn decorative_frames_are_immediate_without_a_reader_and_stepped_with_one() {
        let (plain, _) = delay_after(&reading(false), 0.0, |ui| request_frame(ui.ctx()));
        assert_eq!(plain, Duration::ZERO);
        let (stepped, _) = delay_after(&reading(true), 0.0, |ui| request_frame(ui.ctx()));
        assert!(is_a_step(stepped), "{stepped:?}");
    }

    #[test]
    fn timed_animations_wait_at_least_a_step_with_a_reader() {
        let timed = |reader: bool, delay: u64| {
            delay_after(&reading(reader), 0.0, |ui| {
                request_frame_after(ui.ctx(), Duration::from_millis(delay));
            })
            .0
        };
        // Without a reader every delay is what was asked for.
        assert_eq!(timed(false, 33), Duration::from_millis(33));
        assert_eq!(timed(false, 150), Duration::from_millis(150));
        assert!(is_a_step(timed(true, 33)), "{:?}", timed(true, 33));
        // A slower animation keeps its own pace.
        assert_eq!(timed(true, 150), Duration::from_millis(150));
    }

    /// Schedules passes the way eframe does, the next one `repaint_delay`
    /// after the previous ended, and counts them over two seconds.
    fn frames_in_two_seconds(reader: bool) -> usize {
        let ctx = reading(reader);
        // A frame of a maximised 4K window costs about this much.
        let cost = 0.010;
        let mut time = 0.0;
        let mut frames = 0;
        while time < 2.0 {
            let (delay, _) = delay_after(&ctx, time, |ui| request_frame(ui.ctx()));
            frames += 1;
            // An immediate repaint waits for the next refresh at most.
            time += cost + delay.as_secs_f64().max(1.0 / 60.0 - cost);
        }
        frames
    }

    #[test]
    fn stepped_animations_draw_about_ten_frames_a_second() {
        let stepped = frames_in_two_seconds(true);
        assert!((18..=24).contains(&stepped), "{stepped} frames in 2 s");
        let plain = frames_in_two_seconds(false);
        assert!(plain >= 118, "{plain} frames in 2 s");
    }
}
