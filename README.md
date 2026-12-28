# Vela

Vela is a fast image viewer for Linux, inspired by Gwenview, written in Rust with
[GPUI](https://github.com/zed-industries/gpui).

This is beta 0.1.1.

License: MIT. See `LICENSE`. The AppImage also ships FFmpeg under the GPL; see
the FFmpeg license inside the AppImage.

## Get the Beta

Source and downloads: https://github.com/Sixerg5/vela

The Beta build is `vela-x86_64-beta.AppImage`.

```bash
chmod +x vela-x86_64-beta.AppImage
./vela-x86_64-beta.AppImage
./vela-x86_64-beta.AppImage ~/Pictures
```

The AppImage includes its own `ffmpeg` and `ffprobe` for HEIC, AVIF, JPEG XL,
and video frames. SVG is rasterized inside Vela. The AppImage still needs the
host Vulkan, Wayland or X11, fontconfig, and xkbcommon libraries.

From source:

```bash
cargo run --release --locked -- ~/Pictures
```

A source build uses the host `ffmpeg` when HEIC, AVIF, JPEG XL, or video frames
need it. The vendored GPUI trees live in `third_party/`.

## Support boundary

Vela is supported as an x86_64 Linux AppImage. The release freezes the Rust
toolchain, `Cargo.lock`, the vendored GPUI revision, and the bundled FFmpeg 9.1
build. A later rebuild can still be required if Vulkan, the kernel graphics
ABI, or the host Wayland/X11 stack moves. That host graphics layer is outside
what the AppImage can freeze.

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
