//! The screen as bright as what it shows needs: a code that a machine is to read, a lamp, a book in the dark.
//!
//! There is no "begin" and no "stop": it is so while something on the screen asks for it, and as the person has it as soon as
//! nothing does, or the app is not seen. So no app can forget to give it back.
//!
//! ```ignore
//! u.text(|p, _, t| { t.str(if p.bright.hold(100) { "Покажите код кассиру" } else { "Сделайте экран ярче" }); });
//! ```
//!
//! Where there is none: `hold` is `false`. A computer has one brightness for all programs, and a browser lets no page near it.
#![no_std]
use carb::Shown;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
carb::sys!(android);

/// `default()`: a screen that does what it is told, for the laws.
#[derive(Default)]
pub struct Bright { live: bool }
impl Bright {
    /// The screen of this machine. Once, where the app starts.
    pub fn open() -> Bright { sys::open(); Bright { live: true } }
    /// Whatever on the screen reads this has it so bright, of a hundred; of two the last one. Does the system do so? A phone does. A
    /// computer has one brightness for all programs, and the app is not alone there; a browser lets no page near it.
    pub fn hold(&self, percent: u32) -> bool {
        if !self.live { return true }
        let percent = percent.min(100);
        if MUCH.swap(percent, Relaxed) != percent { SHOWN.anew() }
        SHOWN.read();
        SHOWN.works()
    }
}
static MUCH: AtomicU32 = AtomicU32::new(0);
static SHOWN: Shown = Shown::new(|on| sys::work(if on { MUCH.load(Relaxed) as i32 } else { -1 }));
