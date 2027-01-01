//! How many steps the person has made with this phone since it was switched on. The phone counts by itself, whether the app runs
//! or not, and there is no "begin" and no "stop": it tells while something on the screen reads it. Whoever wants those of a day
//! keeps the number the day began with.
//!
//! ```ignore
//! if let Said::Is(n) = page.steps.said() { t.num(n); }
//! u.when(|p, _| matches!(p.steps.said(), Said::Nothing | Said::No), |u| button(u, "Считать", Msg::Walk));      // `steps.ask()`
//! ```
//!
//! Where there is none: `said` is `Cannot`.
#![no_std]
use carb::May;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
carb::sys!(android);

#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
/// How it stands.
pub enum Said {
    /// The person was not asked yet: `ask`.
    #[default] Nothing,
    /// The question of the system is on the screen, or the counter has not spoken yet.
    Waits,
    Is(u32),
    /// The person has refused.
    No,
    /// The machine has no such thing.
    Cannot,
}
/// `default()`: a counter that is not real and stands at a thousand once it is asked, for the laws.
#[derive(Default)]
pub struct Steps { live: bool, asked: bool }
impl Steps {
    /// That of this phone. Once, where the app starts.
    pub fn open() -> Steps { sys::open(); Steps { live: true, asked: false } }
    /// Who reads this wants to know it, and the phone tells.
    pub fn said(&self) -> Said {
        if !self.live { return if self.asked { Said::Is(1000) } else { Said::Nothing } }
        MAY.read();
        match (MAY.how(), COUNT.load(Relaxed)) { (May::NOTHING, _) => Said::Nothing, (May::YES, 1..) => Said::Is(COUNT.load(Relaxed) - 1), (May::ASKED | May::YES, _) => Said::Waits, (May::NO, _) => Said::No, _ => Said::Cannot }
    }
    /// Asks the person, by the question of the system; after a tap.
    pub fn ask(&mut self) { self.asked = true; if self.live { sys::ask() } }
}
static MAY: May = May::new(|| sys::look(), |on| sys::work(on));
/// So many, and one more; 0: it has not spoken yet.
static COUNT: AtomicU32 = AtomicU32::new(0);
#[cfg_attr(not(target_os = "android"), allow(dead_code))]
fn counted(n: u32) { COUNT.store(n.saturating_add(1), Relaxed) }
