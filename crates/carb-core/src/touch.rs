//! Fingers and the mouse. The core alone tells a press from a drag from a throw, so all systems feel the same.
use crate::{Act, Canvas, Drawing, Env, Grow, Hold, Key, Rect, Writes, gather, own, layout::{Cx, Nodes, Slot, Spot, above, beside, is_on, kids, show}, list::Inner, motion::{Fling, Level, ONE}, over::{Aim, Begin, Board, Event, Listed, carry, far, led, menu}, pen::{Heard, Said}, rare::{Page, WRITES}, tree::{Ask, Asks, Does, Field, Node, Shape, Tap, Way, What}, ui::Ui, zoom::pinch};
#[cfg(not(feature = "write"))] use crate::pen::Write as _;
#[cfg(feature = "trace")] use crate::tree::{Stage, Trace};
use alloc::vec::Vec;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
/// What a finger or a mouse has done.
#[doc(hidden)] pub enum Touch { Down, /** the left button of a mouse; `true`: with `Shift` */ Press(bool), /** the right one */ Menu, Move, Up, /** the system took the finger away */ Cancel }

/// What a finger at a point gets. `Wall`: something opaque is there, nothing below it may answer. `On`: this answers,
/// so (`Tap`); its place, what is seen of it, and how round it is.
pub(crate) enum Hit { Miss, Wall, On(Found) }
#[derive(Clone, Copy)]
pub(crate) struct Found { pub at: Spot, pub tap: Tap, pub r: Rect, pub seen: Rect, pub round: i32 }
pub(crate) fn hit(ns: Nodes, cx: &mut Cx, x: i32, y: i32) -> Hit {
    let Some(((me, sm), ns)) = ns.split_first_mut() else { return Hit::Miss };
    if sm.gone || sm.leaves || !sm.vis.holds(x, y) { return Hit::Miss }
    let mut top = Hit::Miss;
    if let Shape::Part(p) = &mut me.shape { top = p.inside(cx, me.id, Inner::At(x, y), &mut |ns, cx, (x, y)| hit(ns, cx, x, y)) }
    kids(ns, |n| match hit(n, cx, x, y) { Hit::Miss => {} h => top = h });
    match top {
        Hit::On(..) => top,
        _ if if cx.aims { me.takes } else { me.tap.answers() } => Hit::On(Found { at: cx.spot(me.id), tap: me.tap, r: sm.rect, seen: sm.vis, round: cx.v.e.d(me.radius) }),
        Hit::Miss if me.bg => Hit::Wall,
        _ => top,
    }
}
/// Calls `f` for the node at `at` with all that is in it, if it is there and not leaving.
pub(crate) fn find(ns: Nodes, cx: &mut Cx, at: Spot, f: &mut dyn FnMut(Nodes, &mut Cx)) -> bool {
    let Some((me, sm)) = ns.first_mut() else { return false };
    if sm.gone || sm.leaves { return false }
    if cx.spot(me.id) == at { f(ns, cx); return true }
    let mut yes = false;
    if let Shape::Part(p) = &mut me.shape && me.id == at.list { p.inside(cx, at.list, Inner::Row(at.row), &mut |ns, cx, _| { yes = find(ns, cx, at, f); Hit::Miss }); }
    if let Some((_, ns)) = ns.split_first_mut() { kids(ns, |n| yes = yes || find(n, cx, at, f)) }
    yes
}
/// What fingers, or a wheel, ask of what lies under them. `By`: so many pixels to the side and down go out of sight. `Two`:
/// the fingers are here now, or came here `first`. `Turn`: the wheel, with `Ctrl`, by so many 1/256 px. `Twice`: two taps
/// there. Who does it leaves here what is still to be done. `All`: nothing moves, and here comes from where to where what is in it goes.
#[derive(Clone, Copy)]
pub(crate) enum Want { All(i32, i32), By(i32, i32), Two { a: (i32, i32), b: (i32, i32), first: bool }, Turn { at: (i32, i32), by: i32 }, Twice { at: (i32, i32), now: u32 } }
impl Want { pub const DONE: Want = Want::By(0, 0); pub const fn done(&self) -> bool { matches!(self, Want::By(0, 0)) } }
/// Who can move under the point: the topmost layer decides, and in it the innermost one.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Mover { Miss, Wall, Is(u32) }
fn mover(ns: Nodes, x: i32, y: i32) -> Mover {
    let Some(((me, sm), ns)) = ns.split_first_mut() else { return Mover::Miss };
    if sm.gone || sm.leaves || !sm.vis.holds(x, y) { return Mover::Miss }
    let mut top = Mover::Miss;
    kids(ns, |n| match mover(n, x, y) { Mover::Miss => {} m => top = m });
    if let Mover::Is(_) = top { return top }
    if matches!(me.shape, Shape::Part(_) | Shape::Field(..)) || sm.more > 0 { Mover::Is(me.id) } else if top == Mover::Wall || me.bg || me.tap != Tap::No { Mover::Wall } else { Mover::Miss }
}
/// Moves this one; what it has no room for goes on to what holds it, so a field at its end lets the page go on. It is named
/// once, when the finger comes: what the movement brings under the finger later does not take it over.
fn pull(ns: Nodes, id: u32, w: &mut Want) {
    let Some(((me, sm), ns)) = ns.split_first_mut() else { return };
    if sm.gone || sm.leaves { return }
    if me.id != id { kids(ns, |n| if let Some((k, _)) = n.first() && (k.id..k.id + k.n as u32).contains(&id) { pull(n, id, w) }) }
    if w.done() { return }
    match (&mut me.shape, w) {
        (_, Want::All(..)) if me.id != id => {}
        (Shape::Part(p), w) => p.wants(w),
        (Shape::Field(_, p), w) => p.wants(w),
        (_, Want::All(from, to)) => if let Some((_, c)) = ns.first() { (*from, *to) = (c.rect.y, c.rect.y + c.h) },
        (_, Want::By(_, by)) if sm.more > 0 => {
            let to = sm.scroll.saturating_add(*by).min(sm.more).max(0);
            *by -= to - sm.scroll;
            sm.scroll = to
        }
        _ => {}
    }
}

/// How long a finger rests before that means something: a word of a text, or what a thing has for it. Two taps are as near.
const HOLD: u32 = 400;
/// What the finger does. `Rests`: it has not moved. `Writes`: the field that is written in has it.
enum How { /** no finger is down */ Gone, Rests, Drags, Writes, /** it has said all it had to say */ Said }
/// What a finger went down on, and what that sends, by `Way`.
#[derive(PartialEq)]
struct On<M> { at: Spot, tap: Tap, says: [Option<Does<M>>; WAYS] }
/// By a tap alone, where the app has not named the others.
const WAYS: usize = if cfg!(feature = "hands") { 3 } else { 1 };
impl<M: Copy + PartialEq> On<M> {
    /// `Live::over`: the page behind a `sheet` answers as well, and what is drawn on is no button.
    fn over(&self) -> u8 { match self.says(Way::Tap) { Some(Does::Write) => 1, None | Some(Does::Trace) => 0, _ => 2 * (self.tap != Tap::Beside) as u8 } }
    fn writes(&self) -> bool { self.says(Way::Tap) == Some(Does::Write) }
    fn says(&self, w: Way) -> Option<Does<M>> { self.says.get(w as usize).copied().flatten() } }
/// The finger that is down, or was the last: the next one is compared with it. `at`: where it is; `who`: what moves with it;
/// `trail`: its last places, for the speed it leaves with. `n`: how many times in a row it came to the same place; `same`: on the same thing.
pub(crate) struct Grab<M> { id: i32, n: u32, same: bool, x: i32, y: i32, at: (i32, i32), who: Option<u32>, since: u32, finger: bool, on: Option<On<M>>, how: How, trail: [(u32, i32, i32); 6], trod: usize }
impl<M: Copy + PartialEq> Grab<M> {
    pub const NEW: Self = Grab { id: 0, n: 0, same: false, x: 0, y: 0, at: (0, 0), who: None, since: 0, finger: false, on: None, how: How::Gone, trail: [(0, 0, 0); 6], trod: 0 };
    fn begins(&mut self, id: i32, (x, y): (i32, i32), now: u32, how: How) {
        (self.id, self.x, self.y, self.at, self.since, self.how) = (id, x, y, (x, y), now, how);
        (self.trail, self.trod, self.n) = ([(now, x, y); 6], 1, 0)
    }
    pub fn gone(&self) -> bool { matches!(self.how, How::Gone) }
    fn says(&self, w: Way) -> Option<Does<M>> { self.on.as_ref()?.says(w) }
}
/// A wheel that turns: what it moves, and what it turned less than a pixel.
pub(crate) struct Wheel { x: i32, y: i32, at: u32, who: Option<u32>, left: (i32, i32) }
impl Wheel { pub const NEW: Wheel = Wheel { x: 0, y: 0, at: 0, who: None, left: (0, 0) }; }
/// The field `id`.
pub(crate) fn page(ns: &[(Node, Slot)], id: Option<u32>) -> Option<&Page> { if let Shape::Field(_, p) = &ns.get(id? as usize)?.0.shape { Some(p) } else { None } }
/// The pressed node, lit at full strength at once and dimmed after the finger is gone.
pub(crate) type Glow = Option<(Spot, Level)>;

impl<S: 'static, M: Copy + PartialEq + 'static> Ui<S, M> {
    /// A question to the tree.
    pub(crate) fn ask<T>(&mut self, s: &S, f: impl FnOnce(Nodes, &mut Cx) -> T) -> Option<T> { self.look_for(s, false, f) }
    fn look_for<T>(&mut self, s: &S, aims: bool, f: impl FnOnce(Nodes, &mut Cx) -> T) -> Option<T> {
        let v = self.view(self.env?);
        Some(f(&mut self.nodes, &mut Cx::new(&mut Asks { s, k: (), says: &mut self.says }, &v, &mut self.keep, (0, 0), aims)))
    }
    pub(crate) fn asks(&self, s: &S, at: Spot, a: Ask<M>) {
        if at.list == 0 { if let Some(y) = self.says.get(at.node as usize) { y.asks(s, (), a) } }
        else if let Some(What::List(l)) = self.says.get(at.list as usize).map(|y| &y.what) { l.asks(s, (), at.row, at.node, a) }
    }
    pub(crate) fn there(&mut self, s: &S, at: Spot) -> bool { self.ask(s, |n, cx| find(n, cx, at, &mut |_, _| {})) == Some(true) }

    // ---- what lies over the screen --------------------------------------------------------------------------------------------
    pub(crate) fn carried(&self, s: &S, at: Spot) -> Option<M> { let mut m = None; self.asks(s, at, Ask::Carry(&mut m)); m }
    /// Its picture alone, where that is, and how round.
    pub(crate) fn lift(&mut self, s: &S, at: Spot) -> Option<(Drawing, Rect, i32)> {
        let (look, mut ink, mut got) = (self.look, core::mem::take(&mut self.ink), None);
        self.ask(s, |n, cx| find(n, cx, at, &mut |n, cx| {
            let Some((r, round)) = n.first().map(|n| (n.1.vis, cx.v.e.d(n.0.radius))) else { return };
            got = Some((Drawing::of(r.w, r.h, |px, _| show(n, cx, &mut Canvas::new(px, r, look, cx.v.e.dark, &mut ink))), r, round));
        }));
        self.ink = ink;
        got
    }
    /// What there would take this.
    pub(crate) fn aims(&mut self, s: &S, (x, y): (i32, i32), what: M, from: Spot) -> Option<Aim<M>> {
        let Hit::On(f) = self.look_for(s, true, |n, cx| hit(n, cx, x, y))? else { return None };
        let mut to = None;
        // to itself nobody carries a thing
        if f.at != from { self.asks(s, f.at, Ask::Take(what, y >= f.r.y + f.r.h / 2, &mut to)) }
        to.map(|(after, sends)| Aim { r: f.r, round: f.round, after, sends })
    }
    /// What moves under this point, and where it is.
    pub(crate) fn moves(&mut self, x: i32, y: i32) -> Option<(u32, Rect)> { let id = self.mover(x, y)?; Some((id, self.nodes.get(id as usize)?.1.vis)) }
    /// Nothing is in it any more, and it is still there.
    pub(crate) fn empty(&mut self, id: u32) { if let Some(n) = self.nodes.get_mut(id as usize) { n.0.shape = Shape::Space } }
    /// What answers a tap at this point, as much as is seen of it, and what it sends.
    pub(crate) fn place(&mut self, s: &S, x: i32, y: i32) -> Option<(Rect, Spot, M)> {
        let Hit::On(f) = self.ask(s, |n, cx| hit(n, cx, x, y))? else { return None };
        Some((f.seen, f.at, self.sends(s, f.at)?))
    }
    /// In all that answers a tap in there by itself: a corner and the middle.
    pub(crate) fn within(&mut self, s: &S, at: Spot) -> Vec<(i32, i32)> {
        let mut all = Vec::new();
        self.ask(s, |n, cx| find(n, cx, at, &mut |n, _| for (me, sm) in n.iter().skip(1) {
            let r = sm.vis;
            if me.tap.answers() && !r.is_empty() { for p in [(r.x, r.y), (r.x + r.w / 2, r.y + r.h / 2)] { all.add(p) } }
        }));
        all
    }
    pub(crate) fn sends(&self, s: &S, at: Spot) -> Option<M> { if let Does::Send(m) = self.does(s, at, Way::Tap)? { Some(m) } else { None } }
    /// Nothing of a finger, or of the menu over a text, is left when something comes over the screen.
    pub(crate) fn quiet(&mut self, s: &S) { (self.fling, self.press) = (None, None); (self.grab.how, self.grab.n) = (How::Gone, 0); self.pad(s, Heard::Away); }
    /// A menu opens there, a thing is taken, or two fingers have what is there.
    #[inline(never)]
    fn begin(&mut self, s: &S, what: Does<M>, b: Begin) {
        match what {
            Does::Menu if cfg!(feature = "menu") => menu(self, s, b),
            Does::Carry if cfg!(feature = "carry") => carry(self, s, b),
            Does::Zoom if cfg!(feature = "zoom") => pinch(self, s, b),
            Does::Along | Does::Trace if cfg!(any(feature = "along", feature = "trace")) => led(self, s, b, what == Does::Trace),
            _ => {}
        }
    }
    /// A finger has let it go where it had taken it, or it was the other button of a mouse.
    pub(crate) fn rested(&mut self, s: &S, b: Begin) -> Option<Does<M>> {
        let d = self.does(s, b.at, Way::Rest)?;
        if d == Does::Menu { self.begin(s, d, b) }
        Some(d)
    }
    /// This finger is down, and has said all it had to say.
    pub(crate) fn said(&mut self, id: i32, at: (i32, i32)) { let now = self.now; self.grab.begins(id, at, now, How::Said); self.grab.on = None }
    /// The one finger that is left of two goes on moving this.
    pub(crate) fn drags(&mut self, who: u32, id: i32, at: (i32, i32)) { let now = self.now; self.grab.begins(id, at, now, How::Drags); self.grab.who = Some(who) }
    /// The finger that is down and moves something, or may still do that.
    pub(crate) fn finger(&self) -> Option<(i32, (i32, i32))> { let g = &self.grab; (g.finger && matches!(g.how, How::Rests | How::Drags)).then_some((g.id, g.at)) }
    /// It lies here now.
    pub(crate) fn lies(&mut self, r: Rect, look: u64) { let w = self.env.map_or(Rect::ZERO, |e| e.window()); self.keep.seen.add(r, r.meet(w), look, false) }
    /// Tells it to what lies over the screen.
    #[inline(never)]
    pub(crate) fn tells(&mut self, s: &S, e: Event) -> Option<Does<M>> { self.layer.take()?.on(self, s, e) }
    /// What this sends, when it is meant in this way.
    fn does(&self, s: &S, at: Spot, w: Way) -> Option<Does<M>> { let mut d = None; self.asks(s, at, Ask::Does(w, &mut d)); d }
    fn under(&mut self, s: &S, x: i32, y: i32) -> Option<On<M>> {
        // the menu over a text lies over everything
        if self.words().is_some_and(|b| b.place().holds(x, y)) { return None }
        let Hit::On(Found { at, tap, .. }) = self.ask(s, |n, cx| hit(n, cx, x, y))? else { return None };
        Some(On { at, tap, says: core::array::from_fn(|i| self.does(s, at, if i == 0 { Way::Tap } else if i == 1 { Way::Double } else { Way::Hold })) })
    }
    /// Is it still there, and does it mean the same?
    fn means(&mut self, s: &S, at: Spot, w: Way, m: Does<M>) -> bool { self.there(s, at) && self.does(s, at, w) == Some(m) }
    /// The finger is off the pressed node: the light goes out, by itself and without holding anything up.
    fn release(&mut self) { let now = self.now; if let Some((_, l)) = &mut self.press { l.go(0, now) } }
    /// The person writes in this field from now on.
    fn open(&mut self, id: u32) { if WRITES { (self.keep.focus, self.calls) = (Some(id), true) } }
    /// A finger that rests long enough takes the word under it, or sends what the thing has for that. Asked before
    /// everything else that happens, so it is the same for any number of frames between.
    pub(crate) fn rest(&mut self, s: &S, now: u32) -> Option<Does<M>> {
        self.tick(now);
        self.waits = false;
        let Grab { id, x, y, since, finger: true, on: Some(on), how: How::Rests, .. } = &self.grab else { return None };
        let (id, x, y, since, at, hold) = (Some(*id), *x, *y, *since, on.at, on.says(Way::Hold));
        if hold.is_none() && !on.writes() { return None }
        if self.now.wrapping_sub(since) < HOLD { self.waits = true; return None }
        let Some(m) = hold else {
            // on a grip it waits for the finger to move
            if let Said::Mine = self.pad(s, Heard::Grip(x, y, false)) { return None }
            self.open(at.node);
            if let Said::Mine = self.pad(s, Heard::Rests(x, y)) { (self.grab.how, self.knocks) = (How::Writes, true) }
            return None
        };
        self.release();
        self.grab.how = How::Said;
        self.knocks = self.means(s, at, Way::Hold, m);
        if !self.knocks { return None }
        if let Does::Menu | Does::Carry = m { self.begin(s, m, Begin { at, x, y, finger: true, id }) }
        Some(m)
    }
    /// A finger, or a mouse with its button down; `id` tells one from another. Returns what it came to.
    pub fn touch(&mut self, s: &S, t: Touch, id: i32, x: i32, y: i32, now: u32) -> Option<Does<M>> {
        let e = self.env.unwrap_or(Env::EMPTY);
        let slop = e.d(8);
        // let go where it was not seen before: it has moved there
        if t == Touch::Up && self.grab.id == id && self.grab.at != (x, y) { self.moved(s, id, x, y, now) }
        if self.layer.is_some() { return self.tells(s, Event::Touch(t, id, (x, y))) }
        match t {
            // one is down already: with a second one it may make something larger; a third is nobody's, and so is the other
            // button of a mouse that holds something
            Touch::Down | Touch::Press(_) | Touch::Menu if !self.grab.gone() && (self.grab.id != id || t == Touch::Menu) => {
                if cfg!(feature = "zoom") && t == Touch::Down && let Some((_, (a, b))) = self.finger() && let Some(node) = self.mover((a + x) / 2, (b + y) / 2) {
                    self.begin(s, Does::Zoom, Begin { at: Spot { list: 0, row: 0, node }, x, y, finger: true, id: Some(id) })
                }
                None
            }
            Touch::Down | Touch::Press(_) => {
                // a list that runs is stopped by the finger, and that is all this finger means
                let caught = self.fling.take().is_some();
                let mine = matches!(self.pad(s, Heard::Down(x, y)), Said::Mine);
                let on = if caught || mine { None } else { self.under(s, x, y) };
                // one tap after another at the same place: the second means the word, the third the paragraph. What stopped a list is no tap
                let l = &self.grab;
                let again = now.wrapping_sub(l.since) < HOLD && !far((x, y), (l.x, l.y), 2 * slop);
                let (n, same) = (if caught { 0 } else if again { l.n + 1 } else { 1 }, again && l.on == on);
                let (who, mut said, mut how) = (self.mover(x, y), None, if mine { How::Writes } else if caught { How::Drags } else { How::Rests });
                if let (Touch::Press(more), Some(o)) = (t, &on) && o.writes() {
                    let more = more && n % 3 == 1 && self.keep.focus == Some(o.at.node);
                    self.open(o.at.node);
                    if let Said::Mine = self.pad(s, Heard::Press(n, more, x, y)) { (how, said) = (How::Writes, Some(Does::Write)) }
                }
                self.press = match how { How::Rests => on.as_ref().and_then(|o| (o.tap == Tap::Lights).then_some((o.at, Level::FULL))), _ => None };
                let g = &mut self.grab;
                g.begins(id, (x, y), now, how);
                (g.who, g.finger, g.on, g.n, g.same) = (who, t == Touch::Down, on, n, same);
                #[cfg(feature = "trace")] if let (How::Rests, Some(on)) = (&self.grab.how, &self.grab.on) && on.says(Way::Tap) == Some(Does::Trace) {
                    let b = Begin { at: on.at, x, y, finger: true, id: Some(id) };
                    self.begin(s, Does::Trace, b);
                    return self.tells(s, Event::Touch(t, id, (x, y)))
                }
                said
            }
            Touch::Menu => self.asked(s, x, y),
            _ if self.grab.gone() => None,
            Touch::Move => {
                self.moved(s, id, x, y, now);
                if cfg!(any(feature = "along", feature = "trace")) { self.tells(s, Event::Touch(t, id, (x, y))) } else { None }
            }
            Touch::Up | Touch::Cancel => {
                let g = &mut self.grab;
                if g.id != id && id >= 0 { return None }
                let how = core::mem::replace(&mut g.how, How::Gone);
                self.release();
                if t == Touch::Cancel { (self.grab.n, self.calls) = (0, false); self.pad(s, Heard::Cancel); return None }
                self.left(s, how, now)
            }
        }
    }
    /// The other button of a mouse.
    pub(crate) fn asked(&mut self, s: &S, x: i32, y: i32) -> Option<Does<M>> {
        let on = self.under(s, x, y)?;
        if on.says(Way::Hold).is_some() { return self.rested(s, Begin { at: on.at, x, y, finger: false, id: None }) }
        if !on.writes() { return None }
        self.open(on.at.node);
        self.pad(s, Heard::Button(x, y));
        Some(Does::Write)
    }
    /// The finger is gone: what it came to.
    fn moved(&mut self, s: &S, id: i32, x: i32, y: i32, now: u32) {
        let slop = self.env.map_or(0, |e| e.d(8));
        let g = &mut self.grab;
        if g.id != id { return }
        let last = core::mem::replace(&mut g.at, (x, y));
        if let Some(p) = g.trail.get_mut(g.trod % 6) { *p = (now, x, y); g.trod += 1 }
        match &mut g.how {
            How::Rests => {
                if !far((x, y), (g.x, g.y), slop) { return }
                // what moves is no tap, so the next one is the first
                g.n = 0;
                g.how = How::Drags;
                let (from, takes) = ((g.x, g.y), !g.finger);
                if let Said::Mine = self.pad(s, Heard::Pulls(x, y)) { self.grab.how = How::Writes }
                else if cfg!(feature = "along") && let Some(on) = &self.grab.on && on.says(Way::Tap) == Some(Does::Along) && (takes || (x - from.0).abs() > (y - from.1).abs()) {
                    let b = Begin { at: on.at, x: from.0, y: from.1, finger: !takes, id: Some(id) };
                    self.begin(s, Does::Along, b)
                }
                // a mouse takes a thing by pulling it: it has a wheel to move the page with
                else if takes && let Some(on) = &self.grab.on && let (at, Some(d @ Does::Carry)) = (on.at, on.says(Way::Hold)) {
                    let b = Begin { at, x: from.0, y: from.1, finger: false, id: Some(id) };
                    self.begin(s, d, b)
                }
            }
            How::Drags => {
                let who = g.who;
                self.pull(who, Want::By(last.0 - x, last.1 - y));
            }
            How::Writes => { self.pad(s, Heard::Moves(x, y)); }
            _ => {}
        }
        self.release();
    }
    fn left(&mut self, s: &S, how: How, now: u32) -> Option<Does<M>> {
        let (g, e) = (&self.grab, self.env?);
        let (x, y) = g.at;
        match how {
            How::Writes => match self.pad(s, Heard::Ends) {
                Said::Act(a) => Some(Does::Act(a)),
                Said::Word(i, picked) => { let mut m = None; self.asks(s, self.focus_spot()?, Ask::Word(i, picked, &mut m)); m }
                _ => None
            }
            How::Rests => {
                if let Said::Mine = self.pad(s, Heard::Grip(x, y, true)) { return Some(Does::Write) }
                let g = &self.grab;
                let (who, on, double) = (g.who, g.on.as_ref().map(|o| (o.at, o.tap == Tap::Lights)), g.says(Way::Double));
                let second = g.n % 2 == 0;
                // two taps on what has no use of its own for them, and does not light up, bring it nearer
                if cfg!(feature = "zoom") && second && double.is_none() && on.is_none_or(|o| !o.1) {
                    let at = (g.x, g.y);
                    if self.pull(who, Want::Twice { at, now }).done() { return None }
                }
                // The finger stood still, so it means what it went down on, even if that has moved on since. It must
                // still be there and mean the same.
                let (g, (at, _)) = (&self.grab, on?);
                let way = if second && g.same && double.is_some() { Way::Double } else { Way::Tap };
                let m = g.says(way)?;
                if !self.means(s, at, way, m) { return None }
                #[cfg(feature = "along")] if m == Does::Along { return self.along(s, at, x).map(Does::Send) }
                if m == Does::Write { let (n, x, y) = (self.grab.n, self.grab.x, self.grab.y); self.open(at.node); self.pad(s, Heard::Tap(n, x, y)); }
                Some(m)
            }
            How::Drags => {
                // the speed over the last tenth of a second
                let recent = |p: &&(u32, i32, i32)| now.wrapping_sub(p.0) <= 100;
                let first = g.trail.iter().take(g.trod).filter(recent).max_by_key(|p| now.wrapping_sub(p.0))?;
                self.fling = Fling::new(g.who?, [first.1 - x, first.2 - y], now.wrapping_sub(first.0), e.dp as i32, now);
                None
            }
            _ => None,
        }
    }

    /// What it sends when the finger is there; `None`: it is not there any more.
    #[cfg(feature = "along")]
    pub(crate) fn along(&mut self, s: &S, at: Spot, x: i32) -> Option<M> {
        let (mut far, mut m) = (None, None);
        self.ask(s, |n, cx| find(n, cx, at, &mut |n, cx| if let Some((me, sm)) = n.first() {
            let (from, to) = (sm.rect.x + cx.v.e.d(me.pad[3]), sm.rect.right() - cx.v.e.d(me.pad[1]));
            far = Some(crate::canvas::ratio(ONE, x.min(to) - from, to - from).max(0))
        }));
        self.asks(s, at, Ask::Along(far?, &mut m));
        m
    }

    /// The same of one that draws.
    #[cfg(feature = "trace")]
    pub(crate) fn trace(&mut self, s: &S, at: Spot, t: Touch, (x, y): (i32, i32)) -> Option<Does<M>> {
        let (mut is, mut m) = (None, None);
        self.ask(s, |n, cx| find(n, cx, at, &mut |n, cx| if let Some((me, sm)) = n.first() {
            let ([top, right, bottom, left], r) = (me.pad.map(|p| cx.v.e.d(p)), sm.rect);
            is = Some([x - r.x - left, y - r.y - top, r.w - left - right, r.h - top - bottom].map(|n| n.clamp(-1 << 14, 1 << 14) as i16))
        }));
        let [x, y, w, h] = is?;
        let stage = match t { Touch::Up => Stage::Ends, Touch::Cancel => Stage::Lost, Touch::Move => Stage::Goes, _ => Stage::Begins };
        self.asks(s, at, Ask::Trace(Trace { stage, at: [x, y], size: [w, h], ms: self.now }, &mut m));
        m.map(Does::Send)
    }

    // ---- writing --------------------------------------------------------------------------------------------------------------
    #[inline(never)]
    fn field_of(&self, id: u32) -> Option<&Field<S, (), M>> { if let What::Text(.., f) = &self.says.get(id as usize)?.what { f.as_deref() } else { None } }
    fn focus_spot(&self) -> Option<Spot> { if !WRITES { return None } Some(Spot { list: 0, row: 0, node: self.keep.focus? }) }
    /// Tells it to the field that is written in, if the app still shows it. What the app has in it counts at once, whether
    /// there was a frame between or not.
    #[inline(never)]
    fn pad(&mut self, s: &S, h: Heard) -> Said {
        if !WRITES { return Said::Nothing }
        // a keyboard speaks at any time, also while the window has got a new size and no frame yet
        let (Some(id), Some(v)) = (self.keep.focus, self.shown) else { return Said::Nothing };
        let (v, mut says) = (self.view(v.e), Asks { s, k: (), says: &mut self.says });
        if is_on(&self.nodes, &says, id) && let Some((Node { shape: Shape::Field(_, p), .. }, _)) = self.nodes.get_mut(id as usize) { return p.hears(&mut Cx::new(&mut says, &v, &mut self.keep, (0, 0), false), id, h) }
        self.keep.focus = None;
        Said::Nothing
    }
    /// The same, and the app gets the text as it is then, if it is not what it was.
    fn writing(&mut self, s: &mut S, h: Heard) -> Said {
        let said = self.pad(s, h);
        if let Said::New = self.pad(s, Heard::New) && let Some((f, p)) = self.keep.focus.and_then(|id| self.field_of(id)).zip(page(&self.nodes, self.keep.focus)) {
            (f.set)(s, own(p.writes().0));
            self.pad(s, Heard::Amend);
        }
        said
    }
    /// The screen was laid out: what lies over it because of the writing.
    pub(crate) fn laid(&mut self, s: &S) {
        let Some(word) = self.keep.focus.filter(|_| WRITES).and_then(|id| Some(self.field_of(id)?.word)) else { return };
        let mut words = Listed::new();
        if let (Said::Picked(at), Some(spot)) = (self.pad(s, Heard::Laid(&mut words, &|a| word(s, a))), self.focus_spot()) { self.asks(s, spot, Ask::Words(at, &mut words)) }
        let mouse = self.mouse.filter(|_| self.grab.gone());
        self.pad(s, Heard::Own(&mut words, mouse));
    }
    fn words(&self) -> Option<&Board> { page(&self.nodes, self.keep.focus)?.over().1 }
    /// `None`: nobody writes, or it is not a key of writing.
    pub(crate) fn key(&mut self, s: &mut S, k: Key, h: Hold) -> Option<Does<M>> {
        // what lies over the screen has all of them
        if self.layer.is_some() { return self.tells(s, Event::Key(k)).or(Some(Does::Menu)) }
        self.pad(s, Heard::Nothing);
        let sends = if k == Key::Enter && !h.shift { self.field_of(self.keep.focus?)?.enter } else { None };
        match self.writing(s, Heard::Key(k, h, sends.is_some())) { _ if let Some(m) = sends => Some(Does::Send(m)), Said::Nothing => None, Said::Act(a) => Some(Does::Act(a)), _ => Some(Does::Write) }
    }
    /// `Back` means what a tap beside the uppermost window over the page does.
    pub(crate) fn back(&mut self, s: &S) -> Option<Does<M>> { let node = beside(&self.nodes, &Asks { s, k: (), says: &mut self.says })?; self.does(s, Spot { list: 0, row: 0, node }, Way::Tap) }
    pub(crate) fn act(&mut self, s: &mut S, a: Act) { self.writing(s, Heard::Act(a)); }
    pub(crate) fn paste(&mut self, s: &mut S, t: &str) { self.writing(s, Heard::Put(t)); }
    pub(crate) fn told(&mut self, s: &mut S, t: &str, at: [usize; 4]) { self.writing(s, Heard::Told(t, at)); }
    pub(crate) fn writes(&mut self, s: &S) -> Option<Writes<'_>> {
        self.pad(s, Heard::Nothing);
        let field = self.keep.focus?;
        let sends = self.field_of(field)?.enter.is_some();
        let (text, at, cursor) = page(&self.nodes, Some(field))?.writes();
        Some(Writes { field, text, at, cursor, sends })
    }
    /// Not before the finger is gone: a browser brings its keyboard only for that.
    pub(crate) fn calls(&mut self) -> bool { self.grab.gone() && core::mem::take(&mut self.calls) && self.keep.focus.is_some() }
    pub(crate) fn answers(&mut self, s: &S, x: i32, y: i32) -> ([u32; 3], [bool; 3]) {
        if let Some(b) = self.words() && b.place().holds(x, y) { let i = b.holds(x, y); return ([!0, !0, i.map_or(0, |i| i as u32)], [i.is_some(), false, false]) }
        self.under(s, x, y).map_or(([0; 3], [false; 3]), |on| ([on.at.list, on.at.row, on.at.node], [Way::Tap, Way::Double, Way::Hold].map(|w| on.says(w).is_some())))
    }
    /// For the laws: what the finger went down on is there, or is still what lies under it.
    pub(crate) fn stays(&mut self, s: &S) -> bool {
        let (Some(at), (x, y)) = (self.grab.on.as_ref().map(|o| o.at), self.grab.at) else { return false };
        self.there(s, at) || self.under(s, x, y).is_some_and(|on| on.at == at)
    }
    /// For the laws: what is seen of the field, the two grips, and what the menu offers.
    pub(crate) fn field(&self) -> Option<Rect> { Some(self.nodes.get(self.keep.focus? as usize)?.1.vis) }
    pub(crate) fn grips(&self) -> [Rect; 2] { page(&self.nodes, self.keep.focus).map_or([Rect::ZERO; 2], |p| p.over().0) }
    pub(crate) fn menu(&self) -> Vec<(usize, Rect)> { self.board().map_or(Vec::new(), |b| gather(b.at())) }
    fn board(&self) -> Option<&Board> { if let Some(l) = self.layer.as_ref() { l.board() } else { self.words() } }
    pub(crate) fn has_over(&self) -> bool { self.layer.is_some() }

    /// Something is seen over the page, though it may be going.
    pub(crate) fn lies_over(&self) -> bool { above(&self.nodes).is_some() }
    /// Where the mouse is without a button; `None`: outside the window.
    pub fn mouse(&mut self, at: Option<(i32, i32)>) { self.mouse = at }
    /// Whatever is under the mouse now; `true`: the light must move there.
    pub(crate) fn follow(&mut self, s: &S) -> bool {
        let at = self.mouse.filter(|_| self.grab.gone());
        let on = match at { Some((x, y)) if !self.layer.is_some() => self.under(s, x, y), _ => None };
        // as long as a button is held the sign of the mouse is what it was
        if (WRITES || cfg!(target_arch = "wasm32")) && self.grab.gone() {
            self.over = match &on {
                Some(o) => o.over(),
                // a word of a menu
                None => 2 * at.is_some_and(|(x, y)| self.board().is_some_and(|b| b.holds(x, y).is_some())) as u8,
            }
        }
        // what lies over the screen is told at the beginning of a frame: what it shows then is what it was asked for
        let to = on.map(|o| o.at);
        core::mem::replace(&mut self.hover, to) != to
    }
    /// Moves what is under the point to the side and down, or makes it larger and smaller; `false`: nothing there does that.
    pub fn wheel(&mut self, x: i32, y: i32, by: (i32, i32), zooms: bool) -> bool {
        // what lies over the screen speaks of what is where it is
        if self.layer.as_ref().is_some_and(|l| l.board().is_some()) { return true }
        // while it turns and the mouse stands still, it goes on with what it began with
        let t = &self.wheel;
        let who = if t.who.is_some() && (t.x, t.y) == (x, y) && self.now.wrapping_sub(t.at) < HOLD { t.who } else { self.mover(x, y) };
        let left = core::mem::replace(&mut self.wheel, Wheel { x, y, at: self.now, who, left: (0, 0) }).left;
        if zooms { return cfg!(feature = "zoom") && self.pull(who, Want::Turn { at: (x, y), by: by.1 }).done() }
        let (a, b) = (left.0.saturating_add(by.0), left.1.saturating_add(by.1));
        self.wheel.left = (a & 255, b & 255);
        let (a, b) = (a >> 8, b >> 8);
        !matches!(self.pull(who, Want::By(a, b)), Want::By(x, y) if (x, y) == (a, b))
    }
    fn mover(&mut self, x: i32, y: i32) -> Option<u32> { if let Mover::Is(id) = mover(&mut self.nodes, x, y) { Some(id) } else { None } }
    /// Returns what there was no room for.
    #[inline(never)]
    pub(crate) fn pull(&mut self, who: Option<u32>, mut w: Want) -> Want { if let Some(id) = who { self.keep.strays |= !matches!(w, Want::All(..)); pull(&mut self.nodes, id, &mut w) } w }
    /// The thrown list goes on.
    pub(crate) fn run(&mut self) {
        let Some(mut f) = self.fling.take() else { return };
        let [x, y] = f.step(self.now);
        if let Want::By(x, y) = self.pull(Some(f.who), Want::By(x, y)) && f.goes_on([x, y]) { self.fling = Some(f) }
    }
    /// Something is lit by a press, now or a moment ago.
    pub fn lights(&self) -> bool { self.press.is_some() || self.board().is_some_and(|b| b.down.is_some()) }
    pub(crate) fn lit(&mut self) -> Option<(Spot, i32)> {
        let (at, l) = self.press.as_mut()?;
        let level = l.at(self.now);
        if level == 0 { self.press = None; return None }
        Some((*at, level.min(ONE)))
    }
}
