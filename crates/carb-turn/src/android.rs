use super::{HELD, Relaxed};
mod java { carb_android::part! { "carb/turn/Turn"; java { fn work(way: i32); } rust {} } }
/// The system remembers how the last window was turned, also after it has ended the program: the new one says at once that nobody
/// asks for that any more.
pub fn open() { java::open(); java::work(super::FREE as i32); }
pub fn work(way: u32) { HELD.store(java::work(way as i32) != 0, Relaxed) }
