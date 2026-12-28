//! Folder listing and natural sort.

use crate::decode::{is_image, is_video};
use crate::thumbs::home_dir;
use std::cmp::Ordering;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

#[derive(Clone, Debug)]
pub struct Entry {
    pub path: PathBuf,
    pub name: String,
    pub is_dir: bool,
    pub is_image: bool,
    pub is_video: bool,
    pub size: u64,
    pub modified: Option<SystemTime>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SortKey {
    Name,
    Date,
    Size,
    Rating,
}

impl SortKey {
    pub fn label(self) -> &'static str {
        match self {
            SortKey::Name => "Name",
            SortKey::Date => "Date",
            SortKey::Size => "Size",
            SortKey::Rating => "Rating",
        }
    }
}

pub fn pictures_dir() -> PathBuf {
    let pics = home_dir().join("Pictures");
    if pics.is_dir() {
        pics
    } else {
        home_dir()
    }
}

pub fn list_dir(dir: &Path) -> Vec<Entry> {
    let mut out = Vec::new();
    let Ok(rd) = fs::read_dir(dir) else {
        return out;
    };
    for ent in rd.flatten() {
        let path = ent.path().canonicalize().unwrap_or_else(|_| ent.path());
        let name = ent.file_name().to_string_lossy().into_owned();
        if name.starts_with('.') {
            continue;
        }
        let meta = ent.metadata().ok();
        let is_dir = meta.as_ref().map(|m| m.is_dir()).unwrap_or(false);
        let is_image = !is_dir && is_image(&path);
        let is_video = !is_dir && is_video(&path);
        if !is_dir && !is_image && !is_video {
            continue;
        }
        out.push(Entry {
            path,
            name,
            is_dir,
            is_image,
            is_video,
            size: meta.as_ref().map(|m| m.len()).unwrap_or(0),
            modified: meta.and_then(|m| m.modified().ok()),
        });
    }
    sort_entries(&mut out, SortKey::Name, false);
    out
}

pub fn sort_entries(entries: &mut [Entry], key: SortKey, descending: bool) {
    entries.sort_by(|a, b| match (a.is_dir, b.is_dir) {
        (true, false) => Ordering::Less,
        (false, true) => Ordering::Greater,
        (true, true) => natural_cmp(&a.name, &b.name),
        (false, false) => {
            let ord = match key {
                SortKey::Name => natural_cmp(&a.name, &b.name),
                SortKey::Date => a.modified.cmp(&b.modified).then_with(|| natural_cmp(&a.name, &b.name)),
                SortKey::Size => a.size.cmp(&b.size).then_with(|| natural_cmp(&a.name, &b.name)),
                SortKey::Rating => crate::meta::rating(&a.path)
                    .cmp(&crate::meta::rating(&b.path))
                    .then_with(|| natural_cmp(&a.name, &b.name)),
            };
            if descending {
                ord.reverse()
            } else {
                ord
            }
        }
    });
}

/// First image in `dir`, or in a shallow child folder, used as a folder cover.
pub fn first_preview_image(dir: &Path) -> Option<PathBuf> {
    let mut children = Vec::new();
    let rd = fs::read_dir(dir).ok()?;
    for ent in rd.flatten() {
        let path = ent.path();
        let name = ent.file_name();
        if name.to_string_lossy().starts_with('.') {
            continue;
        }
        if path.is_file() && is_image(&path) {
            return Some(path.canonicalize().unwrap_or(path));
        }
        if path.is_dir() {
            children.push(path);
        }
    }
    children.sort();
    for child in children.into_iter().take(16) {
        if let Some(found) = first_image_shallow(&child, 2) {
            return Some(found);
        }
    }
    None
}

fn first_image_shallow(dir: &Path, depth: u8) -> Option<PathBuf> {
    let rd = fs::read_dir(dir).ok()?;
    let mut nested = Vec::new();
    for ent in rd.flatten() {
        let path = ent.path();
        if ent.file_name().to_string_lossy().starts_with('.') {
            continue;
        }
        if path.is_file() && is_image(&path) {
            return Some(path.canonicalize().unwrap_or(path));
        }
        if depth > 0 && path.is_dir() {
            nested.push(path);
        }
    }
    nested.sort();
    for child in nested.into_iter().take(12) {
        if let Some(found) = first_image_shallow(&child, depth - 1) {
            return Some(found);
        }
    }
    None
}

pub fn media_paths(entries: &[Entry]) -> Vec<PathBuf> {
    entries
        .iter()
        .filter(|e| e.is_image || e.is_video)
        .map(|e| e.path.clone())
        .collect()
}

pub fn natural_cmp(a: &str, b: &str) -> Ordering {
    let mut aa = a.chars().peekable();
    let mut bb = b.chars().peekable();
    loop {
        match (aa.peek().copied(), bb.peek().copied()) {
            (None, None) => return Ordering::Equal,
            (None, Some(_)) => return Ordering::Less,
            (Some(_), None) => return Ordering::Greater,
            (Some(ca), Some(cb)) if ca.is_ascii_digit() && cb.is_ascii_digit() => {
                let na = take_num(&mut aa);
                let nb = take_num(&mut bb);
                match na.cmp(&nb) {
                    Ordering::Equal => {}
                    other => return other,
                }
            }
            (Some(ca), Some(cb)) => {
                aa.next();
                bb.next();
                match ca.to_ascii_lowercase().cmp(&cb.to_ascii_lowercase()) {
                    Ordering::Equal => {}
                    other => return other,
                }
            }
        }
    }
}

fn take_num(it: &mut std::iter::Peekable<std::str::Chars>) -> u64 {
    let mut n = 0u64;
    while let Some(c) = it.peek().copied() {
        if !c.is_ascii_digit() {
            break;
        }
        it.next();
        n = n.saturating_mul(10).saturating_add(c as u64 - '0' as u64);
    }
    n
}

pub fn parent(path: &Path) -> Option<PathBuf> {
    path.parent().map(|p| p.to_path_buf())
}

pub fn display_name(path: &Path) -> String {
    if path == home_dir() {
        return "Home".into();
    }
    path.file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .filter(|name| !name.is_empty())
        .unwrap_or_else(|| path.display().to_string())
}

pub fn breadcrumbs(path: &Path) -> Vec<(String, PathBuf)> {
    let home = home_dir();
    let mut crumbs = Vec::new();
    if let Ok(relative) = path.strip_prefix(&home) {
        crumbs.push(("Home".into(), home.clone()));
        let mut current = home;
        for part in relative.components() {
            current.push(part);
            crumbs.push((part.as_os_str().to_string_lossy().into_owned(), current.clone()));
        }
        return crumbs;
    }

    let mut current = PathBuf::new();
    for part in path.components() {
        current.push(part);
        let name = match part {
            std::path::Component::RootDir => "/".into(),
            other => other.as_os_str().to_string_lossy().into_owned(),
        };
        if !name.is_empty() {
            crumbs.push((name, current.clone()));
        }
    }
    crumbs
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn lists_media_and_folders_in_natural_order() {
        let dir = std::env::temp_dir().join(format!("vela-folder-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("b-folder")).unwrap();
        fs::write(dir.join("img10.jpg"), b"not-a-real-jpeg").unwrap();
        fs::write(dir.join("img2.jpg"), b"not-a-real-jpeg").unwrap();
        fs::write(dir.join(".hidden.jpg"), b"hidden").unwrap();
        fs::write(dir.join("notes.txt"), b"skip").unwrap();

        let entries = list_dir(&dir);
        let names: Vec<_> = entries.iter().map(|e| e.name.as_str()).collect();
        assert_eq!(names, ["b-folder", "img2.jpg", "img10.jpg"]);
        assert!(entries[0].is_dir);
        assert!(entries[1].is_image);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn natural_sort_orders_numbered_names() {
        assert_eq!(natural_cmp("img2.jpg", "img10.jpg"), Ordering::Less);
        assert_eq!(natural_cmp("A.png", "a.png"), Ordering::Equal);
    }
}
