# Vendored UI sources

These trees are the pinned GPUI build inputs for Vela. A rebuild should use this
copy, `Cargo.lock`, and `rust-toolchain.toml`.

| Tree | Upstream | Revision |
| --- | --- | --- |
| `gpui/` | https://github.com/zed-industries/gpui | `ae352876787d0f3ec39592b7ba8fc6186eb4700e` |
| `font-kit/` | https://github.com/zed-industries/font-kit | `94b0f28166665e8fd2f53ff6d268a14955c82269` |
| `xim-rs/` | https://github.com/zed-industries/xim-rs | `16f35a2c881b815a2b6cdfd6687988e84f8447d8` |

`gpui/Cargo.toml` and `gpui/crates/gpui_platform_linux/Cargo.toml` point at the
local `font-kit` and `xim-rs` copies instead of git.
