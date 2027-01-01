use crate::Still;
mod java {
    carb_android::part! { "carb/buzz/Buzz"; java { fn can(); fn tick(); fn play(on_off: &[u32]); fn stop(); } rust {} }
}
pub use java::open;
pub fn can() -> bool { java::can() != 0 }
pub fn still() -> Option<Still> {
    match java::can() { 1 => Some(Still::Battery), 2 => Some(Still::Touches), _ => None }
}
pub fn tick() { java::tick(); }
pub fn play(on_off: &[u32]) { java::play(on_off); }
pub fn stop() { java::stop(); }
