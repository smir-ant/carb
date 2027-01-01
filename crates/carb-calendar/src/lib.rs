//! Something for the calendar that the person has, whichever that is: the system shows it there, filled in, and the person keeps it
//! or not. The app sees nothing of the calendar, so it asks for no permission, and does not hear what came of it.
//!
//! ```ignore
//! p.calendar.add(&Event { title: "…", day, minute: 9 * 60, minutes: 45, ..Event::default() });
//! ```
//! Android has a word for it. Elsewhere it is a small file of the kind that all calendars read, and the program that the system has
//! for such files opens it; a browser puts it where it puts what it brings.
//!
//! Where there is none: `failed` is `true`.
#![no_std]
#[cfg(test)] extern crate std;
#[cfg(not(target_os = "android"))] extern crate alloc;
#[cfg(any(windows, target_os = "linux", target_arch = "wasm32", test))] mod file;
carb::sys!(android web windows linux);

use core::sync::atomic::{AtomicBool, Ordering::Relaxed};
/// Nothing here opens it.
static FAILED: AtomicBool = AtomicBool::new(false);

/// `day`: days since 1970, `minute`: of this day, both as the clock of the person has them, there and then. Of `minutes` 0, it is all
/// of the day.
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub struct Event<'a> { pub title: &'a str, pub place: &'a str, pub note: &'a str, pub day: u32, pub minute: u32, pub minutes: u32 }
/// `default()`: one that shows nothing to anybody, for the laws.
#[derive(Default)]
pub struct Calendar { live: bool }
impl Calendar {
    /// That of this machine. Once, where the app starts.
    pub fn open() -> Calendar { sys::open(); Calendar { live: true } }
    /// After a tap.
    pub fn add(&self, e: &Event) { if self.live { FAILED.store(false, Relaxed); if !sys::add(e) { FAILED.store(true, Relaxed) } } }
    /// The last one did not open: there is no calendar here. (No page of a browser hears that, and Windows says it itself.)
    pub fn failed(&self) -> bool { self.live && FAILED.load(Relaxed) }
}
