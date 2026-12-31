//! A browser gives files only to an element of the page, and within a tap: `web.js` hears what is wanted right after it.
use crate::{How, MOST, Pick, Said, begin, came, end, endings};
use alloc::{string::String, vec::Vec};
use carb::Last;
use carb_web::{Word::{N, S}, ask, brought, give, told};
use core::sync::atomic::Ordering::Relaxed;
/// What the next file is called.
static NAME: Last<String> = Last::new();
carb_web::exports! {
    fn files_most() -> usize { MOST.load(Relaxed) }
    fn files_begin() -> u32 { begin() }
    fn files_named() { NAME.put(told()) }
    fn files_came(dropped: i32) { came(&NAME.take().unwrap_or_default(), if dropped != 0 { How::Dropped } else { How::Picked }, Ok(brought())); }
    fn files_end(n: u32, how: i32) { end(n, match how { 0 => Said::Nothing, 2 => Said::Done, 3 => Said::TooLarge, _ => Said::Failed }) }
}
pub fn open() {}
/// 0 one, 1 several, 2 to be saved.
pub fn pick(n: u32, what: Pick, some: bool) { let ends = endings(what, ".", ","); ask("files", &[N(n), N(some as u32), S(if what == Pick::Pictures { "image/*" } else { &ends })]) }
pub fn save(n: u32, name: String, bytes: Vec<u8>) { give("files", &[N(n), N(2), S(&name)], bytes) }
