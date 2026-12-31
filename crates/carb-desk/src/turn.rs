//! What a part does away from the window.
use alloc::{boxed::Box, vec::Vec};
use carb::{Grow, Last};
use core::sync::atomic::{AtomicBool, AtomicU32, Ordering::{Acquire, Relaxed, Release, SeqCst}};

pub type Work = Box<dyn FnOnce() + Send>;
/// One thing after the other, as they were given, on a thread that is there only while there is something to do. The program
/// does not end before.
pub struct Turn(Last<Vec<Work>>);
impl Turn {
    pub const fn new() -> Turn { Turn(Last::new()) }
    /// `aside` does it on a thread, or at once where there is none.
    pub fn add(&'static self, f: Work, aside: fn(Work)) {
        // a list, also an empty one, is there as long as somebody works on it
        let first = self.0.with(|q| { let first = q.is_none(); q.get_or_insert_with(Vec::new).add(f); first });
        if !first { return }
        busy(true);
        aside(Box::new(|| { while let Some(all) = self.next() { for f in all { f() } } busy(false) }))
    }
    fn next(&self) -> Option<Vec<Work>> { self.0.with(|q| { let all = q.take().filter(|q| !q.is_empty()); if all.is_some() { *q = Some(Vec::new()) } all }) }
}

/// A thread that is there as long as something works: never two of them, and whoever begins while it is about to go is not left
/// without one.
pub struct Runs { is: AtomicBool, works: fn() -> bool, does: fn() }
impl Runs {
    /// As long as `works` says so, `does` is done again and again.
    pub const fn new(works: fn() -> bool, does: fn()) -> Runs { Runs { is: AtomicBool::new(false), works, does } }
    /// `thread` begins one. `false`: the system has none for us.
    pub fn go(&'static self, thread: fn(Work) -> bool) -> bool {
        if self.is.swap(true, SeqCst) { return true }
        let on = thread(Box::new(|| loop {
            while (self.works)() { (self.does)() }
            // read and written at once: so it sees all that was there when somebody found it still running
            self.is.swap(false, SeqCst);
            if !(self.works)() || self.is.swap(true, SeqCst) { return }
        }));
        if !on { self.is.store(false, SeqCst) }
        on
    }
}

static BUSY: AtomicU32 = AtomicU32::new(0);
/// One thing more, or one less, that is to be over before the program ends.
pub fn busy(more: bool) { if more { BUSY.fetch_add(1, Relaxed); } else { BUSY.fetch_sub(1, Release); } }
/// Waits for all of that, but not for ever: ten seconds by the clock. A system may sleep longer than it is asked to.
pub fn rest(now: fn() -> u32, moment: impl Fn()) { let from = now(); while BUSY.load(Acquire) > 0 && now().wrapping_sub(from) < 10_000 { moment() } }

/// Whoever comes while the thread is about to go gets another one, and nothing is done twice or out of turn.
#[test]
fn one_after_the_other() {
    static TURN: Turn = Turn::new();
    static SAID: Last<Vec<u32>> = Last::new();
    for i in 0..20_000 {
        TURN.add(Box::new(move || SAID.add(i)), |f| { std::thread::spawn(f); });
        if i % 64 == 0 { std::thread::yield_now() }
    }
    rest(|| 0, || std::thread::sleep(core::time::Duration::from_millis(5)));
    assert!(SAID.take().is_some_and(|s| s.iter().copied().eq(0..20_000)), "all of it, and in turn");
}
/// Something never comes to its end: the program ends without it, and ten seconds are ten, however long the system sleeps.
#[test]
fn nobody_waits_for_ever() {
    static NOW: AtomicU32 = AtomicU32::new(u32::MAX - 3000);
    busy(true);
    rest(|| NOW.load(Relaxed), || { NOW.fetch_add(16, Relaxed); });
    let took = NOW.load(Relaxed).wrapping_sub(u32::MAX - 3000);
    busy(false);
    assert!((10_000..10_100).contains(&took), "it has waited {took} ms");
}
/// Whoever begins finds it at work, however short before it was about to go; and there are never two.
#[test]
fn as_long_as_it_works() {
    static WANTS: AtomicU32 = AtomicU32::new(0);
    static DONE: AtomicU32 = AtomicU32::new(0);
    static IN: AtomicU32 = AtomicU32::new(0);
    static COMES: AtomicBool = AtomicBool::new(true);
    static RUNS: Runs = Runs::new(|| {
        let works = DONE.load(Relaxed) < WANTS.load(Relaxed);
        // it has looked and found nothing more, and that very moment somebody comes
        if !works && COMES.swap(false, SeqCst) { WANTS.fetch_add(1, Relaxed); assert!(RUNS.go(|_| false)) }
        works
    }, || {
        assert_eq!(IN.fetch_add(1, SeqCst), 0, "two at once");
        DONE.fetch_add(1, Relaxed);
        IN.fetch_sub(1, SeqCst);
    });
    let pause = || std::thread::sleep(core::time::Duration::from_micros(50));
    for i in 1..=5000 {
        WANTS.fetch_add(1, Relaxed);
        assert!(RUNS.go(|f| { std::thread::spawn(f); true }));
        for _ in 0..4000 { if DONE.load(Relaxed) > i { break } pause() }
        assert_eq!(DONE.load(Relaxed), i + 1, "it has gone, and nobody came");
        if i % 3 == 0 { pause() }
    }
    static NONE: Runs = Runs::new(|| true, || ());
    assert!(!NONE.go(|_| false) && !NONE.go(|_| false), "there is no thread, and it is said to run");
}
