use core::sync::atomic::{AtomicI32, Ordering::Relaxed};
static IS: AtomicI32 = AtomicI32::new(-1);
carb_web::exports! { fn torch_is(on: i32) { IS.store(on, Relaxed) } }
pub fn open() {}
pub fn is_on() -> Option<bool> { let is = IS.load(Relaxed); (is >= 0).then_some(is == 1) }
pub fn set(on: bool) { carb_web::ask("torch", &[carb_web::Word::N(on as u32)]) }
