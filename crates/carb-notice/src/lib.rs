//! Notices of the system: now or later, with a picture, with a clock that runs down.
//!
//! ```ignore
//! page.notices.show(&Notice::new(1, "Чай", "Заварился"));
//! page.notices.show(&Notice::new(2, "Врач", "Кабинет 12").at(day, 9 * 60));           // that day at nine, whatever the time zone
//! page.notices.show(&Notice::new(3, "Скидка", "Ещё действует").lasts(1800, "Закончилась").picture(&drawn));             // a clock in a ring
//! page.notices.show(&Notice::new(5, "Подъём", "Семь часов").at(day, 7 * 60).rings());                                   // an alarm clock
//! page.notices.show(&Notice::new(4, "Сборка", "Осталось немного").ring(72, "72 %").ink(0x2E9E5B));
//! ```
//! The system keeps what is still to come, so nothing of the app has to run for it: not after the phone was off, not after
//! the app was closed. Where a system cannot do that (`wait_for_us`), the app is told so. Whether Android is on time is for the app to say,
//! and it is not built before it has said so:
//!
//! ```toml
//! [package.metadata.carb]
//! exact = true            # to the second, for a clock, a timer, a calendar: Google Play asks why. false: the phone sleeps, and what is to
//!                         # come may be late by three quarters of the wait: of an hour by 45 minutes
//! ```
//!
//! Where there is none: `allowed` is `false`.
#![cfg_attr(not(test), no_std)]
#![cfg_attr(not(any(target_os = "android", target_arch = "wasm32", windows, target_os = "linux")), expect(dead_code, reason = "a system it does not know asks for nothing"))]
extern crate alloc;
use carb::Drawing;
carb::sys!(android web windows linux);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum When { /** in so many seconds */ In(u32), /** a day since 1970 and a minute of it, where the person then is */ At(u32, u32) }
/// What is shown. `id` is its name: another one with the same takes its place.
#[derive(Clone, Copy)]
pub struct Notice<'a> { id: u32, title: &'a str, text: &'a str, when: When, lasts: u32, end: &'a str, full: u8, sign: &'a str, rings: bool,
    #[cfg_attr(windows, expect(dead_code, reason = "a bar there has the colour of the system"))] ink: u32,
    picture: Option<&'a Drawing> }
impl<'a> Notice<'a> {
    /// At once. `id`: another one with this number takes its place, and `hide` takes it away.
    pub const fn new(id: u32, title: &'a str, text: &'a str) -> Notice<'a> { Notice { id, title, text, when: When::In(0), lasts: 0, end: "", full: 100, sign: "", rings: false, ink: 0xFF6C_8CFF, picture: None } }
    /// In so many seconds.
    pub const fn after(self, seconds: u32) -> Self { Notice { when: When::In(seconds), ..self } }
    /// On a day (since 1970) at a minute of it, by the clock where the person then is.
    pub const fn at(self, day: u32, minute: u32) -> Self { Notice { when: When::At(day, minute), ..self } }
    /// It counts down so many seconds: on Android in a ring at its side, elsewhere it says until when. Then `end` takes the place of its text, with a sound; empty: it goes away by itself.
    pub const fn lasts(self, seconds: u32, end: &'a str) -> Self { Notice { lasts: seconds, end, ..self } }
    /// It rings until the person answers, as an alarm clock does, also on a phone that is silent or sleeps; one with a clock
    /// rings when that has run out. A phone that was off and on rings before its code is entered, and shows the words after it.
    /// Android and Linux are quiet after ten minutes, and it stays. A browser has no such sound:
    /// there it only waits to be pressed. A computer that sleeps is not woken: it rings when it is awake again.
    pub const fn rings(self) -> Self { Notice { rings: true, ..self } }
    /// A ring at its side with a few signs in it, so many hundredths of it full. Shown anew under the same `id`, it goes on
    /// without a sound. Windows has a bar for that; in a browser it is the icon.
    /// Where not every one shows it, the signs stand in the text too.
    pub const fn ring(self, full: u8, sign: &'a str) -> Self { Notice { full, sign, ..self } }
    /// The colour of the ring, 0xRRGGBB; it stands on light and on dark. Blue without it.
    pub const fn ink(self, rgb: u32) -> Self { Notice { ink: rgb | 0xFF00_0000, ..self } }
    /// With a picture.
    pub const fn picture(self, p: &'a Drawing) -> Self { Notice { picture: Some(p), ..self } }
}
/// A thousand letters of it: more is shown nowhere, and Android ends an app that hands over too much.
fn few(s: &str) -> &str { s.char_indices().nth(1000).and_then(|(i, _)| s.get(..i)).unwrap_or(s) }
#[test]
fn a_text_of_any_length_is_shown() {
    let long = "щ".repeat(1 << 20);
    assert_eq!(["", "щи", &long].map(|s| few(s).chars().count()), [0, 2, 1000], "letters of a notice");
}
/// `default()`: notices nobody sees, for the laws.
#[derive(Default)]
pub struct Notices { live: bool }
impl Notices {
    /// Those of this machine. Once, where the app starts.
    pub fn open() -> Notices { sys::open(); Notices { live: true } }
    /// The first one asks the person whether the app may, and is shown once they said yes.
    pub fn show(&self, n: &Notice<'_>) { if self.live { sys::show(&Notice { title: few(n.title), text: few(n.text), end: few(n.end), sign: few(n.sign), ..*n }) } }
    /// Takes it off the screen, or off the list of what is to come.
    pub fn hide(&self, id: u32) { if self.live { sys::hide(id) } }
    /// The person has tapped this one; said once.
    pub fn opened(&self) -> Option<u32> { if self.live { sys::opened() } else { None } }
    /// The person lets the app show notices.
    pub fn allowed(&self) -> bool { !self.live || sys::allowed() }
    /// Opens the place of the system where the person decides about that.
    pub fn ask(&self) { if self.live { sys::ask() } }
    /// What is to come comes only while the app is open: a browser. A server can do more there.
    pub fn wait_for_us(&self) -> bool { sys::WAIT_FOR_US && self.live }
}
