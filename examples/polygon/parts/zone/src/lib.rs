//! In what zone of time the machine is: `Europe/Moscow`. An example of a part of one's own.
//!
//! ```ignore
//! Page { zone: Zone::open(), .. }                                             // in `start`
//! fn news(&mut self) { if let Some(z) = self.zone.take() { self.at = z } }    // in `impl App for Page`
//! ```
//!
//! Where there is none: `can` is `false`.
#![no_std]
extern crate alloc;
use alloc::string::String;
use carb::Last;
// a file for each system named here, and `none.rs` for the others: there the app hears that there is no such thing
carb::sys!(android web windows);

/// What the system has said, on whatever thread, until the app takes it.
static SAID: Last<String> = Last::new();

/// `default()`: a machine that says nothing, for the laws: they try the app with nothing real behind it.
#[derive(Default)]
pub struct Zone { live: bool }
impl Zone {
    /// Once, where the app starts.
    pub fn open() -> Zone { sys::open(); Zone { live: true } }
    /// This system can say it.
    pub fn can(&self) -> bool { self.live && sys::CAN }
    /// What has come since; the system calls `news` of the app when there is something.
    pub fn take(&self) -> Option<String> { if self.live { SAID.take() } else { None } }
}
