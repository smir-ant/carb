//! The page stands upright or lies on its side, whatever way the phone is held: a film, a game, a piano; or it stays as it is,
//! for whoever reads lying down.
//!
//! There is no "begin" and no "stop": it is so while something on the screen asks for it, and turns with the phone as soon as
//! nothing does.
//!
//! ```ignore
//! u.when(|p, _| p.turn.hold(Way::Wide), film);
//! ```
//!
//! Where there is none: `hold` is `false`, and the page stands as the window does.
#![no_std]
use carb::Shown;
use core::sync::atomic::{AtomicBool, AtomicU32, Ordering::Relaxed};
carb::sys!(android web);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
/// How the page stands.
pub enum Way { /** upright, on whichever end */ Tall, /** on its side, on whichever */ Wide, /** as it is now */ Still }
/// `default()`: a phone that does as it is told, for the laws.
#[derive(Default)]
pub struct Turn { live: bool }
impl Turn {
    /// The screen of this machine. Once, where the app starts.
    pub fn open() -> Turn { sys::open(); Turn { live: true } }
    /// Whatever on the screen reads this has the page so; of two the last one. Does the system do so? A browser does on a phone, and only
    /// for a page over the whole screen. Android has the last word where there is room: on a tablet, and where two apps share the
    /// screen, the page is as it is.
    pub fn hold(&self, way: Way) -> bool {
        if !self.live { return true }
        if WAY.swap(way as u32, Relaxed) != way as u32 { SHOWN.anew() }
        SHOWN.read();
        HELD.load(Relaxed)
    }
}
static WAY: AtomicU32 = AtomicU32::new(0);
/// The system does it.
static HELD: AtomicBool = AtomicBool::new(false);
/// It stays when the window goes: a page that turned under every question of the system would turn back after it.
static SHOWN: Shown = Shown::new(|on| { sys::work(if on { WAY.load(Relaxed) } else { FREE }); true }).stays();
/// As the person turns it.
const FREE: u32 = 3;
