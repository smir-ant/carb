//! Shortcuts of the app: what a long press on its icon offers on a phone, and a right press on it in the bar of a computer.
//!
//! ```ignore
//! static ALL: Shortcuts = Shortcuts::new(&LOOK, &[Shortcut::new(1, &["Новая задача"], &PLUS), Shortcut::new(2, &["Сегодня"], &DAY)]);
//! Page { opened: ALL.open(0), .. }                                  // where the app starts
//! if let Some(1) = self.opened.take() { self.on(Msg::Open) }        // in `fn news`
//! ```
//! The system keeps them, so they are there while the app is closed, from its first start on. Whoever has put one of them on
//! the home screen of a phone keeps it when the app gets others: the number stands for what it does. An app of many languages has a name
//! for each: `carb::words::all!(Say.today)`, `ALL.open(say.at())`, and once another one is chosen, `self.opened.speaks(say.at())`.
//!
//! Where there is none: `has_place` is `false`.
#![cfg_attr(not(test), no_std)]
#![cfg_attr(not(any(target_os = "android", windows, target_os = "linux")), expect(dead_code, reason = "a system without a place for them asks for nothing"))]
extern crate alloc;
use carb::{Art, Look, Role};
#[cfg(any(target_os = "android", windows, test))]
use carb::{Drawing, Rect};
carb::sys!(android windows linux);

/// One of them. `id`: what the app hears. `names`: in each language of the app.
pub struct Shortcut { id: u32, names: &'static [&'static str], icon: &'static Art }
impl Shortcut {
    /// `id`: what `take` says when it was chosen, and for ever; `names`: one for each language, or only one.
    pub const fn new(id: u32, names: &'static [&'static str], icon: &'static Art) -> Shortcut { Shortcut { id, names, icon } }
    #[cfg_attr(not(any(target_os = "android", windows, target_os = "linux")), expect(dead_code, reason = "nobody is told"))]
    fn name(&self, language: usize) -> &'static str { self.names.get(language).or(self.names.first()).copied().unwrap_or("") }
}
/// All of them, the most wanted first.
pub struct Shortcuts { look: &'static Look, all: &'static [Shortcut] }
impl Shortcuts {
    /// For a `static`: what some system would not show does not compile. That is more than four, one without a name or with more
    /// than 25 letters, two with one number, and a number above 2 147 483 647.
    pub const fn new(look: &'static Look, all: &'static [Shortcut]) -> Shortcuts {
        assert!(all.len() <= 4, "a phone shows four");
        let mut i = 0;
        while i < all.len() {
            let (names, mut one) = (all[i].names, 0);
            assert!(names.len() > 0 && names.len() == all[0].names.len(), "each has a name in every language");
            while one < names.len() {
                let (name, mut at, mut letters) = (names[one].as_bytes(), 0, 0);
                while at < name.len() { assert!(name[at] >= b' ' && name[at] != b'\\', "a name is one line"); if name[at] & 0xc0 != 0x80 { letters += 1 } at += 1 }
                assert!(letters > 0 && letters <= 25, "a phone cuts a longer name");
                one += 1
            }
            assert!(all[i].id <= i32::MAX as u32, "a phone counts no further");
            let mut other = i + 1;
            while other < all.len() { assert!(all[i].id != all[other].id, "two with one number"); other += 1 }
            i += 1;
        }
        Shortcuts { look, all }
    }
    /// Tells the system of them. Once, where the app starts. `language`: which of their names.
    pub fn open(&'static self, language: usize) -> Opened { sys::open(self, language); Opened { all: Some(self) } }
    /// Of all that is seen of them and done by them: another one of either is another mark.
    fn mark(&self, language: usize) -> u32 {
        let mut m = 0x811c_9dc5u32;
        let mut add = |b: &[u8]| for b in b { m = (m ^ *b as u32).wrapping_mul(0x0100_0193) };
        for c in [Role::Accent, Role::OnAccent] { add(&(self.look.light)(c)) }
        for s in self.all {
            for b in [&s.id.to_le_bytes(), s.name(language).as_bytes(), &s.icon.mark().to_le_bytes()] { add(b) }
        }
        m
    }
    /// The picture of one in the colours of the app by day: the same everywhere, so it stands on a light bar and on a dark one.
    /// `seen`: so much of a side is seen, in hundredths, for a phone cuts its own shape out of a larger one.
    #[cfg(any(target_os = "android", windows, test))]
    fn picture(&self, s: &Shortcut, side: i32, seen: i32) -> Drawing {
        Drawing::new(self.look, false, side, side, |r, c| {
            let part = |n: i32| { let d = side * n / 100; Rect::new((side - d) / 2, (side - d) / 2, d, d) };
            if seen < 100 { c.fill(r, Role::Accent) } else { c.round(r, side / 2, 0, Role::Accent) }
            c.icon(s.icon, part(seen * 6 / 10), Role::OnAccent);
        })
    }
}
/// `default()`: an app that nobody opens by one, for the laws.
#[derive(Default)]
pub struct Opened { all: Option<&'static Shortcuts> }
impl Opened {
    /// The number of the one that was pressed, whether it has opened the app or found it open; said once.
    pub fn take(&self) -> Option<u32> { self.all.and_then(|_| sys::opened()) }
    /// The person has chosen another language: so are they called now.
    pub fn speaks(&self, language: usize) { if let Some(all) = self.all { sys::open(all, language) } }
    /// This system has a place for them. A page in a browser has none.
    pub fn has_place(&self) -> bool { sys::IS || self.all.is_none() }
}

#[cfg(test)]
mod tests {
    use super::*;
    static FACE: carb::Face = carb::Face { font: &carb::Font { spans: &[], letters: &[], step: 1, chances: &[], shapes: &[] }, weight: 0, upem: 1, asc: 1, desc: 0 };
    static LOOK: Look = Look { light: |r| if let Role::Accent = r { [200, 0, 0, 255] } else { [255; 4] }, dark: |_| [0; 4], text: &FACE, bold: &FACE };
    static OTHER: Look = Look { light: |r| if let Role::Accent = r { [201, 0, 0, 255] } else { [255; 4] }, ..LOOK };
    static ICON: Art = carb::art!(2, "M0 0 2 0 2 2 0 2Z");
    static CUT: Art = carb::art!(2, "M0 0 2 0 2 2Z");
    #[allow(dead_code)] pub static NONE: Shortcuts = Shortcuts::new(&LOOK, &[]);
    pub static ALL: Shortcuts = Shortcuts::new(&LOOK, &[Shortcut::new(7, &["Проба ярлыка"], &ICON), Shortcut::new(i32::MAX as u32, &["Второй"], &ICON)]);
    /// Whatever is seen of them, or done by them, is in the mark: else the system keeps the old ones.
    #[test]
    fn another_list_has_another_mark() {
        static SAME: Shortcuts = Shortcuts::new(&LOOK, &[Shortcut::new(7, &["Проба ярлыка"], &ICON), Shortcut::new(i32::MAX as u32, &["Второй"], &ICON)]);
        static OTHERS: [Shortcuts; 6] = [
            Shortcuts::new(&LOOK, &[Shortcut::new(8, &["Проба ярлыка"], &ICON), Shortcut::new(i32::MAX as u32, &["Второй"], &ICON)]),
            Shortcuts::new(&LOOK, &[Shortcut::new(7, &["Проба ярлыкА"], &ICON), Shortcut::new(i32::MAX as u32, &["Второй"], &ICON)]),
            Shortcuts::new(&LOOK, &[Shortcut::new(7, &["Проба ярлыка"], &CUT), Shortcut::new(i32::MAX as u32, &["Второй"], &ICON)]),
            Shortcuts::new(&LOOK, &[Shortcut::new(i32::MAX as u32, &["Второй"], &ICON), Shortcut::new(7, &["Проба ярлыка"], &ICON)]),
            Shortcuts::new(&LOOK, &[Shortcut::new(7, &["Проба ярлыка"], &ICON)]),
            Shortcuts::new(&OTHER, &[Shortcut::new(7, &["Проба ярлыка"], &ICON), Shortcut::new(i32::MAX as u32, &["Второй"], &ICON)]),
        ];
        assert_eq!(ALL.mark(0), SAME.mark(0));
        assert!(OTHERS.iter().all(|o| o.mark(0) != ALL.mark(0)));
        static TWO: Shortcuts = Shortcuts::new(&LOOK, &[Shortcut::new(7, &["Проба", "Trial"], &ICON)]);
        assert_ne!(TWO.mark(0), TWO.mark(1));
        assert_eq!([0, 1, 2].map(|l| TWO.all[0].name(l)), ["Проба", "Trial", "Проба"]);
    }
    /// The sign stands in the middle and is whole within the smallest circle a phone cuts out.
    #[test]
    fn a_sign_is_whole_in_every_shape() {
        for (seen, corner) in [(66, true), (100, false)] {
            let d = ALL.picture(&ALL.all[0], 108, seen);
            let at = |x: i32, y: i32| d.px()[(y * d.w() + x) as usize].to_le_bytes();
            assert_eq!((at(54, 54), at(0, 0)[3] == 255), ([255; 4], corner), "{seen}");
            for (i, p) in d.px().iter().enumerate().filter(|(_, p)| p.to_le_bytes() == [255; 4]) {
                let (x, y) = (i as i32 % 108 * 2 - 107, i as i32 / 108 * 2 - 107);
                assert!(x * x + y * y <= (108 * seen / 100) * (108 * seen / 100), "{p}: {x} {y}");
            }
        }
    }
}
