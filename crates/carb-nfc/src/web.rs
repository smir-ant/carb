use super::{MAY, May, Note};
use alloc::{string::String, vec::Vec};
use carb::Grow;
use carb_web::{Word::{N, S}, told};
carb_web::exports! {
    fn nfc_is(n: u32) { MAY.is(n) }
    // the number of the tag as `04:a2`, then what stands on it, with a letter before each that says what it is
    fn nfc_held(wrote: u32) {
        let b = told();
        let mut w = b.split('\0');
        let (mut id, mut says) = (Vec::new(), Vec::new());
        for n in w.next().unwrap_or("").split(':').filter_map(|n| u8::from_str_radix(n, 16).ok()) { id.add(n); }
        for w in w {
            let Some((kind, w)) = w.split_at_checked(1).filter(|w| !w.1.is_empty()) else { continue };
            let mut s = String::new();
            s.add(w);
            says.add(if kind == "T" { Note::Text(s) } else { Note::Address(s) });
        }
        super::came(super::Kind::Unknown, id, says, wrote as i32);
    }
}
pub fn open() {}
pub fn look() {}
pub fn work(on: bool) -> bool { tell(&[N(on as u32)]); on }
/// A browser has no other question than the one it asks when a page looks for a tag.
pub fn ask() { if MAY.last() != May::CANNOT { MAY.is(May::YES) } }
/// Written as `nfc_held` reads it; nothing: no longer.
pub fn write(n: Option<Note>) { tell(&match &n { Some(Note::Text(w)) => [S("T"), S(w)], Some(Note::Address(w)) => [S("U"), S(w)], None => [S(""), S("")] }) }
fn tell(words: &[carb_web::Word<'_>]) { carb_web::ask("nfc", words) }
