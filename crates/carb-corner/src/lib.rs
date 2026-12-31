//! The app as a small window over all others, while the person does something else: a film, a call, a stopwatch. What it shows
//! there, the app decides: it asks `is`, and puts another page over its own.
//!
//! ```ignore
//! u.page(|p, _| p.corner.is() == Some(true), Msg::Back, |u| { u.text(time).font(40, 48); });
//! ```
//!
//! Where there is none: `is` is `None`.
#![no_std]
carb::sys!(android windows linux);

/// `default()`: a window that does as it is told, for the laws.
#[derive(Default)]
pub struct Corner { live: bool, is: bool }
impl Corner {
    /// The window of this app. Once, where the app starts.
    pub fn open() -> Corner { sys::open(); Corner { live: true, is: false } }
    /// `None`: there is no such thing here. The person takes it back past the app as well.
    pub fn is(&self) -> Option<bool> { if self.live { sys::is() } else { Some(self.is) } }
    /// As wide and as high as this, in units; a phone keeps to the shape, and takes a size of its own. It lets no finger through to the app,
    /// and has buttons of its own to come back by.
    pub fn go(&mut self, wide: u16, high: u16) { self.is = true; if self.live { sys::set(wide.max(1), high.max(1)) } }
    /// As it was.
    pub fn back(&mut self) { self.is = false; if self.live { sys::set(0, 0) } }
}
