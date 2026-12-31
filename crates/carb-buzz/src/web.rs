use carb_web::{Word::N, ask};
use core::sync::atomic::{AtomicBool, Ordering::Relaxed};
static CAN: AtomicBool = AtomicBool::new(false);
carb_web::exports! { fn buzz_can(yes: u32) { CAN.store(yes != 0, Relaxed) } }
pub fn open() {}
pub fn can() -> bool { CAN.load(Relaxed) }
/// A browser does not say what the person has switched off.
pub fn still() -> Option<crate::Still> { None }
pub fn tick() { play(&[10]) }
/// So many are taken: `list`.
pub fn play(on_off: &[u32]) {
    let mut all = [N(0); 200];
    for (to, ms) in all.iter_mut().zip(on_off) { *to = N(*ms) }
    ask("buzz", all.get(..on_off.len()).unwrap_or(&all))
}
pub fn stop() { play(&[]) }
