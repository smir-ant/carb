//! A tag held to a phone: a sticker, a card, a key ring.
//!
//! There is no "begin" and no "stop": the phone looks for a tag while something on the screen reads `said`, and never while
//! the app is not seen. A computer has nothing to hold a tag to, and says so.
//!
//! ```ignore
//! u.text(|p, _, t| { t.str(if p.nfc.said() == Said::Waits { "Поднесите метку" } else { "" }); });
//! fn news(&mut self) { if let Some(tag) = self.nfc.held() { self.tag = Some(tag) } }      // in `impl App for Page`
//! page.nfc.write(Some(Note::Address(link)));                                         // onto the next one
//! ```
//!
//! Where there is none: `can` is `false`.
#![no_std]
extern crate alloc;
#[cfg(test)] extern crate std;
use alloc::{string::String, vec::Vec};
use carb::{Grow, Last, May, gather};
#[cfg_attr(not(any(test, target_os = "android")), allow(dead_code))]
mod ndef;
carb::sys!(android web);

/// What can stand on a tag.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Note { Text(String), /** `https://…`, `tel:…`, whatever has such a beginning */ Address(String) }
/// What a thing is that was held to the phone. That can be said of every one; what is inside most of them keep to themselves.
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub enum Kind {
    /** a sticker or a key ring, made to be written on */ Sticker, /** Mifare Classic: keys of doors and passes. It is read and never written on */ Key,
    /** a bank card, a passport, another phone */ Card, /** FeliCa, of Japan */ Felica, /** of ISO 15693: in books of libraries, for ski lifts */ Far,
    /** another one, or a browser, which does not say */ #[default] Unknown,
}
/// By the numbers of `Nfc.java`: what one of the first family answers when it is chosen (`SAK`), or the family itself.
#[cfg_attr(not(any(test, target_os = "android")), allow(dead_code))]
fn kind(n: i32) -> Kind {
    match n { 0 => Kind::Sticker, 512 => Kind::Felica, 1024 => Kind::Far, n if n & 32 != 0 => Kind::Card, n if n < 256 && n & 24 != 0 => Kind::Key, _ => Kind::Unknown }
}
/// What a key opens a door with may lie where the note would.
#[cfg_attr(not(any(test, target_os = "android")), allow(dead_code))]
fn takes(k: Kind) -> bool { k != Kind::Key }
#[derive(Clone, PartialEq, Eq, Debug)]
/// A tag that was held to the phone.
pub struct Tag {
    pub kind: Kind,
    /// Its number: most have one for ever, a phone or a bank card makes up another each time. A browser may keep it to itself.
    pub id: Vec<u8>,
    /// What stands on it now. Whoever has held it here could write anything.
    pub says: Vec<Note>,
    /// There was something to write: it stands there now, or it does not, and waits for the next tag.
    pub wrote: Option<bool>,
}
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
/// How it stands.
pub enum Said {
    /// The person was not asked yet, and this system wants that: `ask`.
    #[default] Nothing,
    /// A tag may be held to the phone.
    Waits,
    /// The person has refused, or has switched it off.
    No,
    /// The machine has nothing to hold a tag to.
    Cannot,
}
/// `default()`: a phone that is not real, and as soon as it is asked a tag is held to it, for the laws.
#[derive(Default)]
pub struct Nfc { live: bool, said: Said, held: Option<Tag> }
impl Nfc {
    /// That of this machine. Once, where the app starts.
    pub fn open() -> Nfc { sys::open(); Nfc { live: true, ..Nfc::default() } }
    /// The machine has it, whether it is switched on or not.
    pub fn can(&self) -> bool { !self.live || MAY.how() != May::CANNOT }
    /// Who reads this waits for a tag, and the phone looks for one.
    pub fn said(&self) -> Said {
        if !self.live { return self.said }
        MAY.read();
        match MAY.how() { May::NOTHING | May::ASKED => Said::Nothing, May::YES => Said::Waits, May::NO | OFF => Said::No, _ => Said::Cannot }
    }
    /// Asks the person, by the question of the system, where it wants that: after a tap, or a browser does not ask. Who has
    /// switched it off is led to the switch, if the system has a way there.
    pub fn ask(&mut self) {
        if self.live { return sys::ask() }
        let mut s = String::new();
        s.add("carb");
        (self.said, self.held) = (Said::Waits, Some(pretended(Note::Text(s), None)));
    }
    /// The tag that was held to it. Said once: ask in `App::news`.
    pub fn held(&mut self) -> Option<Tag> { if self.live { HELD.take() } else { self.held.take() } }
    /// Onto the next tag that is made ready for notes, in the place of what stands there; `None`: no longer. Any other thing is
    /// left as it is: a ticket, a pass, a card.
    pub fn write(&mut self, n: Option<Note>) {
        if self.live { return sys::write(n) }
        self.held = n.map(|n| pretended(n, Some(true)));
    }
}
fn pretended(n: Note, wrote: Option<bool>) -> Tag { Tag { kind: Kind::Sticker, id: gather([4, 162, 33, 90]), says: gather([n]), wrote } }

/// Switched off for the whole phone. The switch lies over the window, so it is looked at again.
const OFF: u32 = 5;
// in the tests no system is asked
static MAY: May = May::new(|| if !cfg!(test) { sys::look() }, |on| if cfg!(test) { on } else { sys::work(on) });
static HELD: Last<Tag> = Last::new();
/// `wrote`: 0 there was nothing to write, 1 it stands there, 2 it does not.
#[allow(dead_code)]
fn came(kind: Kind, id: Vec<u8>, says: Vec<Note>, wrote: i32) { HELD.put(Tag { kind, id, says, wrote: match wrote { 0 => None, n => Some(n == 1) } }) }
#[cfg(test)] mod tests;
