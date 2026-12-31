//! Sounds that an app has or makes itself. Several at a time, each at once.
//!
//! ```ignore
//! static NOTE: Wave = Wave::file(include_bytes!("note.wav"));
//! static BELL: Wave = Wave::notes(&[Note { hz: 880, ms: 120 }, Note { hz: 1320, ms: 300 }]).loud(40);
//! page.sound.play(&BELL);
//! ```
//! All that is heard is made here in whole numbers, so it is the same on every machine; a system is only asked to take it.
//! While nothing sounds there is no thread and no device.
//!
//! Where there is none: `play` is not heard, and no system says so: what a person must not miss is seen as well.
#![cfg_attr(not(test), no_std)]
#![cfg_attr(not(any(target_os = "android", target_arch = "wasm32", windows, target_os = "linux")), expect(dead_code, reason = "a system it does not know asks for nothing"))]
extern crate alloc;
use carb::Once;
use core::sync::atomic::{AtomicBool, AtomicU32, Ordering::SeqCst};
mod mix;
// for `carb-mic` too: what hears is reached the same way
#[cfg(any(target_os = "linux", test))] #[doc(hidden)] pub mod pulse;
#[cfg(windows)] #[doc(hidden)] pub mod wasapi;
#[cfg(target_os = "linux")] #[doc(hidden)] pub use {mix::Tape, sys::{cookie, dial, talks}};
#[cfg(test)] mod tests;
mod wave;
#[cfg(test)] use wave::Kind;
carb::sys!(android web windows linux);
pub use wave::{Note, Wave};

/// `default()`: silence that touches no system, for the laws.
#[derive(Default)]
pub struct Sound { live: bool }
impl Sound {
    /// The sound of this machine. Once, where the app starts.
    pub fn open() -> Sound { sys::open(); Sound { live: true } }
    /// At once, over all that sounds already, itself too.
    pub fn play(&mut self, w: &'static Wave) {
        if !self.live { return }
        ask(w);
        if !RUNS.swap(true, SeqCst) && !sys::start() { over() }
    }
    /// All that sounds, and all that was just asked for.
    pub fn stop(&mut self) {
        if !self.live { return }
        STOPS.fetch_add(1, SeqCst);
        #[cfg(target_arch = "wasm32")] sys::stop()
    }
}

/// Nobody waits for anybody here: the app says into a wave that it is asked for, and whoever makes the sound finds it there.
/// So the waves that were ever asked for hang on each other, the first one here.
static FIRST: Once<&'static Wave> = Once::new();
/// How often all of it was stopped. What was asked for before the last time is silent.
static STOPS: AtomicU32 = AtomicU32::new(0);
/// Somebody makes the sound, or is about to.
static RUNS: AtomicBool = AtomicBool::new(false);
fn ask(w: &'static Wave) {
    let mut end = &FIRST;
    loop { match end.get() { Some(k) if core::ptr::eq(*k, w) => break, Some(k) => end = &k.next, None => end.set(w) } }
    w.asked.store(STOPS.load(SeqCst).wrapping_add(1), SeqCst);
}
fn all() -> impl Iterator<Item = &'static Wave> { core::iter::successors(FIRST.get(), |w| w.next.get()).copied() }
/// Those that are asked for, each said once.
fn asked() -> impl Iterator<Item = &'static Wave> { all().filter(|w| { let a = w.asked.swap(0, SeqCst); a != 0 && a == STOPS.load(SeqCst).wrapping_add(1) }) }
fn asks() -> bool { all().any(|w| w.asked.load(SeqCst) != 0) }
/// Whoever made the sound goes; `false`: something was asked for at this very moment, and whoever it is stays.
#[allow(dead_code)]
fn leaves() -> bool { RUNS.store(false, SeqCst); !asks() || RUNS.swap(true, SeqCst) }
/// There is nothing to sound with. What is asked for now must not be heard an hour later.
#[allow(dead_code)]
fn over() { asked().for_each(drop); RUNS.store(false, SeqCst) }
