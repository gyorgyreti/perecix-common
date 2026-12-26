//! Screens, windows and the pointer in the same units.
//!
//! Those are points on a Mac and pixels on Windows: the units in which the screens lie side by side there. Tauri multiplies
//! the Mac's by the magnification of one screen or another: `unit` takes that back.

use tauri::{AppHandle, LogicalPosition, LogicalSize, Monitor, PhysicalPosition, WebviewWindow};

use crate::{Rect, Wish, LONG, SHORT};

fn unit(scale: f64) -> f64 {
    if cfg!(target_os = "macos") { scale } else { 1.0 }
}
/// How many of these units a point is.
pub fn zoom(m: &Monitor) -> f64 {
    m.scale_factor() / unit(m.scale_factor())
}

pub fn area(m: &Monitor) -> [f64; 4] {
    let (a, k) = (m.work_area(), unit(m.scale_factor()));
    [f64::from(a.position.x) / k, f64::from(a.position.y) / k, f64::from(a.size.width) / k, f64::from(a.size.height) / k]
}

pub fn rect(w: &WebviewWindow) -> Option<Rect> {
    let (p, s, k) = (w.outer_position().ok()?, w.outer_size().ok()?, unit(w.scale_factor().ok()?));
    Some(Rect { x: f64::from(p.x) / k, y: f64::from(p.y) / k, w: f64::from(s.width) / k, h: f64::from(s.height) / k })
}

/// The page of the tab keeps its size, and only what is there of it changes (`frame`): a page is not seen for a moment, or is
/// seen at a wrong place, whenever it gets another size.
pub const STEADY: bool = cfg!(any(windows, target_os = "macos"));

/// Puts the window so that its page is at `page`, but only this `part` of it (from its corner) is there: neither seen nor
/// clicked elsewhere. On Windows the window is as large as the page, and is cut to that part; on a Mac it is as large as the
/// part, and the page hangs over it. On the main thread.
pub fn frame(w: &WebviewWindow, page: &Rect, part: Option<Rect>, zoom: f64) {
    #[cfg(target_os = "macos")]
    {
        let _ = zoom;
        mac::frame(w, page, &part.map_or(*page, |p| Rect { x: page.x + p.x, y: page.y + p.y, ..p }));
    }
    #[cfg(not(target_os = "macos"))]
    put(w, page, zoom);
    #[cfg(windows)]
    cut(w, part);
}

/// Where the page is of which this `part` is there.
pub fn page(w: &WebviewWindow, part: Option<Rect>) -> Option<Rect> {
    let (r, p) = (rect(w)?, part.filter(|_| cfg!(target_os = "macos")));
    Some(p.map_or(r, |p| Rect { x: r.x - p.x, y: r.y - p.y, ..r }))
}

#[cfg(windows)]
fn cut(w: &WebviewWindow, part: Option<Rect>) {
    use std::ffi::c_void;
    use std::ptr::null_mut;
    #[link(name = "gdi32")]
    extern "system" {
        fn CreateRectRgn(left: i32, top: i32, right: i32, bottom: i32) -> *mut c_void;
        fn DeleteObject(it: *mut c_void) -> i32;
        fn EqualRgn(a: *mut c_void, b: *mut c_void) -> i32;
    }
    #[link(name = "user32")]
    extern "system" {
        fn GetWindowRgn(window: *mut c_void, into: *mut c_void) -> i32;
        fn SetWindowRgn(window: *mut c_void, region: *mut c_void, redraw: i32) -> i32;
    }
    let Ok(h) = w.hwnd() else { return };
    bare(h.0 as _);
    // SAFETY: the window is ours; it takes over the region it gets, the others are deleted here.
    unsafe {
        let now = CreateRectRgn(0, 0, 0, 0);
        // 0: it has none.
        let has = GetWindowRgn(h.0 as _, now) != 0;
        let to = part.map_or(null_mut(), |r| CreateRectRgn(r.x as i32, r.y as i32, (r.x + r.w) as i32, (r.y + r.h) as i32));
        let same = if to.is_null() { !has } else { has && EqualRgn(now, to) != 0 };
        DeleteObject(now);
        if !same {
            SetWindowRgn(h.0 as _, to, 1);
        } else if !to.is_null() {
            DeleteObject(to);
        }
    }
}

/// Takes away the frame and the title that the window has, though they are never seen: once it is cut, Windows would draw them,
/// as old ones, over what is transparent.
#[cfg(windows)]
fn bare(window: *mut std::ffi::c_void) {
    use std::ffi::c_void;
    type Proc = unsafe extern "system" fn(*mut c_void, u32, usize, isize, usize, usize) -> isize;
    #[link(name = "comctl32")]
    extern "system" {
        fn DefSubclassProc(window: *mut c_void, what: u32, w: usize, l: isize) -> isize;
        fn GetWindowSubclass(window: *mut c_void, proc: Proc, id: usize, data: *mut usize) -> i32;
        fn SetWindowSubclass(window: *mut c_void, proc: Proc, id: usize, data: usize) -> i32;
    }
    #[link(name = "user32")]
    extern "system" {
        fn GetWindowLongW(window: *mut c_void, what: i32) -> u32;
        fn SetWindowLongW(window: *mut c_void, what: i32, to: u32) -> u32;
    }
    const STYLE: i32 = -16;
    // WS_CAPTION, WS_SYSMENU, WS_THICKFRAME, WS_MINIMIZEBOX, WS_MAXIMIZEBOX
    const FRAME: u32 = 0x00C0_0000 | 0x0008_0000 | 0x0004_0000 | 0x0002_0000 | 0x0001_0000;
    // Tauri would put them back.
    unsafe extern "system" fn proc(window: *mut c_void, what: u32, w: usize, l: isize, _id: usize, _data: usize) -> isize {
        const WM_STYLECHANGING: u32 = 0x007C;
        let r = DefSubclassProc(window, what, w, l);
        if what == WM_STYLECHANGING && w as i32 == STYLE {
            // STYLESTRUCT: the old one and the new one.
            (*(l as *mut [u32; 2]))[1] &= !FRAME;
        }
        r
    }
    // SAFETY: on the main thread, whose window this is.
    unsafe {
        let mut data = 0;
        if GetWindowSubclass(window, proc, 1, &mut data) == 0 {
            SetWindowSubclass(window, proc, 1, 0);
        }
        let style = GetWindowLongW(window, STYLE);
        if style & FRAME != 0 {
            SetWindowLongW(window, STYLE, style & !FRAME);
        }
    }
}

#[cfg(target_os = "macos")]
mod mac {
    use objc2::runtime::AnyObject;
    use objc2::{class, msg_send};
    use objc2_core_foundation::{CGPoint, CGRect, CGSize};
    use tauri::WebviewWindow;

    use crate::Rect;

    #[link(name = "CoreGraphics", kind = "framework")]
    extern "C" {
        fn CGMainDisplayID() -> u32;
        fn CGDisplayBounds(display: u32) -> CGRect;
    }

    /// The window at `seen`, the page at `page`, in one step.
    pub fn frame(w: &WebviewWindow, page: &Rect, seen: &Rect) {
        let (page, seen) = (*page, *seen);
        let _ = w.with_webview(move |v| {
            let (web, window) = (v.inner().cast::<AnyObject>(), v.ns_window().cast::<AnyObject>());
            // AppKit counts from the bottom of the main screen.
            // SAFETY: both are alive, and this runs on the main thread.
            unsafe {
                let tall = CGDisplayBounds(CGMainDisplayID()).size.height;
                let to = CGRect { origin: CGPoint { x: seen.x, y: tall - seen.y - seen.h }, size: CGSize { width: seen.w, height: seen.h } };
                let at = CGRect { origin: CGPoint { x: page.x - seen.x, y: seen.y + seen.h - page.y - page.h }, size: CGSize { width: page.w, height: page.h } };
                let (now, was): (CGRect, CGRect) = (msg_send![window, frame], msg_send![web, frame]);
                if now == to && was == at {
                    return;
                }
                let _: () = msg_send![class!(CATransaction), begin];
                let _: () = msg_send![class!(CATransaction), setDisableActions: true];
                if was != at {
                    // Its size does not follow the window's.
                    let _: () = msg_send![web, setAutoresizingMask: 0usize];
                    let _: () = msg_send![web, setFrame: at];
                }
                if now.size == to.size {
                    let _: () = msg_send![window, setFrameOrigin: to.origin];
                } else {
                    let _: () = msg_send![window, setFrame: to, display: true];
                }
                let _: () = msg_send![class!(CATransaction), commit];
            }
        });
    }
}

/// Moves and resizes a window, if it is not there yet.
pub fn put(w: &WebviewWindow, r: &Rect, zoom: f64) {
    let now = rect(w);
    let same = |d: [f64; 2], most: f64| d.iter().all(|d| d.abs() < most);
    let sized = now.is_some_and(|now| same([now.w - r.w, now.h - r.h], 1.0));
    if sized && now.is_some_and(|now| same([now.x - r.x, now.y - r.y], 0.5)) {
        return;
    }
    if !sized {
        let _ = w.set_size(LogicalSize::new(r.w / zoom, r.h / zoom));
    }
    let _ = if cfg!(target_os = "macos") {
        w.set_position(LogicalPosition::new(r.x, r.y))
    } else {
        w.set_position(PhysicalPosition::new(r.x.round() as i32, r.y.round() as i32))
    };
}

/// For tests: a pointer (and whether its button is down) in the place of the real one.
#[cfg(feature = "pointer")]
pub static POINTER: std::sync::Mutex<Option<(f64, f64, bool)>> = std::sync::Mutex::new(None);

pub fn cursor(app: &AppHandle) -> Option<(f64, f64)> {
    #[cfg(feature = "pointer")]
    if let Some((x, y, _)) = *POINTER.lock().ok()? {
        return Some((x, y));
    }
    let (p, k) = (app.cursor_position().ok()?, unit(app.primary_monitor().ok()??.scale_factor()));
    Some((p.x / k, p.y / k))
}

pub fn monitor_at(app: &AppHandle, x: f64, y: f64) -> Option<Monitor> {
    let has = |m: &Monitor| {
        let (p, s, k) = (m.position(), m.size(), unit(m.scale_factor()));
        let (px, py) = (f64::from(p.x) / k, f64::from(p.y) / k);
        x >= px && y >= py && x < px + f64::from(s.width) / k && y < py + f64::from(s.height) / k
    };
    app.available_monitors().ok()?.into_iter().find(has)
}

/// The screen of this name, otherwise the main one.
pub fn find(app: &AppHandle, name: &str) -> Option<Monitor> {
    let all = app.available_monitors().ok()?;
    let named = all.iter().find(|m| !name.is_empty() && m.name().is_some_and(|n| n == name)).cloned();
    named.or_else(|| app.primary_monitor().ok().flatten()).or_else(|| all.into_iter().next())
}

/// What an app tells the others about its tab.
pub fn wish(app: &str, rank: u8, m: &Monitor, edge: &str, ratio: f64, moved: u64) -> Wish {
    let k = zoom(m);
    Wish { app: app.into(), edge: edge.into(), area: area(m), ratio, long: (LONG * k).round(), short: (SHORT * k).round(), moved, rank }
}
