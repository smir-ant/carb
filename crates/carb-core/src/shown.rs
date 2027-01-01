//! What the screen shows, for the parts of a system: what works only while it is shown, and what is to be asked again and when.
//! Every update looks through the whole screen, so after it nobody has to guess who still reads what. A part has no "begin", no
//! "stop" and no clock of its own: there is nothing in it to forget.
use crate::Once;
#[cfg(feature = "shown")] use crate::Last;
use core::sync::atomic::{AtomicBool, AtomicU32, Ordering::Relaxed};

/// Somebody sees the window; it is being looked through just now; how often it has come to the front.
static SEEN: AtomicBool = AtomicBool::new(false);
#[cfg(feature = "shown")] static LOOKS: AtomicBool = AtomicBool::new(false);
static TIMES: AtomicU32 = AtomicU32::new(0);
static VISIT: AtomicU32 = AtomicU32::new(0);
/// The time of the last look, and in how long the next one is wanted.
static NOW: AtomicU32 = AtomicU32::new(0);
static AGAIN: AtomicU32 = AtomicU32::new(NEVER);
pub(crate) const NEVER: u32 = u32::MAX;
/// The clock of the system, once a shell has said it.
static HERE: Once<fn() -> u64> = Once::new();
/// All that were ever read, each knows the one before.
#[cfg(feature = "shown")] static LAST: Last<&'static Shown> = Last::new();

/// `work(true)` begins what the system is to do, and says whether it has begun; `work(false)` ends it.
#[cfg(feature = "shown")] pub struct Shown { read: AtomicBool, works: AtomicBool, /** it could not begin; how often the window had come to the front then */ no: AtomicU32, known: AtomicBool, before: Once<&'static Shown>, work: fn(bool) -> bool, holds: fn() -> bool, stays: bool }
#[cfg(feature = "shown")] impl Shown {
    /// `work`: begins it (`true`) or ends it, and says whether it works.
    pub const fn new(work: fn(bool) -> bool) -> Shown { Shown { read: AtomicBool::new(false), works: AtomicBool::new(false), no: AtomicU32::new(NEVER), known: AtomicBool::new(false), before: Once::new(), work, holds: || false, stays: false } }
    /// While this is so it goes on, though the screen shows it no more: something was begun, and is about to be done. When the
    /// window goes it stops all the same.
    pub const fn holds(mut self, so: fn() -> bool) -> Shown { self.holds = so; self }
    /// Nor does it stop when the window goes: it is about the window, not about who looks at it. Back again, the screen is asked.
    pub const fn stays(mut self) -> Shown { self.stays = true; self }
    /// It works just now.
    pub fn works(&self) -> bool { self.works.load(Relaxed) }
    /// Something on the screen shows it: now it works, if it can, and until the screen is looked through and nobody has read it.
    /// Read from anywhere else, or on a screen that nobody sees, it does not begin. What could not begin is tried again when the
    /// window comes back, or after `anew`.
    pub fn read(&'static self) {
        if !LOOKS.load(Relaxed) { return }
        self.read.store(true, Relaxed);
        if !self.known.swap(true, Relaxed) && let Some(s) = LAST.with(|l| l.replace(self)) { self.before.set(s) }
        let times = TIMES.load(Relaxed);
        // it works before it begins: that may have a thread of its own
        if self.no.load(Relaxed) != times && !self.works.swap(true, Relaxed) && !(self.work)(true) { self.works.store(false, Relaxed); self.no.store(times, Relaxed) }
    }
    /// What is wanted of it has changed: if it works, it begins anew.
    pub fn anew(&self) { self.no.store(NEVER, Relaxed); if self.works() { (self.work)(true); } }
    /// Ends it at once.
    pub fn stop(&self) { if self.works.swap(false, Relaxed) { (self.work)(false); } }
}
#[cfg(feature = "shown")] fn each(f: impl Fn(&Shown)) { let mut next = LAST.with(|l| *l); while let Some(s) = next { f(s); next = s.before.get().copied() } }

/// A shell says whether anybody sees the window; coming back, it lets the app look anew.
#[doc(hidden)] pub fn seen(is: bool) {
    if SEEN.swap(is, Relaxed) == is { return }
    if is { VISIT.fetch_add(1, Relaxed); back() }
    #[cfg(feature = "shown")] if !is { each(|s| if !s.stays { s.stop() }) }
}
/// How often the window has come into sight, 1 the first time: whoever looks at it now may be somebody else than before.
pub fn visit() -> u32 { VISIT.load(Relaxed) }
/// The window is seen.
pub fn is_seen() -> bool { SEEN.load(Relaxed) }
/// Something works because the screen shows it.
#[doc(hidden)] #[cfg(not(feature = "shown"))] pub fn works() -> bool { false }
/// Any of them works.
#[doc(hidden)] #[cfg(feature = "shown")] pub fn works() -> bool { let any = AtomicBool::new(false); each(|s| if s.works() { any.store(true, Relaxed) }); any.into_inner() }
/// The app wakes, though its window does not: whatever is asked now is asked of the system.
#[doc(hidden)] pub fn back() { TIMES.fetch_add(1, Relaxed); }
pub(crate) fn at(now: u32) { NOW.store(now, Relaxed) }
/// `f` looks through the whole screen. Gives in how many milliseconds that is to be done again, though nothing happens until then.
#[doc(hidden)] pub fn look<T>(now: u32, f: impl FnOnce() -> T) -> (T, u32) {
    at(now);
    AGAIN.store(NEVER, Relaxed);
    #[cfg(feature = "shown")] LOOKS.store(is_seen(), Relaxed);
    let t = f();
    #[cfg(feature = "shown")] LOOKS.store(false, Relaxed);
    #[cfg(feature = "shown")] each(|s| if !s.read.swap(false, Relaxed) && !(s.holds)() && !(s.stays && !is_seen()) { s.stop() });
    (t, AGAIN.load(Relaxed))
}
/// What was read just now will be something else in so many milliseconds: if the screen shows it, it is looked at again then.
pub fn again(ms: u32) { AGAIN.fetch_min(ms.max(1), Relaxed); }

/// A shell says how the clock of the system is read: milliseconds since 1970, as the clock on the wall shows them where the person is.
#[doc(hidden)] pub fn clock(here: fn() -> u64) { HERE.set(here) }
fn part(of: u64) -> Option<(u32, u32)> { let ms = HERE.get()?(); Some(((ms / of) as u32, (of - ms % of) as u32)) }
/// So many minutes has a day.
pub const DAY: u32 = 1440;
/// Minutes since 1970 where the person is: `/ DAY` is the date, as in `App::today`, and `% DAY` the time of day. While the screen
/// shows it, it is looked at again with every minute. Without a system, as in the laws, it stands still.
///
/// ```ignore
/// u.text(|_, _, t| { let m = carb::minute() % DAY; t.two(m / 60).str(":").two(m % 60); });
/// ```
pub fn minute() -> u32 { part(60_000).map_or(20_000 * DAY + 754, |(m, left)| { again(left); m }) }
/// The date, and how long it still is so.
pub(crate) fn today() -> Option<(u32, u32)> { part(86_400_000) }

/// What a system has to be asked for, and what may have another answer the next time.
pub struct Every { was: AtomicU32, times: AtomicU32 }
impl Every {
    /// Never yet.
    pub const fn new() -> Every { Every { was: AtomicU32::new(0), times: AtomicU32::new(NEVER) } }
    /// It is to be asked now: so much time has passed since the last time, or the window was away meanwhile.
    pub fn is_due(&self, ms: u32) -> bool {
        let (now, times) = (NOW.load(Relaxed), TIMES.load(Relaxed));
        let due = self.times.swap(times, Relaxed) != times || now.wrapping_sub(self.was.load(Relaxed)) >= ms;
        if due { self.was.store(now, Relaxed) }
        if ms < NEVER { again(ms - now.wrapping_sub(self.was.load(Relaxed)).min(ms)) }
        due
    }
    /// Only the latter: until then nobody can have changed it.
    pub fn is_back(&self) -> bool { self.is_due(NEVER) }
}

/// How a camera or a microphone stands.
#[cfg(feature = "shown")] #[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub enum Stands {
    /// The person was not asked yet, and this system wants that.
    #[default] Nothing,
    /// The question of the system is on the screen, or it begins as soon as somebody wants it.
    Waits,
    /// There is something to see, or to hear.
    Works,
    /// The person has refused, or has switched it off for all apps.
    No,
    /// Another app has it, or it was pulled out; it is tried again until it is there.
    Busy,
    /// The machine has none.
    Cannot,
}
#[cfg(feature = "shown")] impl Stands { /// The person lets it.
    pub fn may(self) -> bool { matches!(self, Stands::Waits | Stands::Works | Stands::Busy) } }

/// What works only while the screen shows it, and only if the person lets it: the camera, the place, whatever looks for a tag.
/// How that stands is a number, the same in the half of every system.
#[cfg(feature = "shown")] pub struct May { is: AtomicU32, every: Every, look: fn(), shown: Shown }
#[cfg(feature = "shown")] impl May {
    /// The person was not asked yet, and this system wants that.
    pub const NOTHING: u32 = 0;
    /// The question of the system is on the screen, or on its way.
    pub const ASKED: u32 = 1;
    /// They let it.
    pub const YES: u32 = 2;
    /// The person has refused.
    pub const NO: u32 = 3;
    /// The machine has nothing of the kind. Whatever is more than this says why it does not go on just now, though it may: that
    /// changes by itself.
    pub const CANNOT: u32 = 4;
    /// Somebody else has it, or it does not go on just now: it is tried again.
    pub const BUSY: u32 = 5;
    /// `look` asks the system and tells it to `is`; `work` as in `Shown`.
    pub const fn new(look: fn(), work: fn(bool) -> bool) -> May { May { is: AtomicU32::new(May::NOTHING), every: Every::new(), look, shown: Shown::new(work) } }
    /// As in `Shown`.
    pub const fn holds(mut self, so: fn() -> bool) -> May { self.shown.holds = so; self }
    fn lets(n: u32) -> bool { n == May::YES || n > May::CANNOT }
    /// How it stands. The person changes it elsewhere, so the system is asked when the window comes back; and now and then while
    /// it matters, for there are switches that lie over the window.
    pub fn how(&self) -> u32 {
        let ms = |n| match n { May::YES => 3000, ..=May::CANNOT => NEVER, _ => 1000 };
        // a question is on its way for a while before it lies over the window: until that is back there is no answer
        if is_seen() && self.every.is_due(ms(self.last())) { (self.look)(); again(ms(self.last())) }
        self.last()
    }
    /// The same for an app, with one that has no other number. `works`: there is something to see or to hear.
    pub fn stands(&self, works: bool) -> Stands {
        match self.how() { May::NOTHING => Stands::Nothing, May::YES if works => Stands::Works, May::ASKED | May::YES => Stands::Waits, May::NO => Stands::No, May::CANNOT => Stands::Cannot, _ => Stands::Busy }
    }
    /// As the system has said it last.
    pub fn last(&self) -> u32 { self.is.load(Relaxed) }
    /// The system says how it stands: one of these numbers.
    pub fn is(&self, n: u32) {
        self.is.store(n, Relaxed);
        if n == May::ASKED { self.every.is_back(); }
        if !May::lets(n) { self.shown.stop() }
    }
    /// Something on the screen shows it: it works, if the person lets it.
    pub fn read(&'static self) { if May::lets(self.how()) { self.shown.read() } }
    /// It works just now.
    pub fn works(&self) -> bool { self.shown.works() }
    /// What is wanted of it has changed: if it works, it begins anew.
    pub fn anew(&self) { self.shown.anew() }
}

#[cfg(all(test, feature = "shown"))]
mod tests {
    extern crate std;
    use super::*;
    use std::{sync::Mutex, vec::Vec};
    /// The statics are one for the whole program, and tests run side by side.
    static ONE: Mutex<()> = Mutex::new(());
    #[test]
    fn it_works_only_while_it_is_shown() {
        let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
        static DONE: Mutex<Vec<(u8, bool)>> = Mutex::new(Vec::new());
        static A: Shown = Shown::new(|on| { DONE.lock().unwrap().push((0, on)); on });
        static B: Shown = Shown::new(|on| { DONE.lock().unwrap().push((1, on)); on });
        static NONE: Shown = Shown::new(|_| false);
        let done = || core::mem::take(&mut *DONE.lock().unwrap());
        let shows = |all: &[&'static Shown]| { look(0, || for s in all { s.read() }); done() };
        seen(false);
        assert!(shows(&[&A]).is_empty(), "nobody sees the window, and it works");
        seen(true);
        A.read();
        assert!(done().is_empty(), "no screen shows it, and it works");
        A.anew();
        assert!(done().is_empty(), "what does not work does not begin anew");
        assert!(!works());
        assert_eq!(shows(&[&A, &A]), [(0, true)], "read twice, begun once");
        assert!(works(), "it works, and nobody is told");
        assert!(shows(&[&A]).is_empty(), "read again, and it goes on");
        A.anew();
        assert_eq!(done(), [(0, true)], "begun anew");
        assert_eq!(shows(&[&A, &B]), [(1, true)]);
        assert_eq!(shows(&[&B]), [(0, false)], "what the screen shows no longer goes on");
        assert_eq!(shows(&[&A]).len(), 2, "one begins, the other ends");
        seen(false);
        assert_eq!(done(), [(0, false)], "nobody sees it any more, and it goes on");
        assert!(shows(&[&A]).is_empty() && !A.works());
        seen(true);
        A.stop();
        assert!(done().is_empty(), "what does not work is not ended");
        assert_eq!(shows(&[&A, &NONE]), [(0, true)]);
        assert!(!NONE.works(), "the system does not let it");
        static ONCE: AtomicU32 = AtomicU32::new(0);
        static NOT_YET: Shown = Shown::new(|on| { if on { ONCE.fetch_add(1, Relaxed); } false });
        for _ in 0..3 { shows(&[&A, &NOT_YET]); }
        assert_eq!(ONCE.load(Relaxed), 1, "what cannot begin is asked for at every look");
        back();
        shows(&[&A, &NOT_YET]);
        NOT_YET.anew();
        shows(&[&A, &NOT_YET]);
        assert_eq!(ONCE.load(Relaxed), 3, "it is never tried again");
        assert_eq!(shows(&[]), [(0, false)]);
        static STAYS: Shown = Shown::new(|on| { DONE.lock().unwrap().push((2, on)); on }).stays();
        assert_eq!(shows(&[&STAYS]), [(2, true)]);
        seen(false);
        assert_eq!(shows(&[&STAYS]), [], "it is about the window, and ends with whoever looked at it");
        assert!(STAYS.works());
        seen(true);
        assert_eq!(shows(&[]), [(2, false)], "back again, no screen shows it, and it goes on");
        seen(false);
    }
    #[test]
    fn it_works_only_while_the_person_lets_it() {
        let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
        static SAYS: AtomicU32 = AtomicU32::new(May::NOTHING);
        static ASKS: AtomicU32 = AtomicU32::new(0);
        static M: May = May::new(|| { ASKS.fetch_add(1, Relaxed); M.is(SAYS.load(Relaxed)) }, |on| on);
        let shows = |now: u32| { let (_, wake) = look(now, || M.read()); (M.works(), ASKS.swap(0, Relaxed), wake) };
        seen(false);
        assert_eq!(shows(0), (false, 0, NEVER), "a system is asked for a window that nobody sees");
        seen(true);
        assert_eq!(shows(0), (false, 1, NEVER));
        assert_eq!(shows(9000), (false, 0, NEVER), "nobody was asked, and it looks for an answer");
        SAYS.store(May::NO, Relaxed);
        back();
        M.is(May::ASKED);
        assert_eq!(shows(19_000), (false, 0, NEVER), "the question is not over the window yet, and it is taken for a no");
        SAYS.store(May::YES, Relaxed);
        seen(false);
        assert_eq!(shows(9000).1, 0, "an answer while the question is on the screen");
        seen(true);
        // it was asked how it stands before it could be known that it may
        assert_eq!(shows(9000), (true, 1, 3000));
        assert_eq!(shows(9010), (true, 0, 2990));
        for (n, works, wake) in [(7, true, 1000), (May::NO, false, NEVER), (May::CANNOT, false, NEVER)] {
            SAYS.store(n, Relaxed);
            back();
            look(20_000, || M.read());
            assert_eq!((M.works(), look(20_000, || M.read()).1), (works, wake), "{n}");
        }
        // a no is heard at once, and not only when the screen is looked through again
        SAYS.store(May::YES, Relaxed);
        back();
        assert!(shows(20_000).0);
        M.is(May::YES);
        assert!(M.works());
        M.is(May::NO);
        assert!(!M.works(), "the person has said no, and it goes on");
        seen(false);
        // what an app is told of it
        for (n, there, not, may) in [(May::NOTHING, Stands::Nothing, Stands::Nothing, false), (May::ASKED, Stands::Waits, Stands::Waits, true), (May::YES, Stands::Works, Stands::Waits, true),
            (May::NO, Stands::No, Stands::No, false), (May::CANNOT, Stands::Cannot, Stands::Cannot, false), (May::BUSY, Stands::Busy, Stands::Busy, true), (9, Stands::Busy, Stands::Busy, true)] {
            M.is(n);
            assert_eq!((M.stands(true), M.stands(false), M.stands(false).may(), M.stands(true).may()), (there, not, may, may), "{n}");
        }
    }
    #[test]
    fn what_changes_is_asked_again_in_time() {
        let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
        let (e, b) = (Every::new(), Every::new());
        let shows = |now: u32| look(now, || (e.is_due(5000), b.is_back()));
        let from = u32::MAX - 6000;
        assert_eq!(shows(from), ((true, true), 5000), "the first time");
        assert_eq!(shows(from.wrapping_add(2000)), ((false, false), 3000), "and then not at every look");
        assert_eq!(shows(from.wrapping_add(7000)), ((true, false), 5000), "over the end of the clock");
        seen(true);
        assert_eq!(shows(from.wrapping_add(7001)), ((true, true), 5000), "the window has come back");
        assert_eq!(shows(from.wrapping_add(12_000)).0.0, false);
        assert_eq!(shows(from.wrapping_add(12_001)), ((true, false), 5000), "that time has just passed");
        assert_eq!(look(0, || ()).1, NEVER, "nothing on the screen changes by itself, and it is looked at");
        assert_eq!(look(0, || { again(70); again(0); again(9) }).1, 1, "the first of all");
        seen(false);
    }
    #[test]
    fn what_shows_the_time_is_looked_at_with_every_minute() {
        let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
        assert_eq!(look(0, minute), (20_000 * DAY + 754, NEVER), "without a system it stands still");
        // the hundredth day, 23:59:18.750
        clock(|| (100 * DAY as u64 + 1439) * 60_000 + 18_750);
        assert_eq!(look(0, minute), (100 * DAY + 1439, 41_250), "the minute, and how long it still is so");
        assert_eq!(today(), Some((100, 41_250)), "the date, and how long it still is so");
    }
}
