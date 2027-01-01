//! A browser opens its sheet, or another page, only within a tap: `web.js` hears what is wanted right after it.
use alloc::string::String;
use carb_web::{Word::S, ask, give};
use core::sync::atomic::{AtomicBool, Ordering::Relaxed};
static CAN: AtomicBool = AtomicBool::new(false);
carb_web::exports! { fn share_can(yes: u32) { CAN.store(yes != 0, Relaxed) } }
pub fn open() {}
pub fn can() -> bool { CAN.load(Relaxed) }
/// One word is an address, two are a file, three a text.
pub fn text(s: &str) { ask("share", &[S(""), S(s), S("")]) }
pub fn file(name: &str, kind: &str, b: &[u8]) { give("share", &[S(name), S(kind)], carb::gather(b.iter().copied())) }
/// No page hears whether there is a program for an address: a place is a map at once.
pub fn show(a: String, map: Option<String>) -> bool { ask("share", &[S(map.as_ref().unwrap_or(&a))]); true }
