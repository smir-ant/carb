//! How a phone is held and moved, and what is around it: light, air, something close.
//!
//! There is no "begin" and no "stop": a sensor works while something on the screen shows it, and only then.
//!
//! ```ignore
//! u.text(|p, _, t| { if let Is([x, ..]) = p.sense.read(Heading) { t.num(x as u32 / 100).str("°"); } });
//! ```
//!
//! Where there is none: `read` is `Absent`.
#![no_std]
use carb::Shown;
use core::sync::atomic::{AtomicI32, AtomicU32, Ordering::Relaxed};
carb::sys!(android web);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
/// What can be felt.
pub enum What {
    /// The pull of the earth and the hand, mm/s² along the screen: to the right, up, out of it. At rest 9810 up from the ground.
    Pull,
    /// The gyroscope: how fast it turns about the same three lines, in 1/100 of a degree a second.
    Turn,
    /// The compass: where its top points (from north, to the east), then its tilt forward and to the side, in 1/100 of a degree.
    Heading,
    // Of these the first number says all, and the other two are 0.
    /// How light it is, in lux.
    Light,
    /// 1: something is close before the screen, an ear or a pocket; 0: nothing is.
    Near,
    /// How heavy the air is, in pascals: 101 325 at the sea, 12 less with each metre up.
    Air,
    /// How warm it is around the phone, in 1/100 of a degree of Celsius.
    Warmth,
    /// How damp the air is, in 1/100 of a hundredth.
    Damp,
}
/// `Waits`: it has begun to work and says something soon.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Read { Absent, Waits, Is([i32; 3]) }

/// What each says, as last heard.
static IS: [[AtomicI32; 3]; 8] = [const { [const { AtomicI32::new(0) }; 3] }; 8];
/// A bit for each: it has spoken since it works, there is none.
static SPOKE: AtomicU32 = AtomicU32::new(0);
static ABSENT: AtomicU32 = AtomicU32::new(0);
static SHOWN: [Shown; 8] = [one::<0>(), one::<1>(), one::<2>(), one::<3>(), one::<4>(), one::<5>(), one::<6>(), one::<7>()];
const fn one<const N: u32>() -> Shown { Shown::new(|on| works(N, on)) }
fn works(what: u32, on: bool) -> bool { SPOKE.fetch_and(!(1 << what), Relaxed); sys::work(what, on) }

/// `default()`: sensors that say nothing, for the laws.
#[derive(Default)]
pub struct Sense { live: bool }
impl Sense {
    /// The sensors of this machine. Once, where the app starts.
    pub fn open() -> Sense { sys::open(); Sense { live: true } }
    /// What it feels just now. Who reads it wants it, and only then the sensor works.
    pub fn read(&self, w: What) -> Read {
        let Some((is, shown)) = IS.get(w as usize).zip(SHOWN.get(w as usize)).filter(|_| self.live) else { return Read::Waits };
        shown.read();
        let has = |bits: &AtomicU32| bits.load(Relaxed) >> w as u32 & 1 != 0;
        if has(&SPOKE) { Read::Is(is.each_ref().map(|v| v.load(Relaxed))) } else if has(&ABSENT) { Read::Absent } else { Read::Waits }
    }
}
#[allow(dead_code)]
fn felt(what: u32, v: [i32; 3]) {
    if let Some(is) = IS.get(what as usize) { for (is, v) in is.iter().zip(v) { is.store(v, Relaxed) } }
    SPOKE.fetch_or(1 << what, Relaxed);
}
#[allow(dead_code)]
fn absent(bits: u32) { ABSENT.fetch_or(bits, Relaxed); }
