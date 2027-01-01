//! The app over the whole screen, without the bars of the system: a film, a game, a clock on the wall.
//!
//! The person may leave it past the app (`Esc` on a computer), so how it is, the system says.
//!
//! ```ignore
//! page.full.set(page.full.is() == Some(false));
//! ```
//!
//! Where there is none: `is` is `None`, as in the browser of an iPhone.
#![no_std]
carb::sys!(android web windows linux);

/// `default()`: a window that does as it is told, for the laws.
#[derive(Default)]
pub struct Full { live: bool, is: bool }
impl Full {
    /// The window of this app. Once, where the app starts.
    pub fn open() -> Full { sys::open(); Full { live: true, is: false } }
    /// `None`: there is no such thing here, as in the browser of an iPhone.
    pub fn is(&self) -> Option<bool> { if self.live { sys::is() } else { Some(self.is) } }
    /// A browser does it only for something the person has just touched.
    pub fn set(&mut self, on: bool) { self.is = on; if self.live { sys::set(on) } }
}
