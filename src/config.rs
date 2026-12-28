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
    let appimage = std::env::var_os("APPIMAGE").map(PathBuf::from);
    let exe = std::env::current_exe().ok();
    durable_launch_path(appimage.as_deref(), exe.as_deref())
}

fn durable_launch_path(appimage: Option<&Path>, exe: Option<&Path>) -> Option<PathBuf> {
    if let Some(path) = appimage {
        let name = path
            .file_name()
            .map(|n| n.to_string_lossy().to_ascii_lowercase())
            .unwrap_or_default();
        // Child processes inherit APPIMAGE. Ignore another app's AppImage, such as kfiles.
        if path.is_file() && name.contains("vela") {
            return Some(path.to_path_buf());
        }
    }
    let exe = exe?;
    let text = exe.to_string_lossy();
    // AppImage mounts live under /tmp/.mount_* and disappear when the app exits.
    if text.contains("/.mount_") || text.starts_with("/tmp/.mount_") {
        return None;
    }
    Some(exe.to_path_buf())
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
    // Flatpak exports its own desktop file. Writing the host launcher here
    // would point Exec at /app/bin/vela, which disappears outside the sandbox.
    if std::env::var_os("FLATPAK_ID").is_some() {
        return;
    }
    let dir = home_dir().join(".local/share/applications");
    // A Flatpak install already provides the menu entry. A second vela.desktop
    // would show up as another Vela.
    if flatpak_desktop_installed() {
        let _ = fs::remove_file(dir.join("vela.desktop"));
        let _ = fs::remove_file(dir.join("gwenview-rs.desktop"));
        return;
    }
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

fn flatpak_desktop_installed() -> bool {
    let name = "io.github.Sixerg5.Vela.desktop";
    home_dir()
        .join(".local/share/flatpak/exports/share/applications")
        .join(name)
        .exists()
        || Path::new("/var/lib/flatpak/exports/share/applications")
            .join(name)
            .exists()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn launcher_ignores_foreign_appimage_and_mount_paths() {
        let dir = std::env::temp_dir().join(format!("vela-launch-{}", std::process::id()));
        let _ = fs::create_dir_all(&dir);
        let vela = dir.join("vela-x86_64-beta.AppImage");
        let other = dir.join("kfiles-x86_64-alpha.AppImage");
        fs::write(&vela, b"vela").unwrap();
        fs::write(&other, b"kfiles").unwrap();
        let mounted = Path::new("/tmp/.mount_vela-abc/usr/bin/vela");
        let local = Path::new("/home/six/Downloads/gwenview-rs/target/release/vela");

        assert_eq!(
            durable_launch_path(Some(&vela), Some(mounted)).as_deref(),
            Some(vela.as_path())
        );
        assert_eq!(durable_launch_path(Some(&other), Some(mounted)), None);
        assert_eq!(durable_launch_path(None, Some(mounted)), None);
        assert_eq!(
            durable_launch_path(None, Some(local)).as_deref(),
            Some(local)
        );
        let _ = fs::remove_dir_all(&dir);
    }
}
