//! Moves the tab's window: to its place beside the others, under the pointer while it is dragged, and out of the way of
//! another one that is dragged. What the window shows, and when it can be seen, is the app's own.
//!
//! The app asks `pause` how long to wait, then calls `look` on its watching thread, and `tick` or `follow` on the main one.

use std::path::PathBuf;
use std::sync::{Mutex, MutexGuard};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, WebviewWindow};

use crate::screen::{area, cursor, find, frame, monitor_at, page, wish, zoom, STEADY};
use crate::{Glide, Hold, Moving, Rect, Seen, Settled, Shared, Wish, EDGES};

/// The page has faded the tab out on the old edge by then, and shows it on the new one after this.
const HOP: Duration = Duration::from_millis(30);
/// The page has made the tab thin again by then.
const THIN: Duration = Duration::from_millis(240);
const LOOK: Duration = Duration::from_millis(400);

/// The tab in the app's settings.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Spot {
    pub visible: bool,
    /// left | right | top | bottom
    pub edge: String,
    /// The name of the screen; empty: the main one.
    pub monitor: String,
    pub ratio: f64,
    /// When the user put it there, in milliseconds since 1970.
    pub moved: u64,
}

impl Default for Spot {
    fn default() -> Self {
        Self { visible: true, edge: "right".into(), monitor: String::new(), ratio: 0.25, moved: 0 }
    }
}

impl Spot {
    pub fn sanitized(mut self) -> Self {
        if !EDGES.contains(&self.edge.as_str()) {
            self.edge = "right".into();
        }
        self.ratio = if self.ratio.is_finite() { self.ratio.clamp(0.0, 1.0) } else { 0.25 };
        self
    }
}

struct Hand {
    spot: Spot,
    hold: Hold,
    moving: Moving,
    /// It has got to another edge or screen: its window goes after it then.
    hop: Option<Instant>,
}

#[derive(Default)]
struct Now {
    others: Vec<Wish>,
    settled: Settled,
    /// Where it is going: the place told to the others, and how many units a point is there.
    to: Option<(Wish, f64)>,
    glide: Option<(Glide, Instant)>,
    hand: Option<Hand>,
    /// The window is still as large (or as much of it is there) as while it was dragged, until then at least.
    loose: Option<Instant>,
    /// It was let go before its window got to the new edge.
    hop: bool,
    /// Another one is being dragged.
    moving: Option<Moving>,
    /// The others' files are read again then.
    look: Option<Instant>,
    screens: Vec<[f64; 4]>,
    /// What is there of the window's page (`frame`); `None`: all of it.
    part: Option<Rect>,
}

/// The page for the tab at `to`, and what is there of it: all while it is dragged (`loose`), otherwise only the tab.
fn seen(to: &Wish, k: f64, loose: bool) -> (Rect, Option<Rect>) {
    match (loose, STEADY) {
        (true, _) => (to.loose(k), None),
        (false, true) => (to.loose(k), Some(to.inside(k))),
        (false, false) => (to.rect(to.start(), to.long, to.short), None),
    }
}

impl Now {
    fn put(&mut self, w: &WebviewWindow, (at, part): (Rect, Option<Rect>), k: f64) {
        self.part = part;
        frame(w, &at, part, k);
    }
}

pub struct Seat {
    pub shared: Shared,
    app: &'static str,
    rank: u8,
    now: Mutex<Now>,
}

impl Seat {
    /// `dir`: the folder shared with the other apps (`crate::folder`). `app` and `rank`: see `Wish`.
    pub fn new(dir: PathBuf, app: &'static str, rank: u8) -> Self {
        let shared = Shared::open(dir, app);
        let now = Now { others: shared.others(), ..Now::default() };
        Self { shared, app, rank, now: Mutex::new(now) }
    }

    fn now(&self) -> MutexGuard<'_, Now> {
        self.now.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Where it would be if it was let go now; `None`: it is not dragged.
    pub fn held(&self) -> Option<Spot> {
        self.now().hand.as_ref().map(|h| h.spot.clone())
    }

    /// The tab is being moved, or has just been: this is not the time to open its panel.
    pub fn busy(&self) -> bool {
        let n = self.now();
        n.hand.is_some() || n.loose.is_some() || n.moving.is_some()
    }

    /// Where the tab itself is. (Its window may be larger.)
    pub fn rect(&self, w: &WebviewWindow) -> Option<Rect> {
        let n = self.now();
        let to = n.to.as_ref().filter(|_| n.loose.is_some()).map(|(to, _)| to.rect(to.start(), to.long, to.short));
        let part = n.part;
        // The main thread answers this one, and it may be waiting for `now`.
        drop(n);
        to.or_else(|| page(w, part).map(|r| part.map_or(r, |p| within(&r, &p))))
    }

    /// So long can the watching thread sleep.
    pub fn pause(&self) -> Duration {
        let n = self.now();
        Duration::from_millis(if n.glide.is_some() || n.hand.is_some() || n.loose.is_some() || n.moving.is_some() { 8 } else { 60 })
    }

    /// Puts it where it belongs. On the main thread. If it is already seen on that edge, it glides there.
    pub fn place(&self, app: &AppHandle, w: &WebviewWindow, spot: &Spot) {
        let mut n = self.now();
        if n.hand.is_some() {
            return;
        }
        let Some(m) = find(app, &spot.monitor) else { return };
        let mine = wish(self.app, self.rank, &m, &spot.edge, spot.ratio, spot.moved);
        let Now { settled, others, moving, .. } = &mut *n;
        let (told, _) = settled.settle(&mine, others);
        self.shared.publish(spot.visible.then_some(&told));
        let aside = moving.as_ref().and_then(|m| m.place_of(self.app));
        let to = Wish { ratio: aside.unwrap_or(told.ratio), ..told };
        let k = zoom(&m);
        let near = n.to.replace((to.clone(), k)).is_some_and(|(was, _)| was.edge == to.edge && was.area == to.area && was.long == to.long);
        if n.loose.is_some() && std::mem::take(&mut n.hop) {
            n.glide = None;
            n.put(w, seen(&to, k, true), k);
        } else if n.loose.is_some() || near && w.is_visible().unwrap_or(false) {
            if n.glide.is_none() {
                n.glide = page(w, n.part).map(|r| (Glide::from(&r), Instant::now()));
            }
        } else {
            n.glide = None;
            n.put(w, seen(&to, k, false), k);
        }
    }

    /// The next step of what is going on. On the main thread. Returns whether the tab has moved.
    pub fn tick(&self, w: &WebviewWindow) -> bool {
        let mut n = self.now();
        let Some((to, k)) = n.to.clone() else { return false };
        if n.hand.is_some() {
            return false;
        }
        if n.glide.is_none() && n.loose.is_some_and(|t| Instant::now() >= t) {
            n.loose = None;
            n.put(w, seen(&to, k, false), k);
            // The others have seen by now where they stay.
            self.shared.tell(None);
            return true;
        }
        let (end, part) = seen(&to, k, n.loose.is_some());
        let Some((glide, at)) = &mut n.glide else { return false };
        let secs = at.elapsed().as_secs_f64().min(0.05);
        *at = Instant::now();
        let r = glide.step(&end, secs);
        if r.is_none() {
            n.glide = None;
        }
        n.put(w, (r.unwrap_or(end), part), k);
        true
    }

    /// Looks at the others and the screens, if it is time. Returns whether the tab has to be placed again.
    pub fn look(&self, app: &AppHandle) -> bool {
        let due = {
            let n = self.now();
            if n.hand.is_some() {
                return false;
            }
            n.moving.is_none() && n.look.is_none_or(|t| Instant::now() >= t)
        };
        // The main thread answers this one, and it may be waiting for `now`.
        let screens = if due { app.available_monitors().unwrap_or_default().iter().map(area).collect() } else { Vec::new() };
        let mut n = self.now();
        if n.hand.is_some() {
            return false;
        }
        let mut again = false;
        match self.shared.moving() {
            Seen::Moving(m) => {
                again = n.moving.as_ref().and_then(|m| m.place_of(self.app)) != m.place_of(self.app);
                n.moving = Some(m);
            }
            Seen::Unsure => {}
            Seen::Gone => again = n.moving.take().is_some(),
            Seen::Nothing => {
                if let Some(m) = n.moving.take() {
                    if let Some(ratio) = m.place_of(self.app) {
                        n.settled.stay(ratio);
                    }
                    n.others = m.after(&n.others).into_iter().filter(|w| w.app != self.app).collect();
                    // By then they have all told their new places.
                    n.look = Some(Instant::now() + 2 * LOOK);
                    again = true;
                }
            }
        }
        if due && n.moving.is_none() && n.look.is_none_or(|t| Instant::now() >= t) {
            n.look = Some(Instant::now() + LOOK);
            let others = self.shared.others();
            again |= others != n.others || screens != n.screens;
            (n.others, n.screens) = (others, screens);
        }
        again
    }

    /// The user has taken hold of it, and drags it. On the main thread.
    pub fn grab(&self, app: &AppHandle, w: &WebviewWindow, spot: &Spot) {
        let mut n = self.now();
        let (Some(at), Some(r), Some((to, k))) = (cursor(app), page(w, n.part), n.to.clone()) else { return };
        if n.hand.is_some() {
            return;
        }
        // If it has only just been let go, they have not told their new places yet.
        if n.loose.is_none() {
            n.others = self.shared.others();
        }
        (n.glide, n.moving, n.loose) = (None, None, None);
        // Where it is now: it may be on its way.
        let r = n.part.map_or(r, |p| within(&r, &p));
        let hold = Hold::new(&to, &n.others, &r, at);
        let monitor = monitor_at(app, r.x + r.w / 2.0, r.y + r.h / 2.0).and_then(|m| m.name().cloned()).unwrap_or_else(|| spot.monitor.clone());
        let _ = w.set_always_on_top(true);
        n.put(w, seen(&to, k, true), k);
        n.hop = false;
        n.hand = Some(Hand { spot: Spot { monitor, ratio: to.ratio, ..spot.clone() }, hold, moving: Moving { wish: to, places: Vec::new() }, hop: None });
    }

    /// The dragged tab goes after the pointer. On the main thread. Returns whether it is at another edge or screen now.
    pub fn follow(&self, app: &AppHandle, w: &WebviewWindow) -> bool {
        let Some((x, y)) = cursor(app) else { return false };
        let Some(m) = monitor_at(app, x, y).or_else(|| find(app, "")) else { return false };
        let mut n = self.now();
        let Now { hand: Some(hand), part, .. } = &mut *n else { return false };
        let k = zoom(&m);
        let mut mine = Wish { moved: hand.spot.moved, ..wish(self.app, self.rank, &m, &hand.spot.edge, hand.spot.ratio, 0) };
        let places = hand.hold.follow(&mut mine, (x, y), k);
        let name = m.name().cloned().unwrap_or_default();
        let turned = hand.spot.edge != mine.edge || hand.spot.monitor != name;
        hand.spot = Spot { edge: mine.edge.clone(), ratio: mine.ratio, monitor: name, ..hand.spot.clone() };
        if turned {
            hand.hop = Some(Instant::now() + HOP);
        }
        let there = hand.hop.is_none_or(|t| Instant::now() >= t);
        if there {
            hand.hop = None;
            *part = None;
            frame(w, &mine.loose(k), None, k);
        }
        hand.moving = Moving { wish: mine.clone(), places };
        self.shared.tell(Some(&hand.moving));
        n.to = Some((mine, k));
        turned
    }

    /// It is let go. Returns where: that has to be saved, then `place` called. On the main thread.
    pub fn release(&self) -> Option<Spot> {
        let mut n = self.now();
        let Hand { mut spot, hold, moving: Moving { mut wish, .. }, hop } = n.hand.take()?;
        let moved = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64);
        wish.moved = moved;
        let places = hold.let_go(&mut wish);
        (spot.ratio, spot.moved) = (wish.ratio, moved);
        let moving = Moving { wish, places };
        // They go there at once, and stay there when this is taken back (`tick`).
        self.shared.tell(Some(&moving));
        n.others = moving.after(&n.others).into_iter().filter(|w| w.app != self.app).collect();
        n.look = Some(Instant::now() + 2 * LOOK);
        n.loose = Some(Instant::now() + THIN);
        n.hop = hop.is_some();
        Some(spot)
    }
}

fn within(page: &Rect, part: &Rect) -> Rect {
    Rect { x: page.x + part.x, y: page.y + part.y, ..*part }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_in_the_settings_is_made_right() {
        let s = Spot { edge: "middle".into(), ratio: f64::NAN, ..Spot::default() }.sanitized();
        assert_eq!((s.edge.as_str(), s.ratio, s.visible), ("right", 0.25, true));
        assert_eq!(serde_json::from_str::<Spot>(r#"{"visible":false}"#).unwrap(), Spot { visible: false, ..Spot::default() });
    }
}
