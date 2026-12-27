//! File information and EXIF for the sidebar.

use chrono::{DateTime, Local};
use image::{ExtendedColorType, ImageDecoder};
use std::fs;
use std::path::Path;
use std::time::SystemTime;

#[derive(Clone, Debug, Default)]
pub struct Info {
    pub name: String,
    pub path: String,
    pub kind: String,
    pub size: String,
    pub created: String,
    pub modified: String,
    pub dimensions: String,
    pub color: String,
    pub camera: String,
    pub taken: String,
    pub exposure: String,
    pub aperture: String,
    pub iso: String,
    pub focal: String,
    pub flash: String,
    pub rating: u8,
}

pub fn read(path: &Path, width: u32, height: u32) -> Info {
    let meta = fs::metadata(path).ok();
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let (w, h) = if width > 0 && height > 0 {
        (width, height)
    } else {
        image_size(path).unwrap_or((0, 0))
    };
    let photo = exif_photo(path);
    Info {
        name,
        path: path.display().to_string(),
        kind: kind_label(path),
        size: meta.as_ref().map(|m| human_size(m.len())).unwrap_or_default(),
        created: meta
            .as_ref()
            .and_then(|m| m.created().ok())
            .map(format_time)
            .unwrap_or_default(),
        modified: meta
            .as_ref()
            .and_then(|m| m.modified().ok())
            .map(format_time)
            .unwrap_or_default(),
        dimensions: dimensions_label(w, h),
        color: color_label(path),
        camera: photo.camera,
        taken: photo.taken,
        exposure: photo.exposure,
        aperture: photo.aperture,
        iso: photo.iso,
        focal: photo.focal,
        flash: photo.flash,
        rating: read_rating(path),
    }
}

fn format_time(t: SystemTime) -> String {
    DateTime::<Local>::from(t).format("%Y-%m-%d %H:%M").to_string()
}

fn kind_label(path: &Path) -> String {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    match ext.as_str() {
        "jpg" | "jpeg" | "jpe" | "jfif" => "JPEG image".into(),
        "png" => "PNG image".into(),
        "webp" => "WebP image".into(),
        "gif" => "GIF image".into(),
        "bmp" => "BMP image".into(),
        "tif" | "tiff" => "TIFF image".into(),
        "ico" => "Icon".into(),
        "heic" | "heif" => "HEIF image".into(),
        "avif" => "AVIF image".into(),
        "jxl" => "JPEG XL image".into(),
        "svg" => "SVG image".into(),
        "mp4" | "m4v" => "MP4 video".into(),
        "mkv" => "Matroska video".into(),
        "webm" => "WebM video".into(),
        "mov" => "QuickTime video".into(),
        "avi" => "AVI video".into(),
        "wmv" => "WMV video".into(),
        other if !other.is_empty() => other.to_ascii_uppercase(),
        _ => "File".into(),
    }
}

fn dimensions_label(width: u32, height: u32) -> String {
    if width == 0 || height == 0 {
        return String::new();
    }
    let mp = (width as f64) * (height as f64) / 1_000_000.0;
    if mp > 0.1 {
        format!("{width} × {height} ({mp:.1} MP)")
    } else {
        format!("{width} × {height}")
    }
}

fn image_size(path: &Path) -> Option<(u32, u32)> {
    let reader = image::ImageReader::open(path).ok()?.with_guessed_format().ok()?;
    reader.into_dimensions().ok()
}

fn color_label(path: &Path) -> String {
    let Ok(reader) = image::ImageReader::open(path).and_then(|r| r.with_guessed_format()) else {
        return String::new();
    };
    let Ok(decoder) = reader.into_decoder() else {
        return String::new();
    };
    color_name(decoder.original_color_type())
}

fn color_name(color: ExtendedColorType) -> String {
    match color {
        ExtendedColorType::L8 => "8-bit grayscale".into(),
        ExtendedColorType::La8 => "8-bit grayscale + alpha".into(),
        ExtendedColorType::Rgb8 | ExtendedColorType::Bgr8 => "8-bit RGB".into(),
        ExtendedColorType::Rgba8 | ExtendedColorType::Bgra8 => "8-bit RGBA".into(),
        ExtendedColorType::L16 => "16-bit grayscale".into(),
        ExtendedColorType::La16 => "16-bit grayscale + alpha".into(),
        ExtendedColorType::Rgb16 => "16-bit RGB".into(),
        ExtendedColorType::Rgba16 => "16-bit RGBA".into(),
        ExtendedColorType::Rgb32F => "32-bit float RGB".into(),
        ExtendedColorType::Rgba32F => "32-bit float RGBA".into(),
        other => format!("{other:?}"),
    }
}

fn human_size(n: u64) -> String {
    const U: [&str; 4] = ["B", "KB", "MB", "GB"];
    let mut v = n as f64;
    let mut i = 0;
    while v >= 1024.0 && i < U.len() - 1 {
        v /= 1024.0;
        i += 1;
    }
    if i == 0 {
        format!("{n} B")
    } else {
        format!("{v:.1} {}", U[i])
    }
}

#[derive(Default)]
struct Photo {
    camera: String,
    taken: String,
    exposure: String,
    aperture: String,
    iso: String,
    focal: String,
    flash: String,
}

fn exif_photo(path: &Path) -> Photo {
    let Ok(file) = fs::File::open(path) else {
        return Photo::default();
    };
    let mut buf = std::io::BufReader::new(file);
    let Ok(exif) = exif::Reader::new().read_from_container(&mut buf) else {
        return Photo::default();
    };
    let field = |tag| {
        exif.get_field(tag, exif::In::PRIMARY)
            .map(|f| f.display_value().with_unit(&exif).to_string())
            .unwrap_or_default()
    };
    let make = field(exif::Tag::Make);
    let model = field(exif::Tag::Model);
    let camera = format!("{make} {model}").trim().to_string();
    let iso = {
        let primary = field(exif::Tag::PhotographicSensitivity);
        if primary.is_empty() {
            field(exif::Tag::ISOSpeed)
        } else {
            primary
        }
    };
    Photo {
        camera,
        taken: field(exif::Tag::DateTimeOriginal),
        exposure: field(exif::Tag::ExposureTime),
        aperture: field(exif::Tag::FNumber),
        iso,
        focal: field(exif::Tag::FocalLength),
        flash: field(exif::Tag::Flash),
    }
}

pub fn rating(path: &Path) -> u8 {
    read_rating(path)
}

fn read_rating(path: &Path) -> u8 {
    xattr::get(path, "user.baloo.rating")
        .ok()
        .flatten()
        .and_then(|b| String::from_utf8(b).ok())
        .and_then(|s| s.trim().parse().ok())
        .unwrap_or(0)
}

pub fn write_rating(path: &Path, rating: u8) {
    let _ = xattr::set(path, "user.baloo.rating", rating.to_string().as_bytes());
}
