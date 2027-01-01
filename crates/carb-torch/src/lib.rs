//! The light beside the camera of a phone.
//!
//! ```ignore
//! page.torch.set(page.torch.is_on() == Some(false));
//! ```
//!
//! Where there is none: `is_on` is `None`.
#![no_std]
carb::sys!(android web);

/// `default()`: a light that is not real, for the laws.
#[derive(Default)]
pub struct Torch { live: bool, on: bool }
impl Torch {
    /// The light of this machine. Once, where the app starts.
    pub fn open() -> Torch { sys::open(); Torch { live: true, on: false } }
    /// As it is, whoever has switched it. `None`: there is none, or the app may not have it; and for a moment after the
    /// start, nobody knows yet.
    pub fn is_on(&self) -> Option<bool> { if self.live { sys::is_on() } else { Some(self.on) } }
    /// Switches it.
    pub fn set(&mut self, on: bool) { self.on = on; if self.live { sys::set(on) } }
}
