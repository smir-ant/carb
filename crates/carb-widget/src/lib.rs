//! A screen of the app on the home screen of a phone.
//!
//! ```ignore
//! fn widget(u: &mut Build<Page, (), Msg>) { u.text(|p, _, t| { t.str(&p.note); }); }
//! fn news(&mut self) { self.widget.paint(self, widget, |m| matches!(m, Msg::Edit(_))) }     // in `impl App for Page`
//! ```
//! It is written as any other screen and painted by the same code, for every size the person gives it, in the light and in
//! the dark. What has a `tap` answers there too: its message comes to `update`, and nothing opens, unless `paint` is told that
//! this message wants a window. The first `scroll` or `list` moves under a finger; a `clock` stands beside it, not in it. Nobody can
//! write on a home screen: a tap on what looks like a field opens a `sheet`. Then only that is seen, over the home screen, and
//! where it closes the person is there again; what opens no sheet opens the app.
//! Of what moves there as much as forty rows can be seen: no home screen takes a list without an end. Then it says that there is
//! more, and a tap on that opens the app.
//! The system asks for it when it was put there, got another size, when the window was left, at midnight, when a
//! notice has come: also while the app is closed, it is then started without a window. How many cells it takes is in
//! `[package.metadata.carb.widget]` of the app: `cells = [2, 2]`, `least = [1, 1]`, `most = [5, 4]`.
//!
//! Where there is none: `has_place` is `false`.
#![no_std]
#[cfg(any(target_os = "android", test))] extern crate alloc;
#[cfg(any(target_os = "android", test))] mod slots;
use carb::{App, Build, Made, Role, Value};
carb::sys!(android);

/// `default()`: a widget nobody has put anywhere, for the laws.
#[derive(Default, Clone, Copy)]
pub struct Widget { live: bool }
impl Widget {
    /// Once, where the app starts.
    pub fn open() -> Widget { sys::open(); Widget { live: true } }
    /// Paints what the system is waiting for, and does what was tapped there; nothing, most of the time. `opens`: this message
    /// wants the window.
    pub fn paint<A: App>(self, app: &mut A, screen: fn(&mut Build<A, (), A::Msg>), opens: fn(A::Msg) -> bool) { if self.live { sys::paint(app, screen, opens) } }
    /// Offers the person to put it on the home screen. `false`: there is no place for it here.
    pub fn offer(self) -> bool { self.live && sys::offer() }
    /// This system has a place for it. The laws see what the app shows where it has.
    pub fn has_place(self) -> bool { sys::IS || !self.live }
}
/// Seconds since 1970. `To`: counts down to it and stands at zero from then on; `From`: counts up.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Clock { To(u32), From(u32) }
impl Value for Clock { fn bits(self) -> u64 { match self { Clock::To(at) => (at, true).bits(), Clock::From(at) => (at, false).bits() } } }
/// A clock that runs by itself: the system counts, the app sleeps. One in a widget.
pub fn clock<S: 'static, M: Copy + PartialEq + 'static>(u: &mut Build<S, (), M>, w: i16, h: i16, at: fn(&S, ()) -> Clock, ink: Role) -> Made<'_, S, (), M> {
    u.draw_with(w, h, move |s, k| (at(s, k), ink), |(v, ink), r, c| sys::clock(v, r, c, ink))
}
