//! A screen on a window: from "something happened" to "these pixels".
use crate::{App, Build, Canvas, canvas::Under, grow::rows, Len, Look, Rect, Role, layout::{above, beside, Cx, Keep, Slot, Spot, View, measure, place, show, squeezed}, motion::Fling, rare::{Hands, WRITES}, over::{Event, Layer}, screen::Screen, seen::{follow, next, two}, mix, text::Ink, touch::{Glow, Grab, Wheel}, tree::{Asks, Node, Opens, Says, Say, Shape, Tint, tree}};
#[cfg(not(feature = "write"))] use crate::pen::Write as _;
use alloc::{boxed::Box, string::String, vec::Vec};

/// All that may change the geometry besides the state. `dp` / `sp`: 1/256 px per layout / text unit. `safe`: what the
/// system covers at the top, right, bottom and left. `solid`: at the bottom it has buttons, not a thin line: nothing
/// scrolls under them. `still`: the person asked for no motion. `bare`: the window lies over another app, which is seen where
/// the page would be: only what is over the page (`sheet`) is painted and answers.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[doc(hidden)] pub struct Env { pub w: i32, pub h: i32, pub dp: u16, pub sp: u16, pub dark: bool, pub still: bool, pub safe: [i32; 4], pub solid: bool, pub bare: bool }
impl Env {
    /// Before the system has said anything.
    pub const EMPTY: Env = Env { w: 0, h: 0, dp: 256, sp: 256, dark: false, still: false, safe: [0; 4], solid: false, bare: false };
    /// An app that has no such window has nothing of it either.
    pub fn is_bare(&self) -> bool { cfg!(feature = "bare") && self.bare }
    #[inline(never)]
    pub(crate) fn d(&self, v: i16) -> i32 { (v as i32 * self.dp as i32 + 128) >> 8 }
    pub(crate) fn s(&self, v: i16) -> i32 { ((v as i32 * self.sp as i32 + 128) >> 8).max(1) }
    pub(crate) fn window(&self) -> Rect { Rect::new(0, 0, self.w, self.h) }
    pub(crate) fn safe_area(&self) -> Rect { let [t, r, b, l] = self.safe; Rect::new(l, t, self.w - l - r, self.h - t - b) }
}

/// Rows painted at once: what is painted over and over there never leaves the processor's cache.
pub(crate) const BAND: i32 = 128;
/// The tree of a screen, with what is on the glass.
#[doc(hidden)] pub struct Ui<S, M> {
    pub(crate) look: &'static Look, pub(crate) nodes: Vec<(Node, Slot)>, pub(crate) says: Vec<Say<S, (), M>>, pub(crate) env: Option<Env>, pub(crate) keep: Keep, pub(crate) ink: Ink, /** nobody has the picture yet */ new: bool,
    /// What the last update compared with: painting must see the same.
    pub(crate) shown: Option<View>,
    pub(crate) now: u32, pub(crate) grab: Grab<M>, pub(crate) fling: Option<Fling>, pub(crate) press: Glow, pub(crate) hover: Option<Spot>, /** `Live::over` */ pub(crate) over: u8, pub(crate) mouse: Option<(i32, i32)>,
    pub(crate) wheel: Wheel, /** a finger rests, and soon that will mean something */ pub(crate) waits: bool, /** the person wants the keyboard: said once */ pub(crate) calls: bool, pub(crate) knocks: bool,
    /** a menu, a thing that is carried */ pub(crate) layer: Hands<Box<dyn Layer<S, M>>>,
    /** what the system shows under the window */ pub(crate) under: Vec<Under>,
    /** the nodes of frosted glass */ glass: Vec<u32>,
    /** the page that hides the others */ #[cfg(feature = "page")] covered: u32,
}
impl<A: App> Ui<A, A::Msg> {
    /// Runs the screen function, once.
    pub fn new(screen: fn(&mut Build<A, (), A::Msg>)) -> Self {
        let (mut nodes, mut says) = tree(screen);
        if let (Some((n, _)), Some(s)) = (nodes.first_mut(), says.first_mut()) { (n.h, n.bg, s.bg) = (Len::Fill, true, Tint::Is(Role::Page)) }
        let glass = crate::gather((0..).zip(&nodes).filter(|(_, (n, _))| n.below.is_some()).map(|(i, _)| i));
        Ui { look: A::look(), nodes, says, glass, #[cfg(feature = "page")] covered: 0, env: None, keep: Keep::default(), ink: Ink::default(), new: true, shown: None, now: 0, grab: Grab::NEW, fling: None, press: None, hover: None, over: 0, mouse: None, wheel: Wheel::NEW, waits: false, calls: false, knocks: false, layer: Hands::default(), under: Vec::new() }
    }
}
impl<S: 'static, M: Copy + PartialEq + 'static> Ui<S, M> {
    /// An event may be stamped later than the refresh it is shown in: the clock does not go back for that. Anything else is a time
    /// that has passed, and be it so many weeks that the count of milliseconds has begun anew.
    /// It is told once, before anything else that happens.
    pub(crate) fn tick(&mut self, now: u32) { if self.env.is_none() || self.now.wrapping_sub(now) > 1 << 10 { self.now = now } }
    #[inline(never)]
    /// A page is there at once. Over another app nothing is: there it comes to what the person was looking at.
    pub(crate) fn view(&self, e: Env) -> View { View { e, look: self.look, now: self.now, cut: self.env.is_none() && !e.is_bare() || e.still, press: None, hover: self.hover } }
    /// Asks the app everything and lays it out; `true`: something moves, the next refresh needs another one.
    pub fn update(&mut self, s: &S, e: Env) -> bool {
        self.ink.between_frames();
        self.run();
        if e.still && let Some((_, l)) = &mut self.press && l.moves() { l.snap(0) }
        let press = self.lit();
        let runs = self.tells(s, Event::Run(self.mouse)).is_some();
        self.keep.again = runs | self.waits | self.press.as_ref().is_some_and(|p| p.1.moves());
        (self.keep.turns, self.keep.edge, self.keep.room) = (false, false, self.env != Some(e) && !self.keep.strays);
        let v = View { press, ..self.view(e) };
        self.shown = Some(v);
        let mut says = Asks { s, k: (), says: &mut self.says };
        // where the window lies over another app, the whole page is behind it
        let behind = beside(&self.nodes, &says).or(e.is_bare().then_some(u32::MAX));
        let mut cx = Cx::new(&mut says, &v, &mut self.keep, (0, 0), false);
        // once more if a page has begun to hide the others, or does so no longer; and their sensors must hear of it in a frame of
        // its own
        #[cfg(feature = "page")] let mut twice = false;
        #[cfg_attr(not(feature = "page"), allow(clippy::never_loop))]
        loop {
            #[cfg(feature = "page")] { cx.under = self.covered; }
            measure(&mut self.nodes, &mut cx, e.safe_area().w);
            // the field is behind a window: nothing is written any more. One that is gone, or on its way, `laid` knows of
            if WRITES && behind.is_some_and(|b| cx.keep.focus.is_some_and(|p| p < b)) { cx.keep.focus = None }
            // the screen lies in the safe area; what reaches its edge goes on under the system bars. Once more, if what is written
            // was not in sight
            for _ in 0..3 {
                cx.keep.seen.begin(e.h, mix(e.dp as u64 | (e.sp as u64) << 16 | (e.dark as u64) << 32 | (e.is_bare() as u64) << 33, e.w as u64));
                (cx.keep.sight, cx.keep.anew) = (None, false);
                place(&mut self.nodes, &mut cx, e.safe_area(), e.window());
                if !cx.keep.anew { break }
            }
            #[cfg(feature = "page")] { self.covered = crate::layout::covers(&mut self.nodes, &cx); }
            #[cfg(feature = "page")] if self.covered != cx.under && !core::mem::replace(&mut twice, true) {
                (cx.keep.again, cx.keep.turns, cx.keep.edge) = (true, false, false);
                continue
            }
            break
        }
        if self.keep.edge { self.fling = None }
        self.new |= self.env.replace(e) != Some(e);
        self.laid(s);
        self.tells(s, Event::Laid);
        self.keep.again |= self.follow(s) | self.fling.is_some();
        self.keep.again | self.keep.turns
    }
    /// What the last update has laid out, and where, in one number.
    pub fn looks(&self) -> u64 { self.keep.seen.all }
    /// The same of this part of it, however far below or above it is.
    pub(crate) fn looks_in(&self, r: Rect) -> u64 { self.keep.seen.rows.iter().take(r.bottom().max(0) as usize).skip(r.y.max(0) as usize).fold(two(r.x, r.w), |all, n| mix(all, *n)) }
    /// Nothing changes until the other word: much is asked, and it is laid out once.
    pub(crate) fn holds(&mut self, yes: bool) { self.keep.holds = yes }
    /// The pixels are gone (a new surface, a lost buffer): the next one is handed out whole.
    pub fn lose(&mut self) { self.env = None }
    /// Every glass is made again before it is painted.
    pub fn forget(&mut self) { for i in &self.glass { if let Some(b) = self.nodes.get_mut(*i as usize).and_then(|n| n.0.below.as_mut()) { b.lose() } } }
    /// For the laws: a text that has got no place, and why; with `letters` also one with a letter that is not in the font.
    pub fn squeezed(&mut self, s: &S, letters: bool) -> Vec<(String, String)> { let mut to = Vec::new(); if let Some(e) = self.env { let v = self.view(e); squeezed(&mut self.nodes, &v, &Asks { s, k: (), says: &mut self.says }, (false, letters), i32::MAX, 0, &mut to) } to }
    /// For the laws: the same of what is not there now, each time as if one more thing were: what a `when` says that seldom holds, what a
    /// window says that nobody has opened.
    pub fn behind(&mut self, s: &S) -> Vec<(String, String)> {
        let (mut to, Some(e)) = (Vec::new(), self.env) else { return Vec::new() };
        let v = self.view(e);
        for id in 0..self.nodes.len() as u32 {
            let mut asks = Asks { s, k: (), says: &mut self.says };
            let around = |i: u32, n: &Node| matches!(n.shape, Shape::When(_)) && i <= id && id < i + n.n as u32;
            let Some(many) = self.nodes.get(id as usize).filter(|(n, _)| around(id, n)).map(|(n, _)| n.n) else { continue };
            if asks.tell(id, 0).on { continue }
            let open = crate::gather((0..).zip(&self.nodes).filter(|(i, (n, _))| around(*i, n)).map(|(i, _)| i));
            let mut says = Opens { says: &mut asks, open };
            let mut cx = Cx::new(&mut says, &v, &mut self.keep, (0, 0), false);
            measure(&mut self.nodes, &mut cx, e.safe_area().w);
            place(&mut self.nodes, &mut cx, e.safe_area(), e.window());
            if let Some(ns) = self.nodes.get_mut(id as usize..id as usize + many) { squeezed(ns, &v, &says, (false, true), i32::MAX, 0, &mut to) }
        }
        to
    }
    /// For the laws: nothing goes anywhere any more, but something turns, and that has no end.
    pub fn only_turns(&self) -> bool { self.keep.turns && !self.keep.again }
    /// Fills the rows of `area` held by `px`: the whole window, a tile or one line.
    pub fn paint(&mut self, s: &S, px: &mut [u32], area: Rect, part: Rect) { self.shows(s, px, area, part, false) }
    /// `window`: what the system shows itself is under it.
    fn shows(&mut self, s: &S, px: &mut [u32], area: Rect, part: Rect, window: bool) {
        let Some(v) = self.shown else { return };
        let from = if v.e.is_bare() { above(&self.nodes).unwrap_or(u32::MAX) } else { 0 };
        for i in self.glass.iter().filter(|i| **i >= from).map(|i| *i as usize) {
            // one that is away was laid out over what is there no more
            let Some(mut b) = self.nodes.get_mut(i).filter(|n| n.1.seen).filter(|n| n.0.below.as_ref().is_some_and(|b| b.is_stale())).and_then(|n| n.0.below.take()) else { continue };
            let mut says = Asks { s, k: (), says: &mut self.says };
            let mut cx = Cx { until: i as u32, from, ..Cx::new(&mut says, &v, &mut self.keep, (0, 0), false) };
            b.make(&mut self.nodes, &mut cx, &mut self.ink);
            if let Some(n) = self.nodes.get_mut(i) { n.0.below.replace(b); }
        }
        let mut c = Canvas::new(px, area, self.look, v.e.dark, &mut self.ink);
        c.under = window.then_some(&mut self.under);
        c.within(part, |c| {
            show(&mut self.nodes, &mut Cx { from, ..Cx::new(&mut Asks { s, k: (), says: &mut self.says }, &v, &mut self.keep, (0, 0), false) }, c);
            if WRITES && let Some(id) = self.keep.focus && let Some((Node { shape: Shape::Field(_, p), .. }, _)) = self.nodes.get_mut(id as usize) { p.show_over(&v, &mut self.keep, c) }
            if let Some(l) = self.layer.as_mut() { l.show(&v, &mut self.keep, c) }
        })
    }
    /// Tells what `part` of the window shows, instead of painting it.
    #[cfg(feature = "paper")]
    pub(crate) fn describe(&mut self, s: &S, part: Rect, to: &mut dyn crate::Paper) {
        let Some(v) = self.shown else { return };
        let mut c = Canvas::new(&mut [], part, self.look, false, &mut self.ink);
        c.paper = Some(to);
        show(&mut self.nodes, &mut Cx::new(&mut Asks { s, k: (), says: &mut self.says }, &v, &mut self.keep, (0, 0), false), &mut c)
    }
    /// Brings a window kept in memory to what the last update has laid out: what has only moved goes to its place, what is new is
    /// painted. Returns the rows that are other ones now.
    pub fn catch_up(&mut self, s: &S, to: &mut Screen) -> Rect {
        let (all, new) = (to.window(), core::mem::take(&mut self.new));
        let now = core::mem::take(&mut self.keep.seen.rows);
        let changed = follow(&mut to.at, &now).map_or(Rect::ZERO, |(by, a, b)| {
            let r = Rect { y: a as i32, h: (b - a) as i32, ..all };
            if by != 0 { for (_, u) in &mut self.under { if !u.meet(r).is_empty() { u.y += by } } }
            let mut near = core::mem::take(&mut to.near);
            // from where a line of the processor's cache begins
            let line = near.as_ptr().align_offset(64);
            let px = near.get_mut(line..).unwrap_or(&mut []);
            let mut y = 0;
            while let Some((a, b)) = next(&to.at, &now, y) {
                let band = Rect { y: a as i32, h: (b - a) as i32, ..all };
                self.shows(s, px, band, band, true);
                for ((y, n), px) in (a..b).zip(now.iter().skip(a)).zip(rows(px, all.w as usize)) { to.keep(y, *n, px) }
                y = b
            }
            to.near = near;
            r
        });
        self.keep.seen.rows = now;
        if new { all } else { changed }
    }
    /// For the laws: pictures of so many letters are kept, painted once and used again, and all of it takes so many bytes. When it is too much, they are let go.
    pub fn letters(&self) -> (usize, usize) { self.ink.bytes() }
}
