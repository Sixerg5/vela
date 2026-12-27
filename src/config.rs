//! Recents and a few persisted view settings.

use crate::brand;
use crate::thumbs::home_dir;
use std::fs;
use std::path::{Path, PathBuf};

fn config_root() -> PathBuf {
    std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| home_dir().join(".config"))
}

fn config_dir() -> PathBuf {
    config_root().join("vela")
}

fn migrate_old_recents() {
    let dest = config_dir().join("recent");
    if dest.exists() {
        return;
    }
    let old = config_root().join("gwenview-rs/recent");
    if old.exists() {
        let _ = fs::create_dir_all(config_dir());
        let _ = fs::copy(old, dest);
    }
}

pub fn load_recents() -> Vec<PathBuf> {
    migrate_old_recents();
    let path = config_dir().join("recent");
    fs::read_to_string(path)
        .unwrap_or_default()
        .lines()
        .map(PathBuf::from)
        .filter(|p| p.exists())
        .take(16)
        .collect()
}

pub fn push_recent(path: &Path) {
    let mut recents = load_recents();
    recents.retain(|p| p != path);
    recents.insert(0, path.to_path_buf());
    recents.truncate(16);
    let dir = config_dir();
    let _ = fs::create_dir_all(&dir);
    let body = recents
        .iter()
        .map(|p| p.display().to_string())
        .collect::<Vec<_>>()
        .join("\n");
    let _ = fs::write(dir.join("recent"), body);
}

fn launch_bin() -> Option<PathBuf> {
    if let Some(appimage) = std::env::var_os("APPIMAGE") {
        let path = PathBuf::from(appimage);
        if path.is_file() {
            return Some(path);
        }
    }
    let exe = std::env::current_exe().ok()?;
    let text = exe.to_string_lossy();
    // AppImage mounts live under /tmp/.mount_* and disappear when the app exits.
    if text.contains("/.mount_") || text.starts_with("/tmp/.mount_") {
        return None;
    }
    Some(exe)
}

fn quote_exec(path: &Path) -> String {
    let s = path.to_string_lossy();
    if s.chars()
        .any(|c| c.is_whitespace() || matches!(c, '"' | '\'' | '\\' | '$' | '`'))
    {
        format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\""))
    } else {
        s.into_owned()
    }
}

pub fn install_desktop_entry() {
    let dir = home_dir().join(".local/share/applications");
    let _ = fs::create_dir_all(&dir);
    let Some(exe) = launch_bin() else {
        return;
    };
    let desktop = format!(
        "[Desktop Entry]\nType=Application\nName={}\nComment=Fast image viewer\nExec={} %U\nTryExec={}\nIcon=vela\nTerminal=false\nCategories=Graphics;Viewer;\nMimeType=image/jpeg;image/png;image/webp;image/gif;image/bmp;image/tiff;image/heif;image/heic;image/avif;image/jxl;video/mp4;video/webm;inode/directory;\nStartupNotify=true\nStartupWMClass=vela\n",
        brand::NAME,
        quote_exec(&exe),
        exe.display()
    );
    let _ = fs::write(dir.join("vela.desktop"), desktop);
    let _ = fs::remove_file(dir.join("gwenview-rs.desktop"));
}
