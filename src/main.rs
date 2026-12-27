mod app;
mod brand;
mod config;
mod decode;
mod edit;
mod files;
mod folder;
mod icons;
mod meta;
mod thumbs;
mod ui;

use app::Viewer;
use gpui::{px, size, App, AppContext, Bounds, TaskExt, WindowBounds, WindowOptions};
use gpui_platform::application;
use std::path::PathBuf;

fn main() {
    brand::install_logo();
    config::install_desktop_entry();
    let paths: Vec<PathBuf> = std::env::args_os().skip(1).map(PathBuf::from).collect();
    application().run(move |cx: &mut App| {
        let bounds = Bounds::centered(None, size(px(1440.), px(900.)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Maximized(bounds)),
                app_id: Some(brand::APP_ID.into()),
                ..Default::default()
            },
            {
                let paths = paths.clone();
                move |window, cx| {
                    let view = cx.new(|cx| Viewer::open(paths, cx));
                    let focus = view.read(cx).focus.clone();
                    window.focus(&focus, cx);
                    view
                }
            },
        )
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}
