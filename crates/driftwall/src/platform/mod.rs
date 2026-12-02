//! Everything that differs between operating systems.
//!
//! Each backend exposes the same free functions:
//!
//! | function                    | macOS                          | Windows                              |
//! |-----------------------------|--------------------------------|--------------------------------------|
//! | `attach_to_desktop`         | desktop window level           | re-parent into `WorkerW` / `Progman` |
//! | `cursor_in_window`          | `CGEventGetLocation`           | `GetCursorPos`                       |
//! | `covered_by_fullscreen_app` | handled by occlusion events    | foreground window covers the monitor |
//! | `restore_desktop`           | nothing to do                  | repaint the static wallpaper         |

#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "macos")]
pub use macos::*;

#[cfg(windows)]
mod windows;
#[cfg(windows)]
pub use windows::*;

#[cfg(not(any(target_os = "macos", windows)))]
mod unsupported;
#[cfg(not(any(target_os = "macos", windows)))]
pub use unsupported::*;

/// Opens a folder in Finder / Explorer.
pub fn open_folder(path: &std::path::Path) {
    #[cfg(target_os = "macos")]
    let program = "open";
    #[cfg(windows)]
    let program = "explorer";
    #[cfg(not(any(target_os = "macos", windows)))]
    let program = "xdg-open";

    if let Err(e) = std::process::Command::new(program).arg(path).spawn() {
        log::warn!("could not open {}: {e}", path.display());
    }
}
