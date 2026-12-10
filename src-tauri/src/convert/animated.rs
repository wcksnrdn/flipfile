// Animations stay animations: an animated GIF, WebP or PNG (APNG) converted to GIF,
// WEBP or PNG keeps every frame and its timing, where a photo conversion would keep only
// the first frame. An animated GIF turned WebP is typically a fraction of its size.
//
// - GIF:  every frame, then stored as only what changed (compress/animation.rs, Light)
// - WEBP: libwebp's animation encoder, lossy at the quality setting (lossless at 100)
// - PNG:  APNG, which browsers play and other viewers show as its first frame

use std::fs;
use std::io::{BufReader, Cursor};
use std::path::Path;

use image::codecs::gif::{GifDecoder, GifEncoder, Repeat};
use image::codecs::png::PngDecoder;
use image::codecs::webp::WebPDecoder;
use image::{AnimationDecoder, DynamicImage, Frame, RgbaImage};

use super::encode::{resize, GIF_SPEED};
use super::input::{file_name, header};
use super::output::{save_err, unique_output_path};
use super::Converted;
use crate::state::settings::Options;

/// Decoded frames may take this many pixels at most (1.6 GB as RGBA)
const MAX_PIXELS: u64 = 400_000_000;

/// One frame of the whole canvas, and how long it shows
pub(crate) struct Still {
    pub(crate) pixels: RgbaImage,
    pub(crate) millis: u32,
}

/// Whether converting `input` to `ext` should keep its animation
pub(super) fn keeps_animation(input: &Path, ext: &str) -> bool {
    matches!(ext, "gif" | "webp" | "png") && is_animated(input)
}

/// An animated GIF, WebP or PNG (more than one frame)
pub(crate) fn is_animated(path: &Path) -> bool {
    let head = header(path);
    if head.starts_with(b"GIF8") {
        return frame_count_gif(path) > 1;
    }
    if head.starts_with(b"\x89PNG") {
        return fs::File::open(path)
            .ok()
            .and_then(|f| PngDecoder::new(BufReader::new(f)).ok())
            .and_then(|d| d.is_apng().ok())
            .unwrap_or(false);
    }
    if head.starts_with(b"RIFF") && &head[8..12] == b"WEBP" {
        return fs::File::open(path)
            .ok()
            .and_then(|f| WebPDecoder::new(BufReader::new(f)).ok())
            .is_some_and(|d| d.has_animation());
    }
    false
}

fn frame_count_gif(path: &Path) -> u64 {
    let Ok(file) = fs::File::open(path) else { return 0 };
    let mut options = gif::DecodeOptions::new();
    options.skip_frame_decoding(true);
    let Ok(mut decoder) = options.read_info(BufReader::new(file)) else { return 0 };
    let mut frames = 0;
    while let Ok(Some(_)) = decoder.read_next_frame() {
        frames += 1;
        if frames > 1 {
            break;
        }
    }
    frames
}

/// Every frame of an animated GIF, WebP or PNG, composed onto the full canvas
pub(crate) fn frames(path: &Path) -> Result<Vec<Still>, String> {
    let name = file_name(path);
    let damaged = |e: image::ImageError| format!("\"{name}\": its animation could not be read ({e})");
    let file = BufReader::new(fs::File::open(path).map_err(|e| format!("\"{name}\" could not be read: {e}"))?);
    let head = header(path);
    let decoded: Box<dyn Iterator<Item = image::ImageResult<Frame>>> = if head.starts_with(b"GIF8") {
        Box::new(GifDecoder::new(file).map_err(damaged)?.into_frames())
    } else if head.starts_with(b"\x89PNG") {
        Box::new(PngDecoder::new(file).map_err(damaged)?.apng().map_err(damaged)?.into_frames())
    } else {
        Box::new(WebPDecoder::new(file).map_err(damaged)?.into_frames())
    };
    let mut stills = Vec::new();
    let mut pixels = 0u64;
    for frame in decoded {
        let frame = frame.map_err(damaged)?;
        let (numerator, denominator) = frame.delay().numer_denom_ms();
        let millis = numerator.checked_div(denominator).unwrap_or(100);
        let buffer = frame.into_buffer();
        pixels += u64::from(buffer.width()) * u64::from(buffer.height());
        if pixels > MAX_PIXELS {
            return Err(format!("\"{name}\": this animation is too long to convert"));
        }
        stills.push(Still { pixels: buffer, millis });
    }
    if stills.is_empty() {
        return Err(format!("\"{name}\" has no frames"));
    }
    Ok(stills)
}

/// Converts the animation `input` to `ext` (gif, webp or png)
pub(super) fn convert(input: &Path, ext: &str, out_dir: Option<&Path>, options: &Options, suffix: &str) -> Result<Converted, String> {
    let name = file_name(input);
    let mut stills = frames(input)?;
    // A size preset shrinks every frame alike
    for still in &mut stills {
        let resized = resize(DynamicImage::ImageRgba8(std::mem::take(&mut still.pixels)), options.resize);
        still.pixels = resized.to_rgba8();
    }
    let data = match ext {
        "gif" => to_gif(&stills),
        "webp" => to_webp(&stills, options.quality),
        _ => to_apng(&stills),
    }
    .map_err(|e| format!("\"{name}\": {e}"))?;
    let output = unique_output_path(input, out_dir, suffix, ext);
    fs::write(&output, data).map_err(save_err)?;
    let mut converted = Converted::file(input, &output);
    converted.note = Some(format!("{} frames", stills.len()));
    Ok(converted)
}

pub(crate) fn to_gif(stills: &[Still]) -> Result<Vec<u8>, String> {
    let mut data = Vec::new();
    {
        let mut encoder = GifEncoder::new_with_speed(&mut data, GIF_SPEED);
        encoder.set_repeat(Repeat::Infinite).map_err(save_err)?;
        let frames = stills.iter().map(|s| Frame::from_parts(s.pixels.clone(), 0, 0, image::Delay::from_numer_denom_ms(s.millis, 1)));
        encoder.encode_frames(frames).map_err(save_err)?;
    }
    // Stored as only what changes from frame to frame, every pixel as it was
    Ok(match super::compress::optimize_gif(&data) {
        Ok(smaller) if smaller.len() < data.len() => smaller,
        _ => data,
    })
}

pub(crate) fn to_webp(stills: &[Still], quality: u8) -> Result<Vec<u8>, String> {
    use libwebp_sys::*;
    let (w, h) = stills[0].pixels.dimensions();
    if stills.iter().any(|s| s.pixels.dimensions() != (w, h)) {
        return Err("its frames differ in size".into());
    }
    if w > 16383 || h > 16383 {
        return Err(format!("WEBP cannot be larger than 16383 px per side (this animation is {w} × {h})"));
    }
    let mut config = WebPConfig::new().map_err(|_| save_err("WEBP settings"))?;
    if quality >= 100 {
        config.lossless = 1;
        config.quality = 75.0;
    } else {
        config.quality = f32::from(quality.clamp(1, 100));
    }
    config.method = 4;

    // SAFETY: libwebp's animation encoder, used as its documentation says: options set up
    // by its own init, every picture imported, added and freed, the encoder deleted on
    // every path, the assembled bytes copied and released with WebPDataClear
    unsafe {
        let abi = WebPGetMuxABIVersion();
        let mut options = std::mem::MaybeUninit::<WebPAnimEncoderOptions>::uninit();
        if WebPAnimEncoderOptionsInitInternal(options.as_mut_ptr(), abi) == 0 {
            return Err(save_err("WEBP animation settings"));
        }
        let mut options = options.assume_init();
        options.anim_params.loop_count = 0; // forever, as GIFs do
        let encoder = WebPAnimEncoderNewInternal(w as i32, h as i32, &options, abi);
        if encoder.is_null() {
            return Err(save_err("WEBP animation encoder"));
        }
        let fail = |encoder: *mut WebPAnimEncoder| {
            let message = WebPAnimEncoderGetError(encoder);
            let text = if message.is_null() { "unknown error".into() } else { std::ffi::CStr::from_ptr(message).to_string_lossy().into_owned() };
            WebPAnimEncoderDelete(encoder);
            Err(save_err(text))
        };
        let mut timestamp = 0i32;
        for still in stills {
            let Ok(mut picture) = WebPPicture::new() else {
                WebPAnimEncoderDelete(encoder);
                return Err(save_err("WEBP picture"));
            };
            picture.use_argb = 1;
            picture.width = w as i32;
            picture.height = h as i32;
            let imported = WebPPictureImportRGBA(&mut picture, still.pixels.as_raw().as_ptr(), w as i32 * 4) != 0;
            let added = imported && WebPAnimEncoderAdd(encoder, &mut picture, timestamp, &config) != 0;
            WebPPictureFree(&mut picture);
            if !added {
                return fail(encoder);
            }
            timestamp = timestamp.saturating_add(still.millis.max(10) as i32);
        }
        // The end of the last frame, so it shows for as long as it should
        WebPAnimEncoderAdd(encoder, std::ptr::null_mut(), timestamp, std::ptr::null());
        let mut data = WebPData::default();
        if WebPAnimEncoderAssemble(encoder, &mut data) == 0 {
            return fail(encoder);
        }
        let bytes = std::slice::from_raw_parts(data.bytes, data.size).to_vec();
        WebPDataClear(&mut data);
        WebPAnimEncoderDelete(encoder);
        Ok(bytes)
    }
}

pub(crate) fn to_apng(stills: &[Still]) -> Result<Vec<u8>, String> {
    let (w, h) = stills[0].pixels.dimensions();
    let mut data = Vec::new();
    {
        let mut encoder = png::Encoder::new(Cursor::new(&mut data), w, h);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        encoder.set_compression(png::Compression::High);
        encoder.set_animated(stills.len() as u32, 0).map_err(save_err)?;
        let mut writer = encoder.write_header().map_err(save_err)?;
        for still in stills {
            if still.pixels.dimensions() != (w, h) {
                return Err("its frames differ in size".into());
            }
            // Milliseconds over 65 s are shown in hundredths
            let delay = still.millis.min(65_535);
            writer.set_frame_delay(delay as u16, 1000).map_err(save_err)?;
            writer.write_image_data(still.pixels.as_raw()).map_err(save_err)?;
        }
        writer.finish().map_err(save_err)?;
    }
    Ok(data)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bouncing(frames: u32) -> Vec<Still> {
        (0..frames)
            .map(|i| Still {
                pixels: RgbaImage::from_fn(40, 30, |x, y| {
                    if x.abs_diff(i * 8) < 5 && y < 20 { image::Rgba([220, 40, 40, 255]) } else { image::Rgba([250, 250, 240, 255]) }
                }),
                millis: 80 + i * 10,
            })
            .collect()
    }

    fn check(path: &Path, expected: &[Still], exact: bool) {
        assert!(is_animated(path), "{path:?}");
        let back = frames(path).unwrap();
        assert_eq!(back.len(), expected.len(), "{path:?}");
        for (a, b) in back.iter().zip(expected) {
            assert_eq!(a.millis, b.millis, "{path:?}");
            if exact {
                assert_eq!(a.pixels, b.pixels, "{path:?}");
            }
        }
    }

    #[test]
    fn every_animated_format_keeps_its_frames() {
        let dir = std::env::temp_dir().join(format!("flipfile-anim-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let stills = bouncing(5);
        let gif = dir.join("ball.gif");
        fs::write(&gif, to_gif(&stills).unwrap()).unwrap();
        check(&gif, &stills, true);

        let options = Options::default();
        for ext in ["webp", "png"] {
            let out = convert(&gif, ext, None, &options, "converted").unwrap();
            assert_eq!(out.note.as_deref(), Some("5 frames"));
            // WebP is lossy at the default quality; APNG is exact
            check(Path::new(&out.path), &stills, ext == "png");
            // ...and back to GIF
            let back = convert(Path::new(&out.path), "gif", None, &options, "converted").unwrap();
            check(Path::new(&back.path), &stills, ext == "png");
        }
        // A still image isn't an animation
        let still = dir.join("still.png");
        RgbaImage::new(4, 4).save(&still).unwrap();
        assert!(!is_animated(&still));
    }
}
