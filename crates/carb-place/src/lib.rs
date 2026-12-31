//! Where the machine is.
//!
//! There is no "begin" and no "stop": it works while something on the screen reads it, and only then. The first place comes soon and is rough, finer ones follow.
//!
//! ```ignore
//! if let Some(at) = page.place.at() { t.num(carb::place::metres((at.lat, at.lon), shop)).str(" м"); }
//! u.when(|p, _| matches!(p.place.said(), Said::Nothing | Said::No), |u| button(u, "Где я?", Msg::Where));      // `place.ask()`
//! ```
//!
//! Where there is none: `said` is `Cannot`.
#![no_std]
#[cfg(target_os = "linux")] extern crate alloc;
#[cfg(test)] extern crate std;
use carb::May;
use core::sync::atomic::{AtomicU64, Ordering::Relaxed};
mod far;
carb::sys!(android web windows linux);
pub use far::metres;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
/// A place on the earth.
pub struct Spot {
    /** ten-millionths of a degree to the north */ pub lat: i32, /** and to the east */ pub lon: i32,
    /** metres of doubt: two times of three the machine is no further away than that */ pub near: u32,
    /** the second since 1970 at which it was found */ pub when: u32,
}
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
/// How it stands.
pub enum Said {
    /// The person was not asked yet, and this system wants that: `ask`.
    #[default] Nothing,
    /// The question of the system is on the screen, or the place is being looked for.
    Waits,
    /// `at` has it.
    Here,
    /// The person has refused, or has switched it off for the whole machine.
    No,
    /// The machine has nothing to know it by.
    Cannot,
}
/// `default()`: a place that is not real, found as soon as it is asked for, for the laws.
#[derive(Default)]
pub struct Place { live: bool, said: Said }
impl Place {
    /// That of this machine. Once, where the app starts.
    pub fn open() -> Place { sys::open(); Place { live: true, said: Said::Nothing } }
    /// The last place found. Who reads this or `said` wants to know it, and the machine works for it.
    pub fn at(&self) -> Option<Spot> {
        if !self.live { return (self.said == Said::Here).then_some(Spot { lat: 557_520_000, lon: 376_175_000, near: 20, when: 1_099_511_627 }) }
        MAY.read();
        spot()
    }
    /// How it stands: why there is no place yet.
    pub fn said(&self) -> Said {
        if !self.live { return self.said }
        MAY.read();
        match MAY.how() { May::NOTHING => Said::Nothing, May::YES | BLIND if spot().is_some() => Said::Here, May::ASKED | May::YES => Said::Waits, May::NO | OFF => Said::No, _ => Said::Cannot }
    }
    /// Asks the person, by the question of the system, where it wants that; after a tap, or a browser does not ask. Who has
    /// switched it off is led to the switch, if the system has a way there.
    pub fn ask(&mut self) { self.said = Said::Here; if self.live { sys::ask() } }
}

/// The person has switched it off for the whole machine; nothing here knows the place just now.
const OFF: u32 = 5;
const BLIND: u32 = 6;
// where it was an hour ago is no place to begin with; and in the tests no system is asked
static MAY: May = May::new(|| if !cfg!(test) { sys::look() }, |on| {
    if on { forget() }
    if cfg!(test) { on } else { sys::work(on) }
});
/// Where, and when with how much doubt: 0, there is none. Each half is of one finding. Should another thread bring the next
/// one just between them, its news follows, and both are read again.
static WHERE: AtomicU64 = AtomicU64::new(0);
static WHEN: AtomicU64 = AtomicU64::new(0);

fn pair(a: u32, b: u32) -> u64 { (a as u64) << 32 | b as u64 }
fn forget() { WHEN.store(0, Relaxed) }
fn spot() -> Option<Spot> {
    let (at, how) = (WHERE.load(Relaxed), WHEN.load(Relaxed));
    (how != 0).then_some(Spot { lat: (at >> 32) as i32, lon: at as i32, near: how as u32, when: (how >> 32) as u32 })
}
/// The system says how it stands.
#[allow(dead_code)]
fn is(n: u32) {
    if !matches!(n, May::YES | BLIND) { forget() }
    MAY.is(n)
}
/// The system has found a place: in degrees and metres, at a second since 1970. What is no place on the earth, or has no word on
/// how much to doubt it, is none.
#[allow(dead_code)]
fn found(lat: f64, lon: f64, near: f64, when: u32) {
    let fine = |v: f64| (v * 1e7 + if v < 0.0 { -0.5 } else { 0.5 }) as i32;
    if (-90.0..=90.0).contains(&lat) && (-180.0..=180.0).contains(&lon) && near >= 0.0 && when > 0 { keep(Spot { lat: fine(lat), lon: fine(lon), near: (near + 0.5) as u32, when }) }
}
fn keep(new: Spot) {
    if spot().is_some_and(|old| !better(new, old)) { return }
    WHERE.store(pair(new.lat as u32, new.lon as u32), Relaxed);
    WHEN.store(pair(new.when, new.near), Relaxed);
}
/// Satellites are right to a few metres, networks to a few hundred, and they speak in turn. A car goes thirty metres in a
/// second, so a place is worth less with every second: of two, the one that leaves less doubt at the same moment.
fn better(new: Spot, old: Spot) -> bool {
    let doubt = |s: Spot| s.near as u64 + 30 * (new.when.max(old.when) - s.when) as u64;
    doubt(new) <= doubt(old)
}
#[cfg(test)] mod tests;
