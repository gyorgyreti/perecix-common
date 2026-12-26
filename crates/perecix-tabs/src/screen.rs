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

/// The window of the tab keeps its size, and only what is seen of it and can be clicked changes (`cut`). On Windows a page is
/// not seen for a moment, or is seen at a wrong place, whenever its window gets another size.
pub const STEADY: bool = cfg!(windows);

/// Only this part of the window is there: neither seen nor clicked elsewhere. `None`: all of it. (Only on Windows.)
pub fn cut(w: &WebviewWindow, part: Option<Rect>) {
    #[cfg(windows)]
    if let Ok(h) = w.hwnd() {
        #[link(name = "gdi32")]
        extern "system" {
            fn CreateRectRgn(left: i32, top: i32, right: i32, bottom: i32) -> *mut std::ffi::c_void;
        }
        #[link(name = "user32")]
        extern "system" {
            fn SetWindowRgn(window: *mut std::ffi::c_void, region: *mut std::ffi::c_void, redraw: i32) -> i32;
        }
        // SAFETY: the window is ours, and it takes the region over.
        unsafe {
            let region = part.map_or(std::ptr::null_mut(), |r| CreateRectRgn(r.x as i32, r.y as i32, (r.x + r.w) as i32, (r.y + r.h) as i32));
            SetWindowRgn(h.0 as _, region, 1);
        }
    }
    #[cfg(not(windows))]
    let _ = (w, part);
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
