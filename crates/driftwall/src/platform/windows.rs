//! Windows backend.
//!
//! Classic live-wallpaper technique: send the undocumented `0x052C` message to
//! `Progman`, which makes Explorer create a `WorkerW` window between the desktop
//! icons and the static wallpaper. Our window is re-parented into it.
//!
//! * Windows 10 / 11 before 24H2: the `WorkerW` is a top-level sibling right
//!   after the window that hosts `SHELLDLL_DefView` (the icons).
//! * Windows 11 24H2+: the `WorkerW` is a child of `Progman`. We parent to
//!   `Progman` and place our window just below `SHELLDLL_DefView`.

use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use std::ptr::null_mut;
use windows_sys::Win32::Foundation::{BOOL, HWND, LPARAM, POINT, RECT};
use windows_sys::Win32::Graphics::Gdi::{
    GetMonitorInfoW, MonitorFromWindow, MONITORINFO, MONITOR_DEFAULTTONULL,
};
use windows_sys::Win32::UI::WindowsAndMessaging::*;
use winit::monitor::MonitorHandle;
use winit::window::Window;

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn hwnd_of(window: &Window) -> Option<HWND> {
    let handle = window.window_handle().ok()?;
    match handle.as_raw() {
        RawWindowHandle::Win32(h) => Some(h.hwnd.get() as HWND),
        _ => None,
    }
}

fn find(parent: HWND, after: HWND, class: &str) -> HWND {
    let class = wide(class);
    unsafe { FindWindowExW(parent, after, class.as_ptr(), std::ptr::null()) }
}

unsafe extern "system" fn find_legacy_workerw(hwnd: HWND, out: LPARAM) -> BOOL {
    if !find(hwnd, null_mut(), "SHELLDLL_DefView").is_null() {
        // The WorkerW we want is the next top-level window after this one.
        *(out as *mut HWND) = find(null_mut(), hwnd, "WorkerW");
        return 0; // stop enumerating
    }
    1
}

/// Where to put the wallpaper window.
struct DesktopHost {
    parent: HWND,
    /// Sibling to insert *after* (i.e. below), if any.
    below: HWND,
}

fn desktop_host() -> Option<DesktopHost> {
    unsafe {
        let progman = find(null_mut(), null_mut(), "Progman");
        if progman.is_null() {
            return None;
        }
        let mut result = 0usize;
        SendMessageTimeoutW(progman, 0x052C, 0xD, 0x1, SMTO_NORMAL, 1000, &mut result);

        // Windows 11 24H2+: everything lives under Progman.
        if !find(progman, null_mut(), "WorkerW").is_null() {
            let icons = find(progman, null_mut(), "SHELLDLL_DefView");
            return Some(DesktopHost {
                parent: progman,
                below: icons,
            });
        }

        // Older layout.
        let mut workerw: HWND = null_mut();
        EnumWindows(
            Some(find_legacy_workerw),
            &mut workerw as *mut HWND as LPARAM,
        );
        Some(DesktopHost {
            parent: if workerw.is_null() { progman } else { workerw },
            below: null_mut(),
        })
    }
}

/// Re-parents `window` behind the desktop icons and stretches it over `monitor`.
pub fn attach_to_desktop(window: &Window, monitor: &MonitorHandle) {
    let (Some(hwnd), Some(host)) = (hwnd_of(window), desktop_host()) else {
        log::error!("could not find the Windows desktop host window");
        return;
    };
    unsafe {
        let style = GetWindowLongPtrW(hwnd, GWL_STYLE) as u32;
        let style = (style & !(WS_POPUP | WS_CAPTION | WS_THICKFRAME)) | WS_CHILD;
        SetWindowLongPtrW(hwnd, GWL_STYLE, style as isize);
        SetParent(hwnd, host.parent);

        // Child coordinates are relative to the parent's top-left corner.
        let mut parent_rect: RECT = std::mem::zeroed();
        GetWindowRect(host.parent, &mut parent_rect);
        let pos = monitor.position();
        let size = monitor.size();

        let (insert_after, flags) = if host.below.is_null() {
            (null_mut(), SWP_NOZORDER)
        } else {
            (host.below, 0)
        };
        SetWindowPos(
            hwnd,
            insert_after,
            pos.x - parent_rect.left,
            pos.y - parent_rect.top,
            size.width as i32,
            size.height as i32,
            flags | SWP_NOACTIVATE | SWP_SHOWWINDOW,
        );
    }
}

/// Cursor position over `window`, normalised to `0..1` with a bottom-left origin.
pub fn cursor_in_window(window: &Window) -> Option<[f32; 2]> {
    let hwnd = hwnd_of(window)?;
    unsafe {
        let mut p = POINT { x: 0, y: 0 };
        let mut r: RECT = std::mem::zeroed();
        if GetCursorPos(&mut p) == 0 || GetWindowRect(hwnd, &mut r) == 0 {
            return None;
        }
        let w = (r.right - r.left).max(1) as f32;
        let h = (r.bottom - r.top).max(1) as f32;
        let x = (p.x - r.left) as f32 / w;
        let y = (p.y - r.top) as f32 / h;
        ((0.0..=1.0).contains(&x) && (0.0..=1.0).contains(&y)).then_some([x, 1.0 - y])
    }
}

fn class_name(hwnd: HWND) -> String {
    let mut buf = [0u16; 64];
    let len = unsafe { GetClassNameW(hwnd, buf.as_mut_ptr(), buf.len() as i32) };
    String::from_utf16_lossy(&buf[..len.max(0) as usize])
}

/// True when the foreground window is a full-screen app (game, video, slides)
/// on the same monitor as `window`, so rendering can pause.
pub fn covered_by_fullscreen_app(window: &Window) -> bool {
    let Some(ours) = hwnd_of(window) else {
        return false;
    };
    unsafe {
        let fg = GetForegroundWindow();
        if fg.is_null()
            || matches!(
                class_name(fg).as_str(),
                "Progman" | "WorkerW" | "Shell_TrayWnd"
            )
        {
            return false;
        }
        let monitor = MonitorFromWindow(fg, MONITOR_DEFAULTTONULL);
        if monitor.is_null() || monitor != MonitorFromWindow(ours, MONITOR_DEFAULTTONULL) {
            return false;
        }
        let mut info: MONITORINFO = std::mem::zeroed();
        info.cbSize = std::mem::size_of::<MONITORINFO>() as u32;
        let mut r: RECT = std::mem::zeroed();
        if GetMonitorInfoW(monitor, &mut info) == 0 || GetWindowRect(fg, &mut r) == 0 {
            return false;
        }
        let m = info.rcMonitor;
        r.left <= m.left && r.top <= m.top && r.right >= m.right && r.bottom >= m.bottom
    }
}

/// Repaints the normal static wallpaper after our windows are gone.
pub fn restore_desktop() {
    unsafe {
        let mut path = [0u16; 260];
        if SystemParametersInfoW(
            SPI_GETDESKWALLPAPER,
            path.len() as u32,
            path.as_mut_ptr().cast(),
            0,
        ) != 0
        {
            SystemParametersInfoW(
                SPI_SETDESKWALLPAPER,
                0,
                path.as_mut_ptr().cast(),
                SPIF_SENDCHANGE,
            );
        }
    }
}
