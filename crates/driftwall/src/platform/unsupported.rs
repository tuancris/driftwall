//! Fallback for platforms without a desktop backend yet (Linux is on the roadmap).
//! The wallpaper is shown in a normal window so the renderer can still be tested.

use winit::window::Window;

pub fn attach_to_desktop(_window: &Window, _monitor: &winit::monitor::MonitorHandle) {
    log::warn!("desktop embedding is not implemented on this platform yet");
}

pub fn cursor_in_window(_window: &Window) -> Option<[f32; 2]> {
    None
}

pub fn covered_by_fullscreen_app(_window: &Window) -> bool {
    false
}

pub fn restore_desktop() {}
