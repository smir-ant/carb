//! The page writes down for itself what is asked for, and shows it when its time comes: `web.js`.
use crate::{Notice, When};
use alloc::vec::Vec;
use carb::Last;
use carb_web::{Word::{N, S}, ask as tell, give};
use core::sync::atomic::{AtomicBool, Ordering::Relaxed};
pub const WAIT_FOR_US: bool = true;
static OPENED: Last<u32> = Last::new();
static MAY: AtomicBool = AtomicBool::new(false);
carb_web::exports! {
    fn notice_may(yes: u32) { MAY.store(yes != 0, Relaxed) }
    fn notice_opened(id: u32) { OPENED.put(id) }
}
pub fn open() {}
pub fn show(n: &Notice<'_>) {
    let (after, day, minute) = match n.when { When::In(s) => (s, 0, 0), When::At(d, m) => (0, d, m) };
    let px = n.picture.map_or_else(Vec::new, |p| carb::gather(p.px().iter().flat_map(|p| p.to_le_bytes())));
    give("notice", &[N(n.id), N(n.lasts), N(after), N(day), N(minute), N(n.picture.map_or(0, |p| p.w() as u32)), N(n.full as u32), N(n.ink), N(n.rings as u32), S(n.title), S(n.text), S(n.end), S(n.sign)], px)
}
pub fn hide(id: u32) { tell("notice", &[N(id)]) }
pub fn opened() -> Option<u32> { OPENED.take() }
pub fn allowed() -> bool { MAY.load(Relaxed) }
/// While the page is open, and a browser lets a page that is not looked at sleep up to a minute.
pub fn ask() { tell("notice", &[]) }
