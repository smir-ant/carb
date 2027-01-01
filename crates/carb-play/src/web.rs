use super::{WHICH, is, sees};
use alloc::{borrow::Cow, vec::Vec};
use carb::{Drawing, Last};
use carb_web::Word::{self, N, S};
use core::sync::atomic::Ordering::Relaxed;
/// Where the script writes the next picture.
static ROOM: Last<Vec<u32>> = Last::new();
carb_web::exports! {
    fn play_is(said: u32, at: u32, long: u32) { is(said, at, long) }
    fn play_room(n: usize) -> *const u32 { let px = carb::points(n); let at = if px.len() == n { px.as_ptr() } else { core::ptr::null() }; ROOM.put(px); at }
    fn play_sees(w: i32) { if let Some(px) = ROOM.take() { sees(WHICH.load(Relaxed), Drawing::solid(w, px)) } }
}
pub fn open() {}
fn tell(does: &[Word<'_>]) { carb_web::ask("play", does) }
/// A browser has its own memory for what it plays.
pub fn put(file: Cow<'static, [u8]>, name: &str) { carb_web::give("play", &[S("put"), S(name)], match file { Cow::Owned(b) => b, Cow::Borrowed(b) => carb::gather(b.iter().copied()) }) }
pub fn go(on: bool) { tell(&[S("go"), N(on as u32)]) }
pub fn to(ms: u32) { tell(&[S("to"), N(ms)]) }
pub fn look() { tell(&[S("look")]) }
pub fn eye(on: bool) { tell(&[S("eye"), N(on as u32)]) }
