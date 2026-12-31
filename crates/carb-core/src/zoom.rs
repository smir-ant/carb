//! A place to look at closely. What is in it is laid out once and only seen through another lens: nothing in it moves
//! against anything else while fingers play, and letters are drawn at the size they have, so they stay sharp.
use crate::{Canvas, Env, Len, Rect, mix, canvas::{ratio, root}, layout::{Cx, Keep, Nodes, Slot, View, measure, place, show}, list::{Finds, Inner, Part}, motion::{Level, ONE}, over::{Begin, Event, Layer}, touch::{Hit, Touch, Want}, tree::{Does, Node, Told}, ui::Ui};
use alloc::{boxed::Box, vec::Vec};

/// From what is laid out to the window: `s` / 4096 times as large, then moved.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) struct Lens { pub s: i32, pub x: i32, pub y: i32 }
impl Lens {
    pub const S: i32 = 1 << 12;
    pub const ONE: Lens = Lens { s: Lens::S, x: 0, y: 0 };
    pub fn len(&self, v: i32) -> i32 { ((v as i64 * self.s as i64 + (Lens::S / 2) as i64) >> 12) as i32 }
    /// By its edges, so what touches goes on touching; what is there stays at least a pixel.
    pub fn rect(&self, r: Rect) -> Rect {
        let (x, y) = (self.len(r.x), self.len(r.y));
        Rect { x: self.x + x, y: self.y + y, w: (self.len(r.right()) - x).max((r.w > 0) as i32), h: (self.len(r.bottom()) - y).max((r.h > 0) as i32) }
    }
    fn from(&self, v: i32) -> i32 { ((v as i64) << 12).checked_div_euclid(self.s as i64).unwrap_or(0) as i32 }
    /// Where a point of the window lies in what is laid out.
    pub fn under(&self, x: i32, y: i32) -> (i32, i32) { (self.from(x - self.x), self.from(y - self.y)) }
    /// All that may show in a part of the window.
    pub fn back(&self, r: Rect) -> Rect {
        if *self == Lens::ONE { return r }
        let ((x, y), (a, b)) = (self.under(r.x, r.y), self.under(r.right(), r.bottom()));
        Rect::new(x - 1, y - 1, a - x + 3, b - y + 3)
    }
}
pub(crate) struct Zoom {
    nodes: Vec<(Node, Slot)>, most: i32,
    /// How it is seen, from the corner of its place.
    lens: Lens,
    /// The place, and how large all of it is.
    r: Rect, all: (i32, i32),
    /// What the last frame showed: how large a unit was, what of the place is seen, and through which lens.
    shown: (Env, Rect, Lens),
    /// The size when two fingers came, how far from the corner of it all their middle was, and how far they were apart.
    grip: ((i32, i32, i32), i32),
    /// Two taps: from where, to where, and how far it is.
    way: Option<(Lens, Lens, Level)>,
}
impl Zoom {
    pub fn new(nodes: Vec<(Node, Slot)>, most: i16) -> Zoom {
        Zoom { nodes, most: (most as i32).max(1) * Lens::S, lens: Lens::ONE, r: Rect::ZERO, all: (0, 0), shown: (Env::EMPTY, Rect::ZERO, Lens::ONE), grip: ((Lens::S, 0, 0), 1), way: None }
    }
    fn ask(&mut self, cx: &mut Cx, id: u32, then: &mut dyn FnMut(Nodes, &mut Cx)) {
        let (v, aims, keep, nodes) = (cx.v, cx.aims, &mut *cx.keep, &mut self.nodes);
        cx.says.row(id, 0, &mut |says| then(nodes, &mut Cx::new(says, v, &mut *keep, (id, 0), aims)))
    }
    /// The size at which all of it is seen.
    fn whole(&self) -> i32 {
        let fit = |room: i32, all: i32| ((room as i64) << 12).checked_div(all as i64).unwrap_or(Lens::S as i64) as i32;
        Lens::S.min(fit(self.r.w, self.all.0)).min(fit(self.r.h, self.all.1)).max(1)
    }
    /// No emptiness beside it that need not be: what is smaller than its place stands in the middle.
    fn held(&self, l: Lens) -> Lens {
        let s = l.s.min(self.most).max(self.whole());
        let l = Lens { s, ..l };
        let side = |at: i32, all: i32, room: i32| { let free = room - l.len(all); if free >= 0 { free / 2 } else { at.min(0).max(free) } };
        Lens { x: side(l.x, self.all.0, self.r.w), y: side(l.y, self.all.1, self.r.h), ..l }
    }
    /// `s` as large, and what was `dx`, `dy` from the corner when it was `from` as large is under this point.
    fn seen(&self, s: i32, (x, y): (i32, i32), (from, dx, dy): (i32, i32, i32)) -> Lens {
        let s = s.min(self.most).max(self.whole());
        let far = |d: i32| ratio(d, s, from);
        self.held(Lens { s, x: x - self.r.x - far(dx), y: y - self.r.y - far(dy) })
    }
}
impl Part for Zoom {
    fn place(&mut self, cx: &mut Cx, id: u32, _: &Told, r: Rect, clip: Rect) {
        let mut all = (r.w, r.h);
        self.ask(cx, id, &mut |ns, cx| {
            // as large as the largest thing in it, and never smaller than its place
            for (m, _) in ns.iter().skip(1) { if let Len::Dp(w) = m.w { all.0 = all.0.max(cx.v.e.d(w)) } }
            measure(ns, cx, all.0);
            if let Some((_, c)) = ns.first() { all.1 = all.1.max(c.h) }
        });
        (self.r, self.all) = (r, all);
        if let Some((a, b, l)) = &mut self.way {
            if cx.v.cut { l.snap(ONE) }
            let t = l.at(cx.v.now);
            let on = |a: i32, b: i32| a + ((b - a) as i64 * t as i64 >> 10) as i32;
            self.lens = Lens { s: on(a.s, b.s), x: on(a.x, b.x), y: on(a.y, b.y) };
            if l.moves() { cx.keep.again = true } else { self.way = None }
        }
        self.lens = self.held(self.lens);
        let real = core::mem::take(&mut cx.keep.seen);
        self.ask(cx, id, &mut |ns, cx| place(ns, cx, Rect::new(0, 0, all.0, all.1), Rect::new(0, 0, all.0, all.1)));
        let mine = core::mem::replace(&mut cx.keep.seen, real);
        // its end stands above the bar of the system, and it is seen under the bar as well
        let vis = clip.meet(Rect { h: clip.bottom() - r.y, ..r });
        let l = Lens { x: r.x + self.lens.x, y: r.y + self.lens.y, ..self.lens };
        self.shown = (cx.v.e, vis, l);
        cx.keep.seen.add(Rect::new(l.x, l.y, l.s, 0), vis, mix(mine.all, id as u64), false)
    }
    fn show(&mut self, cx: &mut Cx, id: u32, _: Rect, c: &mut Canvas) { let l = self.shown.2; c.within(self.shown.1, |c| c.through(l, |c| self.ask(cx, id, &mut |ns, cx| show(ns, cx, c)))) }
    fn inside(&mut self, cx: &mut Cx, id: u32, one: Inner, f: Finds) -> Hit {
        let (mut h, l) = (Hit::Miss, self.shown.2);
        let at = if let Inner::At(x, y) = one { l.under(x, y) } else { (0, 0) };
        self.ask(cx, id, &mut |ns, cx| h = f(ns, cx, at));
        if let Hit::On(f) = &mut h { (f.r, f.seen, f.round) = (l.rect(f.r), l.rect(f.seen), l.len(f.round)) }
        h
    }
    fn wants(&mut self, w: &mut Want) {
        let l = self.lens;
        let from = |at: (i32, i32)| (l.s, at.0 - self.r.x - l.x, at.1 - self.r.y - l.y);
        let (to, left, now) = match *w {
            // as large as its place: there is nothing more of it
            Want::All(..) => return,
            Want::By(x, y) => {
                let to = self.held(Lens { x: l.x - x, y: l.y - y, ..l });
                let left = Want::By(x - (l.x - to.x), y - (l.y - to.y));
                if to == l { return *w = left }
                (to, left, None)
            }
            Want::Two { a, b, first } => {
                let (dx, dy, at) = ((a.0 - b.0) as i64, (a.1 - b.1) as i64, ((a.0 + b.0) / 2, (a.1 + b.1) / 2));
                // fingers have no place nearer to each other than this
                let apart = root(dx * dx + dy * dy).max(self.shown.0.d(32));
                if first { self.grip = (from(at), apart) }
                (self.seen(ratio(self.grip.0.0, apart, self.grip.1), at, self.grip.0), Want::DONE, None)
            }
            // one step of a wheel is a hundred units: a quarter larger; a pad comes with many small ones
            Want::Turn { at, by } => {
                let (d, most) = (self.shown.0.d(200) << 8, self.shown.0.d(25) << 8);
                let by = by.min(most).max(-most);
                (self.seen(ratio(l.s, d - by, d + by), at, from(at)), Want::DONE, None)
            }
            Want::Twice { at, now } => {
                let whole = self.whole();
                (self.seen(if l.s > whole { whole } else { whole / 2 * 5 }, at, from(at)), Want::DONE, Some(now))
            }
        };
        *w = left;
        self.way = now.map(|now| { let mut t = Level::default(); t.go(ONE, now); (l, to, t) });
        if now.is_none() { self.lens = to }
    }
}
/// Two fingers: what lies between them gets as much larger as they get further apart, and goes with them.
struct Pinch { who: u32, fingers: [(i32, (i32, i32)); 2] }
pub(crate) fn pinch<S: 'static, M: Copy + PartialEq + 'static>(ui: &mut Ui<S, M>, s: &S, of: Begin) {
    let (Some(one), Some(id)) = (ui.finger(), of.id) else { return };
    let p = Pinch { who: of.at.node, fingers: [one, (id, (of.x, of.y))] };
    // only a zoom takes them; any other goes on with the first of them
    if p.wants(ui, true) { ui.quiet(s); ui.layer.replace(Box::new(p)); }
}
impl Pinch {
    fn wants<S: 'static, M: Copy + PartialEq + 'static>(&self, ui: &mut Ui<S, M>, first: bool) -> bool { let [(_, a), (_, b)] = self.fingers; ui.pull(Some(self.who), Want::Two { a, b, first }).done() }
}
impl<S: 'static, M: Copy + PartialEq + 'static> Layer<S, M> for Pinch {
    fn on(mut self: Box<Self>, ui: &mut Ui<S, M>, _: &S, e: Event) -> Option<Does<M>> {
        if let Event::Touch(t, id, at) = e {
            // the system has taken all of them away
            if id < 0 { return None }
            let [one, two] = &mut self.fingers;
            let (mine, other) = if one.0 == id { (one, *two) } else { (two, *one) };
            if mine.0 == id {
                mine.1 = at;
                if t != Touch::Cancel { self.wants(ui, false); }
                if let Touch::Up | Touch::Cancel = t { ui.drags(self.who, other.0, other.1); return None }
            }
        }
        ui.layer.replace(self);
        None
    }
    fn show(&mut self, _: &View, _: &mut Keep, _: &mut Canvas) {}
}
