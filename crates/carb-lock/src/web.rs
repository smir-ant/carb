use super::{Relaxed, SAID, WAITS};
carb_web::exports! { fn lock_said(n: u32) { SAID.store(n, Relaxed) } }
pub fn open() {}
/// The browser has words of its own for the question.
pub fn ask(_why: &str) -> u32 { carb_web::ask("lock", &[]); WAITS }
