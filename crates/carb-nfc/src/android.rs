use super::{Note, ndef};
mod java {
    carb_android::part! { "carb/nfc/Nfc"; java { fn state(); fn work(on: i32); fn ask(); fn write(b: &[u8]); }
        rust {
            held(e, kind: i32, id: JBytes, says: JBytes, wrote: i32) -> () { crate::came(crate::kind(kind), e.taken(id), crate::ndef::read(&e.taken(says)), wrote); carb_android::news() }
            takes(_e, kind: i32) -> i32 { crate::takes(crate::kind(kind)) as i32 }
        } }
    use carb_android::java::JBytes;
}
pub use java::open;
/// Switched on again, it begins anew: what was wanted while it was off nobody has heard.
pub fn look() { let (was, is) = (super::MAY.last(), java::state() as u32); super::MAY.is(is); if was != is { super::MAY.anew() } }
pub fn work(on: bool) -> bool { java::work(on as i32) != 0 }
pub fn ask() { java::ask(); }
/// Nothing: no longer.
pub fn write(n: Option<Note>) { java::write(&n.as_ref().map(ndef::write).unwrap_or_default()); }
