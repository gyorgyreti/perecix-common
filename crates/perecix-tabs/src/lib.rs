//! The Perecix apps' tabs at the edge of the screen must not cover each other, although every app is a program of its own.
//!
//! Each running app writes where its tab would like to be into a small file of a shared folder (`Wish`: the edge and the
//! place along it, nothing else), and reads the others'. All of them work out the same arrangement from the same wishes
//! (`arrange`), so nobody has to ask anybody. The one moved last stays where it was put, the others make room for it.
//!
//! While a tab is dragged, its app also tells all the way where it is and who goes where to make room (`Moving`). When it is
//! let go, those that were only pushed aside spring back, and it settles beside them.
//!
//! Whether an app is running is told by a lock on its `.lock` file, which the system lets go when the program ends, even
//! if it crashes. An app that does not know about this (an older version) has no file, and is not seen.

#[cfg(feature = "screen")]
pub mod screen;
#[cfg(feature = "screen")]
pub mod seat;
mod shared;
#[cfg(feature = "window")]
pub mod window;

use serde::{Deserialize, Serialize};
pub use shared::{folder, Held, Seen, Shared};

/// The tab along the edge and across it, in points.
pub const LONG: f64 = 84.0;
pub const SHORT: f64 = 18.0;
/// While it is dragged it is this thick (just as long), and its window has this much room around it for its shadow.
pub const DRAG_SHORT: f64 = 26.0;
pub const DRAG_ROOM: f64 = 18.0;

pub const EDGES: [&str; 4] = ["right", "left", "top", "bottom"];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

impl Rect {
    pub fn contains(&self, x: f64, y: f64, pad: f64) -> bool {
        x >= self.x - pad && x <= self.x + self.w + pad && y >= self.y - pad && y <= self.y + self.h + pad
    }
    /// Touching is not covering.
    fn covers(&self, o: &Rect) -> bool {
        let over = |a: f64, b: f64, c: f64, d: f64| (a + b).min(c + d) - a.max(c) > 0.5;
        over(self.x, self.w, o.x, o.w) && over(self.y, self.h, o.y, o.h)
    }
}

/// Where an app would like to have its tab. Everything is in the system's own units: points on a Mac, pixels
/// on Windows.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Wish {
    pub app: String,
    /// left | right | top | bottom
    pub edge: String,
    /// The part of the screen that programs can use.
    pub area: [f64; 4],
    /// Along the edge: 0 at its beginning, 1 at its end.
    pub ratio: f64,
    pub long: f64,
    pub short: f64,
    /// When the user put it there (milliseconds since 1970); 0: never, it is where it was from the beginning.
    pub moved: u64,
    /// Among those never moved the smaller number stays.
    pub rank: u8,
}

impl Wish {
    fn vertical(&self) -> bool {
        self.edge == "left" || self.edge == "right"
    }
    /// How far it can be moved along the edge.
    fn room(&self) -> f64 {
        (if self.vertical() { self.area[3] } else { self.area[2] } - self.long).max(0.0)
    }
    fn start(&self) -> f64 {
        (self.room() * self.ratio.clamp(0.0, 1.0)).round()
    }
    /// The rectangle of a tab that begins `at` this far along the edge.
    fn rect(&self, at: f64, long: f64, short: f64) -> Rect {
        let [x, y, w, h] = self.area;
        match self.edge.as_str() {
            "left" => Rect { x, y: y + at, w: short, h: long },
            "top" => Rect { x: x + at, y, w: long, h: short },
            "bottom" => Rect { x: x + at, y: y + h - short, w: long, h: short },
            _ => Rect { x: x + w - short, y: y + at, w: short, h: long },
        }
    }
    /// Its window while it is dragged (on Windows always, see `screen::STEADY`): the tab itself is in the middle of it, at the edge.
    pub fn loose(&self, scale: f64) -> Rect {
        let room = (DRAG_ROOM * scale).round();
        self.rect(self.start() - room, self.long + 2.0 * room, (DRAG_SHORT * scale).round() + room)
    }
    /// Where the tab itself is in that window, from the window's corner.
    pub fn inside(&self, scale: f64) -> Rect {
        let (all, tab) = (self.loose(scale), self.rect(self.start(), self.long, self.short));
        Rect { x: tab.x - all.x, y: tab.y - all.y, ..tab }
    }
    /// The nearest place to the wish that covers none of `taken`; if there is none, the wish itself.
    fn free(&self, taken: &[Rect]) -> f64 {
        let (wish, room) = (self.start(), self.room());
        let ends = taken.iter().flat_map(|r| {
            let (a, b) = if self.vertical() { (r.y - self.area[1], r.h) } else { (r.x - self.area[0], r.w) };
            [a - self.long, a + b]
        });
        std::iter::once(wish)
            .chain(ends)
            .filter(|at| (0.0..=room).contains(at) && !taken.iter().any(|r| r.covers(&self.rect(*at, self.long, self.short))))
            // Equally far: the one further on.
            .min_by(|a, b| (a - wish).abs().total_cmp(&(b - wish).abs()).then(b.total_cmp(a)))
            .unwrap_or(wish)
    }
    fn sane(&self) -> bool {
        let n = [self.ratio, self.long, self.short].into_iter().chain(self.area);
        EDGES.contains(&self.edge.as_str()) && n.into_iter().all(|v| v.is_finite() && v.abs() < 1e6) && self.long >= 1.0 && self.short >= 1.0
    }
}

/// The place of every tab. Every app gets the same from the same wishes.
fn arrange(wishes: &[Wish]) -> Vec<(&str, Rect)> {
    let mut order: Vec<&Wish> = wishes.iter().collect();
    order.sort_by(|a, b| b.moved.cmp(&a.moved).then(a.rank.cmp(&b.rank)).then(a.app.cmp(&b.app)));
    let mut out: Vec<(&str, Rect)> = Vec::new();
    for w in order {
        let taken: Vec<Rect> = out.iter().map(|o| o.1).collect();
        out.push((&w.app, w.rect(w.free(&taken), w.long, w.short)));
    }
    out
}

/// Where my tab goes, beside the others.
pub fn place(mine: &Wish, others: &[Wish]) -> Rect {
    let all: Vec<Wish> = others.iter().filter(|o| o.app != mine.app).chain([mine]).cloned().collect();
    arrange(&all).into_iter().find(|p| p.0 == mine.app).map_or_else(|| mine.rect(mine.start(), mine.long, mine.short), |p| p.1)
}

/// Where my tab has settled. If it had to make room it stays there, so that dragging one tab does not move a third; it goes
/// home when one of the others is gone, or when its own wish changes.
#[derive(Default)]
pub struct Settled {
    home: Option<Wish>,
    ratio: f64,
    seen: Vec<String>,
}

impl Settled {
    /// It made room for a dragged tab, which has been let go: it stays there.
    pub fn stay(&mut self, ratio: f64) {
        self.ratio = ratio;
    }

    /// Its place, and what the others have to be told.
    pub fn settle(&mut self, mine: &Wish, others: &[Wish]) -> (Wish, Rect) {
        let gone = self.seen.iter().any(|s| !others.iter().any(|o| o.app == *s));
        if gone || self.home.as_ref() != Some(mine) {
            self.home = Some(mine.clone());
            self.ratio = mine.ratio;
        }
        self.seen = others.iter().map(|o| o.app.clone()).collect();
        let mut now = Wish { ratio: self.ratio, ..mine.clone() };
        let r = place(&now, others);
        let at = if now.vertical() { r.y - now.area[1] } else { r.x - now.area[0] };
        if at != now.start() {
            now.ratio = at / now.room().max(1.0);
            self.ratio = now.ratio;
        }
        (now, r)
    }
}

/// What the app whose tab is being dragged tells the others all the way, and when it is let go: where it is, and who has to go
/// where to make room for it. The rest are where they were.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Moving {
    pub wish: Wish,
    /// The name of the app, and its `Wish::ratio` for now.
    pub places: Vec<(String, f64)>,
}

impl Moving {
    pub fn place_of(&self, app: &str) -> Option<f64> {
        self.places.iter().find(|p| p.0 == app).map(|p| p.1)
    }
    /// The tabs as they are when it is let go now.
    pub fn after(&self, wishes: &[Wish]) -> Vec<Wish> {
        let rest = wishes.iter().filter(|w| w.app != self.wish.app);
        rest.map(|w| Wish { ratio: self.place_of(&w.app).unwrap_or(w.ratio), ..w.clone() }).chain([self.wish.clone()]).collect()
    }
    fn sane(&self) -> bool {
        self.wish.sane() && self.places.len() <= 16 && self.places.iter().all(|p| (0.0..=1.0).contains(&p.1))
    }
}

/// My tab in the user's hand. It goes along the nearest edge under the pointer, and where it is, there it lands: the tabs
/// it gets to make room for it, on the side where its middle has not passed theirs yet. When it is let go they spring back
/// (`let_go`), unless it has really taken the place of one of them.
pub struct Hold {
    others: Vec<Wish>,
    /// Where it was taken hold of, from its middle.
    grab: f64,
    row: Option<Row>,
}

/// The tabs along the edge where the dragged one is.
struct Row {
    edge: String,
    area: [f64; 4],
    /// Between these is there room for tabs: around the corner there may be others.
    low: f64,
    high: f64,
    tabs: Vec<Other>,
    /// Where the dragged one is, how long, and how many of the others are before it: now, and when it got to this edge.
    at: f64,
    long: f64,
    before: usize,
    first: usize,
}

struct Other {
    app: String,
    from: f64,
    long: f64,
    room: f64,
}

fn ratio(start: f64, room: f64) -> f64 {
    if room > 0.0 { (start / room).clamp(0.0, 1.0) } else { 0.0 }
}

fn sum(tabs: &[Other]) -> f64 {
    tabs.iter().map(|t| t.long).sum()
}

impl Row {
    /// Who goes where if the dragged one is at `at` with `n` tabs before it: only as far as they have to.
    fn aside(&self, at: f64, n: usize) -> Vec<(String, f64)> {
        let t = &self.tabs;
        let mut to: Vec<f64> = t.iter().map(|t| t.from).collect();
        let mut end = at;
        for i in (0..n).rev() {
            to[i] = to[i].min(end - t[i].long).max(self.low + sum(&t[..i]));
            end = to[i];
        }
        let mut end = at + self.long;
        for i in n..t.len() {
            to[i] = to[i].max(end).min(self.high - sum(&t[i..]));
            end = to[i] + t[i].long;
        }
        t.iter().zip(to).filter(|(t, to)| t.from != *to).map(|(t, to)| (t.app.clone(), ratio(to, t.room))).collect()
    }

    /// The first and the last place for the dragged one between its neighbours at home, with `n` tabs before it. There is no
    /// room for it if the last one comes first.
    fn gap(&self, n: usize) -> (f64, f64) {
        let from = if n > 0 { self.tabs[n - 1].from + self.tabs[n - 1].long } else { self.low };
        (from, self.tabs.get(n).map_or(self.high, |t| t.from) - self.long)
    }

    /// Where it settles when it is let go, and how many are before it there.
    fn settle(&self) -> (f64, usize) {
        let (at, n) = (self.at, self.before);
        let far = |to: f64| (to - at).abs();
        // The nearest place where all the others are at home.
        let free = (0..=self.tabs.len()).map(|n| (self.gap(n), n)).filter(|(g, _)| g.0 <= g.1).map(|(g, n)| (at.clamp(g.0, g.1), n));
        if let Some(near) = free.min_by(|a, b| far(a.0).total_cmp(&far(b.0))).filter(|f| far(f.0) <= self.long / 2.0) {
            return near;
        }
        let (from, to) = self.gap(n);
        if from <= to {
            // It is over more than half of another. If it has passed that one, it takes its place; if not, that one springs back.
            let over = |t: &Other| (at + self.long).min(t.from + t.long) - at.max(t.from);
            let most = (0..self.tabs.len()).max_by(|a, b| over(&self.tabs[*a]).total_cmp(&over(&self.tabs[*b])));
            let passed = most.is_some_and(|i| (i < n) != (i < self.first));
            return (if passed { at } else { at.clamp(from, to) }, n);
        }
        // Between two that are too close: only one of them makes room.
        let fits = |to: f64| to >= self.low + sum(&self.tabs[..n]) && to + self.long + sum(&self.tabs[n..]) <= self.high;
        ([from, to].into_iter().filter(|to| fits(*to)).min_by(|a, b| far(*a).total_cmp(&far(*b))).unwrap_or(at), n)
    }
}

/// So far the pointer has to go beyond the turning point, so that a trembling hand does not make the tabs jump, in points.
const FIRM: f64 = 6.0;
const FIRM_EDGE: f64 = 24.0;

impl Hold {
    /// `now`: where the tab is when it is taken hold of at `at`.
    pub fn new(mine: &Wish, others: &[Wish], now: &Rect, at: (f64, f64)) -> Self {
        let grab = if mine.vertical() { at.1 - now.y - now.h / 2.0 } else { at.0 - now.x - now.w / 2.0 };
        let others = others.iter().filter(|o| o.app != mine.app).cloned().collect();
        Self { others, grab: grab.clamp(-mine.long / 2.0, mine.long / 2.0), row: None }
    }

    /// The pointer is at `at`: sets the edge and the ratio of `mine` (its `area` is the screen under the pointer), and tells
    /// where the others go.
    pub fn follow(&mut self, mine: &mut Wish, at: (f64, f64), scale: f64) -> Vec<(String, f64)> {
        let [x, y, w, h] = mine.area;
        let (cx, cy) = (at.0.clamp(x, x + w), at.1.clamp(y, y + h));
        let far = |e: &str| match e {
            "left" => cx - x,
            "top" => cy - y,
            "bottom" => y + h - cy,
            _ => x + w - cx,
        };
        let firm = |e: &str| if e == mine.edge { FIRM_EDGE * scale } else { 0.0 };
        mine.edge = EDGES.into_iter().min_by(|a, b| (far(a) - firm(a)).total_cmp(&(far(b) - firm(b)))).unwrap_or("right").into();

        let (vertical, long) = (mine.vertical(), mine.long);
        let along = |r: &Rect| if vertical { (r.y - y, r.h) } else { (r.x - x, r.w) };
        let (mut low, mut high) = (0.0, mine.room() + long);
        let whole = mine.rect(0.0, high, mine.short);
        let mut tabs: Vec<Other> = Vec::new();
        for (app, r) in arrange(&self.others).into_iter().filter(|p| p.1.covers(&whole)) {
            let ((from, len), Some(o)) = (along(&r), self.others.iter().find(|o| o.app == app)) else { continue };
            if o.vertical() == vertical {
                tabs.push(Other { app: o.app.clone(), from, long: len, room: o.room() });
            } else if from + len / 2.0 < (low + high) / 2.0 {
                // One around the corner stays.
                low = f64::max(low, from + len);
            } else {
                high = f64::min(high, from);
            }
        }
        tabs.sort_by(|a, b| a.from.total_cmp(&b.from));

        let at = ((if vertical { cy - y } else { cx - x }) - self.grab - long / 2.0).clamp(low, (high - long).max(low)).round();
        let was = self.row.take().filter(|r| r.edge == mine.edge && r.area == mine.area).map(|r| (r.before, r.first));
        // How much more is needed for tab `i` to be before the dragged one than after it.
        let more = |i: usize| was.map_or(0.0, |was| if i < was.0 { -FIRM } else { FIRM } * scale);
        let mut n = tabs.iter().enumerate().take_while(|(i, t)| t.from + t.long / 2.0 + more(*i) < at + long / 2.0).count();
        while n > 0 && sum(&tabs[..n]) + more(n - 1).max(0.0) > at - low {
            n -= 1;
        }
        while n < tabs.len() && sum(&tabs[n..]) > high - at - long && sum(&tabs[..=n]) <= at - low {
            n += 1;
        }
        let row = Row { edge: mine.edge.clone(), area: mine.area, low, high, tabs, at, long, before: n, first: was.map_or(n, |w| w.1) };
        mine.ratio = ratio(at, mine.room());
        let places = row.aside(at, n);
        self.row = Some(row);
        places
    }

    /// It is let go: those it has only pushed aside spring back to where they were, and it settles beside them. It takes the
    /// place of another one only if it has passed that, and is still over more than half of its place. `mine` as in `follow`.
    pub fn let_go(&self, mine: &mut Wish) -> Vec<(String, f64)> {
        let Some(row) = &self.row else { return Vec::new() };
        let (at, n) = row.settle();
        mine.ratio = ratio(at, mine.room());
        row.aside(at, n)
    }
}

/// A tab on its way to another place: it starts at once and slows down softly, also when it is sent elsewhere meanwhile.
#[derive(Clone, Copy, Debug)]
pub struct Glide {
    at: (f64, f64),
    speed: (f64, f64),
}

impl Glide {
    /// The larger, the faster: it is as good as there after 6 / PULL seconds.
    const PULL: f64 = 24.0;

    pub fn from(r: &Rect) -> Self {
        Self { at: (r.x, r.y), speed: (0.0, 0.0) }
    }
    /// Where it is `secs` later on its way to `to`; `None`: it is there.
    pub fn step(&mut self, to: &Rect, secs: f64) -> Option<Rect> {
        // A spring with just as much brake that it does not swing.
        let one = |at: &mut f64, speed: &mut f64, to: f64| {
            let (off, fade) = (*at - to, (-Self::PULL * secs).exp());
            let push = *speed + Self::PULL * off;
            *at = to + (off + push * secs) * fade;
            *speed = (*speed - Self::PULL * push * secs) * fade;
        };
        one(&mut self.at.0, &mut self.speed.0, to.x);
        one(&mut self.at.1, &mut self.speed.1, to.y);
        let there = |at: f64, speed: f64, to: f64| (at - to).abs() < 0.5 && speed.abs() < 30.0;
        if there(self.at.0, self.speed.0, to.x) && there(self.at.1, self.speed.1, to.y) {
            return None;
        }
        Some(Rect { x: self.at.0, y: self.at.1, ..*to })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wish(app: &str, edge: &str, ratio: f64, moved: u64) -> Wish {
        Wish { app: app.into(), edge: edge.into(), area: [0.0, 25.0, 1000.0, 884.0], ratio, long: 84.0, short: 18.0, moved, rank: ["safe", "notes", "capture"].iter().position(|a| *a == app).unwrap_or(9) as u8 }
    }
    fn y(r: Rect) -> f64 {
        r.y - 25.0
    }

    #[test]
    fn alone_it_is_where_it_wants_to_be() {
        assert_eq!(place(&wish("safe", "right", 0.25, 0), &[]), Rect { x: 982.0, y: 225.0, w: 18.0, h: 84.0 });
        assert_eq!(place(&wish("safe", "bottom", 1.0, 0), &[]), Rect { x: 916.0, y: 891.0, w: 84.0, h: 18.0 });
    }

    #[test]
    fn three_new_tabs_are_beside_each_other_and_everybody_agrees() {
        let all = ["capture", "safe", "notes"].map(|a| wish(a, "right", 0.25, 0));
        let at = |i: usize| y(place(&all[i], &all));
        assert_eq!((at(1), at(2), at(0)), (200.0, 284.0, 116.0));
        // Whichever order the files are read in.
        let mut other = all.to_vec();
        other.reverse();
        assert_eq!(y(place(&all[0], &other)), at(0));
    }

    #[test]
    fn the_one_moved_last_stays() {
        let (safe, notes) = (wish("safe", "right", 0.25, 5), wish("notes", "right", 0.27, 9));
        assert_eq!(y(place(&notes, std::slice::from_ref(&safe))), 216.0);
        assert_eq!(y(place(&safe, &[notes])), 132.0);
    }

    #[test]
    fn who_made_room_stays_there_until_somebody_leaves() {
        let mut home = ["safe", "notes", "capture"].map(|a| wish(a, "right", 0.25, 0));
        let mut settled = [(); 3].map(|_| Settled::default());
        let mut told = home.clone();
        let mut round = |home: &[Wish; 3], told: &mut [Wish; 3], on: &[usize]| {
            for _ in 0..3 {
                for &i in on {
                    let others: Vec<Wish> = on.iter().filter(|&&j| j != i).map(|&j| told[j].clone()).collect();
                    told[i] = settled[i].settle(&home[i], &others).0;
                }
            }
            [0, 1, 2].map(|i| told[i].start())
        };
        assert_eq!(round(&home, &mut told, &[0, 1, 2]), [200.0, 284.0, 116.0]);
        // The second is dragged far below, then above the third: only that one moves.
        (home[1].ratio, home[1].moved) = (0.9, 7);
        assert_eq!(round(&home, &mut told, &[0, 1, 2]), [200.0, 720.0, 116.0]);
        (home[1].ratio, home[1].moved) = (0.04, 8);
        assert_eq!(round(&home, &mut told, &[0, 1, 2]), [200.0, 32.0, 116.0]);
        assert_eq!(round(&home, &mut told, &[1, 2])[2], 200.0, "Safe is gone: it goes to where it wanted to be");
    }

    #[test]
    fn corners_and_full_edges() {
        let top = wish("safe", "top", 1.0, 5);
        assert_eq!(y(place(&wish("notes", "right", 0.0, 0), &[top])), 18.0, "around the corner too");
        let mut low = wish("safe", "right", 0.0, 9);
        low.area[3] = 100.0;
        let mut mine = wish("notes", "right", 0.0, 0);
        mine.area[3] = 100.0;
        assert_eq!(y(place(&mine, &[low])), 0.0, "there is no room: better over another than nowhere");
        let far = Wish { area: [1000.0, 0.0, 800.0, 600.0], ..wish("safe", "right", 0.25, 9) };
        assert_eq!(y(place(&wish("notes", "right", 0.25, 0), &[far])), 200.0, "another screen does not matter");
    }

    /// Takes `mine` where it is and drags it through these places of the pointer along the edge; returns where it and the
    /// others are at the last one, after having checked at every one that it lands where it is seen, and nobody is covered.
    fn drag(mine: &Wish, others: &[Wish], way: impl IntoIterator<Item = f64>) -> Vec<(String, f64)> {
        let now = place(mine, others);
        let mut way = way.into_iter().peekable();
        let first = *way.peek().unwrap();
        let mut hold = Hold::new(mine, others, &now, (995.0, 25.0 + first));
        let (mut mine, mut last) = (mine.clone(), Vec::new());
        mine.moved = 99;
        for p in way {
            let places = hold.follow(&mut mine, (995.0, 25.0 + p), 1.0);
            let moving = Moving { wish: mine.clone(), places };
            assert!(moving.sane());
            let after = moving.after(others);
            let at = arrange(&after);
            for w in &after {
                let r = at.iter().find(|a| a.0 == w.app).unwrap().1;
                assert_eq!(r, w.rect(w.start(), w.long, w.short), "{p}: {} lands elsewhere than it is seen", w.app);
            }
            last = after.iter().map(|w| (w.app.clone(), w.start())).collect();
        }
        last.sort_by(|a, b| a.0.cmp(&b.0));
        last
    }
    fn at(app: &str, places: &[(String, f64)]) -> f64 {
        places.iter().find(|p| p.0 == app).unwrap().1
    }
    fn steps(from: i32, to: i32) -> Vec<f64> {
        if from < to { (from..=to).map(f64::from).collect() } else { (to..=from).rev().map(f64::from).collect() }
    }

    #[test]
    fn the_dragged_one_stays_under_the_pointer_and_the_others_make_room() {
        // Safe is at 400-484. The dragged one is taken 10 above its middle, and comes from below.
        let (safe, mine) = (wish("safe", "right", 0.5, 5), wish("notes", "right", 0.75, 3));
        let to = |p| drag(&mine, std::slice::from_ref(&safe), steps(632, p));
        assert_eq!(to(632), [("notes".to_string(), 600.0), ("safe".to_string(), 400.0)], "taking hold of it moves nothing");
        assert_eq!(to(520), [("notes".to_string(), 488.0), ("safe".to_string(), 400.0)]);
        assert_eq!(to(500), [("notes".to_string(), 468.0), ("safe".to_string(), 384.0)], "it is pushed before it");
        assert_eq!(to(400), [("notes".to_string(), 368.0), ("safe".to_string(), 452.0)], "past the middle it gets to the other side");
        assert_eq!(to(300), [("notes".to_string(), 268.0), ("safe".to_string(), 400.0)], "and goes home when it has room");
    }

    #[test]
    fn anywhere_along_two_others_it_lands_where_it_is_seen() {
        for others in [
            [wish("notes", "right", 0.34, 2), wish("capture", "right", 0.445, 3)],
            [wish("notes", "right", 0.0, 2), wish("capture", "right", 0.105, 3)],
            [wish("notes", "right", 1.0, 2), wish("capture", "right", 0.8, 3)],
            [wish("notes", "top", 1.0, 2), wish("capture", "right", 0.03, 3)],
        ] {
            let mine = wish("safe", "right", 0.6, 1);
            drag(&mine, &others, steps(520, 0).into_iter().chain(steps(0, 884)).chain(steps(884, 0)));
            // A fast hand: only a few places on the way.
            drag(&mine, &others, [520.0, 30.0, 700.0, 330.0, 420.0, 884.0, 250.0]);
        }
    }

    #[test]
    fn a_trembling_hand_does_not_make_them_jump() {
        let (safe, mine) = (wish("safe", "right", 0.5, 5), wish("notes", "right", 0.75, 3));
        let under = |way: Vec<f64>| {
            let to = drag(&mine, std::slice::from_ref(&safe), way);
            at("safe", &to) > at("notes", &to)
        };
        // Up past it, then down past it again: it changes sides once, and stays there for a few points back and forth.
        for (way, side) in [(steps(642, 200), true), ([steps(642, 200), steps(200, 800)].concat(), false)] {
            let turn = (1..=way.len()).rev().find(|n| under(way[..*n].to_vec()) != side).unwrap();
            let p = way[turn];
            for d in [0.0, 1.0, 4.0] {
                assert_eq!(under([&way[..=turn], &[p + d, p - d, p + d]].concat()), side, "{p} {d}");
            }
        }
    }

    #[test]
    fn two_make_room_together_and_a_full_edge_is_no_trouble() {
        let others = [wish("safe", "right", 0.5, 5), wish("capture", "right", 0.395, 4)];
        let mine = wish("notes", "right", 0.75, 3);
        assert_eq!(drag(&mine, &others, steps(642, 512)), [("capture".to_string(), 302.0), ("notes".to_string(), 470.0), ("safe".to_string(), 386.0)]);
        let small = |w: Wish| Wish { area: [0.0, 25.0, 1000.0, 200.0], ..w };
        let others = others.map(small);
        let mut mine = small(mine);
        let mut hold = Hold::new(&mine, &others, &place(&mine, &others), (995.0, 60.0));
        for p in 0..200 {
            let places = hold.follow(&mut mine, (995.0, 25.0 + f64::from(p)), 1.0);
            assert!(Moving { wish: mine.clone(), places }.sane());
        }
    }

    /// Drags it from its place to where it begins at `to` (or as near as it can get), and lets it go.
    fn dropped(mine: &Wish, others: &[Wish], to: f64) -> Vec<(String, f64)> {
        let now = place(mine, others);
        let from = y(now) + 42.0;
        let mut hold = Hold::new(mine, others, &now, (995.0, 25.0 + from));
        let mut mine = mine.clone();
        for p in steps(from as i32, (to + 42.0) as i32) {
            hold.follow(&mut mine, (995.0, 25.0 + p), 1.0);
        }
        mine.moved = 99;
        let places = hold.let_go(&mut mine);
        let after = Moving { wish: mine, places }.after(others);
        for w in &after {
            assert_eq!(arrange(&after).iter().find(|a| a.0 == w.app).unwrap().1, w.rect(w.start(), w.long, w.short), "{to}: they agree on it");
        }
        after.iter().map(|w| (w.app.clone(), w.start())).collect()
    }

    #[test]
    fn those_only_pushed_aside_spring_back_when_it_is_let_go() {
        let (safe, notes) = (wish("safe", "right", 0.5, 5), wish("notes", "right", 0.75, 3));
        let to = |to: f64| {
            let r = dropped(&notes, std::slice::from_ref(&safe), to);
            (at("notes", &r), at("safe", &r))
        };
        assert_eq!(to(560.0), (560.0, 400.0), "it touches nobody");
        for pushed in [483.0, 460.0, 440.0, 410.0] {
            assert_eq!(to(pushed), (484.0, 400.0), "{pushed}: only pushed aside, so it springs back");
        }
        assert_eq!(to(380.0), (380.0, 464.0), "it has passed it, and takes its place");
        for past in [350.0, 330.0, 317.0] {
            assert_eq!(to(past), (316.0, 400.0), "{past}: past more than half of it, it settles on the other side");
        }
        assert_eq!(to(250.0), (250.0, 400.0));
        // From the other side it is the same.
        let above = Wish { ratio: 0.25, ..notes.clone() };
        let r = dropped(&above, std::slice::from_ref(&safe), 380.0);
        assert_eq!((at("notes", &r), at("safe", &r)), (316.0, 400.0));
        // At the end of the edge there is no room before the other one: it can only take its place.
        let first = Wish { ratio: 0.0, ..safe };
        let to = |to: f64| dropped(&notes, std::slice::from_ref(&first), to);
        assert_eq!(at("notes", &to(60.0)), 84.0);
        assert_eq!((at("notes", &to(0.0)), at("safe", &to(0.0))), (0.0, 84.0));
    }

    #[test]
    fn let_go_between_two_that_are_close_only_one_makes_room() {
        // Capture at 316, Safe at 400, right beside each other.
        let others = [wish("safe", "right", 0.5, 5), wish("capture", "right", 0.395, 4)];
        let mine = wish("notes", "right", 0.75, 3);
        let to = |to: f64| {
            let r = dropped(&mine, &others, to);
            [at("capture", &r), at("notes", &r), at("safe", &r)]
        };
        assert_eq!(to(470.0), [316.0, 484.0, 400.0], "both are at home again");
        assert_eq!(to(380.0), [316.0, 400.0, 484.0]);
        assert_eq!(to(330.0), [232.0, 316.0, 400.0]);
        assert_eq!(to(240.0), [316.0, 232.0, 400.0]);
    }

    #[test]
    fn wherever_it_is_let_go_nobody_is_covered() {
        for others in [
            [wish("safe", "right", 0.34, 2), wish("capture", "right", 0.445, 3)],
            [wish("safe", "right", 0.0, 2), wish("capture", "right", 0.105, 3)],
            [wish("safe", "right", 1.0, 2), wish("capture", "right", 0.8, 3)],
            [wish("safe", "top", 1.0, 2), wish("capture", "right", 0.03, 3)],
        ] {
            for to in (0..=800).step_by(5) {
                dropped(&wish("notes", "right", 0.6, 1), &others, f64::from(to));
            }
        }
    }

    #[test]
    fn dragging_reaches_every_edge() {
        for (at, edge) in [((3.0, 400.0), "left"), ((500.0, 26.0), "top"), ((500.0, 5000.0), "bottom"), ((9999.0, 300.0), "right")] {
            let mut w = wish("safe", "right", 0.5, 0);
            let mut hold = Hold::new(&w, &[], &place(&w, &[]), (995.0, 450.0));
            hold.follow(&mut w, at, 1.0);
            let r = place(&w, &[]);
            assert_eq!(w.edge, edge);
            assert!(r.x >= 0.0 && r.x + r.w <= 1000.0 && r.y >= 25.0 && r.y + r.h <= 909.0);
            let l = w.loose(1.0);
            assert!(l.covers(&r) && (l.w.max(l.h), l.w.min(l.h)) == (120.0, 44.0), "{l:?}");
            let i = w.inside(1.0);
            assert_eq!(Rect { x: l.x + i.x, y: l.y + i.y, ..i }, r);
        }
        // On the line between two edges it keeps to the one where it is.
        let mut w = wish("safe", "right", 0.5, 0);
        let mut hold = Hold::new(&w, &[], &place(&w, &[]), (995.0, 450.0));
        for (at, edge) in [((900.0, 120.0), "right"), ((900.0, 95.0), "top"), ((900.0, 130.0), "top"), ((900.0, 160.0), "right")] {
            hold.follow(&mut w, at, 1.0);
            assert_eq!(w.edge, edge, "{at:?}");
        }
    }

    #[test]
    fn it_glides_there_without_swinging_over() {
        let (from, to) = (Rect { x: 982.0, y: 200.0, w: 18.0, h: 84.0 }, Rect { x: 982.0, y: 368.0, w: 18.0, h: 84.0 });
        for secs in [0.004, 0.008, 0.05, 0.4] {
            let (mut g, mut y, mut spent) = (Glide::from(&from), from.y, 0.0);
            while let Some(r) = g.step(&to, secs) {
                assert!(r.y >= y && r.y <= to.y && r.x == to.x, "{r:?}");
                (y, spent) = (r.y, spent + secs);
            }
            assert!(spent < 0.45, "{spent}");
        }
    }
}
