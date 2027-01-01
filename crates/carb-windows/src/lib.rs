//! The Windows shell. `sys` is all that touches the system; here is what a message means and when to draw.
//!
//! What a part takes from here is told; all else is for the shell and the parts of carb, and may change. What the system offers itself,
//! a part names in its own `extern "system"`, or finds with `find`.
#![cfg(windows)]
#![no_std]
#![deny(unsafe_code)]
extern crate alloc;
#[cfg(test)] extern crate std;
mod disk;
#[doc(hidden)] #[cfg(feature = "parts")] pub mod rt;
mod sys;
#[cfg(feature = "parts")] pub use {rt::thread, sys::{find, parts::{news, news_now, window}, wide}};
#[doc(hidden)] #[cfg(feature = "parts")] pub use {carb_desk::{Runs, busy}, disk::{ANEW, File, LOOK, Path, home, once, place, room}, sys::{Mine, NEWS, SIGN, asked, line, moment, now, parts::*}};
#[doc(hidden)] #[cfg(feature = "full")] pub use carb_desk::FULL;
#[doc(hidden)] #[cfg(feature = "corner")] pub use carb_desk::CORNER;
use carb::{Clip, Last, Rect};
#[doc(hidden)] pub use {carb::Art, carb_desk::{icon, id}};
use carb_desk::{AGAIN, Button, Disk, Event, Then, Win};
use carb_store::Start;
#[cfg(feature = "parts")] pub use sys::Hwnd;
#[doc(hidden)] pub use sys::{Heap, alone, end, hole};

/// The one line of an app: `main!(start)`, where `start` makes the app: see `carb::store::Start`. The other line is
/// the program's own, `program!`.
#[macro_export]
macro_rules! main { ($start:path) => { pub fn run() {
    static ICON: $crate::Art = $crate::icon!();
    $crate::run([env!("CARGO_PKG_NAME"), $crate::id!()], &ICON, $start)
} } }

static WIN: sys::Mine<Win> = sys::Mine::new();
static DISK: sys::Mine<disk::Worker> = sys::Mine::new();
/// The system calls back from inside its own calls; none of those is made while the window is borrowed.
fn with<T>(f: impl FnOnce(&mut Win) -> T) -> Option<T> { WIN.with(f) }

#[doc(hidden)] pub fn run<H, S: Start<H>>([title, id]: [&'static str; 2], _icon: &'static Art, start: S) {
    // nothing kept and one moment for ever: the same on every machine
    #[cfg(feature = "proof")]
    if sys::asked(" proof") { return sys::spoken::say(&carb::proof::hex(carb::proof::play(&mut *start.window(|| Some(Default::default()), || 1 << 40)))) }
    #[cfg(feature = "parts")] sys::parts::is([title, id], _icon);
    // a second window would write over the first one's file: the first one comes forward instead. It may have no window yet, or
    // be about to end, and then this one takes its place
    let from = sys::now();
    while (S::KEEPS || cfg!(feature = "parts")) && disk::enter(id) {
        // the one that is there is not called by the start of a desk
        #[cfg(feature = "parts")] if sys::asked(sys::parts::AWAY) { return }
        if sys::forward(id) || sys::now().wrapping_sub(from) > 20_000 { return }
        sys::pause(20)
    }
    carb::clock(sys::here);
    let live = start.window(disk::all, sys::wall);
    WIN.set(Win::new(live));
    let Some(w) = sys::Hwnd::open(id, title) else { return };
    #[cfg(feature = "parts")] sys::parts::opened(w);
    if let Some(d) = disk::Worker::new(w) { DISK.set(d) }
    look(w);
    #[cfg(feature = "parts")] if !sys::parts::begins_away() { w.show() }
    #[cfg(not(feature = "parts"))] w.show();
    // one picture per refresh; at rest an event is answered at once
    while w.messages() { clip(w); keep(w); #[cfg(feature = "full")] if let Some(on) = FULL.wanted() { w.full(on != 0) }
        #[cfg(feature = "corner")] if let Some(size) = CORNER.wanted() { w.corner(size) }
        if draw(w) { sys::refresh() } else { sys::sleep() } }
    drain();
}
/// What is wanted of the clipboard, and since when.
static CLIP: Last<(Clip, u32)> = Last::new();
/// The clipboard, when the app wants it. The window is not borrowed while the system is asked. While another program holds it,
/// a copy waits for as long as that takes, and a paste for a second: later nobody knows any more where it would go.
fn clip(w: sys::Hwnd) {
    let now = sys::now();
    while let Some((c, from)) = CLIP.take().or_else(|| with(|v| v.live.clip()).flatten().map(|c| (c, now))) {
        let over = match &c { Clip::Take(t) => w.take(t), Clip::Give => w.give().map(|t| if !t.is_empty() { with(|v| v.paste(&t)); }).is_some() || now.wrapping_sub(from) > 1000 };
        if !over { CLIP.put((c, from)); return w.wake_in(sys::CLIP, (now.wrapping_sub(from) / 8).clamp(10, 1000)) }
    }
}
fn over_text() -> bool { carb::WRITES && with(|v| v.live.over()) == Some(1) }
fn cursor() -> Option<Rect> { with(|v| Some(v.live.writes()?.cursor)).flatten() }
/// Hands what is to be written to the thread that writes, and takes back how it ended.
fn keep(w: sys::Hwnd) {
    match with(|v| v.keep(&disk::SLOT)) {
        Some(Disk::Go) => if DISK.with(|d| d.go()).is_none() { disk::SLOT.save(disk::Disk::default()); w.ring() },
        Some(Disk::Failed) => w.wake_in(sys::AGAIN, AGAIN),
        _ => {}
    }
}
/// The window is gone, or the system is about to end: what the person did last gets to the disk first.
fn drain() {
    with(|v| v.drain::<_, disk::Disk>(&disk::SLOT, sys::now, || { DISK.with(|d| d.wait()); sys::pause(5) }));
    // what the parts still do comes after: it may hang, and a system that ends waits five seconds in all
    #[cfg(feature = "parts")] carb_desk::rest(sys::now, || sys::pause(5));
}
/// The time has come, or a part has something new.
fn told() { with(Win::news); }
fn look(w: sys::Hwnd) { let (dp, dark, still) = (w.dpi() * 256 / 96, sys::dark(), sys::still()); with(|v| v.looks(dp, dark, still)); }
/// `true`: another picture may be due at the next refresh.
fn draw(w: sys::Hwnd) -> bool {
    let seen = !w.is_away();
    carb::seen(seen);
    // back again, the window is told its size
    if !seen { return false }
    let Some(d) = with(|v| v.draw(sys::now(), |s, part, own| w.put(s, part, own))) else { return false };
    if let Some(ms) = d.wake { w.wake_in(sys::WAKE, ms) }
    if let Some((own, px)) = d.own { w.bits(own, &px) }
    if let Some(dark) = d.dark { w.frame_dark(dark) }
    d.more
}
fn strip(x: i32, y: i32) -> Option<Option<Button>> { with(|v| v.strip(x, y)).flatten() }
/// `None`: not ours, the system does its usual.
fn on(w: sys::Hwnd, e: Event) -> Option<()> {
    match with(|v| v.hears(e, sys::now()))? {
        Then::Usual => return None,
        Then::Nothing => {}
        Then::Draw => { draw(w); }
        Then::Does(b) => { w.does(b); draw(w); }
    }
    Some(())
}
