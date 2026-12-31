use super::{HELD, Relaxed};
carb_web::exports! { fn turn_is(held: u32) { HELD.store(held != 0, Relaxed) } }
pub fn open() {}
pub fn work(way: u32) { carb_web::ask("turn", &[carb_web::Word::N(way)]) }
