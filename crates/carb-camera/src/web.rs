use super::{LIGHT, MAY, May, PHOTO, Relaxed, SIDE, has, room, sees};
use alloc::vec::Vec;
use carb::Last;
use carb_web::Word::{self, N, S};
/// Where the script writes: the next picture, and a photo.
static ROOM: Last<Vec<u32>> = Last::new();
static FILM: Last<Vec<u8>> = Last::new();
carb_web::exports! {
    fn camera_is(n: u32) { MAY.is(n) }
    fn camera_has(what: u32, yes: u32) { has(what, yes != 0) }
    fn camera_room(n: usize) -> *const u32 { room(n).map_or(core::ptr::null(), |px| { let at = px.as_ptr(); ROOM.put(px); at }) }
    fn camera_sees(side: u32, w: usize) { if let Some(px) = ROOM.take() { sees(side, w, px); } }
    fn camera_film(n: usize) -> *const u8 { let all = carb::bytes(n); let at = if all.len() == n { all.as_ptr() } else { core::ptr::null() }; FILM.put(all); at }
    fn camera_photo() { if let Some(all) = FILM.take() { PHOTO.put(all) } }
    fn camera_looked() { crate::looked() }
}
/// The pictures come to us, and we show them.
pub const UNDER: bool = false;
/// The script says how it stands as soon as the browser has told it.
pub fn open() {}
fn tell(does: &[Word<'_>]) { carb_web::ask("camera", does) }
pub fn work(on: bool) -> bool { ROOM.take(); has(LIGHT, false); if on { tell(&[S("on"), N(SIDE.load(Relaxed))]) } else { tell(&[S("off")]) } on }
/// A browser asks when a page looks for the camera, and has no other question.
pub fn ask() { MAY.is(May::YES) }
pub fn snap() { tell(&[S("snap")]) }
pub fn light(on: bool) { tell(&[S("light"), N(on as u32)]) }
/// Whether another app still has it shows when it is asked for.
pub fn look() { if MAY.last() == May::BUSY { MAY.anew() } }
/// There is one thread, and the script finds a moment for it once the picture is on the page.
pub fn aside() { tell(&[S("look")]) }
