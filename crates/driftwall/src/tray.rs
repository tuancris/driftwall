//! Menu-bar (macOS) / system-tray (Windows) icon and its menu.

use crate::config::{Config, FPS_CHOICES};
use driftwall_core::Wallpaper;
use tray_icon::menu::{CheckMenuItem, Menu, MenuId, MenuItem, PredefinedMenuItem, Submenu};
use tray_icon::{Icon, TrayIcon, TrayIconBuilder};

/// What the user clicked.
pub enum Action {
    SelectWallpaper(String),
    TogglePause,
    SetFps(u32),
    OpenShaderFolder,
    ReloadShaders,
    Quit,
}

pub struct Tray {
    icon: TrayIcon,
    wallpapers: Vec<(String, CheckMenuItem)>,
    fps: Vec<(u32, CheckMenuItem)>,
    pause: CheckMenuItem,
    open_folder: MenuItem,
    reload: MenuItem,
    quit: MenuItem,
}

impl Tray {
    pub fn new(library: &[Wallpaper], config: &Config) -> Result<Self, String> {
        let (menu, parts) = build_menu(library, config)?;
        let icon = TrayIconBuilder::new()
            .with_tooltip("Driftwall")
            .with_icon(app_icon())
            .with_menu(Box::new(menu))
            .build()
            .map_err(|e| e.to_string())?;
        Ok(parts.into_tray(icon))
    }

    /// Rebuilds the menu after the wallpaper library changed.
    pub fn rebuild(&mut self, library: &[Wallpaper], config: &Config) {
        match build_menu(library, config) {
            Ok((menu, parts)) => {
                self.icon.set_menu(Some(Box::new(menu)));
                let icon = self.icon.clone();
                *self = parts.into_tray(icon);
            }
            Err(e) => log::error!("could not rebuild tray menu: {e}"),
        }
    }

    pub fn action_for(&self, id: &MenuId) -> Option<Action> {
        if let Some((wid, _)) = self.wallpapers.iter().find(|(_, item)| item.id() == id) {
            return Some(Action::SelectWallpaper(wid.clone()));
        }
        if let Some((fps, _)) = self.fps.iter().find(|(_, item)| item.id() == id) {
            return Some(Action::SetFps(*fps));
        }
        if self.pause.id() == id {
            return Some(Action::TogglePause);
        }
        if self.open_folder.id() == id {
            return Some(Action::OpenShaderFolder);
        }
        if self.reload.id() == id {
            return Some(Action::ReloadShaders);
        }
        if self.quit.id() == id {
            return Some(Action::Quit);
        }
        None
    }

    /// Syncs check marks with the config (muda toggles check items on click).
    pub fn sync(&self, config: &Config) {
        for (id, item) in &self.wallpapers {
            item.set_checked(*id == config.wallpaper);
        }
        for (fps, item) in &self.fps {
            item.set_checked(*fps == config.fps);
        }
        self.pause.set_checked(config.paused);
    }
}

struct Parts {
    wallpapers: Vec<(String, CheckMenuItem)>,
    fps: Vec<(u32, CheckMenuItem)>,
    pause: CheckMenuItem,
    open_folder: MenuItem,
    reload: MenuItem,
    quit: MenuItem,
}

impl Parts {
    fn into_tray(self, icon: TrayIcon) -> Tray {
        Tray {
            icon,
            wallpapers: self.wallpapers,
            fps: self.fps,
            pause: self.pause,
            open_folder: self.open_folder,
            reload: self.reload,
            quit: self.quit,
        }
    }
}

fn build_menu(library: &[Wallpaper], config: &Config) -> Result<(Menu, Parts), String> {
    let err = |e: tray_icon::menu::Error| e.to_string();
    let menu = Menu::new();

    let mut wallpapers = Vec::new();
    let mut user_section = false;
    for w in library {
        if !w.builtin && !user_section {
            menu.append(&PredefinedMenuItem::separator()).map_err(err)?;
            user_section = true;
        }
        let item = CheckMenuItem::new(&w.name, true, w.id == config.wallpaper, None);
        menu.append(&item).map_err(err)?;
        wallpapers.push((w.id.clone(), item));
    }

    menu.append(&PredefinedMenuItem::separator()).map_err(err)?;
    let pause = CheckMenuItem::new("Pause", true, config.paused, None);
    menu.append(&pause).map_err(err)?;

    let fps_menu = Submenu::new("Frame Rate", true);
    let mut fps = Vec::new();
    for value in FPS_CHOICES {
        let item = CheckMenuItem::new(format!("{value} FPS"), true, value == config.fps, None);
        fps_menu.append(&item).map_err(err)?;
        fps.push((value, item));
    }
    menu.append(&fps_menu).map_err(err)?;

    menu.append(&PredefinedMenuItem::separator()).map_err(err)?;
    let open_folder = MenuItem::new("Open Shader Folder…", true, None);
    let reload = MenuItem::new("Reload Shaders", true, None);
    menu.append(&open_folder).map_err(err)?;
    menu.append(&reload).map_err(err)?;

    menu.append(&PredefinedMenuItem::separator()).map_err(err)?;
    let about = MenuItem::new(
        format!("Driftwall {}", env!("CARGO_PKG_VERSION")),
        false,
        None,
    );
    let quit = MenuItem::new("Quit Driftwall", true, None);
    menu.append(&about).map_err(err)?;
    menu.append(&quit).map_err(err)?;

    Ok((
        menu,
        Parts {
            wallpapers,
            fps,
            pause,
            open_folder,
            reload,
            quit,
        },
    ))
}

/// 32×32 aurora-coloured disc, drawn in code so no image decoder is needed.
fn app_icon() -> Icon {
    const N: u32 = 32;
    let mut rgba = Vec::with_capacity((N * N * 4) as usize);
    for y in 0..N {
        for x in 0..N {
            let fx = (x as f32 + 0.5) / N as f32 - 0.5;
            let fy = (y as f32 + 0.5) / N as f32 - 0.5;
            let d = (fx * fx + fy * fy).sqrt();
            let alpha = ((0.47 - d) * N as f32).clamp(0.0, 1.0);
            let t = y as f32 / N as f32;
            let r = (40.0 + 140.0 * t) as u8;
            let g = (230.0 - 150.0 * t) as u8;
            let b = (150.0 + 100.0 * t) as u8;
            rgba.extend_from_slice(&[r, g, b, (alpha * 255.0) as u8]);
        }
    }
    Icon::from_rgba(rgba, N, N).expect("valid icon")
}
