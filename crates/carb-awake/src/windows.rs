//! Windows counts how long nobody has touched anything, and a thread may say that this is not to count. It says so for as long
//! as the thread lives, so what a program forgets ends with the program.
use super::{HELD, Relaxed};
pub fn open() {}
pub fn work(on: bool) -> bool { HELD.store(carb_windows::lit(on), Relaxed); on }
