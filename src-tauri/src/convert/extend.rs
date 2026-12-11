// Extend (Photo > Tools > Extend): a photo given the room it needs for another shape (a
// landscape photo made 4:5 for a post, a portrait one 16:9 for a slide), the new edges
// painted by AI from what the photo shows. The photo itself is kept exactly, pixel for
// pixel; only the room around it is new.
//
// The painter (big-lama, src/platform/upscale.rs) reads a 512 x 512 picture, so the new
// canvas is planned at that size and grown towards it in steps, each a third or so
// larger than the last: every step paints a band next to what is already there, which
// keeps far edges calm (a sky stays a sky) where one step would fill them with a busy
// repeated texture. A canvas narrower than 512 px is padded with masked pixels, which the
// painter fills and flipfile drops. The painted canvas is then enlarged to the photo's
// size by the fast upscaler (src/convert/upscale.rs), so the new edges are about as sharp
// as the photo, and the photo goes back on top of it.

use image::{DynamicImage, Rgb, RgbImage, RgbaImage};

use super::colour;
use super::encode::{has_transparency, resize_exact};
use super::upscale::{self, Models, Work};
use crate::platform::upscale::{Upscaler, INPAINT};

/// The painting model of this computer, or a stand-in in tests
pub(super) trait Painter {
    /// A picture (3 x INPAINT x INPAINT planar floats, 0 to 1) with the parts its mask
    /// (INPAINT x INPAINT, 1 where to paint) marks painted: the whole picture back
    fn inpaint(&mut self, image: &[f32], mask: &[f32]) -> Result<Vec<f32>, String>;
}

/// The painter of this computer (src/platform)
pub(super) struct Bundled;

impl Painter for Bundled {
    fn inpaint(&mut self, image: &[f32], mask: &[f32]) -> Result<Vec<f32>, String> {
        crate::platform::upscale::inpaint(image, mask)
    }
}

/// A shape, as width : height
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Ratio {
    pub w: u32,
    pub h: u32,
}

/// The shapes on the Extend ring: `ext-4x5` is 4:5
pub(super) fn ratio_of(format: &str) -> Option<Ratio> {
    let (w, h) = format.strip_prefix("ext-")?.split_once('x')?;
    let ratio = Ratio { w: w.parse().ok()?, h: h.parse().ok()? };
    (ratio.w > 0 && ratio.h > 0).then_some(ratio)
}

/// How much larger than the photo the canvas may be on its long side: 16:9 from 9:16 is
/// 3.2 times as wide
const MOST_GROWTH: f64 = 3.6;

/// Each step makes the canvas this much larger, at most
const STEP_GROWTH: f64 = 1.32;

/// The size of a `w` x `h` photo given the room for `ratio`: wider or taller, never
/// smaller. None when it already has that shape (within 1%).
pub(super) fn canvas_size(w: u32, h: u32, ratio: Ratio) -> Option<(u32, u32)> {
    let (w64, h64) = (u64::from(w), u64::from(h));
    let size = if w64 * u64::from(ratio.h) < h64 * u64::from(ratio.w) {
        // Too narrow: wider
        ((f64::from(h) * f64::from(ratio.w) / f64::from(ratio.h)).round() as u32, h)
    } else {
        (w, (f64::from(w) * f64::from(ratio.h) / f64::from(ratio.w)).round() as u32)
    };
    let growth = f64::from(size.0) / f64::from(w) * f64::from(size.1) / f64::from(h);
    (growth >= 1.01).then_some(size)
}

/// A rectangle on the canvas
#[derive(Clone, Copy, Debug, PartialEq)]
struct Rect {
    x: usize,
    y: usize,
    w: usize,
    h: usize,
}

impl Rect {
    fn contains(&self, x: usize, y: usize) -> bool {
        x >= self.x && y >= self.y && x < self.x + self.w && y < self.y + self.h
    }
}

/// The canvases of the steps, from the photo to the whole canvas: each contains the last
fn steps(photo: Rect, full: Rect) -> Vec<Rect> {
    let growth = (full.w as f64 / photo.w as f64).max(full.h as f64 / photo.h as f64);
    let n = (growth.ln() / STEP_GROWTH.ln()).ceil().clamp(1.0, 8.0) as usize;
    let lerp = |a: usize, b: usize, t: f64| (a as f64 + (b as f64 - a as f64) * t).round() as usize;
    (1..=n)
        .map(|i| {
            let t = i as f64 / n as f64;
            let (x, y) = (lerp(photo.x, full.x, t), lerp(photo.y, full.y, t));
            let (right, bottom) = (lerp(photo.x + photo.w, full.x + full.w, t), lerp(photo.y + photo.h, full.y + full.h, t));
            Rect { x, y, w: right - x, h: bottom - y }
        })
        .collect()
}

/// `img` with the room around it for `ratio`, the room painted. `report` hears how far it
/// has got: (done, total).
pub(super) fn extend(
    img: &DynamicImage,
    ratio: Ratio,
    painter: &mut dyn Painter,
    models: &mut dyn Models,
    report: &dyn Fn(usize, usize),
) -> Result<DynamicImage, String> {
    let (w, h) = (img.width(), img.height());
    let shape = format!("{}:{}", ratio.w, ratio.h);
    let (out_w, out_h) = canvas_size(w, h, ratio).ok_or_else(|| format!("it is already {shape}"))?;
    let growth = if out_w > w { f64::from(out_w) / f64::from(w) } else { f64::from(out_h) / f64::from(h) };
    if growth > MOST_GROWTH {
        return Err(format!("it is too far from {shape} to extend well (more than {MOST_GROWTH}× wider or taller)"));
    }
    if u64::from(out_w) * u64::from(out_h) > upscale::MAX_PIXELS {
        return Err(format!("{shape} would be too large ({out_w} × {out_h} px)"));
    }
    let (left, top) = ((out_w - w) / 2, (out_h - h) / 2);
    let rgb = img.to_rgb8();

    // The canvas the painter works on: the whole new picture, its long side INPAINT
    let scale = (INPAINT as f64 / f64::from(out_w.max(out_h))).min(1.0);
    let at = |v: u32| (f64::from(v) * scale).round() as usize;
    let full = Rect { x: 0, y: 0, w: at(out_w).max(1), h: at(out_h).max(1) };
    let mut photo = Rect { x: at(left), y: at(top), w: at(w).max(1), h: at(h).max(1) };
    photo.w = photo.w.min(full.w - photo.x);
    photo.h = photo.h.min(full.h - photo.y);
    let small = resize_exact(&DynamicImage::ImageRgb8(rgb.clone()), photo.w as u32, photo.h as u32).to_rgb8();
    let mut canvas = RgbImage::new(full.w as u32, full.h as u32);
    image::imageops::replace(&mut canvas, &small, photo.x as i64, photo.y as i64);

    let plan = steps(photo, full);
    let enlarging = scale < 1.0;
    let total = plan.len() + usize::from(enlarging);
    let mut known = photo;
    for (i, step) in plan.iter().enumerate() {
        paint(&mut canvas, known, *step, painter)?;
        known = *step;
        report((i + 1) * 1000, total * 1000);
    }

    // Back to the photo's size, sharp, its own colours
    let mut larger = if enlarging {
        let factor = if f64::from(out_w) / full.w as f64 > 2.0 { 4 } else { 2 };
        // The fast upscaler: the detailed one draws fine scratches into painted mist and
        // sky, and Lanczos enlarges the painter's grain into blotches
        let upscaler = Upscaler::Fast;
        let done = plan.len() * 1000;
        let progress = |d: usize, t: usize| report(done + d * 1000 / t.max(1), total * 1000);
        let mut work = Work::new(models.timings(), &progress);
        work.plan_with(&[(upscaler, upscale::tile_count(full.w, full.h, upscaler))], 0, 0, 0);
        let enlarged = upscale::enlarge_with(&canvas, factor, upscaler, models, &mut work)?;
        models.learned(work.timings);
        let mut sized = resize_exact(&DynamicImage::ImageRgb8(enlarged), out_w, out_h).to_rgb8();
        colour::lock(&mut sized, &canvas, false);
        sized
    } else {
        canvas
    };
    image::imageops::replace(&mut larger, &rgb, i64::from(left), i64::from(top));

    if !has_transparency(img) {
        return Ok(DynamicImage::ImageRgb8(larger));
    }
    // The new room is opaque; the photo keeps its own transparency
    let rgba = img.to_rgba8();
    let combined = RgbaImage::from_fn(out_w, out_h, |x, y| {
        let Rgb([r, g, b]) = *larger.get_pixel(x, y);
        let inside = x >= left && y >= top && x < left + w && y < top + h;
        let a = if inside { rgba.get_pixel(x - left, y - top)[3] } else { 255 };
        image::Rgba([r, g, b, a])
    });
    Ok(DynamicImage::ImageRgba8(combined))
}

/// One step: the part of `step` outside `known` painted on `canvas`
fn paint(canvas: &mut RgbImage, known: Rect, step: Rect, painter: &mut dyn Painter) -> Result<(), String> {
    let side = INPAINT;
    let mut image = vec![0f32; 3 * side * side];
    // Painted unless known; the padding past the step too
    let mut mask = vec![1f32; side * side];
    for y in 0..step.h.min(side) {
        for x in 0..step.w.min(side) {
            let (cx, cy) = (step.x + x, step.y + y);
            if known.contains(cx, cy) {
                let Rgb(p) = *canvas.get_pixel(cx as u32, cy as u32);
                for c in 0..3 {
                    image[(c * side + y) * side + x] = f32::from(p[c]) / 255.0;
                }
                mask[y * side + x] = 0.0;
            }
        }
    }
    let painted = painter.inpaint(&image, &mask)?;
    if painted.len() != image.len() {
        return Err("extending: the AI model gave a picture of the wrong size".into());
    }
    for y in 0..step.h.min(side) {
        for x in 0..step.w.min(side) {
            if mask[y * side + x] > 0.0 {
                let value = |c: usize| (painted[(c * side + y) * side + x].clamp(0.0, 1.0) * 255.0).round() as u8;
                canvas.put_pixel((step.x + x) as u32, (step.y + y) as u32, Rgb([value(0), value(1), value(2)]));
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shapes_come_from_the_ring() {
        assert_eq!(ratio_of("ext-4x5"), Some(Ratio { w: 4, h: 5 }));
        assert_eq!(ratio_of("ext-16x9"), Some(Ratio { w: 16, h: 9 }));
        assert_eq!(ratio_of("ext-0x9"), None);
        assert_eq!(ratio_of("png"), None);
    }

    #[test]
    fn the_canvas_only_grows() {
        let r = |w, h| Ratio { w, h };
        // A 3:2 landscape made 4:5: taller
        assert_eq!(canvas_size(3000, 2000, r(4, 5)), Some((3000, 3750)));
        // Full HD made square, and 16:9 from a phone's portrait
        assert_eq!(canvas_size(1920, 1080, r(1, 1)), Some((1920, 1920)));
        assert_eq!(canvas_size(1080, 1920, r(16, 9)), Some((3413, 1920)));
        // Already that shape
        assert_eq!(canvas_size(1080, 1350, r(4, 5)), None);
        assert_eq!(canvas_size(1000, 1000, r(1, 1)), None);
    }

    #[test]
    fn each_step_contains_the_last() {
        let photo = Rect { x: 0, y: 103, w: 512, h: 230 };
        let full = Rect { x: 0, y: 0, w: 512, h: 512 };
        let plan = steps(photo, full);
        assert_eq!(plan.len(), 3, "{plan:?}");
        assert_eq!(*plan.last().unwrap(), full);
        let mut last = photo;
        for step in plan {
            assert!(step.x <= last.x && step.y <= last.y, "{step:?} {last:?}");
            assert!(step.x + step.w >= last.x + last.w && step.y + step.h >= last.y + last.h, "{step:?} {last:?}");
            last = step;
        }
    }

    /// Paints every masked pixel one colour, checking the mask marks exactly what isn't
    /// known: the picture is black there
    struct Flat {
        calls: usize,
    }

    impl Painter for Flat {
        fn inpaint(&mut self, image: &[f32], mask: &[f32]) -> Result<Vec<f32>, String> {
            let side = INPAINT;
            assert_eq!((image.len(), mask.len()), (3 * side * side, side * side));
            self.calls += 1;
            Ok((0..3 * side * side)
                .map(|i| if mask[i % (side * side)] > 0.0 { [0.2, 0.4, 0.6][i / (side * side)] } else { image[i] })
                .collect())
        }
    }

    /// The models are not needed while the canvas fits the painter
    struct NoModels;

    impl Models for NoModels {
        fn upscale_tile(&mut self, _: crate::platform::upscale::Upscaler, _: &[f32]) -> Result<Vec<f32>, String> {
            unreachable!("not enlarged")
        }
        fn find_faces(&mut self, _: &RgbImage) -> Vec<crate::platform::faces::Face> {
            vec![]
        }
        fn prepare_faces(&mut self) {}
        fn restore_face(&mut self, _: &[f32]) -> Result<Vec<f32>, String> {
            unreachable!()
        }
        fn colorize(&mut self, _: &[f32]) -> Result<Vec<f32>, String> {
            unreachable!()
        }
        fn dejpeg_tile(&mut self, _: &[f32]) -> Result<Vec<f32>, String> {
            unreachable!()
        }
        fn timings(&mut self) -> upscale::Timings {
            unreachable!()
        }
        fn learned(&mut self, _: upscale::Timings) {}
    }

    #[test]
    fn the_photo_is_kept_and_the_room_painted() {
        let photo = RgbImage::from_fn(300, 200, |x, y| Rgb([(x % 251) as u8, (y % 241) as u8, 77]));
        let mut painter = Flat { calls: 0 };
        let out = extend(&DynamicImage::ImageRgb8(photo.clone()), Ratio { w: 1, h: 1 }, &mut painter, &mut NoModels, &|_, _| {})
            .unwrap()
            .to_rgb8();
        assert_eq!(out.dimensions(), (300, 300));
        assert!(painter.calls >= 2, "in steps: {}", painter.calls);
        for (x, y, p) in photo.enumerate_pixels() {
            assert_eq!(out.get_pixel(x, y + 50), p, "the photo is kept at ({x}, {y})");
        }
        assert_eq!(*out.get_pixel(150, 0), Rgb([51, 102, 153]));
        assert_eq!(*out.get_pixel(0, 299), Rgb([51, 102, 153]));
    }

    #[test]
    fn transparency_stays_on_the_photo() {
        let photo = RgbaImage::from_fn(200, 100, |x, _| image::Rgba([10, 20, 30, if x < 100 { 0 } else { 255 }]));
        let out = extend(&DynamicImage::ImageRgba8(photo), Ratio { w: 2, h: 1 }, &mut Flat { calls: 0 }, &mut NoModels, &|_, _| {});
        assert_eq!(out.unwrap_err(), "it is already 2:1");
        let photo = RgbaImage::from_fn(100, 100, |x, _| image::Rgba([10, 20, 30, if x < 50 { 0 } else { 255 }]));
        let out = extend(&DynamicImage::ImageRgba8(photo), Ratio { w: 16, h: 9 }, &mut Flat { calls: 0 }, &mut NoModels, &|_, _| {})
            .unwrap()
            .to_rgba8();
        assert_eq!(out.dimensions(), (178, 100));
        assert_eq!(out.get_pixel(0, 0)[3], 255, "new room is opaque");
        assert_eq!(out.get_pixel(39 + 10, 50)[3], 0, "the photo's own transparency");
        assert_eq!(out.get_pixel(39 + 90, 50)[3], 255);
    }

    #[test]
    fn too_far_is_refused() {
        let thin = DynamicImage::ImageRgb8(RgbImage::new(1000, 100));
        let err = extend(&thin, Ratio { w: 1, h: 1 }, &mut Flat { calls: 0 }, &mut NoModels, &|_, _| {}).unwrap_err();
        assert!(err.contains("too far from 1:1"), "{err}");
    }

    /// The real painter carries a sky on: the new rows above a blue gradient are blue
    fn paints_a_sky(painter: &mut dyn Painter) {
        let sky = RgbImage::from_fn(512, 288, |_, y| Rgb([60 + (y / 8) as u8, 120 + (y / 6) as u8, 220]));
        let out = extend(&DynamicImage::ImageRgb8(sky), Ratio { w: 1, h: 1 }, painter, &mut NoModels, &|_, _| {})
            .unwrap()
            .to_rgb8();
        assert_eq!(out.dimensions(), (512, 512));
        let Rgb([r, g, b]) = *out.get_pixel(256, 20);
        assert!(b > 150 && b > r + 60 && b > g, "top of the new sky: {:?}", [r, g, b]);
    }

    #[test]
    fn the_painter_carries_a_sky_on() {
        if cfg!(target_os = "macos") && crate::platform::upscale::model_path("lama.mlmodelc").is_some() {
            paints_a_sky(&mut Bundled);
        }
    }

    /// The Windows and Linux engine, here on a Mac
    #[cfg(target_os = "macos")]
    struct Onnx;

    #[cfg(target_os = "macos")]
    impl Painter for Onnx {
        fn inpaint(&mut self, image: &[f32], mask: &[f32]) -> Result<Vec<f32>, String> {
            crate::platform::upscale::onnx_models::inpaint(image, mask)
        }
    }

    #[test]
    fn the_onnx_painter_carries_a_sky_on() {
        #[cfg(target_os = "macos")]
        if crate::platform::onnx::available() && crate::platform::upscale::model_path("lama.onnx").is_some() {
            paints_a_sky(&mut Onnx);
        }
        #[cfg(not(target_os = "macos"))]
        if crate::platform::upscale::model_path("lama.onnx").is_some() {
            paints_a_sky(&mut Bundled);
        }
    }
}

