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

/// The window of the tab keeps its size, and only what is there of it changes (`frame`): its page is not seen for a moment, or
/// is seen at a wrong place, whenever the window gets another size.
pub const STEADY: bool = cfg!(any(windows, target_os = "macos"));

/// Puts the window there, but only this `part` of it (from its corner) is there for the pointer: elsewhere what is under it can
/// be clicked. (Its page is transparent there.) On the main thread.
pub fn frame(w: &WebviewWindow, r: &Rect, part: Option<Rect>, zoom: f64) {
    put(w, r, zoom);
    #[cfg(any(windows, target_os = "macos"))]
    through::except(w, *r, part.map_or(*r, |p| Rect { x: r.x + p.x, y: r.y + p.y, ..p }));
    #[cfg(not(any(windows, target_os = "macos")))]
    let _ = part;
}

/// A system can only be told whether a whole window is there for the pointer: it is not while the pointer is over what is
/// transparent of it. (Otherwise it is, so a finger that comes from nowhere finds the tab at once.)
#[cfg(any(windows, target_os = "macos"))]
mod through {
    use std::sync::{Mutex, Once};
    use std::time::Duration;

    use tauri::WebviewWindow;

    use super::system::{held, let_through, pointer};
    use crate::Rect;

    /// The window, and what is there of it. (An app has one tab.)
    static HERE: Mutex<Option<(Rect, Rect)>> = Mutex::new(None);
    static WATCH: Once = Once::new();

    pub fn except(w: &WebviewWindow, window: Rect, part: Rect) {
        *HERE.lock().unwrap_or_else(|e| e.into_inner()) = Some((window, part));
        WATCH.call_once(|| {
            let w = w.clone();
            std::thread::spawn(move || watch(&w));
        });
    }

    /// How far it is from there; 0: it is over it.
    fn far(r: &Rect, (x, y): (f64, f64)) -> f64 {
        let side = |from: f64, long: f64, at: f64| match at - from {
            d if d < 0.0 => -d,
            // The first one after it is not its own.
            d if d >= long => d - long + 1.0,
            _ => 0.0,
        };
        side(r.x, r.w, x).max(side(r.y, r.h, y))
    }

    fn watch(w: &WebviewWindow) {
        loop {
            let here = *HERE.lock().unwrap_or_else(|e| e.into_inner());
            let mut near = false;
            if let Some(((window, part), at)) = here.zip(pointer()) {
                let away = far(&window, at);
                near = away < 300.0;
                let through = away == 0.0 && far(&part, at) > 0.0;
                // Whatever is held down goes on until it is let go.
                if !through || !held() {
                    let_through(w, through);
                }
            }
            std::thread::sleep(Duration::from_millis(if near { 8 } else { 40 }));
        }
    }

    #[test]
    fn over_it_or_not() {
        let r = Rect { x: 100.0, y: 50.0, w: 18.0, h: 84.0 };
        assert_eq!([(100.0, 50.0), (117.9, 133.9), (99.0, 60.0), (118.0, 60.0), (110.0, 144.0)].map(|p| far(&r, p)), [0.0, 0.0, 1.0, 1.0, 11.0]);
    }
}

#[cfg(target_os = "macos")]
mod system {
    use std::ffi::c_void;
    use std::ptr::null;
    use std::sync::atomic::{AtomicBool, Ordering::Relaxed};

    use tauri::WebviewWindow;

    #[repr(C)]
    struct Point {
        x: f64,
        y: f64,
    }
    #[link(name = "CoreGraphics", kind = "framework")]
    extern "C" {
        fn CGEventCreate(source: *const c_void) -> *const c_void;
        fn CGEventGetLocation(event: *const c_void) -> Point;
        fn CGEventSourceButtonState(state: i32, button: u32) -> bool;
    }
    #[link(name = "CoreFoundation", kind = "framework")]
    extern "C" {
        fn CFRelease(it: *const c_void);
    }

    pub fn pointer() -> Option<(f64, f64)> {
        // SAFETY: the event is ours until it is released.
        unsafe {
            let e = CGEventCreate(null());
            if e.is_null() {
                return None;
            }
            let p = CGEventGetLocation(e);
            CFRelease(e);
            Some((p.x, p.y))
        }
    }

    /// The left button.
    pub fn held() -> bool {
        // SAFETY: it only asks. (0: of this session; 0: the left button)
        unsafe { CGEventSourceButtonState(0, 0) }
    }

    pub fn let_through(w: &WebviewWindow, on: bool) {
        static NOW: AtomicBool = AtomicBool::new(false);
        if NOW.load(Relaxed) != on && w.set_ignore_cursor_events(on).is_ok() {
            NOW.store(on, Relaxed);
        }
    }
}

#[cfg(windows)]
mod system {
    use std::ffi::c_void;

    use tauri::WebviewWindow;

    #[link(name = "user32")]
    extern "system" {
        fn GetAsyncKeyState(key: i32) -> i16;
        fn GetCursorPos(into: *mut [i32; 2]) -> i32;
        fn GetWindowLongW(window: *mut c_void, what: i32) -> i32;
        fn SetWindowLongW(window: *mut c_void, what: i32, to: i32) -> i32;
    }
    const GWL_EXSTYLE: i32 = -20;
    const WS_EX_TRANSPARENT: i32 = 0x20;
    const WS_EX_LAYERED: i32 = 0x80000;

    pub fn pointer() -> Option<(f64, f64)> {
        let mut p = [0; 2];
        // SAFETY: it only writes there.
        (unsafe { GetCursorPos(&mut p) } != 0).then(|| (p[0].into(), p[1].into()))
    }

    /// The left button, or the right one if they are changed over.
    pub fn held() -> bool {
        // SAFETY: it only asks.
        unsafe { GetAsyncKeyState(1) < 0 || GetAsyncKeyState(2) < 0 }
    }

    /// (`set_ignore_cursor_events` makes it another kind of window each time: it could be seen.)
    pub fn let_through(w: &WebviewWindow, on: bool) {
        let Ok(h) = w.hwnd() else { return };
        // SAFETY: the window is ours.
        unsafe {
            let now = GetWindowLongW(h.0 as _, GWL_EXSTYLE);
            let to = if on { now | WS_EX_TRANSPARENT } else { now & !WS_EX_TRANSPARENT } | WS_EX_LAYERED;
            if now != to {
                SetWindowLongW(h.0 as _, GWL_EXSTYLE, to);
            }
        }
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
