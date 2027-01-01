//! Is it the owner who holds the machine? The system asks for a finger, a face or the code of the screen, whatever it has,
//! and the app hears only the answer. It holds until the window goes out of sight: whoever comes back may be a stranger. It keeps a stranger from looking; it does not encrypt what the app keeps.
//!
//! ```ignore
//! page.lock.ask("Показать записи");      // and later, on the screen or in `news`:
//! if page.lock.said() == Said::Yes { … }
//! ```
//!
//! Where there is none: `said` is `Cannot`: neither a finger nor a code is asked for here.
#![no_std]
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
carb::sys!(android web windows);

#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
/// What the system has answered.
pub enum Said {
    /// Nobody was asked yet.
    #[default] Nothing,
    /// The question of the system is on the screen.
    Waits,
    Yes,
    /// It was not, or the person has turned away.
    No,
    /// The machine has nothing to know its owner by: no finger, no code.
    Cannot,
}
/// `default()`: a lock that never answers, for the laws.
#[derive(Default)]
pub struct Lock { live: bool, said: Said }
impl Lock {
    /// The lock of this machine. Once, where the app starts.
    pub fn open() -> Lock { sys::open(); Lock { live: true, said: Said::Nothing } }
    /// `why`: what opens when it is the owner, one line.
    pub fn ask(&mut self, why: &str) { self.said = Said::Waits; if self.live { asks(|| sys::ask(why)) } }
    /// The answer to the last question.
    pub fn said(&self) -> Said {
        if !self.live { return self.said }
        let is = SAID.load(Relaxed);
        // the window of the system may have hidden ours while the owner answered: what counts is the visit that first sees the yes
        let (now, was) = (carb::visit(), VISIT.load(Relaxed));
        if is != YES { VISIT.store(0, Relaxed) } else if was == 0 { VISIT.store(now, Relaxed) } else if was != now { SAID.store(0, Relaxed); return Said::Nothing }
        match is { WAITS => Said::Waits, YES => Said::Yes, NO => Said::No, CANNOT => Said::Cannot, _ => Said::Nothing }
    }
}
/// How it stands, for every system: what `ask` gives, and what `SAID` is told later.
const WAITS: u32 = 1;
const YES: u32 = 2;
const NO: u32 = 3;
const CANNOT: u32 = 4;
static SAID: AtomicU32 = AtomicU32::new(0);
/// The answer may be there before the question has come back, from another thread: then it stands.
fn asks(ask: impl FnOnce() -> u32) { SAID.store(WAITS, Relaxed); let is = ask(); if is != WAITS { SAID.store(is, Relaxed) } }
/// In which visit the yes was seen first; 0: in none yet.
static VISIT: AtomicU32 = AtomicU32::new(0);
#[test]
fn a_yes_is_over_when_the_window_was_away() {
    let l = Lock { live: true, said: Said::Nothing };
    carb::seen(true);
    SAID.store(YES, Relaxed);
    // the window of the system lay over ours
    carb::seen(false);
    carb::seen(true);
    assert_eq!([l.said(), l.said()], [Said::Yes; 2]);
    carb::seen(false);
    carb::seen(true);
    assert_eq!([l.said(), l.said()], [Said::Nothing; 2], "whoever comes back sees what only the owner may");
    SAID.store(NO, Relaxed);
    assert_eq!(l.said(), Said::No);
    asks(|| { SAID.store(CANNOT, Relaxed); WAITS });
    assert_eq!(l.said(), Said::Cannot, "the answer was there at once");
}
