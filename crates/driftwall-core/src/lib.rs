//! Platform-independent core of Driftwall.
//!
//! * [`library`] – built-in wallpapers and loading of user `.wgsl` files.
//! * [`render`]  – a tiny wgpu renderer that draws one full-screen shader per surface.
//!
//! This crate knows nothing about windows, monitors or the desktop. Everything
//! OS-specific lives in the `driftwall` app crate under `src/platform/`.

pub mod library;
pub mod render;

pub use library::Wallpaper;
pub use render::{FrameInput, Gpu, WallpaperSurface};
pub use wgpu;
