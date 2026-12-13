//! Restricted image decoding for previews (#44, #76).
//!
//! Clipboard images are untrusted. They are never decoded in the app
//! process and never handed to the webview as-is. Instead a short-lived
//! helper process (the same executable, started with a special argument):
//!
//! 1. reads at most [`MAX_INPUT`] bytes from stdin,
//! 2. locks itself down before touching the bytes (macOS: OS sandbox with
//!    no network, no file access, no process launch; see `sandbox.rs`),
//! 3. checks the declared size against [`MAX_PIXELS`] *before* allocating,
//! 4. decodes with a hard memory limit, downsizes to at most [`THUMB_MAX`]
//!    pixels on the long side and writes a fresh PNG to stdout.
//!
//! The app kills the helper after [`TIMEOUT`] and validates its output. Only
//! that re-encoded thumbnail is ever shown. Where the platform restriction
//! cannot be applied (Windows, until an AppContainer helper exists), previews
//! are reported as unavailable rather than decoded unrestricted.

pub mod sandbox;

use std::io::{Cursor, Read, Write};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

pub const HELPER_ARG: &str = "--atriveo-thumbnail-helper";
pub const MAX_INPUT: usize = 32 * 1024 * 1024;
/// system-design.md: decoded images capped at 40 megapixels.
pub const MAX_PIXELS: u64 = 40_000_000;
pub const MAX_SIDE: u32 = 16_384;
pub const THUMB_MAX: u32 = 320;
const DECODE_MEMORY: usize = 192 * 1024 * 1024;
const MAX_OUTPUT: usize = 2 * 1024 * 1024;
/// Helper output framing: magic, then a big-endian length, then the PNG.
const FRAME_MAGIC: &[u8; 8] = b"ATRVTHB1";
pub const TIMEOUT: Duration = Duration::from_secs(4);

#[derive(Debug, PartialEq, Eq)]
pub enum ThumbnailError {
    TooLarge,
    Unsupported,
    Malformed,
    /// The platform restriction could not be applied, so nothing was decoded.
    RestrictionUnavailable,
    TimedOut,
    HelperFailed,
}

/// Decode a PNG and produce a small RGBA PNG thumbnail. Runs inside the
/// restricted helper; public for unit tests of the limits.
pub fn thumbnail(input: &[u8]) -> Result<Vec<u8>, ThumbnailError> {
    if input.len() > MAX_INPUT {
        return Err(ThumbnailError::TooLarge);
    }
    if !input.starts_with(b"\x89PNG\r\n\x1a\n") {
        return Err(ThumbnailError::Unsupported);
    }
    let mut decoder = png::Decoder::new_with_limits(
        Cursor::new(input),
        png::Limits {
            bytes: DECODE_MEMORY,
        },
    );
    decoder.set_transformations(png::Transformations::normalize_to_color8());
    let mut reader = decoder.read_info().map_err(|_| ThumbnailError::Malformed)?;
    let (width, height) = {
        let info = reader.info();
        (info.width, info.height)
    };
    // Reject decompression bombs from the header alone, before any pixel
    // buffer is allocated.
    if width == 0
        || height == 0
        || width > MAX_SIDE
        || height > MAX_SIDE
        || u64::from(width) * u64::from(height) > MAX_PIXELS
    {
        return Err(ThumbnailError::TooLarge);
    }
    let size = reader
        .output_buffer_size()
        .ok_or(ThumbnailError::TooLarge)?;
    if size > DECODE_MEMORY {
        return Err(ThumbnailError::TooLarge);
    }
    let mut buffer = vec![0u8; size];
    let frame = reader
        .next_frame(&mut buffer)
        .map_err(|_| ThumbnailError::Malformed)?;
    let channels = match frame.color_type {
        png::ColorType::Grayscale => 1,
        png::ColorType::GrayscaleAlpha => 2,
        png::ColorType::Rgb => 3,
        png::ColorType::Rgba => 4,
        png::ColorType::Indexed => return Err(ThumbnailError::Unsupported),
    };
    let stride = frame.line_size;
    let pixel = |x: u32, y: u32| -> [u8; 4] {
        let at = y as usize * stride + x as usize * channels;
        let p = &buffer[at..at + channels];
        match channels {
            1 => [p[0], p[0], p[0], 255],
            2 => [p[0], p[0], p[0], p[1]],
            3 => [p[0], p[1], p[2], 255],
            _ => [p[0], p[1], p[2], p[3]],
        }
    };

    let scale = (f64::from(THUMB_MAX) / f64::from(width.max(height))).min(1.0);
    let out_w = ((f64::from(width) * scale).round() as u32).max(1);
    let out_h = ((f64::from(height) * scale).round() as u32).max(1);
    // Box filter: average the source pixels that map to each output pixel.
    let mut rgba = Vec::with_capacity(out_w as usize * out_h as usize * 4);
    for oy in 0..out_h {
        let y0 = (u64::from(oy) * u64::from(height) / u64::from(out_h)) as u32;
        let y1 = ((u64::from(oy + 1) * u64::from(height) / u64::from(out_h)) as u32).max(y0 + 1);
        for ox in 0..out_w {
            let x0 = (u64::from(ox) * u64::from(width) / u64::from(out_w)) as u32;
            let x1 = ((u64::from(ox + 1) * u64::from(width) / u64::from(out_w)) as u32).max(x0 + 1);
            let mut sum = [0u64; 4];
            let mut n = 0u64;
            // Sample at most 8x8 points per output pixel to bound work.
            let step_y = ((y1 - y0) / 8).max(1);
            let step_x = ((x1 - x0) / 8).max(1);
            let mut y = y0;
            while y < y1 {
                let mut x = x0;
                while x < x1 {
                    let p = pixel(x, y);
                    for c in 0..4 {
                        sum[c] += u64::from(p[c]);
                    }
                    n += 1;
                    x += step_x;
                }
                y += step_y;
            }
            for c in sum {
                rgba.push((c / n) as u8);
            }
        }
    }
    let mut output = Vec::new();
    {
        let mut encoder = png::Encoder::new(&mut output, out_w, out_h);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder
            .write_header()
            .map_err(|_| ThumbnailError::Malformed)?;
        writer
            .write_image_data(&rgba)
            .map_err(|_| ThumbnailError::Malformed)?;
    }
    Ok(output)
}

/// Entry point when the executable is started as the helper. Never returns.
pub fn helper_main() -> ! {
    let mut input = Vec::new();
    let read = std::io::stdin()
        .take(MAX_INPUT as u64 + 1)
        .read_to_end(&mut input);
    // Lock down before parsing anything untrusted.
    if read.is_err() || !sandbox::restrict_current_process() {
        std::process::exit(3);
    }
    match thumbnail(&input) {
        Ok(png) => {
            let mut stdout = std::io::stdout();
            let written = stdout
                .write_all(FRAME_MAGIC)
                .and_then(|_| stdout.write_all(&(png.len() as u32).to_be_bytes()))
                .and_then(|_| stdout.write_all(&png))
                .and_then(|_| stdout.flush());
            if written.is_err() {
                std::process::exit(4);
            }
            std::process::exit(0);
        }
        Err(ThumbnailError::TooLarge) => std::process::exit(10),
        Err(ThumbnailError::Unsupported) => std::process::exit(11),
        Err(_) => std::process::exit(12),
    }
}

/// Whether restricted previews are available on this platform.
pub fn previews_supported() -> bool {
    sandbox::SUPPORTED
}

/// Ask a fresh restricted helper for a thumbnail of `image`.
pub fn request_thumbnail(image: &[u8]) -> Result<Vec<u8>, ThumbnailError> {
    let exe = std::env::current_exe().map_err(|_| ThumbnailError::HelperFailed)?;
    // No inherited environment for the helper.
    request_thumbnail_with(Command::new(exe).arg(HELPER_ARG).env_clear(), image)
}

/// Run `command` as the helper (tests pass a different command line).
pub fn request_thumbnail_with(
    command: &mut Command,
    image: &[u8],
) -> Result<Vec<u8>, ThumbnailError> {
    if !previews_supported() {
        return Err(ThumbnailError::RestrictionUnavailable);
    }
    if image.len() > MAX_INPUT {
        return Err(ThumbnailError::TooLarge);
    }
    let mut child = command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|_| ThumbnailError::HelperFailed)?;
    let mut stdin = child.stdin.take().ok_or(ThumbnailError::HelperFailed)?;
    let input = image.to_vec();
    let writer = std::thread::spawn(move || {
        let _ = stdin.write_all(&input);
    });
    let mut stdout = child.stdout.take().ok_or(ThumbnailError::HelperFailed)?;
    let reader = std::thread::spawn(move || {
        let mut out = Vec::new();
        let _ = (&mut stdout)
            .take(MAX_OUTPUT as u64 + 1)
            .read_to_end(&mut out);
        out
    });
    let started = Instant::now();
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) if started.elapsed() > TIMEOUT => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(ThumbnailError::TimedOut);
            }
            Ok(None) => std::thread::sleep(Duration::from_millis(10)),
            Err(_) => return Err(ThumbnailError::HelperFailed),
        }
    };
    let _ = writer.join();
    let output = reader.join().map_err(|_| ThumbnailError::HelperFailed)?;
    match status.code() {
        Some(0) => {}
        Some(10) => return Err(ThumbnailError::TooLarge),
        Some(11) => return Err(ThumbnailError::Unsupported),
        Some(3) => return Err(ThumbnailError::RestrictionUnavailable),
        _ => return Err(ThumbnailError::HelperFailed),
    }
    // Trust nothing from the helper: exactly one frame and nothing else.
    let png = unframe(&output)?;
    canonical_thumbnail(png)
}

/// Split the helper's reply: magic, big-endian length, PNG, and no other
/// bytes before or after.
fn unframe(output: &[u8]) -> Result<&[u8], ThumbnailError> {
    let rest = output
        .strip_prefix(FRAME_MAGIC.as_slice())
        .ok_or(ThumbnailError::HelperFailed)?;
    let (length, png) = rest
        .split_first_chunk::<4>()
        .ok_or(ThumbnailError::HelperFailed)?;
    let length = u32::from_be_bytes(*length) as usize;
    if length != png.len() || length > MAX_OUTPUT {
        return Err(ThumbnailError::HelperFailed);
    }
    Ok(png)
}

/// Decode the helper's small PNG completely and encode it again, so the
/// webview only ever receives bytes this process wrote from checked pixels.
/// The helper could be compromised; its PNG is never passed through as-is.
fn canonical_thumbnail(png_bytes: &[u8]) -> Result<Vec<u8>, ThumbnailError> {
    let pixels = THUMB_MAX as usize * THUMB_MAX as usize * 4;
    if !png_bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        return Err(ThumbnailError::HelperFailed);
    }
    let decoder = png::Decoder::new_with_limits(
        Cursor::new(png_bytes),
        png::Limits { bytes: pixels * 2 },
    );
    let mut reader = decoder
        .read_info()
        .map_err(|_| ThumbnailError::HelperFailed)?;
    let (width, height) = (reader.info().width, reader.info().height);
    if width == 0 || height == 0 || width > THUMB_MAX || height > THUMB_MAX {
        return Err(ThumbnailError::HelperFailed);
    }
    let size = reader
        .output_buffer_size()
        .filter(|size| *size <= pixels)
        .ok_or(ThumbnailError::HelperFailed)?;
    let mut buffer = vec![0u8; size];
    let frame = reader
        .next_frame(&mut buffer)
        .map_err(|_| ThumbnailError::HelperFailed)?;
    if frame.color_type != png::ColorType::Rgba
        || frame.bit_depth != png::BitDepth::Eight
        || frame.line_size != width as usize * 4
    {
        return Err(ThumbnailError::HelperFailed);
    }
    reader.finish().map_err(|_| ThumbnailError::HelperFailed)?;
    let mut clean = Vec::new();
    {
        let mut encoder = png::Encoder::new(&mut clean, width, height);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder
            .write_header()
            .map_err(|_| ThumbnailError::HelperFailed)?;
        writer
            .write_image_data(&buffer[..width as usize * height as usize * 4])
            .map_err(|_| ThumbnailError::HelperFailed)?;
    }
    Ok(clean)
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    pub fn synthetic_png(width: u32, height: u32) -> Vec<u8> {
        let mut out = Vec::new();
        {
            let mut encoder = png::Encoder::new(&mut out, width, height);
            encoder.set_color(png::ColorType::Rgb);
            encoder.set_depth(png::BitDepth::Eight);
            let mut writer = encoder.write_header().unwrap();
            let data: Vec<u8> = (0..width * height * 3).map(|n| (n % 251) as u8).collect();
            writer.write_image_data(&data).unwrap();
        }
        out
    }

    /// A PNG whose header claims huge dimensions (a decompression bomb).
    fn bomb_png(width: u32, height: u32) -> Vec<u8> {
        let mut png = synthetic_png(1, 1);
        // IHDR width/height live at bytes 16..24; patch them and fix the CRC.
        png[16..20].copy_from_slice(&width.to_be_bytes());
        png[20..24].copy_from_slice(&height.to_be_bytes());
        let crc = crc32(&png[12..29]);
        png[29..33].copy_from_slice(&crc.to_be_bytes());
        png
    }

    fn crc32(bytes: &[u8]) -> u32 {
        let mut crc = 0xFFFF_FFFFu32;
        for byte in bytes {
            crc ^= u32::from(*byte);
            for _ in 0..8 {
                crc = if crc & 1 != 0 {
                    (crc >> 1) ^ 0xEDB8_8320
                } else {
                    crc >> 1
                };
            }
        }
        !crc
    }

    fn dims(png: &[u8]) -> (u32, u32) {
        let reader = png::Decoder::new(Cursor::new(png)).read_info().unwrap();
        (reader.info().width, reader.info().height)
    }

    #[test]
    fn makes_bounded_thumbnails_and_keeps_aspect_ratio() {
        assert_eq!(
            dims(&thumbnail(&synthetic_png(1200, 600)).unwrap()),
            (320, 160)
        );
        assert_eq!(
            dims(&thumbnail(&synthetic_png(40, 30)).unwrap()),
            (40, 30),
            "never upscaled"
        );
        assert_eq!(dims(&thumbnail(&synthetic_png(1, 2000)).unwrap()), (1, 320));
    }

    #[test]
    fn rejects_bombs_before_allocating_and_other_hostile_input() {
        assert_eq!(
            thumbnail(&bomb_png(100_000, 100_000)),
            Err(ThumbnailError::TooLarge)
        );
        assert_eq!(
            thumbnail(&bomb_png(8_000, 8_000)),
            Err(ThumbnailError::TooLarge),
            "64 MP > 40 MP"
        );
        assert_eq!(
            thumbnail(b"GIF89a not a png"),
            Err(ThumbnailError::Unsupported)
        );
        let mut truncated = synthetic_png(64, 64);
        truncated.truncate(truncated.len() / 2);
        assert!(thumbnail(&truncated).is_err());
        let mut corrupt = synthetic_png(64, 64);
        let len = corrupt.len();
        corrupt[len / 2] ^= 0xFF;
        assert!(thumbnail(&corrupt).is_err());
        assert_eq!(
            thumbnail(&vec![0u8; MAX_INPUT + 1]),
            Err(ThumbnailError::TooLarge)
        );
    }

    fn framed(png: &[u8]) -> Vec<u8> {
        let mut out = FRAME_MAGIC.to_vec();
        out.extend_from_slice(&(png.len() as u32).to_be_bytes());
        out.extend_from_slice(png);
        out
    }

    /// A small RGBA PNG carrying a text chunk, as a compromised helper might.
    fn rgba_png_with_text(width: u32, height: u32, text: &str) -> Vec<u8> {
        let mut out = Vec::new();
        {
            let mut encoder = png::Encoder::new(&mut out, width, height);
            encoder.set_color(png::ColorType::Rgba);
            encoder.set_depth(png::BitDepth::Eight);
            encoder
                .add_text_chunk("Comment".into(), text.into())
                .unwrap();
            let mut writer = encoder.write_header().unwrap();
            writer
                .write_image_data(&vec![7u8; (width * height * 4) as usize])
                .unwrap();
        }
        out
    }

    #[test]
    fn helper_replies_must_be_exactly_one_frame() {
        let png = thumbnail(&synthetic_png(64, 64)).unwrap();
        assert_eq!(unframe(&framed(&png)), Ok(png.as_slice()));
        let mut prefixed = b"noise".to_vec();
        prefixed.extend_from_slice(&framed(&png));
        assert!(unframe(&prefixed).is_err(), "bytes before the frame");
        let mut trailing = framed(&png);
        trailing.extend_from_slice(b"extra");
        assert!(unframe(&trailing).is_err(), "bytes after the frame");
        let short = framed(&png);
        assert!(unframe(&short[..short.len() - 1]).is_err(), "truncated");
        assert!(unframe(&FRAME_MAGIC[..]).is_err(), "no length");
        assert!(unframe(b"").is_err(), "empty");
    }

    #[test]
    fn helper_pngs_are_fully_checked_and_re_encoded() {
        let png = thumbnail(&synthetic_png(300, 100)).unwrap();
        assert_eq!(dims(&canonical_thumbnail(&png).unwrap()), (300, 100));
        // Metadata a compromised helper adds never reaches the webview.
        let marker = "ATRIVEO-SYNTHETIC-<script>";
        let tagged = rgba_png_with_text(16, 16, marker);
        assert!(tagged.windows(marker.len()).any(|w| w == marker.as_bytes()));
        let clean = canonical_thumbnail(&tagged).unwrap();
        assert!(!clean.windows(marker.len()).any(|w| w == marker.as_bytes()));
        // Too big for a thumbnail, wrong pixel format, damaged or not a PNG.
        let wide = rgba_png_with_text(THUMB_MAX + 1, 1, "x");
        assert!(canonical_thumbnail(&wide).is_err());
        assert!(canonical_thumbnail(&synthetic_png(16, 16)).is_err(), "RGB");
        let mut damaged = png.clone();
        let len = damaged.len();
        damaged[len / 2] ^= 0xFF;
        assert!(canonical_thumbnail(&damaged).is_err());
        let mut truncated = png.clone();
        truncated.truncate(png.len() - 12);
        assert!(canonical_thumbnail(&truncated).is_err(), "missing IEND");
        assert!(canonical_thumbnail(b"<svg onload=alert(1)>").is_err());
    }

    #[test]
    fn svg_html_and_other_formats_are_never_decoded() {
        for input in [
            &b"<svg xmlns='http://www.w3.org/2000/svg'><script>x</script></svg>"[..],
            b"<html><img src=x onerror=alert(1)></html>",
            b"\xff\xd8\xff\xe0 JPEG",
            b"BM bitmap",
            b"",
        ] {
            assert_eq!(thumbnail(input), Err(ThumbnailError::Unsupported));
        }
    }

    /// A stand-in helper that ignores its input and replies with `reply`.
    #[cfg(target_os = "macos")]
    fn forged_helper(name: &str, reply: &[u8]) -> (Command, std::path::PathBuf) {
        let file = format!("atriveo-forged-{name}-{}", std::process::id());
        let path = std::env::temp_dir().join(file);
        std::fs::write(&path, reply).unwrap();
        let mut command = Command::new("/bin/cat");
        command.arg(&path);
        (command, path)
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn a_forged_or_stalled_helper_is_rejected() {
        let good = thumbnail(&synthetic_png(64, 32)).unwrap();
        let input = synthetic_png(64, 32);
        let (mut command, path) = forged_helper("good", &framed(&good));
        let thumb = request_thumbnail_with(&mut command, &input).unwrap();
        assert_eq!(dims(&thumb), (64, 32));
        let _ = std::fs::remove_file(path);
        let big = rgba_png_with_text(THUMB_MAX * 2, 4, "x");
        let mut garbage = b"noise".to_vec();
        garbage.extend_from_slice(&framed(&good));
        for (name, reply) in [
            ("empty", Vec::new()),
            ("big", framed(&big)),
            ("prefixed", garbage),
            ("html", framed(b"<html><script>x</script></html>")),
        ] {
            let (mut command, path) = forged_helper(name, &reply);
            assert_eq!(
                request_thumbnail_with(&mut command, &input),
                Err(ThumbnailError::HelperFailed),
                "{name}"
            );
            let _ = std::fs::remove_file(path);
        }
        let mut stalled = Command::new("/bin/sleep");
        stalled.arg("30");
        assert_eq!(
            request_thumbnail_with(&mut stalled, &input),
            Err(ThumbnailError::TimedOut)
        );
    }
}
