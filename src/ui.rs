//! Vela rendering.

use crate::app::{fit_scale, Anno, AnnoKind, DialogKind, Mode, SideTab, Tool, Viewer, Zoom};
use crate::brand;
use crate::folder::{self, SortKey};
use crate::icons::{self, icon};
use crate::thumbs::home_dir;
use gpui::prelude::FluentBuilder;
use gpui::*;
use std::path::PathBuf;
use std::time::Duration;

const BG: u32 = 0x0b0c10;
const PANEL: u32 = 0x14151b;
const RAISED: u32 = 0x1c1e27;
const LINE: u32 = 0x2c2f3a;
const TEXT: u32 = 0xf4f5f8;
const DIM: u32 = 0x8b91a1;
const ACCENT: u32 = 0x6ea8ff;
const ACCENT_SOFT: u32 = 0x243656;
const HOVER: u32 = 0x242733;
const FOLDER: u32 = 0xf0c14d;

fn fade_in(id: impl Into<ElementId>, ms: u64) -> Animation {
    let _ = id;
    Animation::new(Duration::from_millis(ms)).with_easing(ease_out_quint())
}

fn icon_btn(id: &'static str, data: &'static [u8], active: bool) -> Stateful<Div> {
    div()
        .id(id)
        .w(px(36.))
        .h(px(36.))
        .rounded_lg()
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .when(active, |d| d.bg(rgb(ACCENT_SOFT)))
        .hover(|s| s.bg(rgb(HOVER)))
        .child(icon(data, 16., if active { ACCENT } else { TEXT }))
}

fn labeled_btn(id: &'static str, data: &'static [u8], label: &'static str, active: bool) -> Stateful<Div> {
    div()
        .id(id)
        .h(px(36.))
        .px_2()
        .rounded_lg()
        .flex()
        .items_center()
        .gap_2()
        .cursor_pointer()
        .when(active, |d| d.bg(rgb(ACCENT_SOFT)))
        .hover(|s| s.bg(rgb(HOVER)))
        .child(icon(data, 16., if active { ACCENT } else { TEXT }))
        .child(
            div()
                .text_sm()
                .text_color(rgb(if active { ACCENT } else { TEXT }))
                .child(label),
        )
}

fn chip(id: &'static str, label: impl Into<SharedString>) -> Stateful<Div> {
    div()
        .id(id)
        .px_3()
        .h(px(30.))
        .flex()
        .items_center()
        .rounded_full()
        .cursor_pointer()
        .text_sm()
        .text_color(rgb(TEXT))
        .bg(rgb(RAISED))
        .hover(|s| s.bg(rgb(HOVER)))
        .child(label.into())
}

fn field(id: &'static str, label: &str, value: &str, active: bool) -> Stateful<Div> {
    div()
        .id(id)
        .px_3()
        .h(px(36.))
        .rounded_lg()
        .bg(rgb(0x0c0d10))
        .border_1()
        .border_color(rgb(if active { ACCENT } else { LINE }))
        .flex()
        .items_center()
        .gap_2()
        .cursor_pointer()
        .child(div().text_xs().text_color(rgb(DIM)).child(label.to_string()))
        .child(div().flex_1().child(if value.is_empty() {
            " ".to_string()
        } else {
            value.to_string()
        }))
        .when(active, |d| d.child(div().w(px(1.5)).h(px(16.)).bg(rgb(TEXT))))
}

fn section(label: &'static str) -> Div {
    div()
        .pt_2()
        .text_xs()
        .text_color(rgb(DIM))
        .child(label)
}

struct DragPreview {
    path: PathBuf,
}

impl Render for DragPreview {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .w(px(120.))
            .h(px(90.))
            .rounded_md()
            .overflow_hidden()
            .border_1()
            .border_color(rgb(ACCENT))
            .bg(rgb(PANEL))
            .child(img(self.path.clone()).size_full().object_fit(ObjectFit::Cover))
    }
}

fn file_drag(path: PathBuf) -> impl Fn(&PathBuf, Point<Pixels>, &mut Window, &mut App) -> Entity<DragPreview> {
    move |_, _, _, cx| {
        let path = path.clone();
        cx.new(|_| DragPreview { path })
    }
}

fn file_drag_payload(path: &PathBuf, _: &mut Window, _: &mut App) -> Option<ExternalDragPayload> {
    Some(ExternalDragPayload::Files(FileDragPaths::new([(
        path.clone(),
        false,
    )])))
}

fn menu_row(id: &'static str, label: &'static str) -> Stateful<Div> {
    div()
        .id(id)
        .h(px(30.))
        .px_2()
        .rounded_md()
        .flex()
        .items_center()
        .cursor_pointer()
        .text_sm()
        .hover(|s| s.bg(rgb(HOVER)))
        .child(label)
}

fn op_row(id: &'static str, data: &'static [u8], label: &'static str) -> Stateful<Div> {
    div()
        .id(id)
        .h(px(32.))
        .px_2()
        .rounded_md()
        .flex()
        .items_center()
        .gap_2()
        .cursor_pointer()
        .hover(|s| s.bg(rgb(HOVER)))
        .child(icon(data, 15., TEXT))
        .child(div().text_sm().child(label))
}

impl Viewer {
    fn toolbar(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let crumbs = if self.mode == Mode::Browse {
            folder::breadcrumbs(&self.folder)
        } else {
            Vec::new()
        };
        div()
            .h(px(48.))
            .px_3()
            .flex()
            .items_center()
            .gap_1()
            .bg(rgb(PANEL))
            .border_b_1()
            .border_color(rgb(LINE))
            .child(icon_btn("side", icons::SIDE, self.sidebar).on_click(cx.listener(|this, _, _, cx| {
                this.sidebar = !this.sidebar;
                cx.notify();
            })))
            .child(icon_btn("home", icons::HOME, self.mode == Mode::Start).on_click(
                cx.listener(|this, _, _, cx| this.go_start(cx)),
            ))
            .child(labeled_btn("browse", icons::GRID, "Browse", self.mode == Mode::Browse).on_click(
                cx.listener(|this, _, _, cx| this.go_browse(cx)),
            ))
            .child(labeled_btn("view", icons::IMAGE, "View", self.mode == Mode::View).on_click(
                cx.listener(|this, _, _, cx| this.enter_view(cx)),
            ))
            .child(div().w(px(1.)).h(px(18.)).bg(rgb(LINE)).mx_1())
            .child(icon_btn("prev", icons::PREV, false).on_click(cx.listener(|this, _, _, cx| this.go(-1, cx))))
            .child(icon_btn("next", icons::NEXT, false).on_click(cx.listener(|this, _, _, cx| this.go(1, cx))))
            .child(icon_btn("full", icons::FULL, self.fullscreen).on_click(cx.listener(
                |this, _, window, cx| this.toggle_fullscreen(window, cx),
            )))
            .child(
                div()
                    .flex_1()
                    .overflow_hidden()
                    .px_3()
                    .flex()
                    .items_center()
                    .gap_1()
                    .children(crumbs.into_iter().enumerate().flat_map(|(i, (name, path))| {
                        let last = path == self.folder;
                        let mut parts = Vec::new();
                        if i > 0 {
                            parts.push(
                                div()
                                    .text_sm()
                                    .text_color(rgb(DIM))
                                    .child("›")
                                    .into_any_element(),
                            );
                        }
                        parts.push(
                            div()
                                .id(("crumb", i))
                                .px_1()
                                .rounded_md()
                                .text_sm()
                                .cursor_pointer()
                                .text_color(rgb(if last { TEXT } else { DIM }))
                                .hover(|s| s.bg(rgb(HOVER)).text_color(rgb(TEXT)))
                                .child(name)
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.open_path(&path, cx);
                                }))
                                .into_any_element(),
                        );
                        parts
                    })),
            )
            .when(!self.status.is_empty(), |d| {
                d.child(
                    div()
                        .px_2()
                        .py_1()
                        .rounded_full()
                        .bg(rgb(RAISED))
                        .text_xs()
                        .text_color(rgb(DIM))
                        .child(self.status.clone()),
                )
            })
    }

    fn start_page(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        let recents = self.recents.clone();
        for path in &recents {
            self.ensure_thumb(path, cx);
        }
        let places = [
            ("Pictures", "Your photo library", folder::pictures_dir(), icons::IMAGE),
            (
                "Screenshots",
                "Captured screens",
                home_dir().join("Pictures/Screenshots"),
                icons::CAMERA,
            ),
            ("Pix", "Saved pictures", home_dir().join("Pictures/Pix"), icons::SPARK),
            ("Home", "Home folder", home_dir(), icons::HOME),
        ];
        for (name, _, path, _) in &places {
            if *name != "Home" {
                self.ensure_folder_cover(path, cx);
            }
        }
        div()
            .id("start")
            .flex_1()
            .p_8()
            .overflow_y_scroll()
            .flex()
            .flex_col()
            .gap_6()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_4()
                    .child(
                        img(brand::logo_path())
                            .w(px(72.))
                            .h(px(72.))
                            .rounded_xl(),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_2()
                            .child(div().text_3xl().child(brand::NAME))
                            .child(
                                div()
                                    .text_color(rgb(DIM))
                                    .child("Browse a folder, open a recent image, or import from a camera."),
                            ),
                    ),
            )
            .child(
                div().flex().flex_wrap().gap_3().children(places.into_iter().enumerate().map(
                    |(i, (name, hint, path, glyph))| {
                        let cover = self.folder_cover(&path);
                        let open = path.clone();
                        div()
                            .id(("place", i))
                            .w(px(228.))
                            .rounded_xl()
                            .bg(rgb(RAISED))
                            .border_1()
                            .border_color(rgb(LINE))
                            .overflow_hidden()
                            .cursor_pointer()
                            .hover(|s| s.border_color(rgb(ACCENT)))
                            .on_click(cx.listener(move |this, _, _, cx| this.open_path(&open, cx)))
                            .child(
                                div()
                                    .h(px(132.))
                                    .w_full()
                                    .bg(rgb(0x0c0d10))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .when_some(cover, |d, p| {
                                        d.child(img(p).size_full().object_fit(ObjectFit::Cover))
                                    })
                                    .when(self.folder_cover(&path).is_none(), |d| {
                                        d.child(icon(glyph, 28., ACCENT))
                                    }),
                            )
                            .child(
                                div()
                                    .p_3()
                                    .flex()
                                    .flex_col()
                                    .gap_1()
                                    .child(div().text_sm().child(name))
                                    .child(div().text_xs().text_color(rgb(DIM)).child(hint)),
                            )
                    },
                ))
                .child(
                    div()
                        .id("import-card")
                        .w(px(228.))
                        .rounded_xl()
                        .bg(rgb(RAISED))
                        .border_1()
                        .border_color(rgb(LINE))
                        .overflow_hidden()
                        .cursor_pointer()
                        .hover(|s| s.border_color(rgb(ACCENT)))
                        .on_click(cx.listener(|this, _, _, cx| this.import_dialog(cx)))
                        .child(
                            div()
                                .h(px(132.))
                                .w_full()
                                .bg(rgb(0x0c0d10))
                                .flex()
                                .items_center()
                                .justify_center()
                                .child(icon(icons::IMPORT, 28., ACCENT)),
                        )
                        .child(
                            div()
                                .p_3()
                                .flex()
                                .flex_col()
                                .gap_1()
                                .child(div().text_sm().child("Import"))
                                .child(div().text_xs().text_color(rgb(DIM)).child("Camera or phone")),
                        ),
                ),
            )
            .child(div().text_sm().text_color(rgb(DIM)).child("Recent"))
            .child(div().flex().flex_wrap().gap_3().children(recents.into_iter().enumerate().map(
                |(i, path)| {
                    let label = path
                        .file_name()
                        .map(|n| n.to_string_lossy().into_owned())
                        .unwrap_or_else(|| path.display().to_string());
                    let thumb = self.thumbs.get(&path).cloned();
                    let open = path.clone();
                    div()
                        .id(("recent", i))
                        .w(px(220.))
                        .flex()
                        .flex_col()
                        .gap_2()
                        .cursor_pointer()
                        .on_click(cx.listener(move |this, _, _, cx| this.open_path(&open, cx)))
                        .child(
                            div()
                                .h(px(132.))
                                .w(px(220.))
                                .rounded_xl()
                                .bg(rgb(0x0c0d10))
                                .border_1()
                                .border_color(rgb(LINE))
                                .overflow_hidden()
                                .when_some(thumb, |d, p| {
                                    d.child(
                                        img(p)
                                            .size_full()
                                            .object_fit(ObjectFit::Cover)
                                            .with_animation(
                                                ("recent-th", i),
                                                fade_in(("recent-th", i), 220),
                                                |el, t| el.opacity(t),
                                            ),
                                    )
                                }),
                        )
                        .child(
                            div()
                                .text_xs()
                                .overflow_hidden()
                                .whitespace_nowrap()
                                .child(label),
                        )
                },
            )))
            .with_animation(
                "start-in",
                fade_in("start-in", 240),
                |el, t| el.opacity(t),
            )
    }

    fn browse(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        let visible = self.visible_entries();
        let cols = self.browse_cols();
        let rows = visible.len().div_ceil(cols).max(1);
        let thumb = self.thumb_size;
        let hover = self.hover;
        div()
            .id("browse-page")
            .flex_1()
            .flex()
            .flex_col()
            .min_h_0()
            .relative()
            .child({
                let entity = cx.entity();
                canvas(
                    move |b, _, cx| {
                        entity.update(cx, |this, cx| {
                            let w = f32::from(b.size.width);
                            if (this.browse_w - w).abs() > 1.0 {
                                this.browse_w = w;
                                cx.notify();
                            }
                        });
                    },
                    |_, _, _, _| {},
                )
                .absolute()
                .size_full()
            })
            .child(
                uniform_list(
                    "browse",
                    rows,
                    cx.processor(move |this: &mut Self, range: std::ops::Range<usize>, _w, cx| {
                        let visible = this.visible_entries();
                        let cols = this.browse_cols();
                        let prefetch_end = (range.end + 3).min(rows);
                        for row in range.start..prefetch_end {
                            for col in 0..cols {
                                let vis = row * cols + col;
                                let Some((_, entry)) = visible.get(vis) else { continue };
                                if entry.is_image || entry.is_video {
                                    this.ensure_thumb(&entry.path, cx);
                                } else if entry.is_dir {
                                    this.ensure_folder_cover(&entry.path, cx);
                                }
                            }
                        }
                        let mut out = Vec::new();
                        for row in range {
                            let mut line = div().flex().gap_3().px_4().py_2();
                            for col in 0..cols {
                                let vis = row * cols + col;
                                let Some((_, entry)) = visible.get(vis) else { continue };
                                let path = entry.path.clone();
                                if entry.is_image || entry.is_video {
                                    this.ensure_thumb(&path, cx);
                                } else if entry.is_dir {
                                    this.ensure_folder_cover(&path, cx);
                                }
                                let name = entry.name.clone();
                                let is_dir = entry.is_dir;
                                let thumb_path = if is_dir {
                                    this.folder_cover(&path)
                                } else {
                                    this.thumbs.get(&path).cloned()
                                };
                                let hovered = hover == Some(vis);
                                let selected = this.selected.contains(&path);
                                line = line.child(
                                    div()
                                        .id(("cell", vis))
                                        .w(px(thumb))
                                        .flex_none()
                                        .flex()
                                        .flex_col()
                                        .gap_2()
                                        .cursor_pointer()
                                        .on_hover(cx.listener(move |this, hovered: &bool, _, cx| {
                                            if *hovered {
                                                this.hover = Some(vis);
                                            } else if this.hover == Some(vis) {
                                                this.hover = None;
                                            }
                                            cx.notify();
                                        }))
                                        .on_click(cx.listener(move |this, e: &ClickEvent, _, cx| {
                                            this.filter_focus = false;
                                            if e.click_count() >= 2 {
                                                this.open_visible(vis, cx);
                                            } else {
                                                let mods = e.modifiers();
                                                this.select_visible(vis, mods.control, mods.shift, cx);
                                            }
                                        }))
                                        .on_aux_click(cx.listener(move |this, e: &ClickEvent, _, cx| {
                                            if e.is_right_click() {
                                                let pos = e.position();
                                                this.open_menu(vis, f32::from(pos.x), f32::from(pos.y), cx);
                                            }
                                        }))
                                        .child(
                                            div()
                                                .relative()
                                                .h(px(thumb * 0.78))
                                                .w(px(thumb))
                                                .rounded_xl()
                                                .bg(rgb(if selected { ACCENT_SOFT } else { 0x0c0d10 }))
                                                .border_1()
                                                .border_color(rgb(if hovered || selected { ACCENT } else { LINE }))
                                                .overflow_hidden()
                                                .flex()
                                                .items_center()
                                                .justify_center()
                                                .when_some(thumb_path, |d, tp| {
                                                    d.child(
                                                        img(tp)
                                                            .size_full()
                                                            .object_fit(ObjectFit::Cover)
                                                            .with_animation(
                                                                ("cell-th", vis),
                                                                fade_in(("cell-th", vis), 200),
                                                                |el, t| el.opacity(t),
                                                            ),
                                                    )
                                                })
                                                .when(is_dir && this.folder_cover(&path).is_none(), |d| {
                                                    d.child(icon(icons::FOLDER, 28., FOLDER))
                                                })
                                                .when(!is_dir && this.thumbs.get(&path).is_none(), |d| {
                                                    d.child(
                                                        div()
                                                            .text_color(rgb(DIM))
                                                            .child("…")
                                                            .with_animation(
                                                                ("cell-wait", vis),
                                                                Animation::new(Duration::from_millis(900))
                                                                    .repeat()
                                                                    .with_easing(pulsating_between(0.35, 1.0)),
                                                                |el, t| el.opacity(t),
                                                            ),
                                                    )
                                                })
                                                .when(is_dir, |d| {
                                                    d.child(
                                                        div()
                                                            .absolute()
                                                            .top(px(8.))
                                                            .left(px(8.))
                                                            .px_2()
                                                            .h(px(22.))
                                                            .rounded_full()
                                                            .bg(rgba(0x0b0c10cc))
                                                            .flex()
                                                            .items_center()
                                                            .gap_1()
                                                            .child(icon(icons::FOLDER, 12., FOLDER))
                                                            .child(
                                                                div()
                                                                    .text_xs()
                                                                    .text_color(rgb(TEXT))
                                                                    .child("Folder"),
                                                            ),
                                                    )
                                                }),
                                        )
                                        .child(
                                            div()
                                                .text_xs()
                                                .overflow_hidden()
                                                .whitespace_nowrap()
                                                .text_color(rgb(if hovered || selected { TEXT } else { DIM }))
                                                .child(name),
                                        ),
                                );
                            }
                            out.push(line);
                        }
                        out
                    }),
                )
                .flex_1(),
            )
            .child(
                div()
                    .h(px(48.))
                    .px_4()
                    .flex()
                    .items_center()
                    .gap_3()
                    .bg(rgb(PANEL))
                    .border_t_1()
                    .border_color(rgb(LINE))
                    .child(
                        div()
                            .id("filter")
                            .px_3()
                            .h(px(32.))
                            .w(px(240.))
                            .rounded_full()
                            .bg(rgb(0x0c0d10))
                            .border_1()
                            .border_color(rgb(if self.filter_focus { ACCENT } else { LINE }))
                            .flex()
                            .items_center()
                            .gap_2()
                            .cursor_pointer()
                            .child(icon(icons::SEARCH, 14., DIM))
                            .child(
                                div()
                                    .text_sm()
                                    .text_color(rgb(if self.filter.is_empty() && !self.filter_focus {
                                        DIM
                                    } else {
                                        TEXT
                                    }))
                                    .child(if self.filter.is_empty() && !self.filter_focus {
                                        "Filter".to_string()
                                    } else if self.filter_focus {
                                        format!("{}|", self.filter)
                                    } else {
                                        self.filter.clone()
                                    }),
                            )
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.filter_focus = true;
                                cx.notify();
                            })),
                    )
                    .child(chip("smaller", "−").on_click(cx.listener(|this, _, _, cx| {
                        this.thumb_size = (this.thumb_size - 16.0).clamp(80.0, 280.0);
                        cx.notify();
                    })))
                    .child(
                        div()
                            .id("thumb-slider")
                            .relative()
                            .w(px(140.))
                            .h(px(8.))
                            .rounded_full()
                            .bg(rgb(0x0c0d10))
                            .cursor_pointer()
                            .child({
                                let entity = cx.entity();
                                canvas(
                                    move |b, _, cx| {
                                        entity.update(cx, |this, _| {
                                            this.slider_x = f32::from(b.origin.x);
                                        });
                                    },
                                    |_, _, _, _| {},
                                )
                                .absolute()
                                .size_full()
                            })
                            .child(
                                div()
                                    .h_full()
                                    .rounded_full()
                                    .bg(rgb(ACCENT))
                                    .w(relative(((self.thumb_size - 80.0) / 200.0).clamp(0.05, 1.0))),
                            )
                            .on_mouse_down(MouseButton::Left, cx.listener(|this, e: &MouseDownEvent, _, cx| {
                                let x = f32::from(e.position.x);
                                let t = ((x - this.slider_x) / 140.0).clamp(0.0, 1.0);
                                this.thumb_size = 80.0 + t * 200.0;
                                cx.notify();
                            })),
                    )
                    .child(chip("bigger", "+").on_click(cx.listener(|this, _, _, cx| {
                        this.thumb_size = (this.thumb_size + 16.0).clamp(80.0, 280.0);
                        cx.notify();
                    })))
                    .child(div().w(px(1.)).h(px(18.)).bg(rgb(LINE)).mx_1())
                    .children([SortKey::Name, SortKey::Date, SortKey::Size, SortKey::Rating].into_iter().map(
                        |key| {
                            let active = self.sort == key;
                            let label = if active && self.sort_desc {
                                format!("{} ↓", key.label())
                            } else if active {
                                format!("{} ↑", key.label())
                            } else {
                                key.label().to_string()
                            };
                            chip(
                                match key {
                                    SortKey::Name => "sort-name",
                                    SortKey::Date => "sort-date",
                                    SortKey::Size => "sort-size",
                                    SortKey::Rating => "sort-rating",
                                },
                                label,
                            )
                            .when(active, |d| d.bg(rgb(ACCENT_SOFT)).text_color(rgb(ACCENT)))
                            .on_click(cx.listener(move |this, _, _, cx| this.set_sort(key, cx)))
                        },
                    ))
                    .child(div().flex_1())
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgb(DIM))
                            .child(if self.selected.len() > 1 {
                                format!("{} selected", self.selected.len())
                            } else {
                                format!("{} shown", visible.len())
                            }),
                    ),
            )
            .with_animation(
                "browse-in",
                fade_in("browse-in", 220),
                |el, t| el.opacity(t),
            )
    }

    fn image_view(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        let frame = self.current().and_then(|p| self.frames.get(p).cloned());
        let zoom = self.zoom;
        let pan = self.pan;
        let bounds = self.view_bounds;
        let crop = self.crop;
        let bird = self.birdseye && matches!(self.zoom, Zoom::Custom(z) if z > 1.0);
        let compare = self.compare.clone();
        let shot = self.index;

        if let Some(fr) = frame.as_ref() {
            let (vw, vh) = (bounds.2.max(1.0), bounds.3.max(1.0));
            let (iw, ih) = (fr.width as f32, fr.height as f32);
            let scale = match zoom {
                Zoom::Fit => fit_scale(vw, vh, iw, ih),
                Zoom::Fill => (vw / iw).max(vh / ih),
                Zoom::Actual => 1.0,
                Zoom::Custom(z) => z,
            };
            let dw = iw * scale;
            let dh = ih * scale;
            let pan = if matches!(zoom, Zoom::Fit) { (0.0, 0.0) } else { pan };
            let left = (vw - dw) / 2.0 + pan.0;
            let top = (vh - dh) / 2.0 + pan.1;
            self.image_bounds = (bounds.0 + left, bounds.1 + top, dw, dh);
        }

        let image_bounds = self.image_bounds;
        let canvas = div()
            .id("canvas")
            .flex_1()
            .min_w_0()
            .w_full()
            .relative()
            .overflow_hidden()
            .bg(rgb(if self.spotlight { 0x050506 } else { 0x242424 }))
            .on_scroll(cx.listener(|this, e: &ScrollEvent, _, cx| {
                let dy = f32::from(e.delta.pixel_delta(px(20.)).y);
                if dy.abs() <= 0.0 {
                    return;
                }
                if e.modifiers.control {
                    this.zoom_by(if dy > 0.0 { 1.1 } else { 0.9 }, cx);
                } else {
                    this.wheel_browse(dy, cx);
                }
            }))
            .when_some(
                self.current()
                    .map(|p| p.to_path_buf())
                    .filter(|_| !self.can_pan() && self.tool == Tool::None),
                |d, path| {
                    d.on_drag(path.clone(), file_drag(path))
                        .external_drag_payload(file_drag_payload)
                },
            )
            .on_mouse_down(MouseButton::Left, cx.listener(|this, e: &MouseDownEvent, _, cx| {
                this.drag = Some((f32::from(e.position.x), f32::from(e.position.y)));
                if this.tool == Tool::Annotate && this.anno_kind == AnnoKind::Text {
                    let (nx, ny) = this.mouse_norm(f32::from(e.position.x), f32::from(e.position.y));
                    this.pending_text.clear();
                    this.crop = Some((nx, ny, 0.0, 0.0));
                }
                cx.notify();
            }))
            .on_mouse_move(cx.listener(|this, e: &MouseMoveEvent, _, cx| {
                if let Some((sx, sy)) = this.drag {
                    let x = f32::from(e.position.x);
                    let y = f32::from(e.position.y);
                    if this.tool == Tool::Crop {
                        let (nx, ny) = this.mouse_norm(x, y);
                        let (sxn, syn) = this.mouse_norm(sx, sy);
                        this.crop = Some((
                            sxn.min(nx),
                            syn.min(ny),
                            (nx - sxn).abs().max(0.01),
                            (ny - syn).abs().max(0.01),
                        ));
                    } else if this.tool == Tool::Annotate {
                        // live drag stored until mouse up
                    } else if e.pressed_button == Some(MouseButton::Left) && this.can_pan() {
                        this.pan.0 += x - sx;
                        this.pan.1 += y - sy;
                        this.drag = Some((x, y));
                    }
                    cx.notify();
                }
            }))
            .on_mouse_up(MouseButton::Left, cx.listener(|this, e: &MouseUpEvent, _, cx| {
                if this.tool == Tool::Annotate {
                    if let Some((sx, sy)) = this.drag {
                        let (x1, y1) = this.mouse_norm(sx, sy);
                        let (x2, y2) = this.mouse_norm(f32::from(e.position.x), f32::from(e.position.y));
                        match this.anno_kind {
                            AnnoKind::Arrow => this.annos.push(Anno::Arrow { x1, y1, x2, y2 }),
                            AnnoKind::Rect => this.annos.push(Anno::Rect {
                                x: x1.min(x2),
                                y: y1.min(y2),
                                w: (x2 - x1).abs().max(0.01),
                                h: (y2 - y1).abs().max(0.01),
                            }),
                            AnnoKind::Text => {}
                        }
                        this.dirty = true;
                    }
                }
                this.drag = None;
                cx.notify();
            }))
            .child({
                let entity = cx.entity();
                canvas(
                    move |b, _, cx| {
                        entity.update(cx, |this, cx| {
                            let next = (
                                f32::from(b.origin.x),
                                f32::from(b.origin.y),
                                f32::from(b.size.width),
                                f32::from(b.size.height),
                            );
                            if this.view_bounds != next || !this.view_measured {
                                this.view_bounds = next;
                                this.view_measured = next.2 > 1.0 && next.3 > 1.0;
                                cx.notify();
                            }
                        });
                    },
                    |_, _, _, _| {},
                )
                .absolute()
                .size_full()
            });

        let mut stage = canvas;

        if compare.len() > 1 {
            let mut row = div().absolute().inset_0().flex();
            for &ix in &compare {
                if let Some(path) = self.media.get(ix) {
                    if let Some(fr) = self.frames.get(path) {
                        let fit = if self.sync_zoom {
                            ObjectFit::Contain
                        } else {
                            ObjectFit::Cover
                        };
                        row = row.child(
                            div()
                                .flex_1()
                                .h_full()
                                .child(img(fr.render.clone()).size_full().object_fit(fit)),
                        );
                    }
                }
            }
            stage = stage.child(row);
        } else if let Some(fr) = frame {
            let (iw, ih) = (fr.width as f32, fr.height as f32);
            let (vw, vh) = (bounds.2.max(1.0), bounds.3.max(1.0));
            let fit_locked = matches!(zoom, Zoom::Fit) && pan == (0.0, 0.0);
            let fill_locked = matches!(zoom, Zoom::Fill) && pan == (0.0, 0.0);
            let native_fit = fit_locked && fit_scale(vw, vh, iw, ih) >= 0.999;
            if fill_locked {
                stage = stage.child(
                    img(fr.render.clone())
                        .id(("shot", shot))
                        .absolute()
                        .top_0()
                        .left_0()
                        .size_full()
                        .object_fit(ObjectFit::Cover),
                );
            } else if native_fit || (fit_locked && !self.view_measured && iw <= vw && ih <= vh) {
                stage = stage.child(
                    div()
                        .absolute()
                        .inset_0()
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(
                            img(fr.render.clone())
                                .id(("shot", shot))
                                .w(px(iw))
                                .h(px(ih)),
                        ),
                );
            } else if (fit_locked || !self.view_measured) && !native_fit {
                stage = stage.child(
                    img(fr.render.clone())
                        .id(("shot", shot))
                        .absolute()
                        .top_0()
                        .left_0()
                        .size_full()
                        .object_fit(ObjectFit::Contain),
                );
            } else {
                let scale = match zoom {
                    Zoom::Fit => fit_scale(vw, vh, iw, ih),
                    Zoom::Fill => (vw / iw).max(vh / ih),
                    Zoom::Actual => 1.0,
                    Zoom::Custom(z) => z,
                };
                let dw = iw * scale;
                let dh = ih * scale;
                let left = (vw - dw) / 2.0 + pan.0;
                let top = (vh - dh) / 2.0 + pan.1;
                stage = stage.child(
                    img(fr.render.clone())
                        .id(("shot", shot))
                        .absolute()
                        .left(px(left))
                        .top(px(top))
                        .w(px(dw))
                        .h(px(dh)),
                );
            }
            if bird {
                stage = stage.child(
                    div()
                        .absolute()
                        .right(px(14.))
                        .bottom(px(14.))
                        .w(px(148.))
                        .h(px(104.))
                        .rounded_lg()
                        .overflow_hidden()
                        .border_1()
                        .border_color(rgb(ACCENT))
                        .bg(rgb(PANEL))
                        .child(img(fr.render.clone()).size_full().object_fit(ObjectFit::Contain)),
                );
            }
        } else {
            stage = stage.child(
                div()
                    .absolute()
                    .inset_0()
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_color(rgb(DIM))
                    .child(
                        div()
                            .child("Loading")
                            .with_animation(
                                "load-pulse",
                                Animation::new(Duration::from_millis(900))
                                    .repeat()
                                    .with_easing(pulsating_between(0.35, 1.0)),
                                |el, t| el.opacity(t),
                            ),
                    ),
            );
        }

        if let Some((x, y, w, h)) = crop {
            if self.tool == Tool::Crop && w > 0.0 && h > 0.0 {
                let (ix, iy, iw, ih) = image_bounds;
                let left = ix - bounds.0 + x * iw;
                let top = iy - bounds.1 + y * ih;
                stage = stage.child(
                    div()
                        .absolute()
                        .left(px(left))
                        .top(px(top))
                        .w(px((w * iw).max(2.0)))
                        .h(px((h * ih).max(2.0)))
                        .border_2()
                        .border_color(rgb(ACCENT))
                        .bg(rgba(0x6ea8ff22)),
                );
            }
        }

        for anno in &self.annos {
            match anno {
                Anno::Arrow { x1, y1, x2, y2 } => {
                    for i in 0..24 {
                        let t = i as f32 / 23.0;
                        let x = x1 + (x2 - x1) * t;
                        let y = y1 + (y2 - y1) * t;
                        let (ix, iy, iw, ih) = image_bounds;
                        stage = stage.child(
                            div()
                                .absolute()
                                .left(px(ix - bounds.0 + x * iw))
                                .top(px(iy - bounds.1 + y * ih))
                                .w(px(4.))
                                .h(px(4.))
                                .rounded_full()
                                .bg(rgb(0xff5d73)),
                        );
                    }
                }
                Anno::Rect { x, y, w, h } => {
                    let (ix, iy, iw, ih) = image_bounds;
                    stage = stage.child(
                        div()
                            .absolute()
                            .left(px(ix - bounds.0 + x * iw))
                            .top(px(iy - bounds.1 + y * ih))
                            .w(px((w * iw).max(2.0)))
                            .h(px((h * ih).max(2.0)))
                            .border_2()
                            .border_color(rgb(0xff5d73)),
                    );
                }
                Anno::Text { x, y, text } => {
                    let (ix, iy, iw, ih) = image_bounds;
                    stage = stage.child(
                        div()
                            .absolute()
                            .left(px(ix - bounds.0 + x * iw))
                            .top(px(iy - bounds.1 + y * ih))
                            .text_sm()
                            .text_color(rgb(0xff5d73))
                            .child(text.clone()),
                    );
                }
            }
        }

        if self.tool == Tool::Annotate && self.anno_kind == AnnoKind::Text && !self.pending_text.is_empty() {
            stage = stage.child(
                div()
                    .absolute()
                    .bottom(px(12.))
                    .left(px(12.))
                    .px_3()
                    .py_1()
                    .rounded_full()
                    .bg(rgb(PANEL))
                    .child(format!("Text: {}", self.pending_text)),
            );
        }

        if self.dirty {
            stage = stage.child(
                div()
                    .absolute()
                    .top(px(12.))
                    .left(px(12.))
                    .px_3()
                    .py_1()
                    .rounded_full()
                    .bg(rgb(0x3a2a12))
                    .child("Unsaved changes  ·  Ctrl+S to save"),
            );
        }

        if self.tool != Tool::None {
            stage = stage.child(
                div()
                    .absolute()
                    .top(px(12.))
                    .right(px(12.))
                    .px_3()
                    .py_1()
                    .rounded_full()
                    .bg(rgb(PANEL))
                    .border_1()
                    .border_color(rgb(LINE))
                    .child(match self.tool {
                        Tool::Crop => "Crop  ·  drag a rectangle, then Apply crop",
                        Tool::Annotate => "Annotate  ·  drag or type, Enter to place text",
                        Tool::None => "",
                    }),
            );
        }

        if self.tool == Tool::Crop {
            stage = stage.child(
                div()
                    .absolute()
                    .bottom(px(16.))
                    .right(px(16.))
                    .flex()
                    .gap_2()
                    .child(
                        chip("crop-apply", "Apply crop")
                            .bg(rgb(ACCENT_SOFT))
                            .text_color(rgb(ACCENT))
                            .on_click(cx.listener(|this, _, _, cx| this.apply_crop(cx))),
                    )
                    .child(chip("crop-cancel", "Cancel").on_click(cx.listener(|this, _, _, cx| {
                        this.tool = Tool::None;
                        this.crop = None;
                        cx.notify();
                    }))),
            );
        }

        stage
    }

    fn filmstrip(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        let current = self.index;
        let n = self.media.len();
        let start = current.saturating_sub(30);
        let end = (current + 31).min(n);
        let slice: Vec<(usize, PathBuf)> = self.media[start..end]
            .iter()
            .cloned()
            .enumerate()
            .map(|(i, p)| (start + i, p))
            .collect();
        for (_, path) in &slice {
            self.ensure_thumb(path, cx);
        }
        if self.film_follow != current {
            let ix = current.saturating_sub(start);
            self.film_scroll.scroll_to_item(ix);
            self.film_follow = current;
        }
        div()
            .id("film")
            .h(px(196.))
            .w_full()
            .min_w_0()
            .bg(rgb(PANEL))
            .border_t_1()
            .border_color(rgb(LINE))
            .flex()
            .items_center()
            .when(n <= 6, |d| d.justify_center())
            .gap_2()
            .px_3()
            .overflow_x_scroll()
            .track_scroll(&self.film_scroll)
            .children(slice.into_iter().map(|(i, path)| {
                let thumb = self.thumbs.get(&path).cloned();
                let active = i == current;
                let drag_path = path.clone();
                div()
                    .id(("film", i))
                    .w(px(220.))
                    .h(px(164.))
                    .flex_none()
                    .rounded_lg()
                    .overflow_hidden()
                    .cursor_pointer()
                    .border_2()
                    .border_color(rgb(if active { ACCENT } else { LINE }))
                    .bg(rgb(0x0c0d10))
                    .when_some(thumb, |d, p| {
                        d.child(
                            img(p)
                                .size_full()
                                .object_fit(ObjectFit::Cover)
                                .with_animation(
                                    ("film-th", i),
                                    fade_in(("film-th", i), 180),
                                    |el, t| el.opacity(t),
                                ),
                        )
                    })
                    .on_drag(drag_path.clone(), file_drag(drag_path))
                    .external_drag_payload(file_drag_payload)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.slideshow = false;
                        this.jump_to(i, cx);
                    }))
            }))
    }

    fn sidebar(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        let tab = self.side_tab;
        div()
            .id("sidebar")
            .w(px(280.))
            .h_full()
            .bg(rgb(PANEL))
            .border_r_1()
            .border_color(rgb(LINE))
            .flex()
            .flex_col()
            .child(
                div()
                    .flex()
                    .gap_1()
                    .p_2()
                    .child(
                        chip("tab-o", "Operations")
                            .when(tab == SideTab::Ops, |d| d.bg(rgb(ACCENT_SOFT)).text_color(rgb(ACCENT)))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.side_tab = SideTab::Ops;
                                cx.notify();
                            })),
                    )
                    .child(
                        chip("tab-f", "Folders")
                            .when(tab == SideTab::Folders, |d| d.bg(rgb(ACCENT_SOFT)).text_color(rgb(ACCENT)))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.side_tab = SideTab::Folders;
                                cx.notify();
                            })),
                    )
                    .child(
                        chip("tab-i", "Info")
                            .when(tab == SideTab::Info, |d| d.bg(rgb(ACCENT_SOFT)).text_color(rgb(ACCENT)))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.side_tab = SideTab::Info;
                                cx.notify();
                            })),
                    ),
            )
            .child(match tab {
                SideTab::Folders => self.folder_tree(cx).into_any_element(),
                SideTab::Info => self.info_panel(cx).into_any_element(),
                SideTab::Ops => self.ops_panel(cx).into_any_element(),
            })
            .with_animation(
                "side-in",
                fade_in("side-in", 200),
                |el, t| el.opacity(t),
            )
    }

    fn folder_tree(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        let mut rows = Vec::new();
        self.collect_tree(folder::pictures_dir(), 0, &mut rows);
        div()
            .id("tree")
            .flex_1()
            .overflow_y_scroll()
            .px_1()
            .children(rows.into_iter().enumerate().map(|(i, (depth, path))| {
                let name = path
                    .file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_else(|| path.display().to_string());
                let open_path = path.clone();
                let expand_path = path.clone();
                let current = path == self.folder;
                div()
                    .id(("tree", i))
                    .pl(px(10.0 + depth as f32 * 12.0))
                    .pr_2()
                    .h(px(28.))
                    .rounded_md()
                    .flex()
                    .items_center()
                    .gap_2()
                    .cursor_pointer()
                    .hover(|s| s.bg(rgb(HOVER)))
                    .when(current, |d| d.bg(rgb(ACCENT_SOFT)))
                    .child(icon(icons::FOLDER, 13., if current { ACCENT } else { FOLDER }))
                    .child(
                        div()
                            .text_sm()
                            .overflow_hidden()
                            .whitespace_nowrap()
                            .text_color(rgb(if current { TEXT } else { DIM }))
                            .child(name),
                    )
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if !this.expanded.contains(&expand_path) {
                            this.expand_folder(expand_path.clone());
                        }
                        this.open_path(&open_path, cx);
                    }))
            }))
    }

    fn collect_tree(&self, path: PathBuf, depth: usize, out: &mut Vec<(usize, PathBuf)>) {
        out.push((depth, path.clone()));
        if self.expanded.contains(&path) {
            if let Some(kids) = self.folder_children.get(&path) {
                for kid in kids {
                    self.collect_tree(kid.clone(), depth + 1, out);
                }
            }
        }
    }

    fn info_panel(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let info = self.info.clone();
        let rating = info.rating;
        let rows = [
            ("Name", info.name),
            ("Type", info.kind),
            ("Size", info.size),
            ("Created", info.created),
            ("Modified", info.modified),
            ("Dimensions", info.dimensions),
            ("Color", info.color),
            ("Camera", info.camera),
            ("Taken", info.taken),
            ("Exposure", info.exposure),
            ("Aperture", info.aperture),
            ("ISO", info.iso),
            ("Focal length", info.focal),
            ("Flash", info.flash),
            ("Path", info.path),
        ];
        div()
            .id("info")
            .flex_1()
            .overflow_y_scroll()
            .p_3()
            .flex()
            .flex_col()
            .gap_3()
            .children(rows.into_iter().filter(|(_, v)| !v.is_empty()).map(|(k, v)| {
                div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(div().text_xs().text_color(rgb(DIM)).child(k))
                    .child(div().text_sm().child(v))
            }))
            .child(section("Rating"))
            .child(
                div()
                    .flex()
                    .gap_1()
                    .children((1..=5).map(|n| {
                        chip(
                            match n {
                                1 => "r1",
                                2 => "r2",
                                3 => "r3",
                                4 => "r4",
                                _ => "r5",
                            },
                            if rating >= n { "★" } else { "☆" },
                        )
                        .when(rating >= n, |d| d.bg(rgb(ACCENT_SOFT)).text_color(rgb(ACCENT)))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.rate(if this.info.rating == n { 0 } else { n }, cx)
                        }))
                    })),
            )
    }

    fn ops_panel(&self, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .id("ops")
            .flex_1()
            .overflow_y_scroll()
            .p_3()
            .flex()
            .flex_col()
            .gap_1()
            .child(section("Image Operations"))
            .child(op_row("op-rl", icons::ROTATE_L, "Rotate Left").on_click(cx.listener(
                |this, _, _, cx| this.apply_op(crate::edit::Op::RotateLeft, cx),
            )))
            .child(op_row("op-rr", icons::ROTATE, "Rotate Right").on_click(cx.listener(
                |this, _, _, cx| this.apply_op(crate::edit::Op::RotateRight, cx),
            )))
            .child(op_row("op-m", icons::MIRROR, "Mirror").on_click(cx.listener(|this, _, _, cx| {
                this.apply_op(crate::edit::Op::Mirror, cx)
            })))
            .child(op_row("op-f", icons::FLIP, "Flip").on_click(cx.listener(|this, _, _, cx| {
                this.apply_op(crate::edit::Op::Flip, cx)
            })))
            .child(op_row("op-rs", icons::RESIZE, "Resize").on_click(cx.listener(|this, _, _, cx| {
                let (w, h) = this
                    .current()
                    .and_then(|p| this.frames.get(p))
                    .map(|f| (f.width, f.height))
                    .unwrap_or((0, 0));
                this.dialog = Some(crate::app::Dialog {
                    kind: DialogKind::Resize,
                    a: w.to_string(),
                    b: h.to_string(),
                    c: String::new(),
                });
                this.dialog_field = 0;
                cx.notify();
            })))
            .child(
                op_row("op-crop", icons::CROP, "Crop")
                    .when(self.tool == Tool::Crop, |d| {
                        d.bg(rgb(ACCENT_SOFT)).text_color(rgb(ACCENT))
                    })
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.start_crop(cx);
                    })),
            )
            .child(op_row("op-an", icons::ANNOTATE, "Annotate").on_click(cx.listener(
                |this, _, _, cx| {
                    this.tool = Tool::Annotate;
                    this.anno_kind = AnnoKind::Arrow;
                    this.mode = Mode::View;
                    cx.notify();
                },
            )))
            .child(section("File Operations"))
            .child(op_row("op-ren", icons::RENAME, "Rename").on_click(cx.listener(|this, _, _, cx| {
                this.rename_dialog(cx);
            })))
            .child(op_row("op-tr", icons::TRASH, "Trash").on_click(cx.listener(|this, _, _, cx| {
                this.trash_current(cx)
            })))
            .child(op_row("op-cp", icons::COPY, "Copy To").on_click(cx.listener(|this, _, _, cx| {
                this.copy_dialog(cx)
            })))
            .child(op_row("op-mv", icons::MOVE, "Move To").on_click(cx.listener(|this, _, _, cx| {
                this.move_dialog(cx)
            })))
            .child(op_row("op-ln", icons::LINK, "Link To").on_click(cx.listener(|this, _, _, cx| {
                this.link_dialog(cx)
            })))
            .child(op_row("op-ow", icons::OPEN_WITH, "Open With").on_click(cx.listener(
                |this, _, _, cx| this.open_with(cx),
            )))
            .child(op_row("op-of", icons::FOLDER, "Open Containing Folder").on_click(
                cx.listener(|this, _, _, cx| this.open_containing(cx)),
            ))
            .child(op_row("op-prp", icons::PROPS, "Properties").on_click(cx.listener(
                |this, _, _, cx| this.show_properties(cx),
            )))
    }

    fn zoom_bar(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let zoom_label = self.zoom_percent_label();
        let fit_active = matches!(self.zoom, Zoom::Fit);
        let is_video = self
            .current()
            .map(crate::decode::is_video)
            .unwrap_or(false);
        div()
            .h(px(40.))
            .w_full()
            .min_w_0()
            .px_3()
            .flex()
            .items_center()
            .gap_2()
            .bg(rgb(PANEL))
            .border_t_1()
            .border_color(rgb(LINE))
            .child(
                chip(
                    "thumbs",
                    if self.filmstrip {
                        "Hide Thumbnails"
                    } else {
                        "Show Thumbnails"
                    },
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.filmstrip = !this.filmstrip;
                    cx.notify();
                })),
            )
            .child(
                chip(
                    "slide",
                    if self.slideshow {
                        "Stop Slideshow"
                    } else {
                        "Slideshow"
                    },
                )
                .when(self.slideshow, |d| d.bg(rgb(ACCENT_SOFT)).text_color(rgb(ACCENT)))
                .on_click(cx.listener(|this, _, _, cx| this.toggle_slideshow(cx))),
            )
            .child(div().flex_1())
            .child(div().text_sm().text_color(rgb(DIM)).child(format!(
                "{} of {}",
                self.index + 1,
                self.media.len().max(1)
            )))
            .child(div().flex_1())
            .when(is_video, |d| {
                d.child(
                    chip("play", if self.video_playing { "Pause" } else { "Play" }).on_click(
                        cx.listener(|this, _, _, cx| {
                            this.video_playing = !this.video_playing;
                            cx.notify();
                        }),
                    ),
                )
            })
            .child(
                chip("zfit", "Fit")
                    .when(fit_active, |d| d.bg(rgb(ACCENT_SOFT)).text_color(rgb(ACCENT)))
                    .on_click(cx.listener(|this, _, _, cx| this.set_zoom(Zoom::Fit, cx))),
            )
            .child(chip("zout", "−").on_click(cx.listener(|this, _, _, cx| this.zoom_by(0.87, cx))))
            .child(chip("zin", "+").on_click(cx.listener(|this, _, _, cx| this.zoom_by(1.15, cx))))
            .child(
                chip("z100", zoom_label).on_click(cx.listener(|this, _, _, cx| {
                    this.set_zoom(Zoom::Actual, cx)
                })),
            )
    }

    fn context_menu(&self, cx: &mut Context<Self>) -> Option<impl IntoElement> {
        let menu = self.menu.clone()?;
        let is_dir = menu.path.is_dir();
        let many = self.selected.len() > 1;
        let x = menu.x.clamp(8.0, 1680.0);
        let y = menu.y.clamp(8.0, 900.0);
        Some(
            div()
                .id("menu-back")
                .absolute()
                .inset_0()
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|this, _, _, cx| this.close_menu(cx)),
                )
                .on_mouse_down(
                    MouseButton::Right,
                    cx.listener(|this, _, _, cx| this.close_menu(cx)),
                )
                .child(
                    div()
                        .id("menu-card")
                        .absolute()
                        .left(px(x))
                        .top(px(y))
                        .w(px(220.))
                        .p_1()
                        .rounded_lg()
                        .bg(rgb(PANEL))
                        .border_1()
                        .border_color(rgb(LINE))
                        .flex()
                        .flex_col()
                        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                        .child(menu_row("m-open", if is_dir { "Open folder" } else { "Open" }).on_click(
                            cx.listener(|this, _, _, cx| {
                                this.menu = None;
                                this.open_selected(cx);
                            }),
                        ))
                        .when(!many, |d| {
                            d.child(menu_row("m-ren", "Rename").on_click(cx.listener(|this, _, _, cx| {
                                this.rename_dialog(cx);
                            })))
                        })
                        .when(!is_dir, |d| {
                            d.child(menu_row("m-copy", "Copy To").on_click(cx.listener(|this, _, _, cx| {
                                this.copy_dialog(cx);
                            })))
                            .child(menu_row("m-move", "Move To").on_click(cx.listener(|this, _, _, cx| {
                                this.move_dialog(cx);
                            })))
                            .child(menu_row("m-link", "Link To").on_click(cx.listener(|this, _, _, cx| {
                                this.link_dialog(cx);
                            })))
                            .child(menu_row("m-with", "Open With").on_click(cx.listener(|this, _, _, cx| {
                                this.menu = None;
                                this.open_with(cx);
                            })))
                        })
                        .child(
                            menu_row("m-folder", "Open Containing Folder").on_click(cx.listener(
                                |this, _, _, cx| {
                                    this.menu = None;
                                    this.open_containing(cx);
                                },
                            )),
                        )
                        .child(menu_row("m-props", "Properties").on_click(cx.listener(|this, _, _, cx| {
                            this.menu = None;
                            this.show_properties(cx);
                        })))
                        .child(menu_row("m-trash", "Trash").on_click(cx.listener(|this, _, _, cx| {
                            this.menu = None;
                            this.trash_current(cx);
                        }))),
                ),
        )
    }

    fn dialog_overlay(&self, cx: &mut Context<Self>) -> Option<impl IntoElement> {
        let dialog = self.dialog.clone()?;
        let field_ix = self.dialog_field;
        Some(
            div()
                .id("dlg-back")
                .absolute()
                .inset_0()
                .flex()
                .items_center()
                .justify_center()
                .bg(rgba(0x00000099))
                .child(
                    div()
                        .id("dlg-card")
                        .w(px(400.))
                        .p_5()
                        .rounded_xl()
                        .bg(rgb(PANEL))
                        .border_1()
                        .border_color(rgb(LINE))
                        .flex()
                        .flex_col()
                        .gap_3()
                        .child(div().text_lg().child(match dialog.kind {
                            DialogKind::Resize => "Resize",
                            DialogKind::Rename => "Rename",
                            DialogKind::NewFolder => "New folder",
                            DialogKind::SaveAs => "Save as",
                            DialogKind::Unsaved => "Unsaved changes",
                        }))
                        .when(dialog.kind == DialogKind::Unsaved, |d| {
                            d.child(
                                div()
                                    .text_sm()
                                    .text_color(rgb(DIM))
                                    .child("This picture has edits that are not saved."),
                            )
                        })
                        .when(dialog.kind != DialogKind::Unsaved, |d| {
                            d.child(
                                field("dlg-a", match dialog.kind {
                                    DialogKind::Resize => "Width",
                                    _ => "Value",
                                }, &dialog.a, field_ix == 0)
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.dialog_field = 0;
                                    cx.notify();
                                })),
                            )
                        })
                        .when(dialog.kind == DialogKind::Resize, |d| {
                            d.child(
                                field("dlg-b", "Height", &dialog.b, field_ix == 1).on_click(
                                    cx.listener(|this, _, _, cx| {
                                        this.dialog_field = 1;
                                        cx.notify();
                                    }),
                                ),
                            )
                        })
                        .child(
                            div()
                                .flex()
                                .gap_2()
                                .child(
                                    chip(
                                        "dlg-ok",
                                        if dialog.kind == DialogKind::Unsaved {
                                            "Save"
                                        } else {
                                            "Apply"
                                        },
                                    )
                                    .bg(rgb(ACCENT_SOFT))
                                    .text_color(rgb(ACCENT))
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.apply_dialog(cx)
                                    })),
                                )
                                .when(dialog.kind == DialogKind::Unsaved, |d| {
                                    d.child(chip("dlg-discard", "Discard").on_click(
                                        cx.listener(|this, _, _, cx| this.discard_unsaved(cx)),
                                    ))
                                })
                                .child(chip("dlg-x", "Cancel").on_click(cx.listener(|this, _, _, cx| {
                                    this.cancel_dialog(cx);
                                }))),
                        )
                        .with_animation(
                            "dlg-in",
                            fade_in("dlg-in", 180),
                            |el, t| el.opacity(t).mt(px((1.0 - t) * 12.0)),
                        ),
                )
                .with_animation("dlg-back-in", fade_in("dlg-back-in", 160), |el, t| el.opacity(t)),
        )
    }
}

impl Render for Viewer {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if !self.did_maximize {
            self.did_maximize = true;
            if !window.is_maximized() && !window.is_fullscreen() {
                window.zoom_window();
            }
        }
        self.fullscreen = window.is_fullscreen();
        let title = match self.mode {
            Mode::View => self
                .current()
                .and_then(|p| p.file_name())
                .map(|n| {
                    let dims = self
                        .current()
                        .and_then(|p| self.frames.get(p))
                        .map(|f| format!("{}x{}", f.width, f.height))
                        .unwrap_or_default();
                    if dims.is_empty() {
                        format!("{} - {}", n.to_string_lossy(), brand::NAME)
                    } else {
                        format!(
                            "{} - {} - {} — {}",
                            n.to_string_lossy(),
                            dims,
                            self.zoom_percent_label(),
                            brand::NAME
                        )
                    }
                })
                .unwrap_or_else(|| brand::NAME.into()),
            Mode::Browse => format!("{} — {}", folder::display_name(&self.folder), brand::NAME),
            Mode::Start => brand::NAME.into(),
        };
        window.set_window_title(&title);

        let body = match self.mode {
            Mode::Start => self.start_page(cx).into_any_element(),
            Mode::Browse => self.browse(cx).into_any_element(),
            Mode::View => {
                let mut col = div()
                    .flex_1()
                    .flex()
                    .flex_col()
                    .min_h_0()
                    .min_w_0()
                    .overflow_hidden()
                    .child(self.image_view(cx));
                if self.filmstrip && !self.fullscreen {
                    col = col.child(self.filmstrip(cx));
                }
                if !self.fullscreen {
                    col = col.child(self.zoom_bar(cx));
                }
                col.into_any_element()
            }
        };

        let mut root = div()
            .id("root")
            .track_focus(&self.focus)
            .relative()
            .size_full()
            .flex()
            .flex_col()
            .bg(rgb(BG))
            .text_color(rgb(TEXT))
            .on_key_down(cx.listener(Self::on_key))
            .on_drop(cx.listener(|this, files: &ExternalPaths, _, cx| {
                if let Some(p) = files.paths().first() {
                    this.open_path(p, cx);
                }
            }));

        if !self.fullscreen {
            root = root.child(self.toolbar(cx));
        }

        let mut mid = div().flex_1().flex().min_h_0().min_w_0().overflow_hidden();
        if self.sidebar && !self.fullscreen {
            mid = mid.child(self.sidebar(cx));
        }
        mid = mid.child(body);
        root = root.child(mid);

        if let Some(menu) = self.context_menu(cx) {
            root = root.child(menu);
        }
        if let Some(dlg) = self.dialog_overlay(cx) {
            root = root.child(dlg);
        }
        root
    }
}

impl Viewer {
    fn on_key(&mut self, e: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let k = &e.keystroke;
        let key = k.key.as_str();
        let ctrl = k.modifiers.control;
        let shift = k.modifiers.shift;
        let alt = k.modifiers.alt;

        if self.dialog.is_some() {
            match key {
                "escape" => self.cancel_dialog(cx),
                "enter" => self.apply_dialog(cx),
                "tab" => {
                    self.dialog_field = (self.dialog_field + 1) % 3;
                    cx.notify();
                }
                "backspace" => {
                    self.dialog_backspace();
                    cx.notify();
                }
                _ => {
                    if !ctrl && !alt {
                        if let Some(ch) = &k.key_char {
                            self.dialog_insert(ch);
                            cx.notify();
                        }
                    }
                }
            }
            return;
        }

        if self.filter_focus && self.mode == Mode::Browse {
            match key {
                "escape" => {
                    self.filter_focus = false;
                    self.set_filter(String::new(), cx);
                }
                "enter" => {
                    self.filter_focus = false;
                    cx.notify();
                }
                "backspace" => {
                    let mut next = self.filter.clone();
                    next.pop();
                    self.set_filter(next, cx);
                }
                _ => {
                    if !ctrl && !alt {
                        if let Some(ch) = &k.key_char {
                            let mut next = self.filter.clone();
                            next.push_str(ch);
                            self.set_filter(next, cx);
                        }
                    }
                }
            }
            return;
        }

        if self.tool == Tool::Annotate && self.anno_kind == AnnoKind::Text {
            match key {
                "enter" => {
                    if let Some((x, y, _, _)) = self.crop {
                        if !self.pending_text.is_empty() {
                            self.annos.push(Anno::Text {
                                x,
                                y,
                                text: self.pending_text.clone(),
                            });
                            self.pending_text.clear();
                            self.mark_dirty();
                        }
                    }
                    cx.notify();
                    return;
                }
                "backspace" => {
                    self.pending_text.pop();
                    cx.notify();
                    return;
                }
                "escape" => {}
                _ => {
                    if !ctrl && !alt {
                        if let Some(ch) = &k.key_char {
                            self.pending_text.push_str(ch);
                            cx.notify();
                            return;
                        }
                    }
                }
            }
        }

        match key {
            "space" if !ctrl => {
                if self.mode == Mode::View {
                    this_toggle_video_or_next(self, cx);
                }
            }
            "enter" if self.mode == Mode::Browse => self.open_selected(cx),
            "backspace" => self.go(-1, cx),
            "left" => self.go(-1, cx),
            "right" | "n" if !ctrl => self.go(1, cx),
            "up" if self.mode == Mode::Browse && !alt => self.move_browse(0, -1, cx),
            "down" if self.mode == Mode::Browse => self.move_browse(0, 1, cx),
            "escape" => {
                if self.menu.is_some() {
                    self.close_menu(cx);
                } else if self.tool != Tool::None {
                    self.tool = Tool::None;
                    self.crop = None;
                    cx.notify();
                } else if self.slideshow {
                    self.slideshow = false;
                    self.status.clear();
                    cx.notify();
                } else if window.is_fullscreen() {
                    self.toggle_fullscreen(window, cx);
                } else if self.mode == Mode::View {
                    self.go_browse(cx);
                }
            }
            "f" if !ctrl => self.toggle_fullscreen(window, cx),
            "f11" => self.toggle_fullscreen(window, cx),
            "z" if !ctrl && !shift => self.set_zoom(Zoom::Fit, cx),
            "z" if shift && !ctrl => self.set_zoom(Zoom::Fill, cx),
            "f4" => {
                self.sidebar = !self.sidebar;
                cx.notify();
            }
            "f7" => self.copy_dialog(cx),
            "f8" => self.move_dialog(cx),
            "f9" => self.link_dialog(cx),
            "b" if ctrl => {
                self.filmstrip = !self.filmstrip;
                cx.notify();
            }
            "o" if ctrl => self.open_dialog(cx),
            "s" if ctrl && shift => self.save_as_dialog(cx),
            "s" if ctrl => self.save(cx),
            "z" if ctrl && shift => self.redo(cx),
            "z" if ctrl => self.undo(cx),
            "r" if ctrl && shift => self.apply_op(crate::edit::Op::RotateLeft, cx),
            "r" if ctrl => self.apply_op(crate::edit::Op::RotateRight, cx),
            "r" if shift => {
                let (w, h) = self
                    .current()
                    .and_then(|p| self.frames.get(p))
                    .map(|f| (f.width, f.height))
                    .unwrap_or((0, 0));
                self.dialog = Some(crate::app::Dialog {
                    kind: DialogKind::Resize,
                    a: w.to_string(),
                    b: h.to_string(),
                    c: String::new(),
                });
                self.dialog_field = 0;
                cx.notify();
            }
            "c" if shift => self.start_crop(cx),
            "a" if shift => {
                self.tool = Tool::Annotate;
                cx.notify();
            }
            "enter" if self.tool == Tool::Crop => self.apply_crop(cx),
            "f2" => self.toggle_slideshow(cx),
            "delete" if shift => self.delete_current(cx),
            "delete" => self.trash_current(cx),
            "p" if ctrl => self.print_current(cx),
            "p" if !ctrl => {
                self.video_playing = !self.video_playing;
                cx.notify();
            }
            "up" if alt => self.go_up(cx),
            "home" if alt => self.go_start(cx),
            "home" => {
                if self.mode == Mode::Browse {
                    self.move_browse(-100000, 0, cx);
                } else {
                    self.jump_to(0, cx);
                }
            }
            "end" => {
                if self.mode == Mode::Browse {
                    self.move_browse(100000, 0, cx);
                } else if !self.media.is_empty() {
                    let last = self.media.len() - 1;
                    self.jump_to(last, cx);
                }
            }
            "=" | "+" if ctrl => self.zoom_by(1.15, cx),
            "-" if ctrl => self.zoom_by(0.87, cx),
            "0" | "1" | "2" | "3" | "4" | "5" if !ctrl => {
                if let Ok(n) = key.parse::<u8>() {
                    self.rate(n, cx);
                }
            }
            "y" if ctrl => {
                self.sync_zoom = !self.sync_zoom;
                cx.notify();
            }
            "/" if self.mode == Mode::Browse => {
                self.filter_focus = true;
                cx.notify();
            }
            _ => {}
        }
    }
}

fn this_toggle_video_or_next(this: &mut Viewer, cx: &mut Context<Viewer>) {
    if this.current().map(crate::decode::is_video).unwrap_or(false) {
        this.video_playing = !this.video_playing;
        cx.notify();
    } else {
        this.go(1, cx);
    }
}
