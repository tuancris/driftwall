//! macOS backend.
//!
//! A borderless window is moved to the *desktop window level*: above the
//! system wallpaper, below Finder's desktop icons. It ignores the mouse, shows
//! on every Space and is skipped by Mission Control and Cmd-Tab.

use objc2::msg_send;
use objc2::runtime::AnyObject;
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use std::ffi::c_void;
use winit::window::Window;

#[repr(C)]
#[derive(Clone, Copy)]
struct CGPoint {
    x: f64,
    y: f64,
}

const K_CG_DESKTOP_WINDOW_LEVEL_KEY: i32 = 2;

// NSWindowCollectionBehavior flags.
const CAN_JOIN_ALL_SPACES: usize = 1 << 0;
const STATIONARY: usize = 1 << 4;
const IGNORES_CYCLE: usize = 1 << 6;

#[link(name = "CoreGraphics", kind = "framework")]
extern "C" {
    fn CGWindowLevelForKey(key: i32) -> i32;
    fn CGEventCreate(source: *const c_void) -> *mut c_void;
    fn CGEventGetLocation(event: *mut c_void) -> CGPoint;
}

#[link(name = "CoreFoundation", kind = "framework")]
extern "C" {
    fn CFRelease(cf: *const c_void);
}

fn ns_window(window: &Window) -> Option<*mut AnyObject> {
    let handle = window.window_handle().ok()?;
    let RawWindowHandle::AppKit(h) = handle.as_raw() else {
        return None;
    };
    let view = h.ns_view.as_ptr() as *mut AnyObject;
    // SAFETY: `ns_view` is a valid NSView owned by winit for the window's lifetime.
    let win: *mut AnyObject = unsafe { msg_send![view, window] };
    (!win.is_null()).then_some(win)
}

/// Turns `window` into a desktop-level wallpaper window.
pub fn attach_to_desktop(window: &Window, _monitor: &winit::monitor::MonitorHandle) {
    let Some(win) = ns_window(window) else {
        log::error!("could not get NSWindow");
        return;
    };
    // SAFETY: plain NSWindow setters, called on the main thread.
    unsafe {
        let level = CGWindowLevelForKey(K_CG_DESKTOP_WINDOW_LEVEL_KEY) as isize;
        let _: () = msg_send![win, setLevel: level];
        let behavior = CAN_JOIN_ALL_SPACES | STATIONARY | IGNORES_CYCLE;
        let _: () = msg_send![win, setCollectionBehavior: behavior];
        let _: () = msg_send![win, setIgnoresMouseEvents: true];
        let _: () = msg_send![win, setHasShadow: false];
    }
}

/// Cursor position over `window`, normalised to `0..1` with a bottom-left origin.
/// Returns `None` when the cursor is on another monitor.
pub fn cursor_in_window(window: &Window) -> Option<[f32; 2]> {
    // Global cursor in points, origin at the top-left of the main display.
    let p = unsafe {
        let event = CGEventCreate(std::ptr::null());
        if event.is_null() {
            return None;
        }
        let p = CGEventGetLocation(event);
        CFRelease(event);
        p
    };
    let sf = window.scale_factor();
    let pos = window.outer_position().ok()?.to_logical::<f64>(sf);
    let size = window.inner_size().to_logical::<f64>(sf);
    let x = (p.x - pos.x) / size.width;
    let y = (p.y - pos.y) / size.height;
    ((0.0..=1.0).contains(&x) && (0.0..=1.0).contains(&y)).then_some([x as f32, (1.0 - y) as f32])
}

/// macOS reports full-screen apps through winit's `Occluded` event instead.
pub fn covered_by_fullscreen_app(_window: &Window) -> bool {
    false
}

pub fn restore_desktop() {}
