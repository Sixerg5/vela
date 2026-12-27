# Vela

Vela is a fast image viewer for Linux, inspired by Gwenview, written in Rust with
[GPUI](https://github.com/zed-industries/gpui).

This is a beta release.

License: MIT. See `LICENSE`.

## Get the Beta

Source and downloads: https://github.com/Sixerg5/vela

The Beta build is `vela-x86_64-beta.AppImage`.

```bash
chmod +x vela-x86_64-beta.AppImage
./vela-x86_64-beta.AppImage
./vela-x86_64-beta.AppImage ~/Pictures
```

The AppImage needs the host Vulkan, Wayland or X11, fontconfig, and xkbcommon libraries. HEIC, AVIF, JPEG XL, and video frames need `ffmpeg`. HEIC can also use `heif-convert`.

From source:

```bash
cargo run --release -- ~/Pictures
```

## Report a bug

Open an issue at https://github.com/Sixerg5/vela/issues

Say what you did, what you expected, and what happened. Include the Beta AppImage name and whether you are on KDE, GNOME, Wayland, or X11. If a save or trash went wrong, say which files were involved.

## Browse and view

- Folder breadcrumbs use short names, the same way Dolphin does
- Click selects, double-click opens, Ctrl-click and Shift-click extend the selection
- Sort by name, date, size, or rating, and filter the current folder
- Filmstrip thumbnails stay large and scroll
- Wheel moves to the next or previous picture, Ctrl+wheel zooms
- Fit is capped at 100%. F or F11 enters fullscreen
- Drag the viewed picture out to another app
- Star ratings write to the file
- GIF and WebP animations play in the viewer

Thumbnails use the shared `~/.cache/thumbnails` cache, also used by Dolphin and Gwenview.

## Edit

Operations match Gwenview: rotate left, rotate right, mirror, flip, resize, crop, and annotate. Edits stay unsaved until Ctrl+S. Ctrl+Z undoes. Leaving a picture with unsaved edits asks to save, discard, or cancel. Save writes a temporary file first, then replaces the picture, so a failed save leaves the original intact.

## Keys

Space or Right next, Backspace or Left previous, F or F11 fullscreen, Z fit, Shift+Z fill, Ctrl+wheel zoom, wheel next or previous, Ctrl+R rotate, Shift+R resize, Shift+C crop, Ctrl+S save, Ctrl+Shift+S save as, F2 slideshow, F4 sidebar, Ctrl+B filmstrip, F7 copy, F8 move, Esc browse, Del trash, / filter. Rename is on the browse context menu.
