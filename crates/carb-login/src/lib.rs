//! The app begins when the person logs in to the computer. With a sign beside the clock (`carb::tray`) it begins without its
//! window, for nobody has asked for one; without a sign the window comes, as ever.
//!
//! ```ignore
//! Page { login: Login::open(), .. }                                 // where the app starts
//! carb::form::switch(u, .., |p| p.login.is() == Is::On, Msg::Login)  // the answer of the system, not a copy of it
//! Msg::Login => self.login.keep(self.login.is() != Is::On),
//! ```
//! Only the person switches it on: nothing begins by itself because it was opened once. A phone begins no app of its own
//! accord, and a page has no place for it either: then `has_place` says so. What is to come on time comes by a notice.
//!
//! Where there is none: `has_place` is `false`.
#![no_std]
carb::sys!(windows linux);
use core::{cell::Cell, sync::atomic::{AtomicU32, Ordering::Relaxed}};

/// `Refused`: the person has switched it off where the system keeps the list of such programs, and only there it goes on again.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Is { Off, On, Refused }
/// `default()`: a system that hears of nothing and keeps to what it was told, for the laws.
#[derive(Default)]
pub struct Login { live: bool, on: Cell<bool> }
/// When it was asked last, and what it was.
static ASKED: [AtomicU32; 2] = [const { AtomicU32::new(0) }; 2];
impl Login {
    /// Once, where the app starts. If the file of the program lies elsewhere now, that is set right.
    pub fn open() -> Login { sys::open(); Login { live: true, ..Login::default() } }
    /// As the system has it, asked anew once a second at the most: the person may switch it there too.
    pub fn is(&self) -> Is {
        if !self.has_place() { return Is::Off }
        if !self.live { return if self.on.get() { Is::On } else { Is::Off } }
        let ([at, was], now) = (&ASKED, sys::now());
        if at.load(Relaxed) == 0 || now.wrapping_sub(at.load(Relaxed)) > 1000 { was.store(sys::is() as u32, Relaxed); at.store(now.max(1), Relaxed); }
        match was.load(Relaxed) { 0 => Is::Off, 1 => Is::On, _ => Is::Refused }
    }
    /// From now on, or no longer: after a tap of the person.
    pub fn keep(&self, on: bool) { if self.has_place() { if self.live { sys::keep(on); ASKED[0].store(0, Relaxed) } else { self.on.set(on) } } }
    /// This system has such a thing.
    pub fn has_place(&self) -> bool { sys::IS || !self.live }
}
