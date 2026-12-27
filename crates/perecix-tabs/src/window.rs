//! The tab and the panel that opens from it, the same in every Perecix app: moving the pointer over the tab opens the panel, moving
//! away closes it, a click opens or closes it, and the tab can be dragged to any edge of any screen.
//!
//! The app gives three pages (`Part`), says where the tab is kept in its settings (`Host`), and calls the functions here
//! from its commands. The pages get the events `tab` (`Look`) and `tab-panel` (whether it is open).

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use parking_lot::Mutex;
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder};

#[cfg(feature = "pointer")]
pub use crate::screen::POINTER;
use crate::screen::{area, cursor, find, monitor_at, put, rect, zoom};
use crate::seat::Seat;
pub use crate::seat::Spot;
use crate::{Rect, Shared, LONG, SHORT};

pub const TAB: &str = "tab";
pub const PANEL: &str = "tab-panel";

/// Room for the shadow around the panel's card, in points.
pub const MARGIN: f64 = 10.0;
/// The panel closes this long after the pointer has left it.
const CLOSE: Duration = Duration::from_millis(100);

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Part {
    Tab,
    Panel,
}

pub trait Host: Send + Sync + 'static {
    fn spot(&self, app: &AppHandle) -> Spot;
    /// Saves where it has been dragged.
    fn keep(&self, app: &AppHandle, spot: Spot);
    fn page(&self, part: Part) -> WebviewUrl;
    /// What a screen reader calls the window.
    fn title(&self, app: &AppHandle, part: Part) -> String;
    fn width(&self) -> f64;
    /// Once for every window, after it is made.
    fn made(&self, _window: &WebviewWindow) {}
    /// Something is going on over the whole screen: moving the pointer to the tab does not open it.
    fn busy(&self, _app: &AppHandle) -> bool {
        false
    }
    /// The panel is about to be seen; the keyboard is still where it was.
    fn opening(&self, _app: &AppHandle) {}
    /// The panel stays open when the pointer leaves it: the user has pinned it.
    fn pinned(&self, _app: &AppHandle) -> bool {
        false
    }
    /// The panel has been closed.
    fn closed(&self, _app: &AppHandle) {}
}

#[derive(Clone, Debug, Serialize)]
pub struct Look {
    pub edge: String,
    pub dragging: bool,
}

#[derive(Default)]
struct Ui {
    hover: Option<Instant>,
    outside: Option<Instant>,
    /// Closed by a click: moving the pointer does not open it until it has left the tab.
    rest: bool,
}

struct Tab {
    host: Box<dyn Host>,
    seat: Seat,
    ui: Mutex<Ui>,
    open: AtomicBool,
    height: Mutex<f64>,
}

fn tab(app: &AppHandle) -> Option<tauri::State<'_, Tab>> {
    app.try_state::<Tab>()
}

/// Makes the windows and starts watching the pointer. `dir`: the folder shared with the other apps (`crate::folder`).
/// `name` and `rank`: see `Wish`.
pub fn start(app: &AppHandle, dir: PathBuf, name: &'static str, rank: u8, host: impl Host) -> tauri::Result<()> {
    let make = |label: &str, part: Part, w: f64, h: f64| -> tauri::Result<WebviewWindow> {
        let w = WebviewWindowBuilder::new(app, label, host.page(part))
            .title(host.title(app, part))
            .inner_size(w, h)
            .decorations(false)
            .transparent(true)
            .shadow(false)
            .resizable(false)
            .maximizable(false)
            .minimizable(false)
            .always_on_top(true)
            .skip_taskbar(true)
            .focused(false)
            .accept_first_mouse(true)
            .visible_on_all_workspaces(true)
            .visible(false)
            .build()?;
        host.made(&w);
        Ok(w)
    };
    make(TAB, Part::Tab, SHORT, LONG)?;
    make(PANEL, Part::Panel, host.width() + 2.0 * MARGIN, 300.0)?;
    app.manage(Tab { host: Box::new(host), seat: Seat::new(dir, name, rank), ui: Mutex::default(), open: AtomicBool::new(false), height: Mutex::new(300.0) });
    apply(app);
    let a = app.clone();
    std::thread::spawn(move || watch(&a));
    Ok(())
}

/// The keyboard stays with the program in which the user is typing. (On Windows Tauri would take it away.)
fn show(w: &WebviewWindow) {
    #[cfg(windows)]
    if let Ok(h) = w.hwnd() {
        use windows_sys::Win32::UI::WindowsAndMessaging::{ShowWindow, SW_SHOWNOACTIVATE};
        unsafe { ShowWindow(h.0 as _, SW_SHOWNOACTIVATE) };
    }
    #[cfg(not(windows))]
    let _ = w.show();
}

fn hide(w: &WebviewWindow) {
    let _ = w.hide();
    // Tauri does not know about a window shown by `show`.
    #[cfg(windows)]
    if let Ok(h) = w.hwnd() {
        use windows_sys::Win32::UI::WindowsAndMessaging::{ShowWindow, SW_HIDE};
        unsafe { ShowWindow(h.0 as _, SW_HIDE) };
    }
}

/// Something is asked of the others or told to them through the shared folder.
pub fn shared<T>(app: &AppHandle, f: impl FnOnce(&Shared) -> T) -> Option<T> {
    tab(app).map(|t| f(&t.seat.shared))
}

/// The settings have changed: shows, hides or moves the tab, and renames the windows if the language is another.
pub fn apply(app: &AppHandle) {
    let a = app.clone();
    let _ = app.run_on_main_thread(move || {
        let Some(t) = tab(&a) else { return };
        for (label, part) in [(TAB, Part::Tab), (PANEL, Part::Panel)] {
            if let Some(w) = a.get_webview_window(label) {
                let _ = w.set_title(&t.host.title(&a, part));
            }
        }
        place(&a);
        let Some(w) = a.get_webview_window(TAB) else { return };
        if t.host.spot(&a).visible {
            show(&w);
        } else {
            hide(&w);
            hide_panel(&a);
        }
    });
}

/// Puts the tab where it belongs. On the main thread.
fn place(app: &AppHandle) {
    let (Some(t), Some(w)) = (tab(app), app.get_webview_window(TAB)) else { return };
    t.seat.place(app, &w, &t.host.spot(app));
    let _ = app.emit("tab", look(app));
    if t.open.load(Ordering::Relaxed) {
        place_panel(app);
    }
}

pub fn look(app: &AppHandle) -> Look {
    tab(app).map_or(Look { edge: "right".into(), dragging: false }, |t| {
        let held = t.seat.held();
        Look { dragging: held.is_some(), edge: held.unwrap_or_else(|| t.host.spot(app)).edge }
    })
}

// ---- Dragging

pub fn drag_start(app: &AppHandle) {
    on_main(app, |app| {
        let (Some(t), Some(w)) = (tab(app), app.get_webview_window(TAB)) else { return };
        hide_panel(app);
        t.seat.grab(app, &w, &t.host.spot(app));
        let _ = app.emit("tab", look(app));
    });
}

pub fn drag_end(app: &AppHandle) {
    on_main(app, |app| {
        let Some(t) = tab(app) else { return };
        let Some(spot) = t.seat.release() else { return };
        {
            let mut ui = t.ui.lock();
            ui.rest = true;
            ui.hover = None;
        }
        t.host.keep(app, spot);
        place(app);
    });
}

// ---- The panel

fn place_panel(app: &AppHandle) {
    let (Some(t), Some(w), Some(p)) = (tab(app), app.get_webview_window(TAB), app.get_webview_window(PANEL)) else { return };
    let Some(r) = t.seat.rect(&w) else { return };
    let Some(m) = monitor_at(app, r.x + r.w / 2.0, r.y + r.h / 2.0).or_else(|| find(app, "")) else { return };
    let (k, [ax, ay, aw, ah]) = (zoom(&m), area(&m));
    let (w, h) = ((t.host.width() + 2.0 * MARGIN) * k, ((*t.height.lock() + 2.0 * MARGIN) * k).min(ah));
    // Right beside the tab, but not over it: a click on the tab has to reach the tab.
    let (x, y) = match look(app).edge.as_str() {
        "left" => (r.x + r.w, r.y + r.h / 2.0 - h * 0.3),
        "top" => (r.x + r.w / 2.0 - w / 2.0, r.y + r.h),
        "bottom" => (r.x + r.w / 2.0 - w / 2.0, r.y - h),
        _ => (r.x - w, r.y + r.h / 2.0 - h * 0.3),
    };
    // Only the shadow may hang over the screen.
    let e = MARGIN * k;
    let (x, y) = (x.min(ax + aw - w + e).max(ax - e), y.min(ay + ah - h + e).max(ay - e));
    put(&p, &Rect { x, y, w, h }, k);
}

/// The page tells how tall its card is.
pub fn panel_height(app: &AppHandle, h: f64) {
    let Some(t) = tab(app) else { return };
    let h = if h.is_finite() { h.clamp(40.0, 900.0) } else { 300.0 };
    if (std::mem::replace(&mut *t.height.lock(), h) - h).abs() > 0.5 && t.open.load(Ordering::Relaxed) {
        place_panel(app);
    }
}

fn show_panel(app: &AppHandle, focus: bool) {
    let (Some(t), Some(p)) = (tab(app), app.get_webview_window(PANEL)) else { return };
    t.host.opening(app);
    place_panel(app);
    if focus {
        let _ = p.show();
        let _ = p.set_focus();
    } else {
        show(&p);
    }
    t.open.store(true, Ordering::Relaxed);
    t.ui.lock().outside = None;
    let _ = app.emit("tab-panel", true);
}

pub fn hide_panel(app: &AppHandle) {
    let (Some(t), Some(p)) = (tab(app), app.get_webview_window(PANEL)) else { return };
    if t.open.swap(false, Ordering::Relaxed) {
        hide(&p);
        t.host.closed(app);
        let _ = app.emit("tab-panel", false);
    }
}

pub fn panel_open(app: &AppHandle) -> bool {
    tab(app).is_some_and(|t| t.open.load(Ordering::Relaxed))
}

/// A click on the tab.
pub fn toggle(app: &AppHandle) {
    let Some(t) = tab(app) else { return };
    if t.open.load(Ordering::Relaxed) {
        hide_panel(app);
        let mut ui = t.ui.lock();
        ui.rest = true;
        ui.hover = None;
    } else {
        show_panel(app, true);
    }
}

// ---- Watching

fn on_main(app: &AppHandle, f: impl FnOnce(&AppHandle) + Send + 'static) {
    let a = app.clone();
    let _ = app.run_on_main_thread(move || f(&a));
}

fn watch(app: &AppHandle) {
    let Some(t) = tab(app) else { return };
    // Only one step waits for the main thread at a time: if that is slow, they do not pile up.
    let waits = Arc::new(AtomicBool::new(false));
    loop {
        std::thread::sleep(t.seat.pause());
        let dragging = t.seat.held().is_some();
        let again = t.seat.look(app);
        if again {
            on_main(app, place);
        }
        if t.seat.pause() < Duration::from_millis(60) && !waits.swap(true, Ordering::AcqRel) {
            let w = waits.clone();
            on_main(app, move |a| {
                step(a);
                w.store(false, Ordering::Release);
            });
        }
        // The panel can be open without the tab too (`toggle` from the app's menu).
        let visible = t.host.spot(app).visible;
        if dragging || !visible && !panel_open(app) {
            continue;
        }
        let (Some((x, y)), Some(r)) = (cursor(app), app.get_webview_window(TAB).and_then(|w| t.seat.rect(&w))) else { continue };
        let on_tab = visible && r.contains(x, y, 1.0);
        let mut ui = t.ui.lock();
        if !on_tab {
            ui.rest = false;
        }
        if !t.open.load(Ordering::Relaxed) {
            // Two looks one after the other: just passing over it on the way to a scroll bar opens nothing.
            if on_tab && !ui.rest && pressed() != Some(true) && !t.seat.busy() && !t.host.busy(app) {
                if ui.hover.replace(Instant::now()).is_some() {
                    ui.hover = None;
                    on_main(app, |a| show_panel(a, false));
                }
            } else {
                ui.hover = None;
            }
            continue;
        }
        let inside = visible && r.contains(x, y, 6.0) || t.host.pinned(app) || app.get_webview_window(PANEL).and_then(|p| rect(&p)).is_some_and(|p| p.contains(x, y, 0.0));
        if inside {
            ui.outside = None;
        } else if ui.outside.get_or_insert_with(Instant::now).elapsed() >= CLOSE {
            ui.outside = None;
            on_main(app, hide_panel);
        }
    }
}

/// One step of dragging or gliding.
fn step(app: &AppHandle) {
    let (Some(t), Some(w)) = (tab(app), app.get_webview_window(TAB)) else { return };
    if t.seat.held().is_none() {
        if t.seat.tick(&w) && t.open.load(Ordering::Relaxed) {
            place_panel(app);
        }
    } else if pressed() == Some(false) {
        // Where the system does not tell it, the page reports the release.
        drag_end(app);
    } else if t.seat.follow(app, &w) {
        let _ = app.emit("tab", look(app));
    }
}

/// Whether the main mouse button is down, if the system tells.
fn pressed() -> Option<bool> {
    #[cfg(feature = "pointer")]
    if let Some((_, _, down)) = POINTER.lock().ok().and_then(|p| *p) {
        return Some(down);
    }
    #[cfg(target_os = "macos")]
    {
        #[link(name = "ApplicationServices", kind = "framework")]
        extern "C" {
            fn CGEventSourceButtonState(state: i32, button: u32) -> bool;
        }
        // The state of the whole session, the left button.
        Some(unsafe { CGEventSourceButtonState(0, 0) })
    }
    #[cfg(windows)]
    {
        #[link(name = "user32")]
        extern "system" {
            fn GetAsyncKeyState(key: i32) -> i16;
            fn GetSystemMetrics(what: i32) -> i32;
        }
        // With swapped buttons (SM_SWAPBUTTON) the main one is the right.
        Some(unsafe { GetAsyncKeyState(if GetSystemMetrics(23) != 0 { 2 } else { 1 }) } < 0)
    }
    #[cfg(not(any(windows, target_os = "macos")))]
    {
        None
    }
}
