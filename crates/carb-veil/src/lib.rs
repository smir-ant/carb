//! Nobody takes a picture of what the window shows: a password, a code that opens something, a letter that is nobody's
//! business. Not the person by mistake, not another program, not whoever looks at the screen from afar during a call; and the list of the last
//! apps shows an empty page.
//!
//! There is no "begin" and no "stop": it is so while something on the screen asks for it.
//!
//! ```ignore
//! u.text(|p, _, t| { if p.veil.hold() { t.str(&p.secret); } });
//! ```
//!
//! Where there is none: `hold` is `false`, and the app decides whether to show it at all.
#![no_std]
use carb::Shown;
carb::sys!(android windows);

/// `default()`: a window that hides itself, for the laws.
#[derive(Default)]
pub struct Veil { live: bool }
impl Veil {
    /// The window of this app. Once, where the app starts.
    pub fn open() -> Veil { sys::open(); Veil { live: true } }
    /// Whatever on the screen reads this is in no picture of it. Does the system do so? Android and Windows do; a browser and
    /// the desktops of Linux have no word for it, and there the app decides whether to show it at all.
    pub fn hold(&self) -> bool { if !self.live { return true } SHOWN.read(); SHOWN.works() }
}
/// It stays when the window goes: that is when the system takes a picture for its list.
static SHOWN: Shown = Shown::new(sys::work).stays();
