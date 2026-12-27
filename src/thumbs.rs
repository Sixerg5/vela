//! Freedesktop thumbnail cache shared with Dolphin and Gwenview.

use crate::decode::{self, is_image, is_video};
use image::RgbaImage;
use std::fs;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::SystemTime;

pub fn home_dir() -> PathBuf {
    std::env::var_os("HOME").map(PathBuf::from).unwrap_or_else(|| PathBuf::from("."))
}

fn file_uri(path: &Path) -> String {
    // Match GLib's g_filename_to_uri so we hit Dolphin/Gwenview cache files.
    let mut uri = String::from("file://");
    for &b in path.as_os_str().as_bytes() {
        if glib_uri_kept(b) {
            uri.push(b as char);
        } else {
            uri.push_str(&format!("%{b:02X}"));
        }
    }
    uri
}

fn glib_uri_kept(b: u8) -> bool {
    b.is_ascii_alphanumeric()
        || matches!(
            b,
            b'!' | b'$'
                | b'&'
                | b'\''
                | b'('
                | b')'
                | b'*'
                | b'+'
                | b','
                | b'-'
                | b'.'
                | b'/'
                | b':'
                | b'='
                | b'@'
                | b'_'
                | b'~'
        )
}

fn cache_path(path: &Path, size_dir: &str) -> PathBuf {
    let cache = std::env::var_os("XDG_CACHE_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| home_dir().join(".cache"));
    cache
        .join("thumbnails")
        .join(size_dir)
        .join(format!("{:x}.png", md5::compute(file_uri(path).as_bytes())))
}

fn fresh_cache(path: &Path, size_dir: &str) -> Option<PathBuf> {
    let modified = fs::metadata(path).ok().and_then(|m| m.modified().ok());
    let p = cache_path(path, size_dir);
    let m = fs::metadata(&p).ok()?;
    if m.len() < 64 {
        return None;
    }
    let fresh = match (m.modified().ok(), modified) {
        (Some(t), Some(src)) => t >= src,
        _ => true,
    };
    fresh.then_some(p)
}

/// Full-size cached thumbnail, if one is already on disk.
pub fn cached_full(path: &Path) -> Option<Arc<Path>> {
    for dir in ["x-large", "large"] {
        if let Some(p) = fresh_cache(path, dir) {
            return Some(Arc::from(p.as_path()));
        }
    }
    None
}

/// Fast preview from the shared 128px cache used by Dolphin and Gwenview.
pub fn cached_preview(path: &Path) -> Option<Arc<Path>> {
    cached_full(path).or_else(|| fresh_cache(path, "normal").map(|p| Arc::from(p.as_path())))
}

pub fn is_full_thumb(path: &Path) -> bool {
    path.components().any(|c| {
        let s = c.as_os_str();
        s == "large" || s == "x-large"
    })
}

pub fn cached(path: &Path) -> Option<Arc<Path>> {
    cached_preview(path)
}

pub fn ensure(path: &Path) -> Option<Arc<Path>> {
    if let Some(hit) = cached_full(path) {
        return Some(hit);
    }
    let img = if is_image(path) {
        decode::thumbnail_image(path, 256).ok()?
    } else if is_video(path) {
        decode::video_frame(path, 1.0).ok()?.rgba.as_ref().clone()
    } else {
        return None;
    };
    write(path, &img).map(|p| Arc::from(p.as_path()))
}

fn write(path: &Path, img: &RgbaImage) -> Option<PathBuf> {
    let out = cache_path(path, "large");
    fs::create_dir_all(out.parent()?).ok()?;
    let mtime = fs::metadata(path)
        .ok()
        .and_then(|m| m.modified().ok())
        .and_then(|t| t.duration_since(SystemTime::UNIX_EPOCH).ok())
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let file = fs::File::create(&out).ok()?;
    let mut enc = png::Encoder::new(std::io::BufWriter::new(file), img.width(), img.height());
    enc.set_color(png::ColorType::Rgba);
    enc.set_depth(png::BitDepth::Eight);
    enc.set_compression(png::Compression::Fast);
    enc.add_text_chunk("Thumb::URI".into(), file_uri(path)).ok()?;
    enc.add_text_chunk("Thumb::MTime".into(), mtime.to_string()).ok()?;
    let mut w = enc.write_header().ok()?;
    w.write_image_data(img.as_raw()).ok()?;
    w.finish().ok()?;
    let _ = fs::set_permissions(&out, fs::Permissions::from_mode(0o600));
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn file_uri_matches_glib() {
        let path = Path::new("/tmp/Photos/Demo's Shot (1).jpg");
        assert_eq!(
            file_uri(path),
            "file:///tmp/Photos/Demo's%20Shot%20(1).jpg"
        );
    }
}
