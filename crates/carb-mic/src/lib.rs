//! What the microphone hears: how loud it is, and a recording of it.
//!
//! There is no "begin" and no "stop" for the microphone: it works while something on the screen shows what it hears, or while a
//! recording goes on, and not a moment longer. A recording goes on only while the app is on the screen: nobody is heard by an app
//! they do not see. What was recorded before that is still there, and it goes on when they come back.
//!
//! ```ignore
//! u.when(|p, _| p.mic.may(), |u| { u.draw_with(Fill, 8, |p, _| p.mic.loud(), |loud, r, c| …); });
//! u.when(|p, _| !p.mic.may(), |u| button(u, "Включить микрофон", Msg::Mic));      // `mic.ask()`
//! p.mic.record(); … let file = p.mic.end();        // a WAV file
//! ```
//!
//! Where there is none: `said` is `Cannot`.
#![no_std]
#[cfg(test)] extern crate std;
extern crate alloc;
use alloc::vec::Vec;
pub use carb::Stands as Said;
use carb::{Grow, Last, May};
use core::sync::atomic::{AtomicBool, AtomicU32, Ordering::Relaxed};
carb::sys!(android web windows linux);

/// Frames in a second: all that a voice has. A browser that cannot do it takes the pace of the device, and the file says so.
const RATE: u32 = 16_000;
/// `default()`: a microphone that is not real, hears something as soon as it is asked for, and records silence, for the laws.
#[derive(Default)]
pub struct Mic { live: bool, asked: bool, records: bool }
impl Mic {
    /// That of this machine. Once, where the app starts.
    pub fn open() -> Mic { sys::open(); Mic { live: true, ..Mic::default() } }
    /// How loud it is now: 0 is a quiet room, 100 as loud as can be. Who reads this wants to hear, and the microphone works for it.
    pub fn loud(&self) -> u8 {
        if !self.live { return if self.asked { 50 } else { 0 } }
        MAY.read();
        if !MAY.works() { return 0 }
        carb::again(50);
        LOUD.load(Relaxed) as u8
    }
    /// How it stands: why there is nothing to hear.
    pub fn said(&self) -> Said {
        if !self.live { return if self.asked { Said::Works } else { Said::Nothing } }
        MAY.stands(MAY.works())
    }
    /// The person lets it.
    pub fn may(&self) -> bool { self.said().may() }
    /// Asks the person, by the question of the system, where it wants that; after a tap, or a browser does not ask. Who has
    /// refused for good is led to the settings, if the system has a way there.
    pub fn ask(&mut self) { if self.live { sys::ask() } else { self.asked = true } }
    /// From now on all that is heard is kept, in memory: two megabytes a minute. Whom the system wants to be asked first is asked, and
    /// it begins with the yes. A no is the end of it: it does not begin by itself when the person thinks better of it another day.
    pub fn record(&mut self) {
        if !self.may() { self.ask() }
        self.records = true;
        if self.live { KEPT.put(Vec::new()); KEEPS.store(true, Relaxed) }
    }
    /// The milliseconds of the recording that goes on; `None`: none does. Who reads this keeps the microphone working for it.
    pub fn kept(&self) -> Option<u32> {
        if !self.records { return None }
        if !self.live { return Some(0) }
        if !self.may() { KEEPS.store(false, Relaxed) }
        if !KEEPS.load(Relaxed) { return None }
        MAY.read();
        carb::again(100);
        Some((KEPT.with(|k| k.as_ref().map_or(0, Vec::len)) as u64 * 500).checked_div(PACE.load(Relaxed) as u64).unwrap_or(0) as u32)
    }
    /// The end of the recording, and all of it: a file of the kind WAV, 16 bit, one side. `None`: there was none.
    pub fn end(&mut self) -> Option<Vec<u8>> {
        KEEPS.store(false, Relaxed);
        core::mem::take(&mut self.records).then(|| wav(&KEPT.take().unwrap_or_default(), PACE.load(Relaxed)))
    }
}
// the only way to the real one, which would hear whoever tries this: no test has it
static MAY: May = May::new(|| if !cfg!(test) { sys::look() }, |on| {
    if !on { LOUD.store(0, Relaxed) }
    cfg!(test) && on || !cfg!(test) && sys::work(on)
}).holds(|| KEEPS.load(Relaxed));
static LOUD: AtomicU32 = AtomicU32::new(0);
static PACE: AtomicU32 = AtomicU32::new(RATE);
/// A recording goes on; and what it has, as it lies in the file.
static KEEPS: AtomicBool = AtomicBool::new(false);
static KEPT: Last<Vec<u8>> = Last::new();

/// So much more was heard, on whatever thread: numbers of 16 bit, the small end first. `false`: nobody listens any more, and what
/// came too late is forgotten.
#[allow(dead_code)]
fn hears(b: &[u8]) -> bool {
    if !MAY.works() { return false }
    if MAY.last() == May::BUSY { MAY.is(May::YES) }
    if KEEPS.load(Relaxed) { KEPT.with(|k| if let Some(k) = k { k.add(b) }) }
    // it rises at once and falls slowly: an eye sees no more
    for b in b.chunks((PACE.load(Relaxed) as usize / 25).max(2)) {
        let peak = b.as_chunks().0.iter().fold(0, |p, v| p.max(i16::from_le_bytes(*v).unsigned_abs()));
        LOUD.store(loud(peak).max(LOUD.load(Relaxed) * 7 / 8), Relaxed)
    }
    true
}
/// A thread that hears, on a computer: never more than one.
#[cfg(any(windows, target_os = "linux"))]
static RUNS: sys::Runs = sys::Runs::new(|| MAY.works(), || if sys::listens().is_none() && MAY.works() { MAY.is(May::BUSY); sys::rests() });
/// As an ear has it: twice as strong is one step louder, ten of these are heard, and a step is ten.
fn loud(peak: u16) -> u32 {
    let steps = peak.max(1).ilog2();
    (steps * 10 + (((peak as u32) << 16 >> steps & 0xffff) * 10 >> 16)).saturating_sub(50)
}
fn wav(v: &[u8], rate: u32) -> Vec<u8> {
    let mut b = Vec::new();
    b.add(&b"RIFF"[..]);
    b.add(&(v.len() as u32 + 36).to_le_bytes()[..]);
    b.add(&b"WAVEfmt \x10\0\0\0\x01\0\x01\0"[..]);
    for n in [rate, rate * 2] { b.add(&n.to_le_bytes()[..]) }
    b.add(&b"\x02\0\x10\0data"[..]);
    b.add(&(v.len() as u32).to_le_bytes()[..]);
    b.add(v);
    b
}
#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{Mutex, MutexGuard};
    /// The statics are one for the whole program, and tests run side by side.
    fn one() -> MutexGuard<'static, ()> {
        static ONE: Mutex<()> = Mutex::new(());
        let one = ONE.lock().unwrap_or_else(|e| e.into_inner());
        MAY.is(May::NOTHING);
        PACE.store(RATE, Relaxed);
        carb::seen(true);
        one
    }
    fn looks<T>(f: impl FnOnce() -> T) -> T { carb::look(0, f).0 }
    fn tone(n: usize, high: i16) -> Vec<u8> { (0..n).flat_map(|i| (if i % 2 == 0 { high } else { -high }).to_le_bytes()).collect() }
    #[test]
    fn it_hears_only_while_that_is_shown() {
        let _one = one();
        let m = Mic { live: true, ..Mic::default() };
        assert_eq!((looks(|| m.loud()), m.may(), MAY.works()), (0, false, false), "nobody was asked, and it works");
        MAY.is(May::YES);
        assert!(m.said() == Said::Waits && !MAY.works() && !hears(&tone(320, 9000)), "to ask how it stands is not to listen");
        looks(|| m.loud());
        assert!(MAY.works() && hears(&tone(320, 9000)) && looks(|| m.loud()) > 70);
        for _ in 0..40 { hears(&tone(320, 0)); }
        assert_eq!(looks(|| m.loud()), 0, "it is quiet again");
        hears(&tone(320, 9000));
        looks(|| ());
        assert!(!MAY.works() && !hears(&tone(320, 9000)) && LOUD.load(Relaxed) == 0, "nobody looks, and it listens");
    }
    #[test]
    fn a_recording_is_all_that_was_heard_meanwhile() {
        let _one = one();
        let mut m = Mic { live: true, ..Mic::default() };
        MAY.is(May::YES);
        looks(|| m.loud());
        hears(&tone(100, 1));
        assert!(m.end().is_none() && m.kept().is_none());
        m.record();
        hears(&tone(RATE as usize, 2));
        // nothing on the screen shows how loud it is: the recording goes on, and ends when the window goes
        looks(|| ());
        assert!(hears(&tone(RATE as usize / 2, 3)), "a recording ends with the look");
        carb::seen(false);
        assert!(!hears(&tone(100, 4)), "nobody sees the app, and it listens");
        carb::seen(true);
        assert_eq!(looks(|| m.kept()), Some(1500));
        assert!(hears(&tone(4, 5)), "they came back, and it does not go on");
        let file = m.end().expect("a recording");
        assert_eq!(file.split_at(44), (&[&b"RIFF"[..], &(48000u32 + 8 + 36).to_le_bytes(), b"WAVEfmt ", &16u32.to_le_bytes(), &[1, 0, 1, 0], &16000u32.to_le_bytes(), &32000u32.to_le_bytes(), &[2, 0, 16, 0], b"data", &48008u32.to_le_bytes()].concat()[..],
            &[tone(16000, 2), tone(8000, 3), tone(4, 5)].concat()[..]));
        assert!(m.end().is_none());
        looks(|| ());
        assert!(!MAY.works(), "the recording is over, and it listens");
    }
    #[test]
    fn as_loud_as_an_ear_has_it() {
        assert_eq!([0, 1, 32, 64, 96, 1024, 32767, 32768].map(loud), [0, 0, 0, 10, 15, 50, 99, 100]);
        assert!((0..32768).all(|p| loud(p) <= loud(p + 1)));
    }
}
