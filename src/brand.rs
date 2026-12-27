//! Vela name, logo, and desktop identity.

use crate::thumbs::home_dir;
use std::fs;
use std::path::PathBuf;
use std::sync::Arc;

pub const NAME: &str = "Vela";
pub const APP_ID: &str = "vela";

const LOGO_PNG: &[u8] = include_bytes!("../assets/vela.png");

pub fn logo_path() -> Arc<std::path::Path> {
    install_logo();
    Arc::from(installed_logo())
}

fn installed_logo() -> PathBuf {
    home_dir().join(".local/share/icons/hicolor/256x256/apps/vela.png")
}

pub fn install_logo() {
    let path = installed_logo();
    if let Some(dir) = path.parent() {
        let _ = fs::create_dir_all(dir);
    }
    let _ = fs::write(&path, LOGO_PNG);
    let scalable = home_dir().join(".local/share/icons/hicolor/scalable/apps");
    let _ = fs::create_dir_all(&scalable);
    let _ = fs::write(scalable.join("vela.svg"), include_bytes!("../assets/vela.svg"));
}
