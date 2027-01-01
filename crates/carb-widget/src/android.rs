use crate::{Clock, slots::{NONE, NOWHERE, Seen, most, slots}};
use alloc::vec::Vec;
use carb::{App, Aside, Build, Canvas, Drawing, Env, Grow, Last, Place, Rect, Role, gather};
use carb_image::png;
use core::sync::atomic::{AtomicI32, AtomicU32, Ordering::Relaxed};
pub const IS: bool = true;
mod java {
    carb_android::part! { "carb/widget/Home";
        java {
            fn begin();
            fn next();
            fn of(n: i32);
            fn same(a: i32, b: i32);
            fn is(what: i32);
            fn put(png: &[u8], clock: &[u32], moves: &[u32], places: &[u32]);
            fn has(a: i32, b: i32);
            fn keep(a: i32, b: i32, png: &[u8]);
            fn strip(a: i32, b: i32, c: i32, d: i32, places: &[u32]);
            fn offer();
        }
        rust {
            woke(_e) -> i32 { carb_android::news_now() }
            tapped(_e, list: i32, row: i32, node: i32) -> () { for (to, v) in super::TAPPED.iter().zip([list, row, node]) { to.store(v as u32, super::Relaxed) } }
        }
    }
}
/// Where the clock is in the picture that is being painted: x, y, height; its second, its way, its colour.
static CLOCK: [AtomicI32; 6] = [const { AtomicI32::new(0) }; 6];
/// What each place for a finger meant last: by widget and side of the phone, by strip and by its number.
static MEANT: Last<Vec<(i32, i32, usize, [u32; 3])>> = Last::new();
/// The name of what was tapped; the node 0 is the whole screen, and that answers nothing.
static TAPPED: [AtomicU32; 3] = [const { AtomicU32::new(0) }; 3];
pub fn open() { java::open(); java::begin(); }
pub fn offer() -> bool { java::offer() != 0 }
pub fn paint<A: App>(app: &mut A, screen: fn(&mut Build<A, (), A::Msg>), opens: fn(A::Msg) -> bool) {
    let name = TAPPED.each_ref().map(|t| t.swap(0, Relaxed));
    if name != [0; 3] && let Some(m) = Aside::sends(app, screen, name) { app.update(m) }
    while let n @ 1.. = java::next() {
        let mut all: Vec<Laid<A>> = gather((0..n).map(|i| {
            java::of(i);
            let (dark, unit) = (app.dark(java::is(2) != 0), |i| java::is(i).clamp(64, 4096) as u16);
            let e = Env { w: java::is(0), h: java::is(1), dp: unit(3), sp: unit(4), dark, still: true, ..Env::EMPTY };
            let mut a = Aside::new(app, screen, e);
            let moves = a.moves(app, screen, long(&e));
            Laid { i, e, a, moves }
        }));
        // mostly nothing has changed when the window is left: that is known before anything is painted
        let look = all.iter().fold(0, |look, l| (look ^ l.a.looks()).rotate_left(1) ^ l.moves.as_ref().map_or(0, |m| m.1.looks()));
        let [a, b] = halves(look);
        if java::same(a, b) != 0 { continue }
        let asks = java::is(5);
        // by day and by night
        for both in all.chunks_mut(2) {
            if asks & 1 != 0 { strips(app, both, opens) }
            if asks & 2 != 0 { for l in both { picture(app, l, opens) } }
        }
    }
}
/// One of the pictures that are wanted, laid out: which, for what, and what moves in it.
struct Laid<A: App> { i: i32, e: Env, a: Aside<A>, moves: Option<(Rect, Aside<A>, i32, i32)> }
/// What moves, strip by strip. The home screen keeps those that look as they did, and Java their pictures.
fn strips<A: App>(app: &A, both: &mut [Laid<A>], opens: fn(A::Msg) -> bool) {
    let [Laid { i, e, moves: Some((r, day, from, end)), .. }, Laid { moves: Some((_, night, ..)), .. }] = both else { return };
    let (all, end, step) = (Rect { y: *from, h: long(e).min(*end - *from), ..*r }, *end, e.dp as i32 >> 3);
    java::of(*i);
    let nth = AtomicI32::new(0);
    let to = Aside::strips(app, [day, night], all, end, step, |look, d| { let [a, b] = halves(look); if java::has(a, b) == 0 { java::keep(a, b, &png(&d())); } }, |[a, b], part, places| {
        let ([a, b], [c, d]) = (halves(a), halves(b));
        java::strip(a, b, c, d, &tells(places, part, opens, nth.fetch_add(1, Relaxed), most)) == 0
    });
    // where the rest of it is: a tap on what answers nothing opens the app
    if to < end { for dark in [false, true] { java::keep(0, dark as i32, &png(&Drawing::new(A::look(), dark, all.w, step, more))); } java::strip(0, 0, 0, 1, &[most(0) as u32]); }
}
/// Its two halves, for Java.
fn halves(v: u64) -> [i32; 2] { [(v >> 32) as i32, v as i32] }
fn picture<A: App>(app: &mut A, Laid { i, e, a, moves }: &mut Laid<A>, opens: fn(A::Msg) -> bool) {
    let (all, r) = (Rect::new(0, 0, e.w, e.h), moves.as_ref().map_or(Rect::ZERO, |m| m.0));
    java::of(*i);
    for c in &CLOCK { c.store(0, Relaxed) }
    // round at the corners, as the home screen makes it since Android 12
    let d = a.drawing(app, all, e.dp as i32 >> 4);
    let mut places = a.places(app, all);
    places.retain(|p| p.r.meet(r).is_empty());
    java::put(&png(&d), &CLOCK.each_ref().map(|c| c.load(Relaxed) as u32), &[r.x, r.y, all.right() - r.right(), all.bottom() - r.bottom(), r.is_empty() as i32].map(|v| v as u32), &tells(&places, all, opens, -1, |_| 64));
}
/// So long is what moves at most, on every phone the same: forty rows and more.
fn long(e: &Env) -> i32 { (e.dp as i32) << 3 }
/// Three points: it goes on.
fn more(r: Rect, c: &mut Canvas<'_>) { let d = r.h / 8; for i in -1..2 { c.round(Rect::new(r.w / 2 + i * d * 3 - d / 2, r.h / 2 - d / 2, d, d), d, 0, Role::Dim) } }
/// Those in this part of the picture, for Java: how many places there are, and of each that means something its number, how far it is
/// from the four sides, whether it wants the window, its name.
fn tells<M: Copy>(all: &[Place<M>], of: Rect, opens: fn(M) -> bool, strip: i32, most: fn(usize) -> usize) -> Vec<u32> {
    let (mut to, mut seen) = (Vec::new(), Vec::new());
    for p in all {
        let r = p.r.meet(of);
        if !r.is_empty() { seen.add(Seen { r, name: p.name, opens: opens(p.sends), over: 0, at: NOWHERE }) }
    }
    let (most, widget) = (most(seen.len()), java::is(6));
    to.add(most as u32);
    MEANT.with(|m| {
        let (m, mut was) = (m.get_or_insert_with(Vec::new), [NONE; 64]);
        for (w, s, at, name) in m.iter() { if *w == widget && *s == strip && let Some(was) = was.get_mut(*at) { *was = *name } }
        slots(&mut seen, was.get(..most).unwrap_or(&was));
        m.retain(|m| m.0 != widget || m.1 != strip);
        for p in &seen {
            if p.at == NOWHERE { continue }
            m.add((widget, strip, p.at, p.name));
            let ([list, row, node], r) = (p.name, p.r);
            for v in [p.at as i32, r.x - of.x, r.y - of.y, of.right() - r.right(), of.bottom() - r.bottom(), p.opens as i32, list as i32, row as i32, node as i32] { to.add(v as u32); }
        }
    });
    to
}
pub fn clock(at: Clock, r: Rect, c: &mut Canvas<'_>, ink: Role) {
    let (at, down) = match at { Clock::To(at) => (at, true), Clock::From(at) => (at, false) };
    let [red, green, blue, all] = c.color(ink);
    for (to, v) in CLOCK.iter().zip([r.x, r.y, r.h, at as i32, down as i32, i32::from_be_bytes([all, red, green, blue])]) { to.store(v, Relaxed) }
}
