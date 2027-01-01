//! What machine this is, and how it is just now. Nothing here tells one machine or one person from another: no number of the
//! device, no name of it or of who uses it.
//!
//! ```ignore
//! let m = page.about.machine();                      // `m.model`, `m.system`, `m.version`
//! u.when(|p, _| p.about.net() == Net::Counted, |u| small(u, "Большой файл подождёт до Wi-Fi"));
//! ```
//!
//! Where there is none: what a system does not say is empty, 0 or `None`, as `battery` of a computer without one, and never a guess: a browser says
//! very little.
#![no_std]
extern crate alloc;
#[cfg(test)] extern crate std;
use carb::{Every, Once};
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
carb::sys!(android web windows linux);

/// What does not change while the app runs.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Machine {
    /** `samsung`, `LENOVO` */ pub maker: &'static str, /** `SM-A525F` */ pub model: &'static str,
    /** `Android`, `Windows`, `Debian GNU/Linux` */ pub system: &'static str, /** `16`, `11` */ pub version: &'static str,
    /** processors a program may use */ pub cores: u32, /** MiB; a browser rounds it a lot */ pub memory: u32,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
/// What feeds the machine.
pub struct Battery { /** how full */ pub percent: u8, /** the machine is fed from outside, whether the battery still takes of it or not */ pub fed: bool }
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
/// How the machine is in the net.
pub enum Net {
    /// There is none.
    #[default] No,
    /// There is one. What it costs, the system does not say.
    Yes,
    /// There is one, and nobody counts.
    Free,
    /// The person pays by the amount.
    Counted,
}
/// A language as `ru`, `en-GB`, `zh-Hant-TW`; a `&str` wherever one is wanted. Empty: nobody has said.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Language([u8; 16]);
impl core::ops::Deref for Language { type Target = str; fn deref(&self) -> &str { core::str::from_utf8(self.0.split(|b| *b == 0).next().unwrap_or(&[])).unwrap_or("") } }

/// `default()`: a machine that is not real, for the laws.
#[derive(Default)]
pub struct About { live: bool }
impl About {
    /// This machine. Once, where the app starts.
    pub fn open() -> About { sys::open(); About { live: true } }
    /// In a browser it is empty for a moment after the start.
    pub fn machine(&self) -> Machine {
        if !self.live { return Machine { maker: "carb", model: "One", system: "Android", version: "16", cores: 8, memory: 8192 } }
        if KNOWN.get().is_none() { sys::machine() }
        KNOWN.get().copied().unwrap_or(Machine { maker: "", model: "", system: "", version: "", cores: 0, memory: 0 })
    }
    /// What the person reads first, of all languages.
    pub fn language(&self) -> Language {
        if !self.live { return tag("en-GB") }
        // to choose another one the person leaves the app
        if WORDS.is_back() && !cfg!(test) { sys::language() }
        let (mut all, halves) = ([0; 16], LANGUAGE.each_ref().map(|h| h.load(Relaxed).to_le_bytes()));
        all.iter_mut().zip(halves.iter().flatten()).for_each(|(a, b)| *a = *b);
        Language(all)
    }
    /// `None`: there is none, or nobody says.
    pub fn battery(&self) -> Option<Battery> {
        if !self.live { return Some(Battery { percent: 80, fed: false }) }
        looks();
        let b = BATTERY.load(Relaxed);
        (b != NONE).then_some(Battery { percent: (b >> 1) as u8, fed: b & 1 != 0 })
    }
    /// How it is just now; the screen is asked again when that changes.
    pub fn net(&self) -> Net { if self.live { looks(); match NET.load(Relaxed) { 1 => Net::Yes, 2 => Net::Free, 3 => Net::Counted, _ => Net::No } } else { Net::Free } }
    /// MiB the app may still write where it keeps things.
    pub fn free(&self) -> Option<u32> { if self.live { looks(); Some(FREE.load(Relaxed)).filter(|n| *n != NONE) } else { Some(16_384) } }
}

const NONE: u32 = u32::MAX;
static KNOWN: Once<Machine> = Once::new();
static LANGUAGE: [AtomicU64; 2] = [const { AtomicU64::new(0) }; 2];
static BATTERY: AtomicU32 = AtomicU32::new(NONE);
static NET: AtomicU32 = AtomicU32::new(0);
static FREE: AtomicU32 = AtomicU32::new(NONE);
static WORDS: Every = Every::new();
static NOW: Every = Every::new();
/// Whoever reads how it is wants to know how it goes on. In the tests no system is asked.
fn looks() { if NOW.is_due(5000) && !cfg!(test) { sys::look() } }

/// The system says what machine it is on; in this order: maker, model, system, version.
#[allow(dead_code)]
fn known(words: [&str; 4], cores: u32, memory: u64) {
    // one line for as long as the program runs
    let [maker, model, system, version] = words.map(|w| &*carb::own(name(w)).leak());
    KNOWN.set(Machine { maker, model, system, version, cores, memory: mib(memory) });
}
/// Who builds a computer at home, or cheaply, leaves the words of the maker of its board: they name nobody.
fn name(s: &str) -> &str {
    let s = s.trim();
    let nobody = ["system manufacturer", "system product name", "system version", "default string", "not applicable", "not specified", "undefined", "unknown", "o.e.m.", "oem", "none", "n/a"];
    if s.as_bytes().get(..12).is_some_and(|h| h.eq_ignore_ascii_case(b"to be filled")) || nobody.iter().any(|n| s.eq_ignore_ascii_case(n)) { "" } else { s }
}
#[allow(dead_code)]
fn speaks(s: &str) {
    let tag = tag(s).0;
    for (to, half) in LANGUAGE.iter().zip(tag.as_chunks::<8>().0) { to.store(u64::from_le_bytes(*half), Relaxed) }
}
/// Of `en_GB.UTF-8`, `ca-ES-valencia`, `de-DE-u-co-phonebk`: which language, in which letters, of which country. What else a
/// system hangs on it is about other things.
fn tag(s: &str) -> Language {
    let (mut all, mut n) = ([0; 16], 0);
    for (i, w) in s.split(['.', '@']).next().unwrap_or("").split(['-', '_']).enumerate() {
        let fits = w.len() > 1 && w.len() <= 8 && w.bytes().all(|b| b.is_ascii_alphanumeric()) && n + w.len() < 16 && !(i == 0 && w == "POSIX");
        if !fits { break }
        let from = if i > 0 { "-" } else { "" };
        for b in from.bytes().chain(w.bytes()) { if let Some(to) = all.get_mut(n) { *to = b } n += 1 }
    }
    Language(all)
}
#[allow(dead_code)] fn mib(bytes: u64) -> u32 { (bytes >> 20).min(NONE as u64 - 1) as u32 }
#[allow(dead_code)] fn power(b: Option<(u32, bool)>) { BATTERY.store(b.map_or(NONE, |(percent, fed)| percent.min(100) << 1 | fed as u32), Relaxed) }
#[allow(dead_code)] fn on(n: Net) { NET.store(n as u32, Relaxed) }
#[allow(dead_code)] fn room(bytes: Option<u64>) { FREE.store(bytes.map_or(NONE, mib), Relaxed) }
#[cfg(test)] mod tests;
