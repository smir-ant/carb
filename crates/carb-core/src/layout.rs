//! Asking, placing, painting. Three walks over the same tree.
use crate::{Align, Canvas, Clip, Env, Grow, Len, Look, Rect, Role, mix, mix_str, Value, canvas::ratio, motion::{Aim, Level, Motion, ONE}, pen::see, rare::PAGES, seen::Seen, text::Out, tree::{BACK, Node, Says, Shape, Tap, Told}};
#[cfg(not(feature = "write"))] use crate::pen::Write as _;
use alloc::{string::String, vec::Vec};

/// One node on the screen now.
#[derive(Clone, Copy, Default)]
pub(crate) struct Slot {
    pub w: i32, pub h: i32, pub gone: bool, pub scroll: i32, pub look: u64, pub told: Told, /** it was there before */ pub seen: bool, pub rect: Rect, pub vis: Rect,
    /// How far something that comes or goes is there, and whether it is on its way out (then no finger gets it).
    level: Level, there: i32, pub leaves: bool,
    /// How much more there is than is seen, of what scrolls.
    pub more: i32,
    /// How strongly the press or the mouse shows on it.
    wash: i32,
}
/// What is pressed: a node of the screen (`list` 0) or of a row of a list.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) struct Spot { pub list: u32, pub row: u32, pub node: u32 }
/// Everything a walk may read besides the state.
#[derive(Clone, Copy)]
pub(crate) struct View { pub e: Env, pub look: &'static Look, pub now: u32, /** nothing is on the screen yet, or motion is unwanted */ pub cut: bool, pub press: Option<(Spot, i32)>, pub hover: Option<Spot> }
/// What a walk leaves.
#[derive(Default)]
pub(crate) struct Keep { pub buf: String, pub seen: Seen, /** something still moves */ pub again: bool, /** something turns, and will as long as it is seen */ pub turns: bool, /** the list a finger moved has no more */ pub edge: bool, /** the field that is written in */ pub focus: Option<u32>, /** this must be seen: what scrolls brings it there */ pub sight: Option<Rect>, /** the person has scrolled since */ pub strays: bool, /** the window is another one, as when a keyboard comes, and nobody has: what is written stays in sight */ pub room: bool, /** it did, and all is to be placed once more */ pub anew: bool, /** what is written, for the clipboard or from it */ pub clip: Option<Clip>, /** nothing changes just now: a row that is laid out already is not laid out again */ pub holds: bool }
pub(crate) struct Cx<'a> { pub says: &'a mut dyn Says, pub v: &'a View, pub keep: &'a mut Keep, /** the list and the row being walked */ pub at: (u32, u32), /** how far a layer that comes is still from its place */ pub off: (i32, i32), /** in something that leaves */ pub leaves: bool, /** what is looked for takes others */ pub aims: bool, /** in something that scrolls */ pub rolls: bool, /** only what lies from this node of the screen on is painted, and below that one */ pub from: u32, pub until: u32, /** all that ends before this node lies under a page that hides it */ #[cfg(feature = "page")] pub under: u32 }
impl<'a> Cx<'a> {
    pub fn new(says: &'a mut dyn Says, v: &'a View, keep: &'a mut Keep, at: (u32, u32), aims: bool) -> Cx<'a> { Cx { says, v, keep, at, off: (0, 0), leaves: false, aims, rolls: false, from: 0, until: u32::MAX, #[cfg(feature = "page")] under: 0 } }
    pub fn spot(&self, node: u32) -> Spot { Spot { list: self.at.0, row: self.at.1, node } }
    fn wash(&self, node: u32) -> i32 {
        let me = self.spot(node);
        match self.v.press { Some((p, l)) if p == me => l, _ => if self.v.hover == Some(me) { ONE / 2 } else { 0 } }
    }
}
pub(crate) type Nodes<'n> = &'n mut [(Node, Slot)];
/// Calls `f` for every child with all that is in it.
pub(crate) fn kids(mut ns: Nodes, mut f: impl FnMut(Nodes)) { while let Some(n) = child(&mut ns) { f(n) } }
#[inline(never)]
fn child<'n>(ns: &mut Nodes<'n>) -> Option<Nodes<'n>> {
    let n = ns.first()?.0.n;
    let (one, rest) = core::mem::take(ns).split_at_mut_checked(n)?;
    *ns = rest;
    Some(one)
}
/// Does it take what the others leave? Whoever is to be as long as there is room does, and in a column what scrolls, if nothing says how high it is.
fn grows(n: &Node, col: bool) -> bool { if col { n.h == Len::Fill || n.h == Len::Fit && matches!(n.shape, Shape::Scroll(..)) } else { n.w == Len::Fill } }
/// One line of a row, or the whole of a column: how many nodes it takes, what they leave of `long`, how many share that,
/// and how large it is across. What has no room beside the others begins the next line, so no text is ever cut for it.
fn line(ns: &[(Node, Slot)], long: i32, gap: i32, col: bool) -> (usize, i32, i32, i32) {
    let (mut n, mut left, mut grow, mut across, mut some) = (0, long, 0, 0, false);
    while let Some((m, s)) = ns.get(n) {
        if !s.gone {
            let g = grows(m, col);
            // in a row it is as wide as `measure` has made it: until then it has nothing
            let need = if !col { s.w } else if g { 0 } else { s.h } + if some { gap } else { 0 };
            if some && !col && !g && need > left { break }
            (left, grow, across, some) = (left - need, grow + g as i32, across.max(if col { s.w } else { s.h }), true);
        }
        n += m.n;
    }
    (n, left, grow, across)
}
/// Asks every value and the size it needs when `avail` px are there. Each node is asked once.
pub(crate) fn measure(ns: Nodes, cx: &mut Cx, avail: i32) {
    let Some(((me, sm), ns)) = ns.split_first_mut() else { return };
    #[cfg(feature = "page")] if me.id + me.n as u32 <= cx.under { (sm.gone, sm.w, sm.h) = (true, 0, 0); return }
    let e = &cx.v.e;
    let [t, r, b, l] = me.pad.map(|p| e.d(p));
    let avail = match me.w { Len::Dp(w) => e.d(w).min(avail), _ => avail }.min(e.d(me.max_w)).max(0);
    let inner = (avail - l - r).max(0);
    let (mut w, mut h, mut look, mut gone) = (0, 0, 1, false);
    let (gap, col) = (e.d(me.gap), matches!(me.shape, Shape::Col));
    sm.told = cx.says.tell(me.id, inner);
    match &mut me.shape {
        Shape::Space | Shape::Part(_) => {}
        Shape::Draw => {
            match sm.told.aim {
                Aim::To(v) => { if cx.v.cut || !sm.seen { sm.level.snap(v) } else { sm.level.go(v, cx.v.now) } sm.there = sm.level.at(cx.v.now) }
                Aim::Turns(every) if !e.still => sm.there = sm.level.turns(every, cx.v.now),
                _ => { sm.level.snap(0); sm.there = 0 }
            }
            (w, h, look) = (inner, sm.told.high, mix(sm.told.bits, sm.there as u64))
        }
        Shape::Text(x) => {
            cx.keep.buf.clear();
            cx.says.text(me.id, false, &mut Out(&mut cx.keep.buf));
            look = mix_str(look, &cx.keep.buf);
            let (face, px, high) = (x.face(cx.v.look), e.s(x.size), e.s(x.line));
            let (wide, n) = face.lines(&cx.keep.buf, px, inner * 64, x.most as i32, |_, _, _| {});
            (w, h) = ((wide + 63) >> 6, n * high)
        }
        Shape::Field(x, p) => (w, h, look) = p.measure(cx, me.id, x, inner, !sm.seen),
        Shape::When(how) => {
            let on = sm.told.on;
            if *how == Motion::Cut || cx.v.cut { sm.level.snap(if on { ONE } else { 0 }) } else { sm.level.go(if on { ONE } else { 0 }, cx.v.now) }
            sm.there = sm.level.at(cx.v.now);
            cx.keep.again |= sm.level.moves();
            (gone, sm.leaves) = (!on && sm.there == 0, !on);
            look = mix(look, (sm.there as u64) << 1 | gone as u64);
            let leaves = cx.leaves;
            cx.leaves |= !on;
            if !gone { measure(ns, cx, inner); if let Some((_, c)) = ns.first() { (w, h) = (c.w, if *how == Motion::Unfold { ratio(c.h, sm.there, ONE) } else { c.h }) } }
            cx.leaves = leaves;
        }
        Shape::Scroll(..) => { measure(ns, cx, inner); if let Some((_, c)) = ns.first() { h = c.h } }
        Shape::Stack | Shape::Col => {
            // a picture as wide as there is room is the ground under the others, and asks for no more than they do
            let (mut before, mut ground) = (0, 0);
            kids(ns, |n| { measure(n, cx, inner); if let Some((m, c)) = n.first_mut() && !c.gone {
                if !col && matches!(m.shape, Shape::Draw) && m.w == Len::Fill { ground = c.w } else { w = w.max(c.w) }
                if !col { h = h.max(c.h); return }
                // it comes with the gap beside it
                if matches!(m.shape, Shape::When(Motion::Unfold)) { c.h -= ratio(gap, ONE - c.there, ONE) }
                (h, before) = (h + before + c.h, gap)
            } });
            if w == 0 { w = ground }
        }
        Shape::Row => {
            // the growing ones last, in the width the others leave of their line; what is away takes none
            kids(ns, |n| match n.first_mut() {
                Some((m, s)) if grows(m, false) => (s.w, s.h, s.gone) = (0, -1, matches!(m.shape, Shape::When(how) if !cx.says.tell(m.id, 0).on && (how == Motion::Cut || cx.v.cut || s.level.at(cx.v.now) == 0))),
                _ => measure(n, cx, inner)
            });
            let mut ns = &mut *ns;
            while let (n @ 1.., mut left, mut grow, _) = line(ns, inner, gap, false) && let Some((a, b)) = ns.split_at_mut_checked(n) {
                // whoever may not be as wide as its share leaves the rest of it to the others
                let (mut last, mut high) = (false, 0);
                while grow > 0 {
                    let many = grow;
                    kids(a, |n| if let Some((m, s)) = n.first() && !s.gone && s.h < 0 && let Some(share) = left.max(0).checked_div(grow) && (last || e.d(m.max_w) < share) {
                        measure(n, cx, share);
                        (left, grow) = (left - n.first().map_or(0, |n| n.1.w), grow - 1)
                    });
                    if last { break }
                    last = grow == many
                }
                w = w.max(inner - left);
                kids(a, |n| if let Some((_, c)) = n.first() { high = high.max(c.h) });
                h += high + gap;
                ns = b;
            }
            h = (h - gap).max(0)
        }
    }
    sm.wash = if me.tap == Tap::Lights { cx.wash(me.id) } else { 0 };
    let role = |r: Option<Role>| r.map_or(0, |r| r.bits() + 1);
    sm.look = mix(mix(look, (sm.wash as u64) << 32 | sm.told.on as u64), mix(role(sm.told.bg), role(sm.told.ink)));
    sm.gone = gone;
    sm.w = if gone { 0 } else { match me.w { Len::Fit => (w + l + r).min(avail), _ => avail } };
    sm.h = if gone { 0 } else { match me.h { Len::Dp(h) => e.d(h), _ => (h + t + b).max(e.d(me.min_h)) } };
}
/// Every text that has something to say and cannot: it has got no place, or is cut though it is one line or tapped, or
/// what it is on goes on below the end of what holds it (to the side nothing is ever wider): the text, and why. For the laws; rows of lists are not asked.
pub(crate) fn squeezed(ns: Nodes, v: &View, says: &dyn Says, (tap, letters): (bool, bool), end: i32, past: i32, to: &mut Vec<(String, String)>) {
    let Some(((me, sm), ns)) = ns.split_first_mut() else { return };
    if sm.gone { return }
    let tap = tap || me.tap != Tap::No;
    let past = if past > 0 { past } else { sm.rect.bottom().saturating_sub(end) };
    if let Shape::Text(x) | Shape::Field(x, _) = &me.shape {
        let mut t = String::new();
        says.text(me.id, me.writes() && letters, &mut Out(&mut t));
        let lacks = t.chars().find(|c| letters && !x.face(v.look).has(*c));
        let cut = (tap || x.most == 1) && !me.writes() && x.face(v.look).lines(&t, v.e.s(x.size), sm.rect.w * 64, i32::MAX, |_, _, _| {}).1 > x.most as i32;
        let mut why = String::new();
        let mut says = Out(&mut why);
        if let Some(c) = lacks { says.str("the font has no letter `").str(c.encode_utf8(&mut [0; 4])).str("`: one that stands nowhere in the app is named in `fonts/set.txt`"); }
        else if past > 0 { says.str("it, or something it is in, goes past the lower end of what holds that, by ").num(past as u32).str(" px"); }
        else if sm.rect.w == 0 || sm.rect.h == 0 { says.str("the others leave no room for it"); }
        else if cut { says.str("it is cut after its last line: `.lines(…)` says how many it may have"); }
        if !t.is_empty() && !why.is_empty() { to.add((t, why)) }
    }
    let end = if matches!(me.shape, Shape::Row | Shape::Col | Shape::Stack) { sm.rect.bottom() - v.e.d(me.pad[2]) } else { i32::MAX };
    kids(ns, |n| squeezed(n, v, says, (tap, letters), end, past, to));
}
/// The app shows the node `id` now, whatever the last frame showed.
pub(crate) fn is_on(ns: &[(Node, Slot)], says: &dyn Says, id: u32) -> bool { !ns.iter().take(id as usize).any(|(n, _)| matches!(n.shape, Shape::When(_)) && id < n.id + n.n as u32 && !says.tell(n.id, 0).on) }
/// The dark page behind the uppermost `sheet` that the app shows now, or a `page`, which is there when what is in it is.
pub(crate) fn beside(ns: &[(Node, Slot)], says: &dyn Says) -> Option<u32> { ns.iter().rev().find(|(n, _)| (n.tap == Tap::Beside || n.tap == BACK) && is_on(ns, says, n.id + (PAGES && n.tap == BACK) as u32)).map(|n| n.0.id) }
/// The undermost dark page that is still seen: what stands from there on lies over the page.
pub(crate) fn above(ns: &[(Node, Slot)]) -> Option<u32> { ns.iter().find(|(n, s)| n.tap == Tap::Beside && !s.vis.is_empty()).map(|n| n.0.id) }
/// All that something passes until it is in its place, and the place: the same at every step. `None`: it is there.
fn way(r: Rect, (x, y): (i32, i32), win: Rect) -> Option<Rect> {
    let to = Rect { x: r.x - x, y: r.y - y, ..r };
    let (l, t) = (if x < 0 { win.x } else { to.x }, if y < 0 { win.y } else { to.y });
    ((x, y) != (0, 0)).then_some(Rect { x: l, y: t, w: if x > 0 { win.right() } else { to.right() } - l, h: if y > 0 { win.bottom() } else { to.bottom() } - t })
}
/// Places what scrolls. Only an app that has such a thing carries this.
pub(crate) fn roll(ns: Nodes, cx: &mut Cx, sm: &mut Slot, holds: &mut Stays, q: Rect, clip: Rect) {
    let Some((_, Slot { h, rect: Rect { y: top, .. }, .. })) = ns.first() else { return };
    sm.more = (h - q.h).max(0);
    let (from, at) = (sm.scroll, sm.scroll.min(sm.more).max(0));
    // Whatever comes or goes above it, one thing stays where the person sees it, until that is gone or the person scrolls. So a
    // page that was turned to its side and back stands where it stood
    if holds.at != from || ns.iter().enumerate().any(|(i, (n, s))| s.gone && (i..i + n.n).contains(&holds.i)) {
        // the smallest thing at the upper edge; what scrolls by itself is not looked into
        let (mut i, mut end) = (0, ns.len());
        while i < end && let Some((n, s)) = ns.get(i) {
            let y = s.rect.y - top;
            if s.gone || !s.seen || y + s.rect.h <= from { i += n.n; continue }
            (holds.i, holds.y) = (i, y);
            if y >= from || matches!(n.shape, Shape::Scroll(..)) { break }
            (i, end) = (i + 1, i + n.n)
        }
    }
    let rolls = core::mem::replace(&mut cx.rolls, true);
    let before = cx.keep.sight.take();
    place(ns, cx, Rect::new(q.x, q.y - at, q.w, sm.more + q.h), clip);
    let y = ns.get(holds.i).map_or(0, |(_, s)| s.rect.y - q.y + at);
    let to = (from + y - holds.y).min(sm.more).max(0);
    // at its beginning a page shows what comes there
    *holds = if to == 0 { Stays::default() } else { Stays { i: holds.i, y, at: to } };
    sm.scroll = cx.keep.sight.map_or(to, |c| see(to, c.y - q.y + at, c.h, q.h).min(sm.more).max(0));
    cx.keep.anew |= sm.scroll != at;
    cx.keep.sight = cx.keep.sight.or(before);
    cx.rolls = rolls;
}
/// What stays where it is while a page changes: this one of all in it, so far below its beginning, when it was scrolled so far.
#[derive(Clone, Copy, Default)]
pub(crate) struct Stays { i: usize, y: i32, at: i32 }
/// Gives every node its rectangle and says what will be seen in it.
pub(crate) fn place(ns: Nodes, cx: &mut Cx, mut r: Rect, clip: Rect) {
    let Some(((me, sm), ns)) = ns.split_first_mut() else { return };
    let e = &cx.v.e;
    let mut pad = me.pad.map(|p| e.d(p));
    // what reaches the edge of the safe area goes on to the edge of the window; its content stays where it was
    let scrolls = matches!(me.shape, Shape::Scroll(..) | Shape::Part(_));
    if me.radius == 0 && cx.at.0 == 0 && (scrolls || matches!(me.shape, Shape::Row | Shape::Col | Shape::Stack | Shape::Space | Shape::When(_))) {
        let ([top, right, bottom, left], mut s) = (e.safe, e.safe_area());
        (s.x, s.y) = (s.x + cx.off.0, s.y + cx.off.1);
        // what scrolls goes on below only, where the system has a thin line: above it has signs of its own, and below it may
        // have buttons. What is in it comes by the edge and does not grow there
        if !cx.rolls && r.bottom() == s.bottom() && !(scrolls && e.solid) { r.h += bottom; pad[2] += bottom }
        if !scrolls {
            if r.x == s.x { r.x -= left; r.w += left; pad[3] += left }
            if !cx.rolls && r.y == s.y { r.y -= top; r.h += top; pad[0] += top }
            if r.right() == s.right() { r.w += right; pad[1] += right }
        }
    }
    let vis = r.meet(clip);
    let below = me.below.as_mut().map(|b| b.lies(e, if sm.gone { Rect::ZERO } else { way(r, cx.off, e.window()).unwrap_or(vis) }, &cx.keep.seen.rows));
    (sm.rect, sm.vis, sm.seen) = (r, vis, true);
    if sm.gone {
        for s in core::iter::once(sm).chain(ns.iter_mut().map(|n| &mut n.1)) { *s = Slot { gone: s.gone, scroll: s.scroll, level: s.level, ..Slot::default() } }
        return
    }
    let [t, right, b, l] = pad;
    let q = Rect::new(r.x + l, r.y + t, (r.w - l - right).max(0), (r.h - t - b).max(0));
    let col = matches!(me.shape, Shape::Col);
    // what is seen through a glass does not go along with it
    let mut look = mix(mix(sm.look, below.map_or(0, |b| mix(b, r.y as u64))), me.id as u64);
    if let Shape::Field(_, p) = &mut me.shape { look = mix(look, p.place(cx, me.id, q, vis.meet(q))) }
    if below.is_some() || matches!(me.shape, Shape::Text(_) | Shape::Draw | Shape::Field(..)) { cx.keep.seen.add(r, vis, look, false) }
    else if me.bg || sm.wash > 0 {
        // all but its corners is the same in every row
        let side = e.d(me.radius).max(e.d(me.ring)).min(r.h / 2);
        for (y, h, even) in [(r.y, side, false), (r.y + side, r.h - 2 * side, true), (r.bottom() - side, side, false)] { cx.keep.seen.add(r, vis.meet(Rect { y, h, ..r }), look, even) }
    }
    else if matches!(me.shape, Shape::When(Motion::Fade)) && sm.there < ONE { cx.keep.seen.add(r, vis, look, true) }
    match &mut me.shape {
        Shape::Space | Shape::Text(_) | Shape::Field(..) => {}
        // what nobody sees needs no picture
        Shape::Draw => if sm.level.moves() && !vis.is_empty() { if sm.level.is_endless() { cx.keep.turns = true } else { cx.keep.again = true } },
        Shape::Part(p) => p.place(cx, me.id, &sm.told, q, vis),
        Shape::When(how) => {
            let ((x, y), off) = (how.off((r.w, r.h), sm.there), cx.off);
            cx.off = (off.0 + x, off.1 + y);
            let h = if let (Motion::Unfold, Some((_, c))) = (how, ns.first()) { c.h } else { q.h };
            place(ns, cx, Rect { x: q.x + x, y: q.y + y, h, ..q }, vis);
            cx.off = off;
        }
        // the end stands above the bar of the system, and until then it is seen under the bar
        Shape::Scroll(roll, holds) => roll(ns, cx, sm, holds, q, vis.meet(Rect { h: r.bottom() - q.y, ..q })),
        Shape::Stack => kids(ns, |n| {
            let Some((n0, c0)) = n.first() else { return };
            let w = c0.w.min(q.w);
            // what scrolls is as high as what is in it, while there is room
            let h = if matches!(n0.shape, Shape::Scroll(..)) && n0.h != Len::Fill { c0.h.min(q.h) } else if n0.h == Len::Fill || matches!(n0.shape, Shape::When(_)) { q.h } else { c0.h };
            let to = Rect::new(q.x + side(me.align, q.w - w), q.y + side(me.align, q.h - h), w, h);
            place(n, cx, to, vis)
        }),
        Shape::Row | Shape::Col => {
            let (gap, mut q, mut ns) = (e.d(me.gap), q, &mut *ns);
            while let (n @ 1.., free, mut grow, across) = line(ns, if col { q.h } else { q.w }, gap, col) && let Some((a, b)) = ns.split_at_mut_checked(n) {
                let (mut at, mut left) = (if col { q.y } else { q.x }, free.max(0));
                // the last line of a row has all the height that is left
                let room = if col { q.w } else if b.is_empty() { q.h } else { across };
                #[cfg(feature = "spread")]
                let (spare, mut many, mut i) = (if col && grow > 0 { 0 } else { left }, 0, 0);
                #[cfg(feature = "spread")] kids(a, |n| many += n.first().is_some_and(|n| !n.1.gone) as i32);
                kids(a, |n| {
                    let Some((n0, c0)) = n.first() else { return };
                    if c0.gone { return place(n, cx, Rect::ZERO, vis) }
                    let long = if !col { c0.w } else if grows(n0, col) { let v = left.checked_div(grow).unwrap_or(0); (left, grow) = (left - v, grow - 1); v } else { c0.h };
                    // how wide it is it knows already
                    let wide = if !col && n0.h == Len::Fill { room } else { (if col { c0.w } else { c0.h }).min(room) };
                    let o = side(me.align, room - wide);
                    let to = at;
                    #[cfg(feature = "spread")] let (to, _) = (to + me.spread.before(spare, i, many), i += 1);
                    place(n, cx, if col { Rect::new(q.x + o, to, wide, long) } else { Rect::new(to, q.y + o, long, wide) }, vis);
                    at += long + gap;
                });
                (q.y, q.h, ns) = (q.y + across + gap, (q.h - across - gap).max(0), b);
            }
        }
    }
}
#[inline(never)]
const fn side(a: Align, free: i32) -> i32 { match a { Align::Start => 0, Align::Center => free / 2, Align::End => free } }
/// The innermost page that hides the whole window: what ends before it is not there. Whoever holds it is as large as the
/// window whatever else is in it, so nothing moves when that goes.
#[cfg(feature = "page")]
pub(crate) fn covers(ns: Nodes, cx: &Cx) -> u32 {
    let (mut top, Some(((me, _), ns))) = (0, ns.split_first_mut()) else { return 0 };
    if matches!(me.shape, Shape::When(_)) || matches!(me.shape, Shape::Stack) && me.h == Len::Fill {
        kids(ns, |n| if hides(n, cx, cx.v.e.window(), false) { top = n.first().map_or(0, |n| n.0.id).max(covers(n, cx)) });
    }
    top
}
/// Is every pixel of `r` painted by this node or by something in it, whatever was there before? `glass`: a picture of what
/// is below does it too.
fn hides(ns: Nodes, cx: &Cx, r: Rect, glass: bool) -> bool {
    let Some(((me, sm), ns)) = ns.split_first_mut() else { return false };
    if sm.gone || me.id >= cx.until || matches!(me.shape, Shape::When(Motion::Fade)) && sm.there < ONE { return false }
    let (theme, round) = (if cx.v.e.dark { cx.v.look.dark } else { cx.v.look.light }, cx.v.e.d(me.radius));
    // frosted glass is itself a picture of what is below
    let mut yes = (if me.below.is_some() { glass } else { me.ring == 0 && sm.told.bg.is_some_and(|r| theme(r)[3] == 255) }) && Rect { y: sm.rect.y + round, h: sm.rect.h - 2 * round, ..sm.rect }.meet(sm.vis).meet(r) == r;
    kids(ns, |n| yes = yes || hides(n, cx, r, glass));
    yes
}
/// The topmost layer of one colour over the whole window: which child it is and its colour now.
fn veil(ns: Nodes, cx: &Cx, c: &Canvas) -> Option<(i32, u32)> {
    let (win, mut i, mut top) = (Rect::new(0, 0, cx.v.e.w, cx.v.e.h), 0, None);
    kids(ns, |n| {
        i += 1;
        if let [(w, there), _, (one, at)] = n && matches!((&w.shape, &one.shape), (Shape::When(Motion::Fade), Shape::Space)) && !there.gone && one.id < cx.until && !one.below.is_some() && (one.radius, one.ring, at.wash) == (0, 0, 0)
            && there.vis.join(win) == there.vis && at.vis.join(win) == at.vis && let Some(bg) = at.told.bg { top = Some((i, c.colour(bg, there.there))) }
    });
    top
}
/// Paints a node and all in it.
pub(crate) fn show(ns: Nodes, cx: &mut Cx, c: &mut Canvas) {
    let Some(((me, sm), ns)) = ns.split_first_mut() else { return };
    // on the screen itself layers lie over each other; rows of a list have nothing to hide
    let (e, r, top) = (&cx.v.e, sm.rect, cx.at.0 == 0);
    // another app is seen where this would be: only what is in it may be painted
    let bare = cfg!(feature = "bare") && top && me.id < cx.from;
    if bare && me.id == 0 { c.clear() }
    if sm.gone || top && me.id >= cx.until || bare && me.id + me.n as u32 <= cx.from || sm.vis.meet(c.clip()).is_empty() { return }
    #[cfg(feature = "paper")] if let Some(p) = &mut c.paper && me.id > 0 && (sm.told.bg.is_some() || matches!(me.shape, Shape::Row | Shape::Stack | Shape::Text(_) | Shape::Draw)) { p.whole(r) }
    c.within(sm.vis, |c| {
        // the last child that hides everything here: what is below it is not painted
        let (mut from, mut i) = (0, 0);
        if top { kids(ns, |n| { i += 1; if hides(n, cx, c.clip(), true) { from = i } }) }
        // of the window itself: what lies below a layer of one colour is seen through it
        let veil = if top && me.id == 0 && !bare && let Some((i, v)) = veil(ns, cx, c) && i > from { c.veil = v; i } else { 0 };
        let (bg, ring) = (sm.told.bg, e.d(me.ring));
        let (night, held, theme) = (c.night, core::mem::replace(&mut c.held, r), c.theme);
        if let Some(b) = bg && ring == 0 { c.ground(b) }
        if from == 0 && !bare {
            let below = me.below.as_ref();
            // what is behind frosted glass is a picture of points, and on paper there is none
            #[cfg(feature = "paper")] let below = below.filter(|_| c.paper.is_none());
            if let Some(b) = below { b.show(r, e.d(me.radius), bg.filter(|_| ring == 0), c) }
            if let Some(bg) = bg && (below.is_none() || ring > 0) { c.round(r, e.d(me.radius), ring, bg) }
        }
        if matches!(me.shape, Shape::Draw) { cx.says.paint(me.id, r, (e.d(me.radius), sm.there), c) }
        match &mut me.shape {
            Shape::Space | Shape::Draw => {}
            Shape::Text(x) => {
                cx.keep.buf.clear();
                cx.says.text(me.id, false, &mut Out(&mut cx.keep.buf));
                let face = x.face(c.look);
                let ink = sm.told.ink.unwrap_or(Role::Text);
                let (px, high, struck) = (e.s(x.size), e.s(x.line), sm.told.on);
                let [t, right, _, l] = me.pad.map(|p| e.d(p));
                face.lines(&cx.keep.buf, px, (r.w - l - right) * 64, x.most as i32, |i, line, cut| {
                    let y = r.y + t + i * high;
                    let mut end = c.line(face, px, (r.x + l) * 64, y, high, line, ink);
                    if cut { end = c.line(face, px, end, y, high, "…", ink) }
                    if struck { c.fill(Rect::new(r.x + l, y + high * 9 / 16, (end >> 6) - r.x - l, (px / 14).max(1)), ink) }
                });
            }
            Shape::Field(_, p) => p.show(r, sm.told.ink.unwrap_or(Role::Text), c),
            Shape::Part(p) => p.show(cx, me.id, r, c),
            Shape::When(Motion::Fade) => if let [_, (one, s1)] = &*ns && matches!(one.shape, Shape::Space) && s1.wash == 0 && !one.below.is_some() {
                // one box has no parts that could show through each other
                if let Some(bg) = s1.told.bg { c.within(s1.vis, |c| c.shape(s1.rect, e.d(one.radius), e.d(one.ring), bg, sm.there)) }
            } else { c.faded(sm.there, |c| kids(ns, |n| show(n, cx, c))) },
            Shape::Row | Shape::Col | Shape::Stack | Shape::Scroll(..) | Shape::When(_) => {
                i = 0;
                kids(ns, |n| { i += 1; if i == veil { c.veil = 0 } else if i >= from { show(n, cx, c) } })
            }
        }
        // over all that is in it: whatever that is, a press shows
        if !bare && sm.wash > 0 { c.wash(r, e.d(me.radius), sm.wash) }
        (c.held, c.theme) = (held, theme);
        if r.join(held) != r { c.night = night }
    })
}
