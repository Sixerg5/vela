//! File operations: trash, rename, copy, move, link, open, properties, print.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

pub fn trash(path: &Path) -> anyhow::Result<()> {
    trash::delete(path)?;
    Ok(())
}

pub fn delete_permanent(path: &Path) -> anyhow::Result<()> {
    if path.is_dir() {
        fs::remove_dir_all(path)?;
    } else {
        fs::remove_file(path)?;
    }
    Ok(())
}

pub fn rename(path: &Path, new_name: &str) -> anyhow::Result<PathBuf> {
    let dest = path.with_file_name(new_name);
    fs::rename(path, &dest)?;
    Ok(dest)
}

pub fn copy_to(path: &Path, dest_dir: &Path) -> anyhow::Result<PathBuf> {
    let dest = dest_dir.join(path.file_name().unwrap_or_default());
    if path.is_dir() {
        copy_dir(path, &dest)?;
    } else {
        fs::copy(path, &dest)?;
    }
    Ok(dest)
}

pub fn link_to(path: &Path, dest_dir: &Path) -> anyhow::Result<PathBuf> {
    let dest = dest_dir.join(path.file_name().unwrap_or_default());
    std::os::unix::fs::symlink(path, &dest)?;
    Ok(dest)
}

pub fn open_with(path: &Path) -> anyhow::Result<()> {
    if Command::new("kioclient").arg("exec").arg(path).spawn().is_ok() {
        return Ok(());
    }
    Command::new("xdg-open").arg(path).spawn()?;
    Ok(())
}

pub fn open_containing(path: &Path) -> anyhow::Result<()> {
    let status = Command::new("dolphin").arg("--select").arg(path).spawn();
    if status.is_ok() {
        return Ok(());
    }
    let folder = path.parent().unwrap_or(path);
    Command::new("xdg-open").arg(folder).spawn()?;
    Ok(())
}

pub fn show_properties(path: &Path) -> anyhow::Result<()> {
    Command::new("kioclient")
        .arg("openProperties")
        .arg(path)
        .spawn()?;
    Ok(())
}

pub fn move_to(path: &Path, dest_dir: &Path) -> anyhow::Result<PathBuf> {
    let dest = dest_dir.join(path.file_name().unwrap_or_default());
    if fs::rename(path, &dest).is_err() {
        copy_to(path, dest_dir)?;
        delete_permanent(path)?;
    }
    Ok(dest)
}

fn copy_dir(src: &Path, dest: &Path) -> anyhow::Result<()> {
    fs::create_dir_all(dest)?;
    for ent in fs::read_dir(src)? {
        let ent = ent?;
        let to = dest.join(ent.file_name());
        if ent.file_type()?.is_dir() {
            copy_dir(&ent.path(), &to)?;
        } else {
            fs::copy(ent.path(), to)?;
        }
    }
    Ok(())
}

pub fn new_folder(dir: &Path, name: &str) -> anyhow::Result<PathBuf> {
    let path = dir.join(name);
    fs::create_dir(&path)?;
    Ok(path)
}

pub fn print_file(path: &Path) -> anyhow::Result<()> {
    let status = Command::new("lp").arg(path).status();
    if status.map(|s| s.success()).unwrap_or(false) {
        return Ok(());
    }
    Command::new("lpr").arg(path).status()?;
    Ok(())
}

pub fn import_folder(src: &Path) -> anyhow::Result<PathBuf> {
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let dest = crate::folder::pictures_dir().join("Imported").join(stamp.to_string());
    fs::create_dir_all(&dest)?;
    for ent in fs::read_dir(src)? {
        let ent = ent?;
        let path = ent.path();
        if path.is_file() && (crate::decode::is_image(&path) || crate::decode::is_video(&path)) {
            copy_to(&path, &dest)?;
        }
    }
    Ok(dest)
}

pub fn unique_save_path(path: &Path) -> PathBuf {
    if !path.exists() {
        return path.to_path_buf();
    }
    let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("image");
    let ext = path.extension().and_then(|s| s.to_str()).unwrap_or("png");
    let dir = path.parent().unwrap_or(Path::new("."));
    for i in 1..1000 {
        let cand = dir.join(format!("{stem}-{i}.{ext}"));
        if !cand.exists() {
            return cand;
        }
    }
    path.to_path_buf()
}
