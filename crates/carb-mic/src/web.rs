use super::{MAY, May, PACE, Relaxed, hears};
use alloc::vec::Vec;
use carb::Last;
use carb_web::Word::N;
/// Where the script writes what was heard.
static ROOM: Last<Vec<u8>> = Last::new();
carb_web::exports! {
    fn mic_is(n: u32) { MAY.is(n) }
    fn mic_room(n: usize) -> *const u8 { let all = ROOM.take().filter(|b| b.len() == n).unwrap_or_else(|| carb::bytes(n)); let at = all.as_ptr(); ROOM.put(all); at }
    fn mic_heard(rate: u32) { PACE.store(rate, Relaxed); if let Some(all) = ROOM.take() { hears(&all); ROOM.put(all) } }
}
/// The script says how it stands as soon as the browser has told it.
pub fn open() {}
pub fn work(on: bool) -> bool { carb_web::ask("mic", &[N(on as u32)]); on }
/// A browser asks when a page wants to hear, and has no other question.
pub fn ask() { MAY.is(May::YES) }
/// Whether another app still has it shows when it is asked for.
pub fn look() { if MAY.last() == May::BUSY { MAY.anew() } }
