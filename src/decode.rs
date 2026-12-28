//! Background image decode. The UI thread never opens pixel data.

use anyhow::{bail, Context, Result};
use gpui::{ImageFrame, RenderImage};
use image::{AnimationDecoder, DynamicImage, GenericImageView, ImageDecoder, ImageReader, RgbaImage};
use std::fs::File;
use std::io::{Cursor, Read};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Arc;
use std::time::Duration;

#[derive(Clone)]
pub struct Frame {
    pub width: u32,
    pub height: u32,
    pub rgba: Arc<RgbaImage>,
    pub render: Arc<RenderImage>,
}

pub fn is_image(path: &Path) -> bool {
    if matches!(
        ext(path).as_str(),
        "png" | "jpg" | "jpeg" | "jpe" | "gif" | "webp" | "bmp" | "tif" | "tiff" | "ico"
            | "heic" | "heif" | "avif" | "jxl" | "jfif" | "svg"
    ) {
        return true;
    }
    path.extension().is_none() && sniff_image(path)
}

fn sniff_image(path: &Path) -> bool {
    let mut buf = [0u8; 16];
    let Ok(mut file) = File::open(path) else {
        return false;
    };
    let Ok(n) = file.read(&mut buf) else {
        return false;
    };
    let b = &buf[..n];
    b.starts_with(&[0x89, b'P', b'N', b'G'])
        || b.starts_with(&[0xFF, 0xD8, 0xFF])
        || b.starts_with(b"GIF8")
        || b.starts_with(b"BM")
        || b.starts_with(b"II*\0")
        || b.starts_with(b"MM\0*")
        || (b.starts_with(b"RIFF") && b.get(8..12) == Some(b"WEBP"))
        || b.starts_with(&[0x00, 0x00, 0x01, 0x00])
        || (b.len() >= 12 && &b[4..8] == b"ftyp")
}

pub fn is_video(path: &Path) -> bool {
    matches!(
        ext(path).as_str(),
        "mp4" | "mkv" | "webm" | "mov" | "avi" | "m4v" | "wmv"
    )
}

pub fn ext(path: &Path) -> String {
    path.extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase()
}

pub fn decode_path(path: &Path) -> Result<Frame> {
    if matches!(ext(path).as_str(), "gif" | "webp") {
        if let Ok(frame) = decode_animation(path) {
            return Ok(frame);
        }
    }
    let img = load_dynamic(path)?;
    frame_from_dynamic(img)
}

fn decode_animation(path: &Path) -> Result<Frame> {
    let bytes = std::fs::read(path)?;
    let frames = match ext(path).as_str() {
        "gif" => image::codecs::gif::GifDecoder::new(Cursor::new(bytes.as_slice()))?
            .into_frames()
            .collect_frames()?,
        "webp" => image::codecs::webp::WebPDecoder::new(Cursor::new(bytes.as_slice()))?
            .into_frames()
            .collect_frames()?,
        _ => bail!("not an animation"),
    };
    if frames.len() <= 1 {
        bail!("still image");
    }
    let mut render_frames = Vec::new();
    let mut first = None;
    let mut used = 0u64;
    for frame in frames.into_iter().take(240) {
        let delay = Duration::from(frame.delay());
        let delay = if delay.is_zero() {
            Duration::from_millis(100)
        } else {
            delay.max(Duration::from_millis(20))
        };
        let rgba = frame.into_buffer();
        let (width, height) = rgba.dimensions();
        used = used.saturating_add(width as u64 * height as u64 * 4);
        if used > 96_000_000 && !render_frames.is_empty() {
            break;
        }
        if first.is_none() {
            first = Some(rgba.clone());
        }
        render_frames.push(bgra_frame(rgba, delay)?);
    }
    let rgba = first.context("animation had no frames")?;
    let (width, height) = rgba.dimensions();
    Ok(Frame {
        width,
        height,
        rgba: Arc::new(rgba),
        render: Arc::new(RenderImage::from_frames(render_frames)),
    })
}

fn bgra_frame(rgba: RgbaImage, delay: Duration) -> Result<ImageFrame> {
    let (width, height) = rgba.dimensions();
    let mut bgra = rgba.into_raw();
    for px in bgra.chunks_exact_mut(4) {
        px.swap(0, 2);
    }
    ImageFrame::from_bgra(width, height, bgra, delay)
}

pub fn load_dynamic(path: &Path) -> Result<DynamicImage> {
    let kind = ext(path);
    if matches!(kind.as_str(), "heic" | "heif" | "avif" | "jxl") {
        return decode_with_ffmpeg(path).or_else(|_| decode_with_heif(path));
    }
    if kind == "svg" || kind == "svgz" {
        return decode_svg(path);
    }
    match decode_with_image(path) {
        Ok(img) => Ok(img),
        Err(_) => decode_with_ffmpeg(path),
    }
}

fn decode_with_image(path: &Path) -> Result<DynamicImage> {
    let reader = ImageReader::open(path)?.with_guessed_format()?;
    let mut decoder = reader.into_decoder()?;
    let orientation = decoder.orientation().ok();
    let mut img = DynamicImage::from_decoder(decoder)?;
    if let Some(o) = orientation {
        img.apply_orientation(o);
    }
    Ok(img)
}

fn decode_svg(path: &Path) -> Result<DynamicImage> {
    let data = std::fs::read(path)?;
    let mut opt = resvg::usvg::Options::default();
    opt.resources_dir = path.parent().map(|dir| dir.to_path_buf());
    let font_resolver = resvg::usvg::FontdbResolver::system();
    let resolvers = resvg::usvg::Resolvers {
        font: &font_resolver,
        ..resvg::usvg::Resolvers::default()
    };
    let tree = resvg::usvg::Tree::from_data(&data, &opt, &resolvers)
        .map_err(|err| anyhow::anyhow!("svg: {err}"))?;
    let size = tree.size();
    let max_edge = 8192.0;
    let scale = (max_edge / size.width().max(size.height())).min(1.0);
    let width = ((size.width() * scale).round() as u32).max(1);
    let height = ((size.height() * scale).round() as u32).max(1);
    let mut pixmap = resvg::tiny_skia::Pixmap::new(width, height)
        .ok_or_else(|| anyhow::anyhow!("svg is too large to rasterize"))?;
    resvg::render(
        &tree,
        resvg::tiny_skia::Transform::from_scale(scale, scale),
        &mut pixmap.as_mut(),
    );
    let rgba = RgbaImage::from_raw(width, height, pixmap.take_demultiplied())
        .ok_or_else(|| anyhow::anyhow!("svg raster is incomplete"))?;
    Ok(DynamicImage::ImageRgba8(rgba))
}

/// Prefer a decoder shipped beside Vela, then the AppImage `usr/bin`, then PATH.
pub fn tool_path(name: &str) -> PathBuf {
    tool_path_from(
        name,
        std::env::var_os("APPDIR").map(PathBuf::from).as_deref(),
        std::env::current_exe().ok().as_deref(),
    )
}

fn tool_path_from(name: &str, appdir: Option<&Path>, exe: Option<&Path>) -> PathBuf {
    if let Some(exe) = exe {
        if let Some(dir) = exe.parent() {
            let candidate = dir.join(name);
            if candidate.is_file() {
                return candidate;
            }
        }
    }
    if let Some(dir) = appdir {
        let candidate = dir.join("usr/bin").join(name);
        if candidate.is_file() {
            return candidate;
        }
    }
    PathBuf::from(name)
}

fn decode_with_heif(path: &Path) -> Result<DynamicImage> {
    let out = std::env::temp_dir().join(format!(
        "vela-{}-{}.png",
        std::process::id(),
        format!("{:x}", md5::compute(path.to_string_lossy().as_bytes()))
    ));
    let status = Command::new(tool_path("heif-convert"))
        .arg(path)
        .arg(&out)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
    let img = if status.map(|s| s.success()).unwrap_or(false) {
        decode_with_image(&out)
    } else {
        bail!("heif-convert failed")
    };
    let _ = std::fs::remove_file(&out);
    img
}

pub fn decode_with_ffmpeg(path: &Path) -> Result<DynamicImage> {
    let output = Command::new(tool_path("ffmpeg"))
        .args(["-v", "error", "-i"])
        .arg(path)
        .args(["-frames:v", "1", "-f", "image2pipe", "-vcodec", "png", "-"])
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .output()
        .context("ffmpeg")?;
    if !output.status.success() || output.stdout.is_empty() {
        bail!("ffmpeg could not decode {}", path.display());
    }
    Ok(image::load_from_memory(&output.stdout)?)
}

pub fn frame_from_dynamic(img: DynamicImage) -> Result<Frame> {
    let rgba = img.to_rgba8();
    frame_from_rgba(rgba)
}

pub fn frame_from_rgba(rgba: RgbaImage) -> Result<Frame> {
    let (width, height) = rgba.dimensions();
    let frame = bgra_frame(rgba.clone(), Duration::from_millis(0))?;
    Ok(Frame {
        width,
        height,
        rgba: Arc::new(rgba),
        render: Arc::new(RenderImage::from_frames([frame])),
    })
}

pub fn thumbnail_image(path: &Path, max: u32) -> Result<RgbaImage> {
    let img = load_dynamic(path)?;
    let (w, h) = img.dimensions();
    let scale = (max as f32 / w.max(h) as f32).min(1.0);
    let nw = ((w as f32 * scale).round() as u32).max(1);
    let nh = ((h as f32 * scale).round() as u32).max(1);
    Ok(img.thumbnail(nw, nh).to_rgba8())
}

pub fn video_frame(path: &Path, seconds: f32) -> Result<Frame> {
    let output = Command::new(tool_path("ffmpeg"))
        .args(["-v", "error", "-ss", &format!("{seconds:.2}"), "-i"])
        .arg(path)
        .args(["-frames:v", "1", "-f", "image2pipe", "-vcodec", "png", "-"])
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .output()?;
    if output.stdout.is_empty() {
        bail!("no video frame");
    }
    frame_from_dynamic(image::load_from_memory(&output.stdout)?)
}

pub fn probe_duration(path: &Path) -> f32 {
    let output = Command::new(tool_path("ffprobe"))
        .args(["-v", "error", "-show_entries", "format=duration", "-of", "csv=p=0"])
        .arg(path)
        .output();
    output
        .ok()
        .and_then(|o| String::from_utf8(o.stdout).ok())
        .and_then(|s| s.trim().parse().ok())
        .unwrap_or(0.0)
}

#[allow(dead_code)]
pub fn png_bytes(img: &RgbaImage) -> Result<Vec<u8>> {
    let mut buf = Cursor::new(Vec::new());
    DynamicImage::ImageRgba8(img.clone()).write_to(&mut buf, image::ImageFormat::Png)?;
    Ok(buf.into_inner())
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{Rgb, RgbImage};
    use std::fs;

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("vela-decode-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn loads_a_png() {
        let dir = scratch("png");
        let path = dir.join("shot.png");
        DynamicImage::ImageRgb8(RgbImage::from_pixel(4, 3, Rgb([9, 8, 7])))
            .save(&path)
            .unwrap();
        let img = load_dynamic(&path).unwrap();
        assert_eq!(img.dimensions(), (4, 3));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn rasterizes_svg_without_ffmpeg() {
        let dir = scratch("svg");
        let path = dir.join("mark.svg");
        fs::write(
            &path,
            r##"<svg xmlns="http://www.w3.org/2000/svg" width="6" height="4"><rect width="6" height="4" fill="#336699"/></svg>"##,
        )
        .unwrap();
        let img = load_dynamic(&path).unwrap().to_rgba8();
        assert_eq!(img.dimensions(), (6, 4));
        assert_eq!(img.get_pixel(0, 0).0, [0x33, 0x66, 0x99, 255]);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn bundled_tool_beats_path() {
        let dir = scratch("tool");
        let exe = dir.join("vela");
        let ffmpeg = dir.join("ffmpeg");
        fs::write(&exe, b"vela").unwrap();
        fs::write(&ffmpeg, b"ffmpeg").unwrap();
        assert_eq!(
            tool_path_from("ffmpeg", None, Some(&exe)),
            ffmpeg
        );
        assert_eq!(
            tool_path_from("ffmpeg", None, Some(Path::new("/no/such/vela"))),
            PathBuf::from("ffmpeg")
        );
        let _ = fs::remove_dir_all(&dir);
    }
}
