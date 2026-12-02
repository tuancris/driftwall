//! User settings, stored as TOML:
//!
//! * macOS:   `~/Library/Application Support/Driftwall/config.toml`
//! * Windows: `%APPDATA%\Driftwall\config.toml`

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

pub const FPS_CHOICES: [u32; 3] = [15, 30, 60];

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    /// Id of the active wallpaper (`aurora`, `user:my-shader`, ...).
    pub wallpaper: String,
    /// Frame-rate cap. Lower = less GPU and battery.
    pub fps: u32,
    /// Paused from the tray menu.
    pub paused: bool,
    /// Shader resolution relative to the screen.
    /// `0` = auto: one shader pixel per logical point (half resolution on Retina).
    pub render_scale: f32,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            wallpaper: "aurora".into(),
            fps: 30,
            paused: false,
            render_scale: 0.0,
        }
    }
}

impl Config {
    pub fn dir() -> PathBuf {
        dirs::config_dir()
            .unwrap_or_else(std::env::temp_dir)
            .join("Driftwall")
    }

    pub fn shader_dir() -> PathBuf {
        Self::dir().join("shaders")
    }

    fn path() -> PathBuf {
        Self::dir().join("config.toml")
    }

    pub fn load() -> Self {
        match std::fs::read_to_string(Self::path()) {
            Ok(text) => toml::from_str(&text).unwrap_or_else(|e| {
                log::warn!("invalid config, using defaults: {e}");
                Self::default()
            }),
            Err(_) => Self::default(),
        }
    }

    pub fn save(&self) {
        let result = std::fs::create_dir_all(Self::dir()).and_then(|_| {
            let text = toml::to_string_pretty(self).expect("config serialises");
            std::fs::write(Self::path(), text)
        });
        if let Err(e) = result {
            log::warn!("could not save config: {e}");
        }
    }

    /// Creates the user shader folder with a starter template on first run.
    pub fn ensure_shader_dir() -> PathBuf {
        let dir = Self::shader_dir();
        if std::fs::create_dir_all(&dir).is_ok() {
            let template = dir.join("template.wgsl.example");
            if !template.exists() {
                let _ = std::fs::write(template, driftwall_core::library::TEMPLATE);
            }
        }
        dir
    }

    /// Render scale for a window with the given DPI scale factor.
    pub fn effective_render_scale(&self, scale_factor: f64) -> f32 {
        if self.render_scale > 0.0 {
            self.render_scale.clamp(0.1, 1.0)
        } else {
            (1.0 / scale_factor.max(1.0)) as f32
        }
    }
}
