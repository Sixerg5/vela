//! Viewer state and actions.

use crate::config;
use crate::decode::{self, is_video, Frame};
use crate::edit::{self, Op};
use crate::files;
use crate::folder::{self, Entry, SortKey};
use crate::meta::{self, Info};
use crate::thumbs::{self};
use gpui::{Context, FocusHandle, PathPromptOptions, ScrollHandle, Window};
use image::DynamicImage;
use std::collections::{HashMap, HashSet, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Start,
    Browse,
    View,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SideTab {
    Folders,
    Info,
    Ops,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Zoom {
    Fit,
    Fill,
    Actual,
    Custom(f32),
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Tool {
    None,
    Crop,
    Annotate,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum AnnoKind {
    Arrow,
    Rect,
    Text,
}

#[derive(Clone, Debug)]
pub enum Anno {
    Rect { x: f32, y: f32, w: f32, h: f32 },
    Arrow { x1: f32, y1: f32, x2: f32, y2: f32 },
    Text { x: f32, y: f32, text: String },
}

#[derive(Clone)]
pub struct Dialog {
    pub kind: DialogKind,
    pub a: String,
    pub b: String,
    pub c: String,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum DialogKind {
    Resize,
    Rename,
    NewFolder,
    SaveAs,
    Unsaved,
}

#[derive(Clone)]
enum PendingLeave {
    Show(usize),
    Open(PathBuf),
    Start,
}

#[derive(Clone)]
pub struct ContextMenu {
    pub x: f32,
    pub y: f32,
    pub path: PathBuf,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Transfer {
    Copy,
    Move,
    Link,
}

pub struct Viewer {
    pub focus: FocusHandle,
    pub mode: Mode,
    pub folder: PathBuf,
    pub entries: Vec<Entry>,
    pub media: Vec<PathBuf>,
    pub index: usize,
    pub selected: HashSet<PathBuf>,
    pub select_anchor: Option<PathBuf>,
    pub filter: String,
    pub sort: SortKey,
    pub sort_desc: bool,
    pub menu: Option<ContextMenu>,
    pub wheel_accum: f32,
    pub thumb_size: f32,
    pub thumbs: HashMap<PathBuf, Arc<Path>>,
    pub frames: HashMap<PathBuf, Arc<Frame>>,
    pub loading: HashSet<PathBuf>,
    pub zoom: Zoom,
    pub pan: (f32, f32),
    pub sidebar: bool,
    pub side_tab: SideTab,
    pub filmstrip: bool,
    pub film_scroll: ScrollHandle,
    pub film_follow: usize,
    pub info: Info,
    pub recents: Vec<PathBuf>,
    pub dirty: bool,
    edit_path: Option<PathBuf>,
    pending_leave: Option<PendingLeave>,
    pub working: Option<DynamicImage>,
    pub undo: Vec<DynamicImage>,
    pub redo: Vec<DynamicImage>,
    pub tool: Tool,
    pub crop: Option<(f32, f32, f32, f32)>,
    pub drag: Option<(f32, f32)>,
    pub annos: Vec<Anno>,
    pub dialog: Option<Dialog>,
    pub status: String,
    pub fullscreen: bool,
    pub did_maximize: bool,
    pub slideshow: bool,
    pub slideshow_loop: bool,
    pub slideshow_random: bool,
    pub slideshow_secs: f32,
    pub last_slide: Instant,
    pub spotlight: bool,
    pub compare: Vec<usize>,
    pub sync_zoom: bool,
    pub birdseye: bool,
    pub video_playing: bool,
    pub video_pos: f32,
    pub video_dur: f32,
    pub last_video: Instant,
    pub view_bounds: (f32, f32, f32, f32),
    pub view_measured: bool,
    pub image_bounds: (f32, f32, f32, f32),
    pub browse_w: f32,
    pub slider_x: f32,
    pub folder_children: HashMap<PathBuf, Vec<PathBuf>>,
    pub folder_covers: HashMap<PathBuf, Option<PathBuf>>,
    pub folder_cover_pending: HashSet<PathBuf>,
    pub expanded: HashSet<PathBuf>,
    pub thumb_queue: VecDeque<PathBuf>,
    pub thumb_pending: HashSet<PathBuf>,
    pub thumb_ready: HashSet<PathBuf>,
    pub thumb_failed: HashSet<PathBuf>,
    pub thumb_jobs: u8,
    pub decode_gen: u64,
    pub filter_focus: bool,
    pub dialog_field: u8,
    pub hover: Option<usize>,
    pub anno_kind: AnnoKind,
    pub pending_text: String,
}

impl Viewer {
    pub fn open(paths: Vec<PathBuf>, cx: &mut Context<Self>) -> Self {
        let mut this = Self {
            focus: cx.focus_handle(),
            mode: Mode::Start,
            folder: folder::pictures_dir(),
            entries: Vec::new(),
            media: Vec::new(),
            index: 0,
            selected: HashSet::new(),
            select_anchor: None,
            filter: String::new(),
            sort: SortKey::Name,
            sort_desc: false,
            menu: None,
            wheel_accum: 0.0,
            thumb_size: 168.0,
            thumbs: HashMap::new(),
            frames: HashMap::new(),
            loading: HashSet::new(),
            zoom: Zoom::Fit,
            pan: (0.0, 0.0),
            sidebar: false,
            side_tab: SideTab::Ops,
            filmstrip: false,
            film_scroll: ScrollHandle::new(),
            film_follow: usize::MAX,
            info: Info::default(),
            recents: config::load_recents(),
            dirty: false,
            edit_path: None,
            pending_leave: None,
            working: None,
            undo: Vec::new(),
            redo: Vec::new(),
            tool: Tool::None,
            crop: None,
            drag: None,
            annos: Vec::new(),
            dialog: None,
            status: String::new(),
            fullscreen: false,
            did_maximize: false,
            slideshow: false,
            slideshow_loop: true,
            slideshow_random: false,
            slideshow_secs: 5.0,
            last_slide: Instant::now(),
            spotlight: false,
            compare: Vec::new(),
            sync_zoom: true,
            birdseye: true,
            video_playing: false,
            video_pos: 0.0,
            video_dur: 0.0,
            last_video: Instant::now(),
            view_bounds: (0.0, 0.0, 1280.0, 800.0),
            view_measured: false,
            image_bounds: (0.0, 0.0, 1.0, 1.0),
            browse_w: 960.0,
            slider_x: 0.0,
            folder_children: HashMap::new(),
            folder_covers: HashMap::new(),
            folder_cover_pending: HashSet::new(),
            expanded: HashSet::new(),
            thumb_queue: VecDeque::new(),
            thumb_pending: HashSet::new(),
            thumb_ready: HashSet::new(),
            thumb_failed: HashSet::new(),
            thumb_jobs: 0,
            decode_gen: 0,
            filter_focus: false,
            dialog_field: 0,
            hover: None,
            anno_kind: AnnoKind::Arrow,
            pending_text: String::new(),
        };
        this.reveal_folder(&folder::pictures_dir());
        if let Some(first) = paths.first() {
            this.open_path(first, cx);
        } else {
            let folder = this.folder.clone();
            this.reveal_folder(&folder);
        }
        this.start_ticker(cx);
        this
    }

    pub fn current(&self) -> Option<&Path> {
        self.media.get(self.index).map(|p| p.as_path())
    }

    pub fn visible_entries(&self) -> Vec<(usize, Entry)> {
        let f = self.filter.to_ascii_lowercase();
        self.entries
            .iter()
            .cloned()
            .enumerate()
            .filter(|(_, e)| f.is_empty() || e.name.to_ascii_lowercase().contains(&f))
            .collect()
    }

    pub fn apply_view_order(&mut self) {
        folder::sort_entries(&mut self.entries, self.sort, self.sort_desc);
        let current = self.current().map(|p| p.to_path_buf());
        let f = self.filter.to_ascii_lowercase();
        self.media = self
            .entries
            .iter()
            .filter(|e| e.is_image || e.is_video)
            .filter(|e| f.is_empty() || e.name.to_ascii_lowercase().contains(&f))
            .map(|e| e.path.clone())
            .collect();
        if let Some(path) = current {
            if let Some(i) = self.media.iter().position(|p| p == &path) {
                self.index = i;
            } else if self.index >= self.media.len() {
                self.index = self.media.len().saturating_sub(1);
            }
        } else if self.index >= self.media.len() {
            self.index = self.media.len().saturating_sub(1);
        }
    }

    pub fn set_sort(&mut self, key: SortKey, cx: &mut Context<Self>) {
        if self.sort == key {
            self.sort_desc = !self.sort_desc;
        } else {
            self.sort = key;
            self.sort_desc = false;
        }
        self.apply_view_order();
        cx.notify();
    }

    pub fn set_filter(&mut self, filter: String, cx: &mut Context<Self>) {
        self.filter = filter;
        self.apply_view_order();
        cx.notify();
    }

    pub fn open_path(&mut self, path: &Path, cx: &mut Context<Self>) {
        let path = path.canonicalize().unwrap_or_else(|_| path.to_path_buf());
        if self.dirty && !self.same_edit(&path) {
            self.ask_unsaved(PendingLeave::Open(path), cx);
            return;
        }
        self.open_path_now(&path, cx);
    }

    fn open_path_now(&mut self, path: &Path, cx: &mut Context<Self>) {
        let path = path.canonicalize().unwrap_or_else(|_| path.to_path_buf());
        if path.is_dir() {
            self.load_folder(&path, cx);
            self.mode = Mode::Browse;
            self.side_tab = SideTab::Ops;
        } else if path.is_file() {
            if self.dirty && self.same_edit(&path) {
                self.restore_edit_index();
                self.mode = Mode::View;
                self.side_tab = SideTab::Ops;
                cx.notify();
                return;
            }
            let dir = path.parent().unwrap_or(Path::new("/")).to_path_buf();
            self.load_folder(&dir, cx);
            if let Some(i) = self.media.iter().position(|p| p == &path) {
                self.index = i;
            } else if let Some(name) = path.file_name() {
                if let Some(i) = self.media.iter().position(|p| p.file_name() == Some(name)) {
                    self.index = i;
                }
            }
            self.mode = Mode::View;
            self.side_tab = SideTab::Ops;
            self.show_current(cx);
        }
        cx.notify();
    }

    pub fn load_folder(&mut self, dir: &Path, cx: &mut Context<Self>) {
        self.folder = dir.to_path_buf();
        self.entries = folder::list_dir(dir);
        self.selected.clear();
        self.select_anchor = None;
        self.filter.clear();
        self.filter_focus = false;
        self.menu = None;
        self.index = 0;
        self.apply_view_order();
        self.queue_nearby_thumbs(cx);
        self.reveal_folder(dir);
        self.status = format!("{} items", self.entries.len());
    }

    pub fn show_current(&mut self, cx: &mut Context<Self>) {
        let Some(path) = self.current().map(|p| p.to_path_buf()) else {
            return;
        };
        config::push_recent(&path);
        self.recents = config::load_recents();
        self.dirty = false;
        self.edit_path = None;
        self.working = None;
        self.undo.clear();
        self.redo.clear();
        self.annos.clear();
        self.tool = Tool::None;
        self.crop = None;
        self.zoom = Zoom::Fit;
        self.pan = (0.0, 0.0);
        self.video_playing = is_video(&path);
        self.video_pos = 0.0;
        self.video_dur = if is_video(&path) {
            decode::probe_duration(&path)
        } else {
            0.0
        };
        self.request_decode(path.clone(), cx);
        self.prefetch(cx);
        self.refresh_info();
        self.queue_nearby_thumbs(cx);
        for &ix in &self.compare.clone() {
            if let Some(p) = self.media.get(ix).cloned() {
                self.request_decode(p, cx);
            }
        }
    }

    fn refresh_info(&mut self) {
        if let Some(path) = self.current() {
            let (w, h) = self
                .frames
                .get(path)
                .map(|f| (f.width, f.height))
                .unwrap_or((0, 0));
            self.info = meta::read(path, w, h);
        }
    }

    pub fn request_decode(&mut self, path: PathBuf, cx: &mut Context<Self>) {
        if self.frames.contains_key(&path) || self.loading.contains(&path) {
            return;
        }
        self.loading.insert(path.clone());
        self.decode_gen += 1;
        let gen = self.decode_gen;
        cx.spawn(async move |this, cx| {
            let decoded = cx
                .background_executor()
                .spawn({
                    let path = path.clone();
                    async move {
                        if is_video(&path) {
                            decode::video_frame(&path, 0.0)
                        } else {
                            decode::decode_path(&path)
                        }
                    }
                })
                .await;
            this.update(cx, |this, cx| {
                this.loading.remove(&path);
                if let Ok(frame) = decoded {
                    this.frames.insert(path.clone(), Arc::new(frame));
                    if this.current() == Some(path.as_path()) {
                        this.refresh_info();
                    }
                } else if this.current() == Some(path.as_path()) {
                    this.status = format!("Could not decode {}", path.display());
                }
                let _ = gen;
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn prefetch(&mut self, cx: &mut Context<Self>) {
        if self.media.is_empty() {
            return;
        }
        let n = self.media.len();
        for i in [self.index, (self.index + 1) % n, (self.index + n - 1) % n] {
            self.request_decode(self.media[i].clone(), cx);
        }
        // Drop far-away full frames to keep memory bounded.
        let keep: HashSet<_> = [
            self.media[self.index].clone(),
            self.media[(self.index + 1) % n].clone(),
            self.media[(self.index + n - 1) % n].clone(),
        ]
        .into_iter()
        .collect();
        self.frames.retain(|p, _| keep.contains(p) || self.compare.iter().any(|&i| self.media.get(i) == Some(p)));
    }

    pub fn browse_cols(&self) -> usize {
        ((self.browse_w / (self.thumb_size + 16.0)).floor() as usize).max(1)
    }

    pub fn queue_nearby_thumbs(&mut self, cx: &mut Context<Self>) {
        if self.media.is_empty() {
            self.pump_thumbs(cx);
            return;
        }
        let n = self.media.len();
        let start = self.index.saturating_sub(24);
        let end = (self.index + 24).min(n);
        for path in self.media[start..end].iter().cloned().collect::<Vec<_>>() {
            self.ensure_thumb(&path, cx);
        }
        self.pump_thumbs(cx);
    }

    pub fn folder_cover(&self, dir: &Path) -> Option<Arc<Path>> {
        let cover = self.folder_covers.get(dir)?.as_ref()?;
        self.thumbs.get(cover).cloned()
    }

    pub fn ensure_folder_cover(&mut self, dir: &Path, cx: &mut Context<Self>) {
        if let Some(cover) = self.folder_covers.get(dir).cloned() {
            if let Some(path) = cover {
                self.ensure_thumb(&path, cx);
            }
            return;
        }
        if !self.folder_cover_pending.insert(dir.to_path_buf()) {
            return;
        }
        let dir = dir.to_path_buf();
        cx.spawn(async move |this, cx| {
            let found = cx
                .background_executor()
                .spawn({
                    let dir = dir.clone();
                    async move { folder::first_preview_image(&dir) }
                })
                .await;
            this.update(cx, |this, cx| {
                this.folder_cover_pending.remove(&dir);
                this.folder_covers.insert(dir, found.clone());
                if let Some(path) = found {
                    this.ensure_thumb(&path, cx);
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    pub fn ensure_thumb(&mut self, path: &Path, cx: &mut Context<Self>) {
        if self.thumb_ready.contains(path) || self.thumb_pending.contains(path) {
            return;
        }
        if self.thumb_failed.contains(path) {
            return;
        }
        if let Some(hit) = thumbs::cached_full(path) {
            self.thumbs.insert(path.to_path_buf(), hit);
            self.thumb_ready.insert(path.to_path_buf());
            return;
        }
        if !self.thumbs.contains_key(path) {
            if let Some(preview) = thumbs::cached_preview(path) {
                self.thumbs.insert(path.to_path_buf(), preview);
            }
        }
        if !self.thumb_pending.insert(path.to_path_buf()) {
            return;
        }
        self.thumb_queue.push_back(path.to_path_buf());
        self.pump_thumbs(cx);
    }

    fn pump_thumbs(&mut self, cx: &mut Context<Self>) {
        while self.thumb_jobs < 8 {
            let Some(path) = self.thumb_queue.pop_front() else {
                break;
            };
            if self.thumb_ready.contains(&path) {
                self.thumb_pending.remove(&path);
                continue;
            }
            self.thumb_jobs += 1;
            cx.spawn(async move |this, cx| {
                let made = cx
                    .background_executor()
                    .spawn({
                        let path = path.clone();
                        async move { thumbs::ensure(&path) }
                    })
                    .await;
                this.update(cx, |this, cx| {
                    this.thumb_jobs = this.thumb_jobs.saturating_sub(1);
                    this.thumb_pending.remove(&path);
                    if let Some(p) = made {
                        this.thumbs.insert(path.clone(), p);
                        this.thumb_failed.remove(&path);
                        this.thumb_ready.insert(path);
                    } else {
                        this.thumb_failed.insert(path);
                    }
                    this.pump_thumbs(cx);
                    cx.notify();
                })
                .ok();
            })
            .detach();
        }
    }

    pub fn go(&mut self, delta: isize, cx: &mut Context<Self>) {
        if self.mode == Mode::Browse {
            self.move_browse(delta, 0, cx);
            return;
        }
        if self.media.is_empty() {
            return;
        }
        self.slideshow = false;
        let n = self.media.len() as isize;
        let next = ((self.index as isize + delta).rem_euclid(n)) as usize;
        self.jump_to(next, cx);
    }

    pub fn jump_to(&mut self, index: usize, cx: &mut Context<Self>) {
        if self.media.is_empty() || index >= self.media.len() {
            return;
        }
        if self.dirty && index != self.edit_index().unwrap_or(self.index) {
            self.ask_unsaved(PendingLeave::Show(index), cx);
            return;
        }
        if self.dirty && index == self.edit_index().unwrap_or(self.index) {
            self.restore_edit_index();
            self.mode = Mode::View;
            self.side_tab = SideTab::Ops;
            cx.notify();
            return;
        }
        self.index = index;
        self.mode = Mode::View;
        self.side_tab = SideTab::Ops;
        self.show_current(cx);
        cx.notify();
    }

    pub fn enter_view(&mut self, cx: &mut Context<Self>) {
        if self.media.is_empty() {
            return;
        }
        if self.dirty {
            self.restore_edit_index();
            self.mode = Mode::View;
            self.side_tab = SideTab::Ops;
            cx.notify();
            return;
        }
        self.mode = Mode::View;
        self.side_tab = SideTab::Ops;
        self.show_current(cx);
        cx.notify();
    }

    pub fn move_browse(&mut self, dx: isize, dy: isize, cx: &mut Context<Self>) {
        let visible = self.visible_entries();
        if visible.is_empty() {
            return;
        }
        let cols = self.browse_cols().max(1) as isize;
        let current_path = self
            .select_anchor
            .clone()
            .or_else(|| self.selected.iter().next().cloned())
            .or_else(|| self.current().map(|p| p.to_path_buf()));
        let mut ix = visible
            .iter()
            .position(|(_, e)| current_path.as_ref() == Some(&e.path))
            .unwrap_or(0) as isize;
        ix = (ix + dx + dy * cols).clamp(0, visible.len() as isize - 1);
        let path = visible[ix as usize].1.path.clone();
        self.selected.clear();
        self.selected.insert(path.clone());
        self.select_anchor = Some(path.clone());
        if let Some(i) = self.media.iter().position(|p| p == &path) {
            self.index = i;
            self.refresh_info_for(&path);
        }
        self.hover = Some(ix as usize);
        cx.notify();
    }

    fn refresh_info_for(&mut self, path: &Path) {
        let (w, h) = self
            .frames
            .get(path)
            .map(|f| (f.width, f.height))
            .unwrap_or((0, 0));
        self.info = meta::read(path, w, h);
    }

    pub fn select_visible(&mut self, vis_ix: usize, ctrl: bool, shift: bool, cx: &mut Context<Self>) {
        let visible = self.visible_entries();
        let Some((_, entry)) = visible.get(vis_ix) else {
            return;
        };
        let path = entry.path.clone();
        if shift {
            let anchor = self
                .select_anchor
                .clone()
                .or_else(|| self.selected.iter().next().cloned())
                .unwrap_or_else(|| path.clone());
            let a = visible
                .iter()
                .position(|(_, e)| e.path == anchor)
                .unwrap_or(vis_ix);
            let (lo, hi) = if a <= vis_ix { (a, vis_ix) } else { (vis_ix, a) };
            if !ctrl {
                self.selected.clear();
            }
            for (_, item) in &visible[lo..=hi] {
                self.selected.insert(item.path.clone());
            }
        } else if ctrl {
            if !self.selected.remove(&path) {
                self.selected.insert(path.clone());
            }
            self.select_anchor = Some(path.clone());
        } else {
            self.selected.clear();
            self.selected.insert(path.clone());
            self.select_anchor = Some(path.clone());
        }
        if let Some(i) = self.media.iter().position(|p| p == &path) {
            self.index = i;
            self.refresh_info_for(&path);
        }
        self.menu = None;
        self.status = if self.selected.len() > 1 {
            format!("{} selected", self.selected.len())
        } else {
            format!("{} items", self.entries.len())
        };
        cx.notify();
    }

    pub fn open_visible(&mut self, vis_ix: usize, cx: &mut Context<Self>) {
        self.open_entry(vis_ix, cx);
    }

    pub fn open_selected(&mut self, cx: &mut Context<Self>) {
        let visible = self.visible_entries();
        let path = self
            .select_anchor
            .clone()
            .or_else(|| self.selected.iter().next().cloned());
        if let Some(path) = path {
            if let Some(ix) = visible.iter().position(|(_, e)| e.path == path) {
                self.open_entry(ix, cx);
                return;
            }
        }
        if let Some(path) = self.media.get(self.index).cloned() {
            self.open_path(&path, cx);
        }
    }

    pub fn open_menu(&mut self, vis_ix: usize, x: f32, y: f32, cx: &mut Context<Self>) {
        let visible = self.visible_entries();
        let Some((_, entry)) = visible.get(vis_ix) else {
            return;
        };
        if !self.selected.contains(&entry.path) {
            self.selected.clear();
            self.selected.insert(entry.path.clone());
            self.select_anchor = Some(entry.path.clone());
            if let Some(i) = self.media.iter().position(|p| p == &entry.path) {
                self.index = i;
                self.refresh_info_for(&entry.path);
            }
        }
        self.menu = Some(ContextMenu {
            x,
            y,
            path: entry.path.clone(),
        });
        cx.notify();
    }

    pub fn close_menu(&mut self, cx: &mut Context<Self>) {
        if self.menu.take().is_some() {
            cx.notify();
        }
    }

    pub fn action_paths(&self) -> Vec<PathBuf> {
        if self.mode == Mode::Browse && !self.selected.is_empty() {
            let visible = self.visible_entries();
            let mut paths: Vec<PathBuf> = visible
                .into_iter()
                .map(|(_, e)| e.path)
                .filter(|p| self.selected.contains(p))
                .collect();
            if paths.is_empty() {
                paths = self.selected.iter().cloned().collect();
            }
            paths
        } else if let Some(path) = self.current() {
            vec![path.to_path_buf()]
        } else {
            Vec::new()
        }
    }

    pub fn toggle_slideshow(&mut self, cx: &mut Context<Self>) {
        if self.media.is_empty() {
            return;
        }
        if self.mode != Mode::View {
            if let Some(path) = self.media.get(self.index).cloned() {
                self.open_path(&path, cx);
            }
        }
        self.slideshow = !self.slideshow;
        self.last_slide = Instant::now();
        self.status = if self.slideshow {
            "Slideshow".into()
        } else {
            String::new()
        };
        cx.notify();
    }

    pub fn wheel_browse(&mut self, dy: f32, cx: &mut Context<Self>) {
        if dy.abs() < 0.01 {
            return;
        }
        if self.wheel_accum != 0.0 && self.wheel_accum.signum() != dy.signum() {
            self.wheel_accum = 0.0;
        }
        self.wheel_accum += dy;
        if self.wheel_accum.abs() < 36.0 {
            return;
        }
        let delta = if self.wheel_accum > 0.0 { -1 } else { 1 };
        self.wheel_accum = 0.0;
        self.go(delta, cx);
    }

    pub fn go_browse(&mut self, cx: &mut Context<Self>) {
        self.mode = Mode::Browse;
        self.slideshow = false;
        self.tool = Tool::None;
        self.side_tab = SideTab::Ops;
        self.menu = None;
        let path = self
            .edit_path
            .clone()
            .or_else(|| self.current().map(|p| p.to_path_buf()));
        if let Some(path) = path {
            self.restore_edit_index();
            self.selected.clear();
            self.selected.insert(path.clone());
            self.select_anchor = Some(path);
        }
        cx.notify();
    }

    pub fn go_start(&mut self, cx: &mut Context<Self>) {
        if self.dirty {
            self.ask_unsaved(PendingLeave::Start, cx);
            return;
        }
        self.mode = Mode::Start;
        self.slideshow = false;
        cx.notify();
    }

    pub fn go_up(&mut self, cx: &mut Context<Self>) {
        if let Some(parent) = folder::parent(&self.folder) {
            if self.dirty {
                self.ask_unsaved(PendingLeave::Open(parent), cx);
                return;
            }
            self.load_folder(&parent, cx);
            self.mode = Mode::Browse;
            cx.notify();
        }
    }

    pub fn open_entry(&mut self, vis_ix: usize, cx: &mut Context<Self>) {
        let visible = self.visible_entries();
        let Some((_, entry)) = visible.get(vis_ix) else {
            return;
        };
        self.menu = None;
        if entry.is_dir {
            if self.dirty {
                self.ask_unsaved(PendingLeave::Open(entry.path.clone()), cx);
                return;
            }
            self.load_folder(&entry.path, cx);
            self.mode = Mode::Browse;
        } else if let Some(i) = self.media.iter().position(|p| p == &entry.path) {
            self.jump_to(i, cx);
            return;
        }
        cx.notify();
    }

    pub fn open_dialog(&mut self, cx: &mut Context<Self>) {
        let rx = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: true,
            multiple: false,
            prompt: None,
        });
        cx.spawn(async move |this, cx| {
            if let Ok(Ok(Some(paths))) = rx.await {
                if let Some(p) = paths.into_iter().next() {
                    this.update(cx, |this, cx| this.open_path(&p, cx)).ok();
                }
            }
        })
        .detach();
    }

    pub fn set_zoom(&mut self, zoom: Zoom, cx: &mut Context<Self>) {
        self.zoom = zoom;
        if !matches!(zoom, Zoom::Custom(_)) {
            self.pan = (0.0, 0.0);
        }
        cx.notify();
    }

    pub fn current_scale(&self) -> f32 {
        let Some(path) = self.current() else {
            return 1.0;
        };
        let Some(fr) = self.frames.get(path) else {
            return 1.0;
        };
        let (vw, vh) = (self.view_bounds.2.max(1.0), self.view_bounds.3.max(1.0));
        let (iw, ih) = (fr.width as f32, fr.height as f32);
        match self.zoom {
            Zoom::Fit => fit_scale(vw, vh, iw, ih),
            Zoom::Fill => (vw / iw).max(vh / ih),
            Zoom::Actual => 1.0,
            Zoom::Custom(z) => z,
        }
    }

    pub fn zoom_percent_label(&self) -> String {
        format!("{:.0}%", self.current_scale() * 100.0)
    }

    pub fn can_pan(&self) -> bool {
        if !matches!(self.zoom, Zoom::Fit) {
            return true;
        }
        let Some(path) = self.current() else {
            return false;
        };
        let Some(fr) = self.frames.get(path) else {
            return false;
        };
        let scale = self.current_scale();
        let dw = fr.width as f32 * scale;
        let dh = fr.height as f32 * scale;
        dw > self.view_bounds.2 + 1.0 || dh > self.view_bounds.3 + 1.0
    }

    pub fn zoom_by(&mut self, factor: f32, cx: &mut Context<Self>) {
        let cur = self.current_scale();
        self.zoom = Zoom::Custom((cur * factor).clamp(0.05, 32.0));
        cx.notify();
    }

    fn push_undo(&mut self) {
        if let Some(img) = self.working.clone().or_else(|| self.current_dynamic()) {
            self.undo.push(img);
            self.redo.clear();
        }
    }

    fn current_dynamic(&self) -> Option<DynamicImage> {
        let path = self.current()?;
        let frame = self.frames.get(path)?;
        Some(DynamicImage::ImageRgba8((*frame.rgba).clone()))
    }

    fn commit_working(&mut self, img: DynamicImage, cx: &mut Context<Self>) {
        if let Ok(frame) = decode::frame_from_dynamic(img.clone()) {
            if let Some(path) = self.current().map(|p| p.to_path_buf()) {
                self.frames.insert(path, Arc::new(frame));
            }
        }
        self.working = Some(img);
        self.mark_dirty();
        self.refresh_info();
        cx.notify();
    }

    pub fn mark_dirty(&mut self) {
        self.dirty = true;
        if self.edit_path.is_none() {
            self.edit_path = self.current().map(|p| p.to_path_buf());
        }
    }

    pub fn start_crop(&mut self, cx: &mut Context<Self>) {
        self.tool = Tool::Crop;
        self.crop = Some((0.1, 0.1, 0.8, 0.8));
        self.mode = Mode::View;
        self.side_tab = SideTab::Ops;
        cx.notify();
    }

    pub fn apply_crop(&mut self, cx: &mut Context<Self>) {
        let Some((x, y, w, h)) = self.crop else {
            return;
        };
        if w < 0.01 || h < 0.01 {
            return;
        }
        let Some(src) = self.working.clone().or_else(|| self.current_dynamic()) else {
            return;
        };
        let (iw, ih) = (src.width() as f32, src.height() as f32);
        self.push_undo();
        let img = edit::crop(
            &src,
            (x * iw) as u32,
            (y * ih) as u32,
            (w * iw).round() as u32,
            (h * ih).round() as u32,
        );
        self.tool = Tool::None;
        self.crop = None;
        self.commit_working(img, cx);
    }

    pub fn apply_op(&mut self, op: Op, cx: &mut Context<Self>) {
        let Some(src) = self.working.clone().or_else(|| self.current_dynamic()) else {
            return;
        };
        self.push_undo();
        self.commit_working(edit::apply_op(&src, op), cx);
    }

    pub fn undo(&mut self, cx: &mut Context<Self>) {
        if let Some(prev) = self.undo.pop() {
            if let Some(cur) = self.working.clone().or_else(|| self.current_dynamic()) {
                self.redo.push(cur);
            }
            self.commit_working(prev, cx);
            self.dirty = !self.undo.is_empty();
            if !self.dirty {
                self.edit_path = None;
            }
        }
    }

    pub fn redo(&mut self, cx: &mut Context<Self>) {
        if let Some(next) = self.redo.pop() {
            if let Some(cur) = self.working.clone().or_else(|| self.current_dynamic()) {
                self.undo.push(cur);
            }
            self.commit_working(next, cx);
        }
    }

    pub fn save(&mut self, cx: &mut Context<Self>) {
        let Some(path) = self
            .edit_path
            .clone()
            .or_else(|| self.current().map(|p| p.to_path_buf()))
        else {
            return;
        };
        let Some(img) = self.working.clone().or_else(|| self.current_dynamic()) else {
            return;
        };
        let painted = edit::paint_annos(&img, &self.annos);
        match edit::save(&painted, &path) {
            Ok(()) => {
                self.dirty = false;
                self.edit_path = None;
                self.annos.clear();
                self.working = None;
                self.status = format!("Saved {}", path.display());
                self.thumbs.remove(&path);
                self.thumb_ready.remove(&path);
                if let Ok(frame) = decode::frame_from_dynamic(painted) {
                    self.frames.insert(path, Arc::new(frame));
                }
                self.queue_nearby_thumbs(cx);
            }
            Err(e) => self.status = format!("Save failed: {e}. Try Save as PNG."),
        }
        cx.notify();
    }

    pub fn save_as(&mut self, dest: PathBuf, cx: &mut Context<Self>) {
        let Some(img) = self.working.clone().or_else(|| self.current_dynamic()) else {
            return;
        };
        let painted = edit::paint_annos(&img, &self.annos);
        match edit::save(&painted, &dest) {
            Ok(()) => {
                self.dirty = false;
                self.edit_path = None;
                self.open_path_now(&dest, cx);
            }
            Err(e) => self.status = format!("Save failed: {e}"),
        }
        cx.notify();
    }

    pub fn apply_resize(&mut self, w: u32, h: u32, cx: &mut Context<Self>) {
        let Some(src) = self.working.clone().or_else(|| self.current_dynamic()) else {
            return;
        };
        self.push_undo();
        self.commit_working(edit::resize(&src, w, h), cx);
    }

    pub fn trash_current(&mut self, cx: &mut Context<Self>) {
        self.remove_paths(false, cx);
    }

    pub fn delete_current(&mut self, cx: &mut Context<Self>) {
        self.remove_paths(true, cx);
    }

    fn remove_paths(&mut self, permanent: bool, cx: &mut Context<Self>) {
        let paths = self.action_paths();
        if paths.is_empty() {
            return;
        }
        let stay_browse = self.mode == Mode::Browse;
        let mut removed = 0usize;
        for path in &paths {
            let ok = if permanent {
                files::delete_permanent(path).is_ok()
            } else {
                files::trash(path).is_ok()
            };
            if ok {
                self.frames.remove(path);
                removed += 1;
            }
        }
        if removed == 0 {
            self.status = "Could not move to trash".into();
            cx.notify();
            return;
        }
        if self
            .edit_path
            .as_ref()
            .is_some_and(|path| paths.iter().any(|removed| removed == path) && !path.exists())
        {
            self.discard_edits();
        }
        let folder = self.folder.clone();
        self.load_folder(&folder, cx);
        if stay_browse || self.media.is_empty() {
            self.mode = Mode::Browse;
        } else if self.dirty {
            self.restore_edit_index();
            self.mode = Mode::View;
        } else {
            self.show_current(cx);
        }
        self.status = if permanent {
            format!("Deleted {removed}")
        } else {
            format!("Moved {removed} to trash")
        };
        cx.notify();
    }

    pub fn toggle_fullscreen(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let leaving = window.is_fullscreen();
        window.toggle_fullscreen();
        self.fullscreen = window.is_fullscreen();
        if leaving && !window.is_maximized() {
            window.zoom_window();
        }
        cx.notify();
    }

    pub fn expand_folder(&mut self, path: PathBuf) {
        if self.expanded.contains(&path) {
            self.expanded.remove(&path);
            return;
        }
        self.reveal_one(&path);
    }

    fn reveal_one(&mut self, path: &Path) {
        let kids = folder::list_dir(path)
            .into_iter()
            .filter(|e| e.is_dir)
            .map(|e| e.path)
            .collect();
        self.folder_children.insert(path.to_path_buf(), kids);
        self.expanded.insert(path.to_path_buf());
    }

    pub fn reveal_folder(&mut self, path: &Path) {
        let mut chain = Vec::new();
        let mut current = path.to_path_buf();
        loop {
            chain.push(current.clone());
            match current.parent() {
                Some(parent) if parent != current => current = parent.to_path_buf(),
                _ => break,
            }
        }
        for folder in chain.into_iter().rev() {
            self.reveal_one(&folder);
        }
    }

    pub fn start_ticker(&mut self, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| loop {
            cx.background_executor().timer(Duration::from_millis(80)).await;
            let keep = this.update(cx, |this, cx| {
                let mut dirty = false;
                if this.slideshow && this.mode == Mode::View {
                    if this.dirty {
                        this.slideshow = false;
                        this.status = "Slideshow stopped because this picture has unsaved changes".into();
                        dirty = true;
                    } else if this.last_slide.elapsed() >= Duration::from_secs_f32(this.slideshow_secs.max(0.5)) {
                        this.last_slide = Instant::now();
                        if this.slideshow_random && !this.media.is_empty() {
                            this.index = (this.index + 1 + (this.media.len() / 3)) % this.media.len();
                            this.show_current(cx);
                        } else if this.index + 1 < this.media.len() || this.slideshow_loop {
                            let n = this.media.len();
                            this.index = (this.index + 1) % n;
                            this.show_current(cx);
                        } else {
                            this.slideshow = false;
                        }
                        dirty = true;
                    }
                }
                if this.video_playing {
                    if let Some(path) = this.current().map(|p| p.to_path_buf()) {
                        if is_video(&path) && this.last_video.elapsed() >= Duration::from_millis(80) {
                            this.last_video = Instant::now();
                            this.video_pos += 0.08;
                            if this.video_dur > 0.0 && this.video_pos >= this.video_dur {
                                this.video_pos = 0.0;
                            }
                            let pos = this.video_pos;
                            this.loading.remove(&path);
                            this.frames.remove(&path);
                            this.request_video_frame(path, pos, cx);
                            dirty = true;
                        }
                    }
                }
                if dirty {
                    cx.notify();
                }
                true
            });
            if keep.is_err() {
                break;
            }
        })
        .detach();
    }

    fn request_video_frame(&mut self, path: PathBuf, seconds: f32, cx: &mut Context<Self>) {
        if self.loading.contains(&path) {
            return;
        }
        self.loading.insert(path.clone());
        cx.spawn(async move |this, cx| {
            let decoded = cx
                .background_executor()
                .spawn({
                    let path = path.clone();
                    async move { decode::video_frame(&path, seconds) }
                })
                .await;
            this.update(cx, |this, cx| {
                this.loading.remove(&path);
                if let Ok(frame) = decoded {
                    this.frames.insert(path, Arc::new(frame));
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    pub fn print_current(&mut self, cx: &mut Context<Self>) {
        if let Some(path) = self.current() {
            match files::print_file(path) {
                Ok(()) => self.status = "Sent to printer".into(),
                Err(e) => self.status = format!("Print failed: {e}"),
            }
            cx.notify();
        }
    }

    pub fn rate(&mut self, rating: u8, cx: &mut Context<Self>) {
        let path = if self.mode == Mode::Browse {
            self.action_paths()
                .into_iter()
                .find(|p| p.is_file())
        } else {
            self.current().map(|p| p.to_path_buf())
        };
        if let Some(path) = path {
            meta::write_rating(&path, rating);
            self.info.rating = rating;
            if self.sort == SortKey::Rating {
                self.apply_view_order();
            }
            cx.notify();
        }
    }

    pub fn mouse_norm(&self, x: f32, y: f32) -> (f32, f32) {
        let (ix, iy, iw, ih) = self.image_bounds;
        if iw > 1.0 && ih > 1.0 {
            (((x - ix) / iw).clamp(0.0, 1.0), ((y - iy) / ih).clamp(0.0, 1.0))
        } else {
            let (vx, vy, vw, vh) = self.view_bounds;
            (((x - vx) / vw.max(1.0)).clamp(0.0, 1.0), ((y - vy) / vh.max(1.0)).clamp(0.0, 1.0))
        }
    }

    pub fn dialog_insert(&mut self, s: &str) {
        let Some(dialog) = self.dialog.as_mut() else {
            return;
        };
        match self.dialog_field {
            1 => dialog.b.push_str(s),
            2 => dialog.c.push_str(s),
            _ => dialog.a.push_str(s),
        }
    }

    pub fn dialog_backspace(&mut self) {
        let Some(dialog) = self.dialog.as_mut() else {
            return;
        };
        match self.dialog_field {
            1 => {
                dialog.b.pop();
            }
            2 => {
                dialog.c.pop();
            }
            _ => {
                dialog.a.pop();
            }
        }
    }

    pub fn apply_dialog(&mut self, cx: &mut Context<Self>) {
        let Some(d) = self.dialog.take() else {
            return;
        };
        match d.kind {
            DialogKind::Resize => {
                let w = d.a.parse().unwrap_or(0);
                let h = d.b.parse().unwrap_or(0);
                self.apply_resize(w, h, cx);
            }
            DialogKind::Rename => {
                let path = self
                    .menu
                    .as_ref()
                    .map(|m| m.path.clone())
                    .or_else(|| self.action_paths().into_iter().next())
                    .or_else(|| self.current().map(|p| p.to_path_buf()));
                if let Some(path) = path {
                    if let Ok(dest) = files::rename(&path, &d.a) {
                        let folder = self.folder.clone();
                        let browse = self.mode == Mode::Browse;
                        self.load_folder(&folder, cx);
                        if browse {
                            self.mode = Mode::Browse;
                            self.selected.insert(dest.clone());
                            self.select_anchor = Some(dest);
                        } else {
                            self.open_path(&dest, cx);
                        }
                    }
                }
            }
            DialogKind::NewFolder => {
                let _ = files::new_folder(&self.folder, &d.a);
                self.load_folder(&self.folder.clone(), cx);
            }
            DialogKind::SaveAs => {
                self.save_as(PathBuf::from(d.a), cx);
            }
            DialogKind::Unsaved => {
                self.save(cx);
                if !self.dirty {
                    self.finish_leave(cx);
                } else {
                    self.dialog = Some(d);
                }
            }
        }
        cx.notify();
    }

    pub fn cancel_dialog(&mut self, cx: &mut Context<Self>) {
        self.dialog = None;
        self.pending_leave = None;
        cx.notify();
    }

    pub fn discard_unsaved(&mut self, cx: &mut Context<Self>) {
        self.dialog = None;
        self.discard_edits();
        self.finish_leave(cx);
    }

    fn finish_leave(&mut self, cx: &mut Context<Self>) {
        let Some(pending) = self.pending_leave.take() else {
            cx.notify();
            return;
        };
        match pending {
            PendingLeave::Show(index) => self.jump_to(index, cx),
            PendingLeave::Open(path) => self.open_path_now(&path, cx),
            PendingLeave::Start => {
                self.mode = Mode::Start;
                self.slideshow = false;
                cx.notify();
            }
        }
    }

    fn ask_unsaved(&mut self, pending: PendingLeave, cx: &mut Context<Self>) {
        self.slideshow = false;
        self.pending_leave = Some(pending);
        self.dialog = Some(Dialog {
            kind: DialogKind::Unsaved,
            a: String::new(),
            b: String::new(),
            c: String::new(),
        });
        cx.notify();
    }

    fn discard_edits(&mut self) {
        if let Some(path) = self
            .edit_path
            .clone()
            .or_else(|| self.current().map(|p| p.to_path_buf()))
        {
            self.frames.remove(&path);
            self.thumbs.remove(&path);
            self.thumb_ready.remove(&path);
            self.loading.remove(&path);
        }
        self.dirty = false;
        self.edit_path = None;
        self.working = None;
        self.undo.clear();
        self.redo.clear();
        self.annos.clear();
        self.tool = Tool::None;
        self.crop = None;
    }

    fn same_edit(&self, path: &Path) -> bool {
        if let Some(edit) = self.edit_path.as_deref() {
            return edit == path;
        }
        self.current() == Some(path)
    }

    fn edit_index(&self) -> Option<usize> {
        let path = self.edit_path.as_ref()?;
        self.media.iter().position(|p| p == path)
    }

    fn restore_edit_index(&mut self) {
        if let Some(index) = self.edit_index() {
            self.index = index;
        }
    }

    pub fn save_as_dialog(&mut self, cx: &mut Context<Self>) {
        let dir = self.folder.clone();
        let name = self
            .current()
            .and_then(|p| p.file_name())
            .map(|n| n.to_string_lossy().into_owned());
        let rx = cx.prompt_for_new_path(&dir, name.as_deref());
        cx.spawn(async move |this, cx| {
            if let Ok(Ok(Some(path))) = rx.await {
                this.update(cx, |this, cx| this.save_as(path, cx)).ok();
            }
        })
        .detach();
    }

    pub fn copy_dialog(&mut self, cx: &mut Context<Self>) {
        self.transfer_dialog(Transfer::Copy, cx);
    }

    pub fn move_dialog(&mut self, cx: &mut Context<Self>) {
        self.transfer_dialog(Transfer::Move, cx);
    }

    pub fn link_dialog(&mut self, cx: &mut Context<Self>) {
        self.transfer_dialog(Transfer::Link, cx);
    }

    pub fn open_with(&mut self, cx: &mut Context<Self>) {
        if let Some(path) = self.action_paths().into_iter().next() {
            match files::open_with(&path) {
                Ok(()) => self.status = "Opened with another app".into(),
                Err(e) => self.status = format!("Open failed: {e}"),
            }
            cx.notify();
        }
    }

    pub fn open_containing(&mut self, cx: &mut Context<Self>) {
        if let Some(path) = self.action_paths().into_iter().next() {
            match files::open_containing(&path) {
                Ok(()) => self.status = "Opened containing folder".into(),
                Err(e) => self.status = format!("Open folder failed: {e}"),
            }
            cx.notify();
        }
    }

    pub fn show_properties(&mut self, cx: &mut Context<Self>) {
        if let Some(path) = self.action_paths().into_iter().next() {
            match files::show_properties(&path) {
                Ok(()) => self.status = "Opened properties".into(),
                Err(e) => self.status = format!("Properties failed: {e}"),
            }
            cx.notify();
        }
    }

    pub fn rename_dialog(&mut self, cx: &mut Context<Self>) {
        let name = self
            .action_paths()
            .into_iter()
            .next()
            .and_then(|p| p.file_name().map(|n| n.to_string_lossy().into_owned()))
            .unwrap_or_else(|| self.info.name.clone());
        self.dialog = Some(Dialog {
            kind: DialogKind::Rename,
            a: name,
            b: String::new(),
            c: String::new(),
        });
        self.dialog_field = 0;
        self.menu = None;
        cx.notify();
    }

    fn transfer_dialog(&mut self, kind: Transfer, cx: &mut Context<Self>) {
        let sources = self.action_paths();
        if sources.is_empty() {
            return;
        }
        self.menu = None;
        let prompt = match kind {
            Transfer::Copy => "Copy To",
            Transfer::Move => "Move To",
            Transfer::Link => "Link To",
        };
        let rx = cx.prompt_for_paths(PathPromptOptions {
            files: false,
            directories: true,
            multiple: false,
            prompt: Some(prompt.into()),
        });
        cx.spawn(async move |this, cx| {
            if let Ok(Ok(Some(paths))) = rx.await {
                if let Some(dest) = paths.into_iter().next() {
                    this.update(cx, |this, cx| {
                        let mut ok = 0usize;
                        let mut last = None;
                        let mut err = None;
                        for src in &sources {
                            let result = match kind {
                                Transfer::Copy => files::copy_to(src, &dest),
                                Transfer::Move => files::move_to(src, &dest),
                                Transfer::Link => files::link_to(src, &dest),
                            };
                            match result {
                                Ok(p) => {
                                    ok += 1;
                                    last = Some(p);
                                    if kind == Transfer::Move {
                                        this.frames.remove(src);
                                    }
                                }
                                Err(e) => err = Some(e.to_string()),
                            }
                        }
                        let verb = match kind {
                            Transfer::Copy => "Copied",
                            Transfer::Move => "Moved",
                            Transfer::Link => "Linked",
                        };
                        if let Some(e) = err {
                            this.status = format!("File action failed: {e}");
                        } else if let Some(p) = last {
                            this.status = if ok == 1 {
                                format!("{verb} to {}", p.display())
                            } else {
                                format!("{verb} {ok} items")
                            };
                        }
                        if kind == Transfer::Move {
                            if this
                                .edit_path
                                .as_ref()
                                .is_some_and(|path| !path.exists())
                            {
                                this.discard_edits();
                            }
                            let stay_browse = this.mode == Mode::Browse;
                            this.load_folder(&this.folder.clone(), cx);
                            if stay_browse || this.media.is_empty() {
                                this.mode = Mode::Browse;
                            } else if this.dirty {
                                this.restore_edit_index();
                                this.mode = Mode::View;
                            } else {
                                this.show_current(cx);
                            }
                        }
                        cx.notify();
                    })
                    .ok();
                }
            }
        })
        .detach();
    }

    pub fn import_dialog(&mut self, cx: &mut Context<Self>) {
        let rx = cx.prompt_for_paths(PathPromptOptions {
            files: false,
            directories: true,
            multiple: false,
            prompt: Some("Import from folder".into()),
        });
        cx.spawn(async move |this, cx| {
            if let Ok(Ok(Some(paths))) = rx.await {
                if let Some(src) = paths.into_iter().next() {
                    this.update(cx, |this, cx| {
                        match files::import_folder(&src) {
                            Ok(dest) => {
                                this.status = format!("Imported into {}", dest.display());
                                this.open_path(&dest, cx);
                            }
                            Err(e) => this.status = format!("Import failed: {e}"),
                        }
                        cx.notify();
                    })
                    .ok();
                }
            }
        })
        .detach();
    }

}

/// Fit the image in the viewport without enlarging past 100%.
pub fn fit_scale(vw: f32, vh: f32, iw: f32, ih: f32) -> f32 {
    (vw / iw.max(1.0)).min(vh / ih.max(1.0)).min(1.0)
}

