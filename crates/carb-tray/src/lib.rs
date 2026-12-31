//! A sign of the app beside the clock of a computer. While it is there, the window that a person closes is only put away: the
//! app goes on, a press on the sign brings the window back, and the other button of the mouse opens a menu. For what works
//! while nobody looks: something that plays, or waits for others.
//!
//! ```ignore
//! static TRAY: Tray = Tray::new(&[Entry::opens(1, all!(Say.note)), Entry::quiet(2, all!(Say.more))], all!(Say.quit));
//! Page { tray: TRAY.open(), .. }                                    // where the app starts: nothing is there yet
//! self.tray.keep(say.at(), true)                                    // from now on, or no longer; in this language
//! if let Some(1) = self.tray.take() { self.on(Msg::Note) }          // in `fn news`
//! ```
//! The picture is that of the app. A phone and a browser have no such place, and GNOME has none unless the person has given it
//! one: then `has_place` says so, and a closed window ends the app as ever.
//!
//! Where there is none: `has_place` is `false`.
#![cfg_attr(not(test), no_std)]
#![cfg_attr(not(any(windows, target_os = "linux")), expect(dead_code, reason = "a system without a place for it asks for nothing"))]
extern crate alloc;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
carb::sys!(windows linux);

/// A line of the menu. `id`: what the app hears. `names`: in each language of the app.
pub struct Entry { id: u32, names: &'static [&'static str], opens: bool }
impl Entry {
    /// Brings the window along.
    pub const fn opens(id: u32, names: &'static [&'static str]) -> Entry { Entry { id, names, opens: true } }
    /// Does what it says, and the window stays where it is.
    pub const fn quiet(id: u32, names: &'static [&'static str]) -> Entry { Entry { id, names, opens: false } }
}
/// The menu. The last line is always there: a person has to be able to end what has no window.
pub struct Tray { all: &'static [Entry], ends: &'static [&'static str] }
impl Tray {
    /// For a `static`: two with one number do not compile, and neither do more than sixteen or one without a name.
    pub const fn new(all: &'static [Entry], ends: &'static [&'static str]) -> Tray {
        assert!(all.len() <= 16, "nobody reads a longer menu");
        assert!(ends.len() > 0, "the last line has a name");
        let mut i = 0;
        while i < all.len() {
            assert!(all[i].names.len() == ends.len(), "each has a name in every language");
            let mut other = i + 1;
            while other < all.len() { assert!(all[i].id != all[other].id, "two with one number"); other += 1 }
            i += 1;
        }
        Tray { all, ends }
    }
    /// Once, where the app starts: nothing is there yet.
    pub const fn open(&'static self) -> Sign { Sign { all: Some(self) } }
    /// What stands in a line, from 0; past all of the app's it is the last one.
    fn line(&self, i: usize, language: usize) -> &'static str { let n = self.all.get(i).map_or(self.ends, |e| e.names); n.get(language).or(n.first()).copied().unwrap_or("") }
    /// It was pressed. `Some(true)`: the window comes along. `None`: that is no line of the app's.
    fn press(&self, i: usize) -> Option<bool> { let e = self.all.get(i)?; PRESSED.store(e.id + 1, Relaxed); Some(e.opens) }
}
/// The number of the pressed line and one more.
static PRESSED: AtomicU32 = AtomicU32::new(0);
/// `default()`: an app without one, for the laws.
#[derive(Default)]
pub struct Sign { all: Option<&'static Tray> }
impl Sign {
    /// Is it to be there? Said again it costs nothing. `language`: which of the names.
    pub fn keep(&self, language: usize, on: bool) { if let Some(all) = self.all { sys::keep(all, language, on) } }
    /// The number of the line that was pressed; said once.
    pub fn take(&self) -> Option<u32> { self.all.and_then(|_| PRESSED.swap(0, Relaxed).checked_sub(1)) }
    /// This desktop has a place for it, as far as anybody has asked. The app hears it if that changes.
    pub fn has_place(&self) -> bool { self.all.is_none() || sys::has_place() }
}
