//! The languages of an app. Its words lie in `lang/` beside its `Cargo.toml`, a file for each language, `lang/ru.toml`:
//!
//! ```toml
//! name = "Русский"                                                                # as its own people call it
//! flag = "by"                                                                     # only if it is to be another one than is usual
//! save = "Сохранить"
//! hello = "Привет, {name}!"
//! tasks = { one = "{n} задача", few = "{n} задачи", many = "{n} задач" }          # by the number {n}
//! invited = { he = "{name} пригласил вас", she = "{name} пригласила вас" }        # by a word the app chooses
//! ```
//!
//! `carb::words::words!()` brings them into the app as a type with a function for each word: `say.save()`, `say.hello(t, "Аня")`,
//! `say.tasks(t, 5)`, `say.invited(t, HeShe::She, "Аня")`. Which plural forms a language has (`one`, `few`, `many`, `other`…) is known,
//! and a wrong one is not compiled; nor is a word that one language has and another has not. A word that the app does not say is a
//! warning, for the words are seen by the app alone, and not by its `tests/`.
//!
//! ```ignore
//! use carb::words::{Speaks, say};
//! mod say { carb::words::words!(); }
//! // what the person has chosen, then what the system speaks; if there is neither, the `language` of Cargo.toml
//! fn say(&self) -> Say { Say::pick(&[self.store.one(Is::language), &self.about.language()]) }
//!
//! u.text(|p, _, t| { t.str(p.say().save()); });
//! u.text(|p, _, t| p.say().tasks(t, p.count()));                      // «5 задач»
//! ```
//!
//! An app of one language has no more of this than its words.
#![no_std]
#![forbid(unsafe_code)]
use carb::{Art, Canvas, Out, Rect, Role, Value};
pub mod flags;
#[cfg(feature = "choice")] mod choice;
#[cfg(feature = "choice")] pub use choice::choice;

/// What a `text` writes, if it is one word of the app and no more: `u.text(say!(save))` is `u.text(|p, _, t| { t.str(p.say().save()); })`.
#[macro_export]
macro_rules! say { ($word:ident) => { |p, _, t| { t.str(p.say().$word()); } } }
/// The same word in every language, for who has to know it before the app runs: `all!(Say.save)` is `&["Сохранить", "Save"]`.
#[macro_export]
macro_rules! all { ($say:ident.$word:ident) => { const {
    const N: usize = <$say as $crate::Speaks>::ALL.len();
    let (mut all, mut i) = ([""; N], 0);
    while i < N { all[i] = <$say as $crate::Speaks>::ALL[i].$word(); i += 1 }
    &{ all }
} } }
/// `Say`, with all the words of the app.
#[macro_export]
macro_rules! words { () => { include!(concat!(env!("OUT_DIR"), "/say.rs")); } }

/// What `Say` of every app is.
pub trait Speaks: Value + PartialEq {
    /// The first one is what is spoken where nobody has asked for another.
    const ALL: &'static [Self];
    /// Which of them it is.
    fn at(self) -> usize;
    /// The name of its file, `ru`.
    fn tag(self) -> &'static str;
    /// How else some systems call it.
    fn also(self) -> &'static [&'static str];
    /// As its own people call it.
    fn name(self) -> &'static str;
    /// The flag beside its name.
    fn flag(self) -> Option<&'static Art>;
    /// The language of the first wish that can be granted. A wish is `ru`, `en-GB`, `zh-Hant-TW`, or empty; a neighbour is better than none.
    fn pick(wishes: &[&str]) -> Self {
        let mut best = Self::ALL[0];
        if Self::ALL.len() == 1 { return best }
        for w in wishes {
            let mut most = 0;
            for l in Self::ALL {
                let n = l.also().iter().fold(near(w, l.tag()), |n, t| n.max(near(w, t)));
                if n > most { (most, best) = (n, *l) }
            }
            if most > 0 { break }
        }
        best
    }
}
/// How many of their parts are the same, from the first one on; and `pt` is nearer to `pt-PT` than `pt-BR` is.
fn near(a: &str, b: &str) -> usize {
    let n = a.split('-').zip(b.split('-')).take_while(|(a, b)| a.eq_ignore_ascii_case(b)).count();
    if n == 0 { 0 } else { 2 * n + (n == b.split('-').count()) as usize }
}

/// A flag with a thin edge: a white one would not be seen on white. Without a flag, only its place.
pub fn flag(f: Option<&'static Art>, r: Rect, c: &mut Canvas) {
    let round = r.h / 5;
    if let Some(f) = f { c.art(f, r, round) }
    c.shape(r, round, (r.h / 21).max(1), Role::Dim, 320)
}

/// What can stand at a `{place}` of a text: letters, a number, or a function that writes.
/// What can stand in a place `{…}` of a sentence.
pub trait Put { /** Writes it. */ fn put(&self, t: &mut Out); }
impl Put for &str { fn put(&self, t: &mut Out) { t.str(self); } }
impl Put for u32 { fn put(&self, t: &mut Out) { t.num(*self); } }
impl<F: Fn(&mut Out)> Put for F { fn put(&self, t: &mut Out) { self(t) } }

/// For `words!`: a text in which the sign 1 is the place of the number, and those from 2 on are the places of the others.
#[doc(hidden)]
pub fn fill(t: &mut Out, text: &str, n: u32, puts: &[&dyn Put]) {
    let mut from = 0;
    for (i, b) in text.bytes().enumerate().filter(|b| b.1 < b'\t') {
        t.str(text.get(from..i).unwrap_or(""));
        from = i + 1;
        if b == 1 { t.num(n); } else if let Some(p) = puts.get((b as usize).wrapping_sub(2)) { p.put(t) }
    }
    t.str(text.get(from..).unwrap_or(""));
}
/// For `words!`: from where to where it is.
#[doc(hidden)]
pub const fn cut(all: &'static str, from: usize, to: usize) -> &'static str {
    match all.split_at_checked(to) { Some((s, _)) => match s.split_at_checked(from) { Some((_, s)) => s, None => "" }, None => "" }
}
#[cfg(test)]
mod tests {
    use super::*;
    extern crate alloc;
    #[derive(Clone, Copy, PartialEq, Debug)]
    struct L(usize);
    const TAGS: [&str; 6] = ["en", "ru", "pt-BR", "pt", "he", "zh-Hant"];
    impl Value for L { fn bits(self) -> u64 { self.0 as u64 } }
    impl Speaks for L {
        const ALL: &'static [L] = &[L(0), L(1), L(2), L(3), L(4), L(5)];
        fn at(self) -> usize { self.0 }
        fn tag(self) -> &'static str { TAGS[self.0] }
        fn also(self) -> &'static [&'static str] { if self.0 == 4 { &["iw"] } else { &[] } }
        fn name(self) -> &'static str { "" }
        fn flag(self) -> Option<&'static Art> { None }
    }
    #[test]
    fn the_first_wish_that_can_be_granted() {
        for (wishes, is) in [
            // what the person has chosen, then what the system speaks
            (["", "ru"], "ru"), (["ru", "en-US"], "ru"), (["", "ru-KZ"], "ru"), (["", "RU"], "ru"),
            // what the app does not speak any more is no wish
            (["kk", "ru-RU"], "ru"), (["kk", "de"], "en"), (["", ""], "en"),
            (["", "pt-BR"], "pt-BR"), (["", "pt-PT"], "pt"), (["", "pt"], "pt"), (["", "iw-IL"], "he"), (["", "zh-Hant-TW"], "zh-Hant"), (["", "zh-Hans-CN"], "zh-Hant"), (["", "r"], "en"),
        ] { assert_eq!(L::pick(&wishes).tag(), is, "{wishes:?}") }
    }
    #[test]
    fn every_place_gets_its_own() {
        let mut to = alloc::string::String::new();
        fill(&mut Out(&mut to), "\u{3}: \u{1} and \u{2}, again \u{1}.", 21, &[&"Anna", &|t: &mut Out| { t.str("<").num(7).str(">"); }]);
        assert_eq!(to, "<7>: 21 and Anna, again 21.");
        for f in flags::ALL { let d = carb::Drawing::art(f, 28, 21); assert!(d.is_solid(), "a flag is seen through") }
    }
}
