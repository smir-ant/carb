//! The list: any number of rows, only the visible ones exist.
use crate::{Canvas, Grow, Rect, Role, layout::{Cx, Nodes, Slot, measure, place, show}, mix, touch::{Hit, Want}, tree::{Node, Told}};
use alloc::vec::Vec;

/// A node with a tree of its own in it, whose rows share their places. The walks know no more of it than this, so an app
/// that has none of a kind does not carry it.
pub(crate) trait Part {
    fn place(&mut self, cx: &mut Cx, id: u32, told: &Told, r: Rect, clip: Rect);
    /// `r`: all of the node, with what its padding leaves free.
    fn show(&mut self, cx: &mut Cx, id: u32, r: Rect, c: &mut Canvas);
    /// Calls `f` for this one, if it is there, with the point as it is in there. What that finds comes back as it is in the window.
    fn inside(&mut self, cx: &mut Cx, id: u32, one: Inner, f: Finds) -> Hit;
    /// Does what it can of that and leaves the rest.
    fn wants(&mut self, w: &mut Want);
}

/// A row, by its number or by what is at a point.
#[derive(Clone, Copy)]
pub(crate) enum Inner { Row(u32), At(i32, i32) }
pub(crate) type Finds<'f> = &'f mut dyn FnMut(Nodes, &mut Cx, (i32, i32)) -> Hit;
/// A row on the screen. Its pixels are a function of `look`, its size and the environment, so equal `look` = equal pixels.
#[derive(Clone, Copy)]
struct Shown { i: u32, y: i32, h: i32, look: u64 }
/// What a row is only the app's half of the list knows (`tree::Rows`).
pub(crate) struct List {
    nodes: Vec<(Node, Slot)>,
    /// The first visible row and how much of it is above the edge: no height of any other row is ever needed.
    top: u32, off: i32, pulled: bool,
    /// The number of the last wish of the app to go somewhere.
    went: u32,
    on: Vec<Shown>, rect: Rect,
    /// The row whose places are in `nodes` now.
    laid: Option<u32>,
}
impl List {
    pub fn new(nodes: Vec<(Node, Slot)>) -> Self { List { nodes, top: 0, off: 0, pulled: false, went: 0, on: Vec::new(), rect: Rect::ZERO, laid: None } }
    /// Asks everything about the row `i` and goes on with it. `laid`: its places are there already.
    fn ask(&mut self, cx: &mut Cx, id: u32, i: u32, laid: bool, then: &mut dyn FnMut(Nodes, &mut Cx)) {
        // the places are shared by all rows: nothing of the previous one may stay
        if !laid { self.laid = None; for (_, s) in &mut self.nodes { *s = Slot::default() } }
        let (v, aims, keep) = (cx.v, cx.aims, &mut *cx.keep);
        cx.says.row(id, i, &mut |says| {
            let mut cx = Cx::new(says, v, &mut *keep, (id, i), aims);
            if !laid { measure(&mut self.nodes, &mut cx, self.rect.w) }
            then(&mut self.nodes, &mut cx)
        })
    }
    fn row(&mut self, cx: &mut Cx, id: u32, i: u32) -> Shown {
        let mut s = Shown { i, y: 0, h: 1, look: 0 };
        self.ask(cx, id, i, false, &mut |ns, _| (s.h, s.look) = (ns.first().map_or(0, |n| n.1.h).max(1), ns.iter().fold(0, |h, n| mix(h, n.1.look))));
        s
    }
    /// Lays one shown row out again. What is seen of it was said when all of them were placed.
    fn lay(&mut self, cx: &mut Cx, id: u32, s: Shown, then: &mut dyn FnMut(Nodes, &mut Cx)) {
        let (all, r, laid) = (self.rect, Rect::new(self.rect.x, s.y, self.rect.w, s.h), cx.keep.holds && self.laid == Some(s.i));
        self.ask(cx, id, s.i, laid, &mut |ns, cx| {
            if !laid {
                let real = core::mem::take(&mut cx.keep.seen);
                place(ns, cx, r, all.meet(r));
                cx.keep.seen = real;
            }
            then(ns, cx)
        });
        self.laid = Some(s.i)
    }
}
impl Part for List {
    fn wants(&mut self, w: &mut Want) {
        if let Want::All(from, to) = w && let (Some(a), Some(b)) = (self.on.first(), self.on.last()) { (*from, *to) = (a.y, b.y + b.h) }
        // where a list ends is seen only when it gets there, so it takes all of it
        let Want::By(_, by) = w else { return };
        let by = core::mem::take(by);
        self.off = self.off.saturating_add(by);
        self.pulled |= by != 0
    }
    fn place(&mut self, cx: &mut Cx, id: u32, told: &Told, r: Rect, clip: Rect) {
        // its end stands above the bar of the system, its rows are seen under the bar as well
        let (end, r) = (r.bottom(), Rect { h: r.h.max(clip.bottom() - r.y), ..r });
        (self.rect, self.laid) = (r, None);
        let n = told.count;
        cx.says.keep(id, 0, 0);
        let mut on = core::mem::take(&mut self.on);
        let mut edge = false;
        if let Some((n, to)) = told.goes && n != self.went { (self.went, self.top, self.off) = (n, to, 0) }
        // the list became shorter than where it stood: from its end, the hole below is filled with rows from above
        if self.top >= n { (self.top, self.off) = (n, 0) }
        // a second pass only when the end of the list came into view and rows from above must fill the hole
        for _ in 0..2 {
            on.clear();
            // rows above the edge first: `off` may be negative after a pull
            while self.off < 0 && self.top > 0 { self.top -= 1; self.off += self.row(cx, id, self.top).h }
            edge |= self.off < 0;
            self.off = self.off.max(0).min(1 << 24);
            let (mut y, mut i) = (r.y - self.off, self.top);
            let mut skip = 0;
            while y < r.bottom() && i < n {
                let s = Shown { y, ..self.row(cx, id, i) };
                if s.y + s.h > r.y { on.add(s); } else { skip += s.h; self.top = i + 1 }
                (y, i) = (y + s.h, i + 1);
            }
            self.off = (self.off - skip).max(0);
            let hole = end - y;
            if hole <= 0 || (self.top == 0 && self.off == 0) || n == 0 { break }
            edge = true;
            self.off -= hole;
            // the hole may be larger than what is above: the walk up stops at row 0
        }
        cx.says.keep(id, on.first().map_or(0, |s| s.i), on.len() as u32);
        cx.keep.edge |= edge && self.pulled;
        self.pulled = false;
        let vis = clip.meet(r);
        cx.keep.seen.add(r, vis, id as u64, true);
        for s in &on { let r = Rect::new(r.x, s.y, r.w, s.h); cx.keep.seen.add(r, r.meet(vis), mix(s.look, id as u64), false) }
        self.on = on
    }
    fn show(&mut self, cx: &mut Cx, id: u32, r: Rect, c: &mut Canvas) {
        // opaque: what moves with the rows is only theirs
        c.fill(r, Role::Page);
        c.within(self.rect, |c| for i in 0..self.on.len() {
            let Some(s) = self.on.get(i).copied() else { return };
            if Rect::new(self.rect.x, s.y, self.rect.w, s.h).meet(c.clip()).is_empty() { continue }
            self.lay(cx, id, s, &mut |ns, cx| show(ns, cx, c));
        })
    }
    fn inside(&mut self, cx: &mut Cx, id: u32, one: Inner, f: Finds) -> Hit {
        let (at, mut h) = (if let Inner::At(x, y) = one { (x, y) } else { (0, 0) }, Hit::Miss);
        if let Some(s) = self.on.iter().find(|s| match one { Inner::Row(i) => s.i == i, Inner::At(_, y) => y >= s.y && y < s.y + s.h }).copied() { self.lay(cx, id, s, &mut |ns, cx| h = f(ns, cx, at)) }
        h
    }
}
