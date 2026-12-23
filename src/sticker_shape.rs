//! Which part of a sticker is a square picture, so only that gets rounded.
//!
//! Stickers come in every shape. One cut out along its subject has no corners
//! to round, while a photo sent as a sticker often sits inside a see-through
//! margin, where rounding the sticker's own frame would change nothing.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use eframe::egui::{Context, Id, Rect, pos2};

/// Files looked at together.
const AT_ONCE: usize = 2;
/// How see-through a pixel may be and still belong to the picture.
const SEEN: u8 = 128;
/// How solid the picture's rim must be.
const SOLID: u8 = 200;
/// How far frames of one animation may differ, in pixels.
const DRIFT: u32 = 2;

/// Pixels, from the left and top edge to the right and bottom one.
type Edges = [u32; 4];

/// Each file's square picture, in parts of the whole. `None` while it is
/// being looked for.
#[derive(Clone, Default)]
struct Found(Arc<Mutex<HashMap<PathBuf, Option<Option<Rect>>>>>);

/// The square picture in the sticker at `path`, in parts of the whole, once
/// known. The file is read on a thread of its own, once.
pub fn picture(ctx: &Context, path: &Path) -> Option<Rect> {
    let found = ctx.data_mut(|data| {
        data.get_temp_mut_or_default::<Found>(Id::unique("sticker-shapes"))
            .clone()
    });
    let mut files = found.0.lock().unwrap_or_else(|error| error.into_inner());
    if let Some(known) = files.get(path) {
        return known.flatten();
    }
    if files.values().filter(|known| known.is_none()).count() >= AT_ONCE {
        ctx.request_repaint_after(std::time::Duration::from_millis(100));
        return None;
    }
    files.insert(path.to_path_buf(), None);
    drop(files);
    let (ctx, path) = (ctx.clone(), path.to_path_buf());
    std::thread::spawn(move || {
        let picture = std::panic::catch_unwind(|| read(&path)).ok().flatten();
        found
            .0
            .lock()
            .unwrap_or_else(|error| error.into_inner())
            .insert(path, Some(picture));
        if picture.is_some() {
            ctx.request_repaint();
        }
    });
    None
}

/// Reads the file one frame at a time, up to the first that has no square
/// picture or has it elsewhere: rounding must never cut into any frame.
fn read(path: &Path) -> Option<Rect> {
    let bytes = crate::animation::image_source(path)?;
    let reader = crate::animation::image_reader(&bytes)?;
    if reader.format() != Some(image::ImageFormat::WebP) {
        let image = reader.decode().ok()?.to_rgba8();
        let edges = square(image.as_raw(), image.width(), image.height())?;
        return Some(part(edges, image.width(), image.height()));
    }
    reader.into_dimensions().ok()?;
    let decoder = webp_animation::Decoder::new(&bytes).ok()?;
    let (width, height) = decoder.dimensions();
    let mut first: Option<Edges> = None;
    for frame in decoder {
        let edges = square(frame.data(), width, height)?;
        let first = *first.get_or_insert(edges);
        if first.iter().zip(edges).any(|(a, b)| a.abs_diff(b) > DRIFT) {
            return None;
        }
    }
    first.map(|edges| part(edges, width, height))
}

fn part([left, top, right, bottom]: Edges, width: u32, height: u32) -> Rect {
    let (width, height) = (width as f32, height as f32);
    Rect::from_min_max(
        pos2(left as f32 / width, top as f32 / height),
        pos2(right as f32 / width, bottom as f32 / height),
    )
}

/// The box around everything seen in an RGBA picture, if it has four square
/// corners and solid sides.
fn square(rgba: &[u8], width: u32, height: u32) -> Option<Edges> {
    let alpha = |x: u32, y: u32| rgba[(y as usize * width as usize + x as usize) * 4 + 3];
    let row = |y: &u32| (0..width).any(|x| alpha(x, *y) >= SEEN);
    let top = (0..height).find(row)?;
    let bottom = (top..height).rev().find(row)? + 1;
    let column = |x: &u32| (top..bottom).any(|y| alpha(*x, y) >= SEEN);
    let left = (0..width).find(column)?;
    let right = (left..width).rev().find(column)? + 1;

    let side = (right - left).min(bottom - top);
    // The rim is looked at just inside, past the blur saving leaves there.
    let rim = (side / 64).max(1);
    let corner = side / 20;
    if side < 32 {
        return None;
    }
    let (l, t, r, b) = (left + rim, top + rim, right - rim, bottom - rim);
    let solid = |x: u32, y: u32| alpha(x, y) >= SOLID;
    let corners = (0..corner).all(|dx| {
        (0..corner).all(|dy| {
            solid(l + dx, t + dy)
                && solid(r - 1 - dx, t + dy)
                && solid(l + dx, b - 1 - dy)
                && solid(r - 1 - dx, b - 1 - dy)
        })
    });
    let sides = (l..r).all(|x| solid(x, t) && solid(x, b - 1))
        && (t..b).all(|y| solid(l, y) && solid(r - 1, y));
    (corners && sides).then_some([left, top, right, bottom])
}

#[cfg(test)]
mod tests {
    use super::*;

    const SIDE: u32 = 200;

    fn drawn(seen: impl Fn(i32, i32) -> bool) -> Option<Edges> {
        let image = image::RgbaImage::from_fn(SIDE, SIDE, |x, y| {
            image::Rgba([90, 120, 60, if seen(x as i32, y as i32) { 255 } else { 0 }])
        });
        square(image.as_raw(), SIDE, SIDE)
    }

    #[test]
    fn a_photo_is_found_with_or_without_a_margin() {
        assert_eq!(drawn(|_, _| true), Some([0, 0, 200, 200]));
        let inside = |x: i32, y: i32| (10..190).contains(&x) && (50..150).contains(&y);
        assert_eq!(drawn(inside), Some([10, 50, 190, 150]));
    }

    #[test]
    fn a_cut_out_sticker_is_left_alone() {
        let circle = |x: i32, y: i32| (x - 100).pow(2) + (y - 100).pow(2) < 90 * 90;
        assert_eq!(drawn(circle), None);
        assert_eq!(drawn(|_, _| false), None, "an empty one");
        assert_eq!(drawn(|x, y| x + y > 30), None, "one corner is cut");
        let notch = |x: i32, y: i32| !((90..110).contains(&x) && y < 40);
        assert_eq!(drawn(notch), None, "a side is cut into");
        let head = |x: i32, y: i32| y >= 60 || (80..120).contains(&x);
        assert_eq!(drawn(head), None, "a head above the photo");
    }

    fn animation(frames: &[&dyn Fn(u32, u32) -> bool]) -> Option<Rect> {
        let mut encoder = webp_animation::Encoder::new((SIDE, SIDE)).expect("encoder");
        for (index, seen) in frames.iter().enumerate() {
            let image = image::RgbaImage::from_fn(SIDE, SIDE, |x, y| {
                let alpha = if seen(x, y) { 255 } else { 0 };
                image::Rgba([90, 40 * index as u8, 60, alpha])
            });
            encoder
                .add_frame(image.as_raw(), index as i32 * 100)
                .expect("frame");
        }
        let bytes = encoder.finalize(frames.len() as i32 * 100).expect("webp");
        let dir = tempfile::tempdir().expect("folder");
        let path = dir.path().join("moving.webp");
        std::fs::write(&path, &*bytes).expect("writes");
        read(&path)
    }

    /// Says which stickers in the folder `ZAPFAST_STICKERS` get rounded.
    #[test]
    #[ignore = "reads stickers of your own"]
    fn real_stickers_are_told_apart() {
        let dir = PathBuf::from(std::env::var_os("ZAPFAST_STICKERS").expect("a folder"));
        for file in std::fs::read_dir(dir).expect("lists").flatten() {
            let started = std::time::Instant::now();
            let found = read(&file.path()).map(|part| [part.min, part.max]);
            let took = started.elapsed().as_millis();
            println!("{}|{found:?}|{took}", file.path().display());
        }
    }

    #[test]
    fn a_moving_sticker_is_rounded_only_if_every_frame_is_square() {
        let photo = |_: u32, y: u32| (50..150).contains(&y);
        let whole = |_: u32, _: u32| true;
        let found = animation(&[&photo, &photo]).expect("a square picture");
        assert_eq!(
            (found.top(), found.bottom(), found.width()),
            (0.25, 0.75, 1.0)
        );
        assert_eq!(animation(&[&photo, &whole]), None, "it grows later");
    }
}
