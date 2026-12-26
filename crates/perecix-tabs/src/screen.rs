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
/// clicked elsewhere. The window is as large as the part, and the page hangs over it. On the main thread.
pub fn frame(w: &WebviewWindow, page: &Rect, part: Option<Rect>, zoom: f64) {
    let seen = part.map_or(*page, |p| Rect { x: page.x + p.x, y: page.y + p.y, ..p });
    #[cfg(target_os = "macos")]
    mac::frame(w, page, &seen);
    #[cfg(windows)]
    win::frame(w, page, &seen);
    #[cfg(any(windows, target_os = "macos"))]
    let _ = zoom;
    #[cfg(not(any(windows, target_os = "macos")))]
    put(w, &seen, zoom);
}

/// Where the page is of which this `part` is there.
pub fn page(w: &WebviewWindow, part: Option<Rect>) -> Option<Rect> {
    let r = rect(w)?;
    Some(part.map_or(r, |p| Rect { x: r.x - p.x, y: r.y - p.y, ..r }))
}

#[cfg(windows)]
mod win {
    use std::ffi::c_void;
    use std::ptr::null_mut;
    use std::sync::atomic::{AtomicBool, AtomicI32, Ordering::Relaxed};

    use tauri::WebviewWindow;

    use crate::Rect;

    type Window = *mut c_void;
    type Proc = unsafe extern "system" fn(Window, u32, usize, isize, usize, usize) -> isize;
    #[link(name = "comctl32")]
    extern "system" {
        fn DefSubclassProc(window: Window, what: u32, w: usize, l: isize) -> isize;
        fn SetWindowSubclass(window: Window, proc: Proc, id: usize, data: usize) -> i32;
    }
    #[link(name = "user32")]
    extern "system" {
        fn FindWindowExW(parent: Window, after: Window, class: *const u16, title: *const u16) -> Window;
        fn GetWindowRect(window: Window, into: *mut [i32; 4]) -> i32;
        fn SetWindowPos(window: Window, after: Window, x: i32, y: i32, w: i32, h: i32, how: u32) -> i32;
    }
    /// SWP_NOZORDER | SWP_NOACTIVATE | SWP_NOOWNERZORDER | SWP_NOCOPYBITS
    const HOW: u32 = 0x0004 | 0x0010 | 0x0200 | 0x0100;
    const SWP_NOSIZE: u32 = 0x0001;

    /// Where the page begins in the window. (An app has one tab.)
    static AT: [AtomicI32; 2] = [AtomicI32::new(0), AtomicI32::new(0)];
    /// The page gets the size of the window now.
    static FIT: AtomicBool = AtomicBool::new(false);

    /// The page in the window. (The webview has a window of its own in it.)
    unsafe fn inner(window: Window) -> Window {
        let class: Vec<u16> = "WRY_WEBVIEW\0".encode_utf16().collect();
        FindWindowExW(window, null_mut(), class.as_ptr(), std::ptr::null())
    }
    unsafe fn place_page(window: Window) {
        let page = inner(window);
        let ([x, y], mut now, mut out) = (AT.each_ref().map(|v| v.load(Relaxed)), [0; 4], [0; 4]);
        if !page.is_null() && GetWindowRect(page, &mut now) != 0 && GetWindowRect(window, &mut out) != 0 && [now[0] - out[0], now[1] - out[1]] != [x, y] {
            SetWindowPos(page, null_mut(), x, y, 0, 0, HOW | SWP_NOSIZE);
        }
    }

    unsafe extern "system" fn watch(window: Window, what: u32, w: usize, l: isize, _id: usize, _data: usize) -> isize {
        const WM_SIZE: u32 = 0x0005;
        const WM_WINDOWPOSCHANGED: u32 = 0x0047;
        if !FIT.load(Relaxed) {
            match what {
                // The page would be made as large as the window.
                WM_SIZE => return 0,
                // Before anybody else hears of it: the two are never seen apart.
                WM_WINDOWPOSCHANGED => place_page(window),
                _ => {}
            }
        }
        DefSubclassProc(window, what, w, l)
    }

    /// The window at `seen`, the page at `page`, in one step.
    pub fn frame(w: &WebviewWindow, page: &Rect, seen: &Rect) {
        let Ok(h) = w.hwnd() else { return };
        let window: Window = h.0 as _;
        let whole = |r: &Rect| [r.x, r.y, r.w, r.h].map(|v| v.round() as i32);
        let ([px, py, pw, ph], [x, y, sw, sh]) = (whole(page), whole(seen));
        // SAFETY: the window is ours, and this is its thread.
        unsafe {
            // Once more is no trouble.
            SetWindowSubclass(window, watch, 1, 0);
            let mut now = [0; 4];
            let it = inner(window);
            if !it.is_null() && GetWindowRect(it, &mut now) != 0 && [now[2] - now[0], now[3] - now[1]] != [pw, ph] {
                AT.iter().for_each(|v| v.store(0, Relaxed));
                FIT.store(true, Relaxed);
                SetWindowPos(window, null_mut(), px, py, pw, ph, HOW);
                FIT.store(false, Relaxed);
            }
            AT[0].store(px - x, Relaxed);
            AT[1].store(py - y, Relaxed);
            if GetWindowRect(window, &mut now) != 0 && now != [x, y, x + sw, y + sh] {
                SetWindowPos(window, null_mut(), x, y, sw, sh, HOW);
            }
            place_page(window);
        }
    }
}

#[cfg(target_os = "macos")]
mod mac {
    use objc2::runtime::AnyObject;
    use objc2::{class, msg_send, sel};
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
                    // Its size does not follow the window's, and what hangs over is no reason to begin lower: it would take that
                    // for the place of a title.
                    let _: () = msg_send![web, setAutoresizingMask: 0usize];
                    if msg_send![web, respondsToSelector: sel!(_setAutomaticallyAdjustsContentInsets:)] {
                        let _: () = msg_send![web, _setAutomaticallyAdjustsContentInsets: false];
                    }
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
