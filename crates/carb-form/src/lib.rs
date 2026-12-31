//! What people choose and set with. All of it is made of what any app has: who wants another look, or another thing, writes a
//! function like these. They keep nothing: `on` asks the app what is chosen, and a tap sends it a message.
//!
//! ```ignore
//! form::check(u, say!(sound), |p| p.sound, Msg::Sound);                               // one thing, on or off
//! form::radios(u, |p, n| p.first == n, Msg::First, &[(0, say!(monday)), (1, say!(sunday))]);
//! ```
//!
//! What is off is an empty shape, and what is on is filled with colour: that is all of the look.
#![no_std]
#![forbid(unsafe_code)]
use carb::{Art, Align, Build, Canvas, Len, Made, Many, Out, Rect, Role::{self, *}};
use Len::{Fill, Fit};

/// What stands beside it, or on it. `say!(word)` is one. `K`: what a row of a list stands for.
pub type Says<S, K = ()> = fn(&S, K, &mut Out);
/// So many things to choose from, each with its words.
pub type All<'a, S, T> = &'a [(T, Says<S>)];
/// The screen of an app, as it hands it to `screen`: `u`.
pub type Ui<S, M> = Build<S, (), M>;
const ONE: i32 = 1024;
fn part(n: i32, of: i32, all: i32) -> i32 { (n as i64 * of as i64).checked_div(all as i64).unwrap_or(0) as i32 }

// ---- the shapes: `v` of 1024 is how much of the way from off to on is done. For a row of a list: `u.draw(22, 22, on, square)` ------
/// A square that fills from its middle.
pub fn square(v: i32, r: Rect, c: &mut Canvas) {
    let round = |w: i32| part(w, 7, 22);
    edge(v, r, round(r.w), c);
    let full = r.inset(part(r.w, ONE - v, 2 * ONE));
    if v > 0 { c.round(full, round(full.w), 0, Accent) }
}
/// A circle whose edge grows inwards.
pub fn circle(v: i32, r: Rect, c: &mut Canvas) {
    edge(v, r, r.w, c);
    if v > 0 { c.round(r, r.w, thin(r.w) + part(part(r.w, 5, 22), v, ONE), Accent) }
}
/// A track with a knob.
pub fn knob(v: i32, r: Rect, c: &mut Canvas) {
    c.shape(r, r.h, 0, Dim, part(ONE, 5, 8));
    c.shape(r, r.h, 0, Accent, v);
    let k = r.inset(part(r.h, 3, 26));
    c.round(Rect { x: k.x + part(k.w - k.h, v, ONE), w: k.h, ..k }, k.h, 0, Card)
}
fn thin(w: i32) -> i32 { part(w, 2, 22).max(1) }
fn edge(v: i32, r: Rect, round: i32, c: &mut Canvas) { if v < ONE { c.shape(r, round, thin(r.w), Dim, part(ONE, 5, 8)) } }

// ---- one thing, on or off -------------------------------------------------------------------------------------------------
fn level(on: bool) -> i32 { if on { ONE } else { 0 } }
fn words<S, M: Copy + PartialEq>(u: &mut Ui<S, M>, says: Says<S>) { u.text(says).font(16, 22).lines(9).wide(Fill); }
/// A line that answers as a whole.
fn answers<S, M: Copy + PartialEq>(u: &mut Ui<S, M>, m: M, kids: impl FnOnce(&mut Ui<S, M>)) { u.row(kids).min_h(44).pad(6, 0, 6, 0).gap(12).tap_plain(m); }
/// A shape and its words.
fn line<S, M: Copy + PartialEq>(u: &mut Ui<S, M>, says: Says<S>, on: impl Fn(&S) -> bool + 'static, m: M, shape: fn(i32, Rect, &mut Canvas)) {
    answers(u, m, |u| { u.flow_with(22, 22, move |s| level(on(s)), shape); words(u, says) });
}
/// A square: any number of them can be on.
pub fn check<S, M: Copy + PartialEq>(u: &mut Ui<S, M>, says: Says<S>, on: impl Fn(&S) -> bool + 'static, m: M) { line(u, says, on, m, square) }
/// A circle: one of several is on.
pub fn radio<S, M: Copy + PartialEq>(u: &mut Ui<S, M>, says: Says<S>, on: impl Fn(&S) -> bool + 'static, m: M) { line(u, says, on, m, circle) }
/// A switch: what it does begins at once.
pub fn switch<S, M: Copy + PartialEq>(u: &mut Ui<S, M>, says: Says<S>, on: impl Fn(&S) -> bool + 'static, m: M) {
    answers(u, m, |u| { words(u, says); u.flow_with(44, 26, move |s| level(on(s)), knob); });
}
/// Words that fill with colour, as wide as they are: several stand in one line, `u.row(…).gap(8)`.
pub fn chip<S, M: Copy + PartialEq>(u: &mut Ui<S, M>, says: Says<S>, on: impl Fn(&S) -> bool + Copy + 'static, m: M) {
    filled(u, says, on, 14, |v, r, c| c.shape(r, r.h, 0, Accent, v)).bg(Well).radius(18).wide(Fit).tap(m);
}
fn filled<'a, S, M: Copy + PartialEq>(u: &'a mut Ui<S, M>, says: Says<S>, on: impl Fn(&S) -> bool + Copy + 'static, side: i16, full: fn(i32, Rect, &mut Canvas)) -> Made<'a, S, (), M, Many> {
    u.stack(|u| {
        u.flow_with(0, 0, move |s| level(on(s)), full).full();
        u.text_with(move |s, _, t| says(s, (), t), move |s, _| if on(s) { OnAccent } else { Text }).font(15, 20).lines(4).pad(8, side, 8, side);
    }).align(Align::Center)
}

// ---- several of them ------------------------------------------------------------------------------------------------------
// `on`: is this one chosen; `to`: what choosing it sends
/// Squares, one below the other.
pub fn checks<S, T: Copy + 'static, M: Copy + PartialEq>(u: &mut Ui<S, M>, on: fn(&S, T) -> bool, to: fn(T) -> M, all: All<S, T>) { u.col(|u| for &(t, says) in all { check(u, says, move |s| on(s, t), to(t)) }); }
/// Circles, one below the other: one of them is on.
pub fn radios<S, T: Copy + 'static, M: Copy + PartialEq>(u: &mut Ui<S, M>, on: fn(&S, T) -> bool, to: fn(T) -> M, all: All<S, T>) { u.col(|u| for &(t, says) in all { radio(u, says, move |s| on(s, t), to(t)) }); }
/// Chips side by side, and in further lines what has no room.
pub fn chips<S, T: Copy + 'static, M: Copy + PartialEq>(u: &mut Ui<S, M>, on: fn(&S, T) -> bool, to: fn(T) -> M, all: All<S, T>) { u.row(|u| for &(t, says) in all { chip(u, says, move |s| on(s, t), to(t)) }).gap(8); }
/// One of a few, side by side and alike in width.
pub fn segments<S, T: Copy + 'static, M: Copy + PartialEq>(u: &mut Ui<S, M>, on: fn(&S, T) -> bool, to: fn(T) -> M, all: All<S, T>) {
    u.row(|u| for &(t, says) in all {
        filled(u, says, move |s| on(s, t), 4, |v, r, c| c.shape(r, r.h / 4, 0, Accent, v)).min_h(38).radius(9).wide(Fill).tap(to(t));
    }).align(Align::Start).pad(3, 3, 3, 3).bg(Well).radius(12);
}

// ---- lists that open ------------------------------------------------------------------------------------------------------
static DOWN: Art = carb::art!(20, "M4 7 5 6 10 11 15 6 16 7 10 13Z");
static UP: Art = carb::art!(20, "M4 13 5 14 10 9 15 14 16 13 10 7Z");
/// A field that opens a list under itself. `open`: whether it is, for the app to keep; `turn`: a tap on the field; `shows`: what
/// is chosen now; `list`: what there is, in lines of `option`.
pub fn opens<S, M: Copy + PartialEq>(u: &mut Ui<S, M>, open: fn(&S, ()) -> bool, turn: M, shows: impl FnOnce(&mut Ui<S, M>), list: impl FnOnce(&mut Ui<S, M>)) {
    u.col(|u| {
        u.row(|u| { u.row(shows).gap(10); u.draw(20, 20, open, |on, r, c| c.icon(if on { &UP } else { &DOWN }, r, Dim)); }).min_h(44).pad(6, 12, 6, 14).gap(10).bg(Well).radius(12).tap(turn);
        u.unfold(open, |u| { u.col(|u| { u.col(list).pad(4, 4, 4, 4).bg(Well).radius(12); }).pad(6, 0, 0, 0); }).wide(Fill);
    });
}
/// A line of such a list; the one that is chosen has a ground of its own.
pub fn option<S, M: Copy + PartialEq>(u: &mut Ui<S, M>, on: impl Fn(&S) -> bool + 'static, m: M, inside: impl FnOnce(&mut Ui<S, M>)) {
    u.stack(|u| {
        u.flow_with(0, 0, move |s| level(on(s)), |v, r, c| c.shape(r, r.h / 4, 0, Mark, v)).full();
        u.row(inside).pad(6, 10, 6, 10).gap(10).min_h(42);
    }).radius(10).tap(m);
}
/// One of many.
pub fn select<S, T: Copy + 'static, M: Copy + PartialEq>(u: &mut Ui<S, M>, open: fn(&S, ()) -> bool, turn: M, on: fn(&S, T) -> bool, to: fn(T) -> M, all: All<S, T>) {
    opens(u, open, turn, |u| chosen(u, on, all, |_, _| {}), |u| for &(t, says) in all { option(u, move |s| on(s, t), to(t), |u| words(u, says)) });
}
/// Any number of many. The field names them all; `none`: what it says while there is nothing to name.
pub fn select_many<S, T: Copy + 'static, M: Copy + PartialEq>(u: &mut Ui<S, M>, open: fn(&S, ()) -> bool, turn: M, on: fn(&S, T) -> bool, to: fn(T) -> M, none: Says<S>, all: All<S, T>) {
    opens(u, open, turn, |u| chosen(u, on, all, move |s, t| none(s, (), t)), |u| { u.col(|u| checks(u, on, to, all)).pad(0, 10, 0, 10); });
}
fn chosen<S, T: Copy + 'static, M: Copy + PartialEq>(u: &mut Ui<S, M>, on: fn(&S, T) -> bool, all: All<S, T>, none: impl Fn(&S, &mut Out) + 'static) {
    let all = carb::gather(all.iter().copied());
    u.text_with(move |s, _, t| {
        let mut some = false;
        for (i, says) in &all { if on(s, *i) { if some { t.str(", "); } some = true; says(s, (), t) } }
        if !some { none(s, t) }
    }, |_, _| Text).font(16, 22).lines(9).wide(Fill);
}

// ---- numbers --------------------------------------------------------------------------------------------------------------
static LESS: Art = carb::art!(20, "M4 9 16 9 16 11 4 11Z");
static MORE: Art = carb::art!(20, "M4 9 9 9 9 4 11 4 11 9 16 9 16 11 11 11 11 16 9 16 9 11 4 11Z");
/// A number with less on one side of it and more on the other.
pub fn steps<S, M: Copy + PartialEq>(u: &mut Ui<S, M>, says: Says<S>, less: M, more: M) {
    let sign = |u: &mut Ui<S, M>, m: M, i: fn(bool, Rect, &mut Canvas)| { u.stack(|u| { u.draw(20, 20, |_, _| false, i); }).size(Len::Dp(44), Len::Dp(44)).align(Align::Center).bg(Well).radius(12).tap(m); };
    u.row(|u| {
        sign(u, less, |_, r, c| c.icon(&LESS, r, Accent));
        u.text(says).font(16, 22).bold().lines(3);
        sign(u, more, |_, r, c| c.icon(&MORE, r, Accent));
    }).gap(14).wide(Fit);
}
/// A number between two others, by a finger that goes along a line.
#[cfg(feature = "slider")]
pub fn slider<S, M: Copy + PartialEq>(u: &mut Ui<S, M>, (from, to): (i32, i32), value: fn(&S) -> i32, m: fn(i32) -> M) {
    u.draw_with(0, 44, move |s, _| part(value(s).clamp(from.min(to), to.max(from)) - from, ONE, to - from) as u32, |v, r, c| {
        // half a knob is what `pad` leaves on each side
        let (thin, k) = ((r.h / 11).max(1), r.h / 4);
        let (x, track) = (part(r.w - 2 * k, v as i32, ONE), Rect { y: r.y + (r.h - thin) / 2, h: thin, ..r });
        c.shape(track, thin, 0, Dim, part(ONE, 5, 8));
        c.round(Rect { w: x + k, ..track }, thin, 0, Accent);
        c.round(Rect { x: r.x + x, y: r.y + r.h / 2 - k, w: 2 * k, h: 2 * k }, k, 0, Accent)
    }).wide(Fill).pad(0, 11, 0, 11).along(move |_, v| m(from + ((to as i64 - from as i64) * v as i64 + ONE as i64 / 2 >> 10) as i32));
}

// ---- words to press, and to write -----------------------------------------------------------------------------------------
/// Words to press, as wide as they are; with `.wide(Fill)` in the middle of the room there is. In a row of a list what they send is said
/// after it: `button(u, say!(remove), Msg::Shut).tap_with(|row| Msg::Remove(row))`.
pub fn button<'a, S, K: Copy, M: Copy + PartialEq>(u: &'a mut Build<S, K, M>, says: Says<S, K>, m: M) -> Made<'a, S, K, M, Many> { press(u, says, Accent, m).bg(Well) }
/// The same, for the one thing that the window is there for.
pub fn main<'a, S, K: Copy, M: Copy + PartialEq>(u: &'a mut Build<S, K, M>, says: Says<S, K>, m: M) -> Made<'a, S, K, M, Many> { press(u, says, OnAccent, m).bg(Accent) }
fn press<'a, S, K: Copy, M: Copy + PartialEq>(u: &'a mut Build<S, K, M>, says: Says<S, K>, ink: Role, m: M) -> Made<'a, S, K, M, Many> {
    u.stack(|u| { u.text(says).font(15, 20).bold().ink(ink).lines(3); }).align(Align::Center).wide(Fit).min_h(44).pad(6, 16, 6, 16).radius(22).tap(m)
}
