use super::{HELD, Relaxed};
mod java { carb_android::part! { "carb/awake/Awake"; java { fn work(on: i32); } rust {} } }
pub use java::open;
pub fn work(on: bool) -> bool { let on = java::work(on as i32) != 0; HELD.store(on, Relaxed); on }
