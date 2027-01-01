//! An address that opens the app, from a page, a letter or a code on a wall: `polygon:note`. In a browser the app has an address
//! already, and what is said stands behind it: `https://…/polygon.html#/note`.
//!
//! ```ignore
//! [package.metadata.carb]                                           // `Cargo.toml`: the first word of all its addresses
//! link = { scheme = ["polygon"] }
//!
//! Page { links: Links::open(carb::link::scheme!()), .. }             // where the app starts
//! while let Some(what) = self.links.take() { self.go(&what) }       // in `fn news`: just what was given to `to`
//! let address = self.links.to("note");                              // to be sent, or made a code
//! ```
//! **Anybody can write such an address**, and a person only sees the app open: so it may show something, and it does not delete,
//! send or pay. Another app may take the same word for itself, so there is nothing secret in it either.
//!
//! Where there is none: nobody comes by an address, and `take` is `None`.
#![cfg_attr(not(test), no_std)]
extern crate alloc;
use alloc::{string::String, vec::Vec};
use carb::{Grow, Last, Once, Out};
carb::sys!(android web windows linux);

static CAME: Last<String> = Last::new();
static SCHEME: Once<&'static str> = Once::new();
/// `default()`: nobody comes by an address, for the laws.
#[derive(Default)]
pub struct Links { scheme: Option<&'static str> }
impl Links {
    /// Once, where the app starts: from then on the system knows the word.
    pub fn open(scheme: &'static str) -> Links { SCHEME.set(scheme); sys::open(scheme); Links { scheme: Some(scheme) } }
    /// What the app was opened with, or was told while it was open; said once. The last one counts.
    pub fn take(&self) -> Option<String> { self.scheme.and_then(|_| CAME.take()) }
    /// The address that opens the app with this, whatever text it is.
    pub fn to(&self, what: &str) -> String { let mut s = self.scheme.map_or_else(|| carb::one(&["app:"]), before); Out(&mut s).plain(what); s }
}
/// What stands before it: the word of the app, and in a browser the address of the page.
#[cfg(target_arch = "wasm32")] use sys::before;
#[cfg(not(target_arch = "wasm32"))] fn before(scheme: &str) -> String { carb::one(&[scheme, ":"]) }
/// What stands behind the first word of an address: any text, with signs in it that an address may not have.
fn behind<'a>(scheme: &str, address: &'a str) -> Option<&'a str> { let (s, what) = address.split_once(':')?; s.eq_ignore_ascii_case(scheme).then_some(what) }
/// Some word, or an address: one of ours is what the app was opened by.
#[cfg_attr(target_arch = "wasm32", expect(dead_code, reason = "a page is told only what stands behind it"))]
fn heard(address: &str) { if let Some(what) = SCHEME.get().and_then(|s| behind(s, address)) { came(what) } }
fn came(what: &str) { CAME.put(read(what)); }
/// What was written by `Out::plain`, back; a sign that is written in no way there is stands for itself.
fn read(what: &str) -> String {
    let (mut all, mut rest) = (Vec::new(), what.as_bytes());
    while let Some((b, after)) = rest.split_first() {
        let two = |b: &[u8]| Some((b.iter().try_fold(0, |n, d| Some(n << 4 | (*d as char).to_digit(16)?))? as u8, after.get(2..)?));
        let (b, after) = if *b == b'%' { after.get(..2).and_then(two).unwrap_or((*b, after)) } else { (*b, after) };
        all.add(b);
        rest = after;
    }
    carb::utf8(&all)
}
/// The word in the `Cargo.toml` of the app this stands in.
#[macro_export]
macro_rules! scheme { () => { const {
    // a part of a text would bring all of it into the program: this one is a text of its own
    const WORD: &str = $crate::scheme(include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml")));
    const OWN: [u8; WORD.len()] = match WORD.as_bytes().first_chunk() { Some(b) => *b, None => panic!() };
    match core::str::from_utf8(&OWN) { Ok(s) => s, Err(_) => panic!() }
} } }
/// The same, of a `Cargo.toml`. A word that some system would not take does not compile.
pub const fn scheme(toml: &str) -> &str {
    let (b, key) = (toml.as_bytes(), b"\nlink = { scheme = [\"");
    let mut at = 0;
    while at + key.len() < b.len() {
        let mut n = 0;
        while n < key.len() && b[at + n] == key[n] { n += 1 }
        if n == key.len() {
            let from = at + n;
            let mut to = from;
            while to < b.len() && b[to] != b'"' { assert!(b[to].is_ascii_lowercase() || to > from && (b[to].is_ascii_digit() || b[to] == b'-'), "the first word of an address: small letters, then also figures and `-`"); to += 1 }
            assert!(to > from + 1, "one letter is a disk");
            return toml.split_at(to).0.split_at(from).1
        }
        at += 1;
    }
    panic!("Cargo.toml has no line that begins with `link = {{ scheme = [\"…\"]`")
}
const _: () = assert!(matches!(scheme("id = \"a\"\nlink = { scheme = [\"poly-7\"] }\n").as_bytes(), b"poly-7"));

#[cfg(test)]
mod tests {
    use super::*;
    /// Whatever text goes into an address comes out of it, and on the way there is no sign that a system, a page or a command line
    /// could take for something else.
    #[test]
    fn what_is_said_comes_as_it_was_said() {
        for what in ["", "note", "Купить молоко, 100 %", "a b\"c'd\\e\n&?#%41", "\u{1f600}/..", "%", "%4", "%zz"] {
            let a = Links { scheme: Some("polygon") }.to(what);
            assert!(a.bytes().all(|b| b.is_ascii_alphanumeric() || b"-._~/%:".contains(&b)), "no address may have such a sign: {a}");
            assert_eq!(behind("polygon", &a).map(read).as_deref(), Some(what), "{a}");
        }
    }
    /// Whoever writes one by hand writes it as they like.
    #[test]
    fn a_strange_one_is_read_and_nothing_falls() {
        for (a, is) in [("POLYGON:x", Some("x")), ("polygon://x", Some("//x")), ("polygon:%", Some("%")), ("polygon:%d0", Some("\u{fffd}")), ("polygon:%+1", Some("%+1")), ("polygon:а%2", Some("а%2")), ("polygons:x", None), ("polygon", None), (":", None)] {
            assert_eq!(behind("polygon", a).map(read).as_deref(), is, "{a}");
        }
    }
    #[test]
    fn nobody_comes_to_the_laws() { came("x"); assert!(Links::default().take().is_none()); assert_eq!(Links { scheme: Some("a") }.take().as_deref(), Some("x")) }
}
