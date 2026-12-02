//! Wallpaper library: built-in shaders plus user shaders loaded from disk.
//!
//! A wallpaper is a WGSL snippet that defines
//!
//! ```wgsl
//! fn wallpaper(frag: vec2f) -> vec3f { ... }
//! ```
//!
//! It is appended to [`PRELUDE`], which provides the `u` uniforms
//! (`resolution`, `mouse`, `time`, `scale`) and the `hash`, `noise`, `fbm` helpers.
//! See `docs/WRITING_SHADERS.md`.

use std::borrow::Cow;
use std::path::Path;

/// Shared code prepended to every wallpaper shader.
pub const PRELUDE: &str = include_str!("../shaders/prelude.wgsl");

/// Starter file written into the user's shader folder.
pub const TEMPLATE: &str = include_str!("../shaders/template.wgsl");

#[derive(Debug, Clone)]
pub struct Wallpaper {
    /// Stable identifier stored in the config file (`aurora`, `user:my-file`).
    pub id: String,
    /// Human-readable name shown in the tray menu.
    pub name: String,
    /// WGSL source of the `wallpaper()` function (without the prelude).
    pub source: Cow<'static, str>,
    pub builtin: bool,
}

macro_rules! builtin {
    ($id:literal, $name:literal) => {
        Wallpaper {
            id: $id.to_string(),
            name: $name.to_string(),
            source: Cow::Borrowed(include_str!(concat!("../shaders/", $id, ".wgsl"))),
            builtin: true,
        }
    };
}

/// Wallpapers that ship inside the binary.
pub fn builtins() -> Vec<Wallpaper> {
    vec![
        builtin!("aurora", "Aurora"),
        builtin!("night-rain", "Night Rain"),
        builtin!("fireflies", "Fireflies"),
        builtin!("liquid-gradient", "Liquid Gradient"),
        builtin!("nebula", "Nebula"),
        builtin!("horizon", "Synthwave Horizon"),
    ]
}

/// Loads every `*.wgsl` file in `dir` (non-recursive), sorted by file name.
///
/// The display name comes from a `// name: My Wallpaper` comment on the first
/// line, falling back to the file stem.
pub fn load_dir(dir: &Path) -> Vec<Wallpaper> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut paths: Vec<_> = entries
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().is_some_and(|ext| ext == "wgsl"))
        .collect();
    paths.sort();

    paths
        .into_iter()
        .filter_map(|path| {
            let source = std::fs::read_to_string(&path)
                .map_err(|e| log::warn!("cannot read {}: {e}", path.display()))
                .ok()?;
            let stem = path.file_stem()?.to_string_lossy().into_owned();
            let name = source
                .lines()
                .next()
                .and_then(|l| l.trim().strip_prefix("// name:"))
                .map(|n| n.trim().to_string())
                .filter(|n| !n.is_empty())
                .unwrap_or_else(|| stem.clone());
            Some(Wallpaper {
                id: format!("user:{stem}"),
                name,
                source: Cow::Owned(source),
                builtin: false,
            })
        })
        .collect()
}

/// Full WGSL module for a wallpaper: prelude + user code.
pub fn compose(wallpaper: &Wallpaper) -> String {
    format!(
        "{PRELUDE}\n// ---- {} ----\n{}",
        wallpaper.name, wallpaper.source
    )
}
