use super::{HELD, Relaxed};
carb_web::exports! { fn awake_is(held: u32) { HELD.store(held != 0, Relaxed) } }
pub fn open() {}
pub fn work(on: bool) -> bool { if !on { HELD.store(false, Relaxed) } carb_web::ask("awake", &[carb_web::Word::N(on as u32)]); on }
