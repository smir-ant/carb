use core::sync::atomic::{AtomicI32, Ordering::Relaxed};
/// -2: nobody has asked, -1: there is none.
static IS: AtomicI32 = AtomicI32::new(-2);
mod java {
    carb_android::part! { "carb/torch/Torch"; java { fn look(); fn set(on: i32); } rust { is(_e, on: i32) -> () { super::IS.store(on, super::Relaxed); carb_android::news() } } }
}
pub use java::open;
/// The system takes its time to find a light, so it is asked when a screen first wants to know.
pub fn is_on() -> Option<bool> {
    let is = IS.load(Relaxed);
    if is == -2 { IS.store(-1, Relaxed); java::look(); }
    (is >= 0).then_some(is == 1)
}
pub fn set(on: bool) { java::set(on as i32); }
