//! The screen does not go dark while the app shows something that is to be looked at: a recipe, a map, a stopwatch.
//!
//! There is no "begin" and no "stop": it stays lit while something on the screen asks for it, and goes dark as ever as soon as nothing does, or the app is not seen. So no app can forget to let it go.
//!
//! ```ignore
//! u.text(|p, _, t| { t.str(if p.awake.hold() { "Экран не погаснет" } else { "Экран гаснет, как всегда" }); });
//! ```
//!
//! Where there is none: `hold` is `false`; a browser may refuse as well, to spare the battery.
#![no_std]
#[cfg(target_os = "linux")] extern crate alloc;
use carb::{Every, Shown};
use core::sync::atomic::{AtomicBool, Ordering::Relaxed};
carb::sys!(android web windows linux);

/// `default()`: a screen that is always lit, for the laws.
#[derive(Default)]
pub struct Awake { live: bool }
impl Awake {
    /// The screen of this machine. Once, where the app starts.
    pub fn open() -> Awake { sys::open(); Awake { live: true } }
    /// Whatever on the screen reads this keeps it lit. Does the system do so? A browser may refuse, to spare the battery.
    pub fn hold(&self) -> bool {
        if !self.live { return true }
        // it was refused, or taken back: it is wanted still
        if !HELD.load(Relaxed) && TRIED.is_due(3000) { SHOWN.anew() }
        SHOWN.read();
        HELD.load(Relaxed)
    }
}
/// The system does it.
static HELD: AtomicBool = AtomicBool::new(false);
static SHOWN: Shown = Shown::new(sys::work);
static TRIED: Every = Every::new();
