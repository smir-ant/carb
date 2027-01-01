//! A window on a desk, whatever the system: a shell says what has happened, and hears what it is to do. The window has no
//! frame of the system, so its buttons are here as well.
#![no_std]
#![forbid(unsafe_code)]
extern crate alloc;
#[cfg(test)] extern crate std;
mod bar;
mod turn;
#[cfg(any(feature = "full", feature = "corner"))] mod wish;
#[cfg(any(feature = "full", feature = "corner"))] pub use wish::*;
pub use bar::{Bar, Button};
pub use turn::{Runs, Turn, Work, busy, rest};
pub use carb_kernels::turn;
use alloc::{boxed::Box, vec::Vec};
use carb::{Env, Hold, Key, Live, Once, Rect, Screen, Touch};
use carb_store::{Files, Slot};

/// Who hears of something, one after another: each is a `static` of the part it is for.
pub struct Ear<F: 'static> { hears: F, next: Once<&'static Ear<F>> }
impl<F> Ear<F> {
    pub const fn new(hears: F) -> Ear<F> { Ear { hears, next: Once::new() } }
    /// From now on, behind those who hear already.
    pub fn joins(&'static self, first: &'static Once<&'static Ear<F>>) { let mut at = first; while let Some(e) = at.get() { if core::ptr::eq(*e, self) { return } at = &e.next } at.set(self) }
    /// Tells them, until one has an answer.
    pub fn each<T>(first: &Once<&'static Ear<F>>, mut f: impl FnMut(&F) -> Option<T>) -> Option<T> { let mut at = first; while let Some(e) = at.get() { let r = f(&e.hears); if r.is_some() { return r } at = &e.next } None }
}
/// `id = "…"` of the app this stands in. A part of a text would bring all of it into the program: this one is a text of its own.
#[macro_export]
macro_rules! id { () => { const {
    const ID: &str = $crate::id(include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml")));
    const OWN: [u8; ID.len()] = match ID.as_bytes().first_chunk() { Some(b) => *b, None => panic!() };
    match core::str::from_utf8(&OWN) { Ok(s) => s, Err(_) => panic!() }
} } }
/// The picture of the app this stands in, `icon.svg` beside its `Cargo.toml`, with round corners.
#[macro_export]
macro_rules! icon { () => { $crate::art!(@ include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/icon.svg")), true) } }
#[doc(hidden)] pub use carb::art;
/// The same, of a `Cargo.toml`.
pub const fn id(toml: &str) -> &str {
    let (b, key) = (toml.as_bytes(), b"\nid = \"");
    let mut at = 0;
    while at + key.len() < b.len() {
        let mut n = 0;
        while n < key.len() && b[at + n] == key[n] { n += 1 }
        if n == key.len() {
            let from = at + n;
            let mut to = from;
            while to < b.len() && b[to] != b'"' { to += 1 }
            return toml.split_at(to).0.split_at(from).1
        }
        at += 1;
    }
    panic!("Cargo.toml has no id")
}
const _: () = assert!(matches!(id("[a]\nname = \"x\"\nid = \"app.x\"\nlabel = \"y\"\n").as_bytes(), b"app.x"));
/// A program that stood still for a moment hears late what a finger did, and all of it at once: the finger was as fast as it
/// was. Nobody promises that the clock of the system is the shell's own, so a time that cannot be is none.
const fn was(when: u32, now: u32) -> u32 { if now.wrapping_sub(when) < 10_000 { when } else { now } }
const _: () = assert!(was(100, 900) == 100 && was(u32::MAX, 900) == u32::MAX && was(901, 900) == 900 && was(0, 90_000) == 90_000, "a time that cannot be");
/// The mouse among the fingers: theirs begin at 1.
pub const MOUSE: i32 = 0;
/// A step of a wheel.
pub const STEP: i32 = 120;
pub enum Event {
    /** and is it as large as the screen */ Size(i32, i32, bool), Paint, /** where, and when by the clock of the system */ Mouse(i32, i32, u32), Left, /** which, where and when */ Finger(Touch, i32, i32, i32, u32),
    /** where, how far to the side and down, and with `Ctrl` */ Wheel(i32, i32, i32, i32, bool), Char(char), Stroke(Key, Hold),
    /** the mouse is over a button of the window, or no longer */ Over(Option<Button>), Held(Button), /** no other window is in front */ Front(bool),
}
/// What the shell does next.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Then { /** the event is not ours: the system does its usual */ Usual, Nothing, /** a picture at once: only the picture has the field, and the next letter in the queue may be for it */ Draw, /** the work of this button, and a picture */ Does(Button) }
pub struct Win { pub live: Box<dyn Live>, pub env: Env, pub dirty: bool, whole: bool, /** the last writing */ failed: bool, pub bar: Bar, /** the buttons as they are on the screen */ shown: Bar }
/// After a picture. `more`: another may be due at the next refresh. `dark`: the app has just become dark, or light. `own`: the
/// place of the buttons and its pixels, if it has changed. `wake`: in so many milliseconds the app wants to look again, though
/// nothing happens (`u32::MAX`: never); `None`: nothing was drawn, and what was said last still stands.
pub struct Drawn { pub more: bool, pub wake: Option<u32>, pub dark: Option<bool>, pub own: Option<(Rect, Vec<u32>)> }
/// What is to be done about the disk: nothing; the job that lies there, on a thread that writes; to try again in `AGAIN`
/// milliseconds what has just failed.
#[derive(Clone, Copy, PartialEq, Eq, Debug)] pub enum Disk { Rests, Go, Failed }
pub const AGAIN: u32 = 1100;
/// Over the whole screen a window has neither a strip nor buttons.
fn is_full() -> bool { #[cfg(feature = "full")] { FULL.is() } #[cfg(not(feature = "full"))] { false } }
fn high(dp: i32) -> i32 { if is_full() { 0 } else { Bar::high(dp) } }
impl Win {
    /// After every event: hears how the last job has ended, and offers the next.
    pub fn keep<P>(&mut self, s: &Slot<P>) -> Disk {
        let over = self.ended(s);
        self.dirty |= over.is_some();
        if s.free() && let Some(j) = self.live.job() && s.offer(j) { Disk::Go } else if over == Some(false) { Disk::Failed } else { Disk::Rests }
    }
    fn ended<P>(&mut self, s: &Slot<P>) -> Option<bool> { let ok = s.ended()?; self.live.saved(ok); self.failed = !ok; Some(ok) }
    /// The window is gone: what the person did last gets to the disk first. Somebody may hold the file for a moment, to copy it or to
    /// look for a virus: for three seconds it is tried again, more a system that ends does not give. `waits` a moment, or for the thread that writes.
    pub fn drain<P, F: Files + Default>(&mut self, s: &Slot<P>, now: fn() -> u32, waits: impl Fn()) {
        let from = now();
        while s.place().is_some() {
            self.ended(s);
            if !s.free() { waits() }
            else if let Some(j) = self.live.job() { if s.offer(j) { s.save(F::default()); } }
            else if self.failed && now().wrapping_sub(from) < 3000 { waits() }
            else { return }
        }
    }
    /// The time has come that `wake` said, or a part has something new.
    pub fn news(&mut self) { self.live.news(); self.dirty = true }
    pub fn paste(&mut self, t: &str) { self.live.paste(t); self.dirty = true }
    pub fn new(live: Box<dyn Live>) -> Win { Win { live, env: Env::EMPTY, dirty: true, whole: true, failed: false, bar: Bar::default(), shown: Bar::default() } }
    pub fn button(&self, x: i32, y: i32) -> Option<Button> { if is_full() { None } else { Bar::at(self.env.w, self.env.dp as i32, x, y) } }
    /// What of the window the system itself takes care of: the strip at its top, by which it is moved, and the buttons in it.
    pub fn strip(&self, x: i32, y: i32) -> Option<Option<Button>> { (y < self.env.safe[0]).then(|| self.button(x, y)) }
    /// How large one unit is, in 1/256 px, and what the person has asked the system for. The first time, when it has no strip yet, the app
    /// also hears what it was started with, and what there was before the window: before there is a picture.
    pub fn looks(&mut self, dp: u32, dark: bool, still: bool) { if self.env.safe[0] == 0 && !is_full() { self.live.news() } self.env = Env { dp: dp as u16, sp: dp as u16, dark, still, safe: [high(dp as i32), 0, 0, 0], ..self.env }; self.place() }
    fn place(&mut self) { if self.env.w > 0 { self.live.resize(self.env) } self.dirty = true }
    pub fn hears(&mut self, e: Event, now: u32) -> Then {
        use Event::*;
        let at = if let Mouse(x, y, _) | Finger(_, _, x, y, _) = e { self.button(x, y) } else { None };
        let bar = self.bar;
        let own = self.bar.hears(&e, at);
        self.dirty |= self.bar != bar;
        if let Some(does) = own { return does.map_or(Then::Draw, Then::Does) }
        let draws = match e {
            Size(0, ..) | Size(_, 0, _) => return Then::Nothing,
            Size(x, y, most) => { (self.env.w, self.env.h, self.bar.most) = (x, y, most); self.place(); true }
            Paint => { self.whole = true; true }
            Mouse(x, y, when) => { self.live.mouse(Some((x, y))); self.live.touch(Touch::Move, MOUSE, x, y, was(when, now)); false }
            Left => { self.live.mouse(None); false }
            Finger(t, id, x, y, when) => { self.live.touch(t, id, x, y, was(when, now)); t == Touch::Up }
            // a step of a wheel is a hundred units long
            Wheel(x, y, to, by, zooms) => { let one = self.env.dp as i32 * 100; self.live.wheel(x, y, (to * one / STEP, by * one / STEP), zooms); false }
            // the keys that are no letters come as `Stroke`
            Char(c) => { let writes = self.live.writes().is_some(); if c.is_control() || !carb::letter(c).is_some_and(|k| self.live.key(k, Hold::default())) { return Then::Usual } !writes }
            Stroke(k, h) => {
                if !self.live.key(k, h) {
                    // the app has no use for it, and there is no button to get out by
                    #[cfg(feature = "full")] if k == Key::Back && is_full() { FULL.wants(0); return Then::Nothing }
                    return Then::Usual
                }
                true
            }
            Over(_) | Held(_) | Front(_) => return Then::Nothing,
        };
        self.dirty = true;
        if draws { Then::Draw } else { Then::Nothing }
    }
    /// The picture, brought up to date. `put` shows what is in the first place, but for what is in the second: that is `own`.
    pub fn draw(&mut self, now: u32, put: impl FnOnce(&Screen, Rect, Rect)) -> Drawn {
        if !self.dirty || self.env.w == 0 { return Drawn { more: false, wake: None, dark: None, own: None } }
        let was = core::mem::replace(&mut self.bar.dark, self.live.is_dark());
        let p = self.live.frame(now);
        let (dp, all, wake) = (self.env.dp as i32, p.screen.window(), Some(p.wake));
        let own = if is_full() { Rect::ZERO } else { Bar::place(all.w, dp) };
        let part = if self.whole { all } else if self.bar != self.shown { own.join(p.changed) } else { p.changed };
        put(p.screen, part, own);
        (self.dirty, self.whole, self.shown) = (p.again, false, self.bar);
        let more = !part.is_empty() || p.again;
        let own = (!part.meet(own).is_empty()).then(|| {
            let mut px = self.live.picture().part(own);
            self.bar.paint(&mut px, dp);
            (own, px)
        });
        Drawn { more, wake, dark: (was != self.bar.dark).then_some(self.bar.dark), own }
    }
}
