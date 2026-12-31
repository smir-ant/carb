//! Out of the app: the system's own sheet for a text or a file, and the program an address is for.
//!
//! ```ignore
//! page.share.text("…");
//! page.share.file("card.png", "image/png", &bytes);
//! page.share.show("https://…");       // or mailto:, tel:, sms:, geo:55.75,37.61?z=15
//! ```
//! In a browser each of these has to come of a tap.
//!
//! Where there is none: `can` is `false`.
#![cfg_attr(not(test), no_std)]
extern crate alloc;
use core::sync::atomic::{AtomicBool, Ordering::Relaxed};
mod address;
// a name of a file has one rule
carb::sys!(android web windows linux);
static FAILED: AtomicBool = AtomicBool::new(false);

/// `default()`: a sheet that takes everything and shows nothing, for the laws.
#[derive(Default)]
pub struct Share { live: bool }
impl Share {
    /// That of this machine. Once, where the app starts.
    pub fn open() -> Share { sys::open(); Share { live: true } }
    /// There is a sheet here. Linux has none, nor has Firefox on a desktop: there an app offers to save the file, or to copy the
    /// text.
    pub fn can(&self) -> bool { !self.live || sys::can() }
    /// A text to whoever the person chooses.
    pub fn text(&self, text: &str) { if self.live && sys::can() { sys::text(text) } }
    /// Others see it by this name. `kind`: such as `image/png`.
    pub fn file(&self, name: &str, kind: &str, bytes: &[u8]) { if self.live && sys::can() { sys::file(&carb::named(name), kind, bytes) } }
    /// Opens the program for an address. A place is a page with a map where no program shows places.
    pub fn show(&self, address: &str) {
        if !self.live { return }
        FAILED.store(false, Relaxed);
        if !address::address(address).is_some_and(|(a, map)| sys::show(a, map)) { FAILED.store(true, Relaxed) }
    }
    /// The last address did not open: it is none of the six kinds, and nothing else is ever opened; or longer than 16 KB; or
    /// there is no program for it here. (No page of a browser hears that, and Windows says it itself.)
    pub fn failed(&self) -> bool { self.live && FAILED.load(Relaxed) }
}
#[test]
fn a_sheet_for_the_laws_opens_nothing() {
    let s = Share::default();
    s.text("a");
    s.file("a", "b", &[1]);
    s.show("file:///a");
    assert!(s.can() && !s.failed());
}
