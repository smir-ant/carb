//! A button of the app in the shade of Android: what a person pulls down from above, where the light and the net are switched.
//!
//! ```ignore
//! Page { tile: Tile::open(), .. }                                   // where the app starts
//! self.tile.keep(say.stopwatch(), Does::Is(self.runs()))            // in `fn news`: the system asks each time it is seen
//! if self.tile.take() { self.on(Msg::Watch) }                   // before that: it was pressed
//! ```
//! It does its work with the app closed, or brings a window along: only what lies over the page, if there is such a thing, and
//! the page itself if there is none. The person puts it there, or says yes to `offer`. It has the sign of the app, white.
//!
//! Where there is none: `has_place` is `false`.
#![no_std]
carb::sys!(android);

/// What a press on it does. `Is`: something is switched, and the tile is lit while it is on; that needs no window, and a phone
/// that is locked does it for anybody. `Opens`: the window comes, once the phone is unlocked.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Does { Is(bool), Opens }
/// `default()`: nobody presses it, for the laws.
#[derive(Default)]
pub struct Tile { live: bool }
impl Tile {
    /// Once, where the app starts.
    pub fn open() -> Tile { sys::open(); Tile { live: true } }
    /// So is it called and seen from now on. Said again it costs nothing.
    pub fn keep(&self, name: &str, does: Does) { if self.live { sys::keep(name, does) } }
    /// It was pressed; said once.
    pub fn take(&self) -> bool { self.live && sys::take() }
    /// Asks the person whether to put it there. `false`: this system has no such question (Android has it since 13).
    pub fn offer(&self) -> bool { self.live && sys::offer() }
    /// The system lets an app ask whether the person wants it: Android 13 and later.
    pub fn can_offer(&self) -> bool { !self.live || sys::can_offer() }
    /// Android has a place for it, and nothing else.
    pub fn has_place(&self) -> bool { sys::IS || !self.live }
}
