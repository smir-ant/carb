use super::What;
use carb_web::{Word::N, ask as asks, brought};
use core::sync::atomic::{AtomicBool, Ordering::Relaxed};
static CAN: AtomicBool = AtomicBool::new(false);
carb_web::exports! {
    fn people_can() { CAN.store(true, Relaxed) }
    // so many bytes of what was brought are the name
    fn people_is(name: usize) { let b = brought(); let (n, at) = b.split_at_checked(name).unwrap_or_default(); let s = |b| core::str::from_utf8(b).unwrap_or(""); crate::came(s(n), s(at)) }
}
pub fn open() {}
pub fn can() -> bool { CAN.load(Relaxed) }
pub fn ask(what: What) -> bool { if can() { asks("people", &[N(what as u32)]) } can() }
