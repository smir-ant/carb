use crate::Does;
use core::sync::atomic::{AtomicBool, Ordering::Relaxed};
pub const IS: bool = true;
static PRESSED: AtomicBool = AtomicBool::new(false);
mod java {
    carb_android::part! { "carb/tile/Tile";
        java { fn begin(); fn keep(name: &str, does: i32); fn offer(asks: i32); }
        rust {
            pressed(_e) -> () { super::PRESSED.store(true, super::Relaxed) }
            woke(_e) -> i32 { carb_android::news_now() }
        }
    }
}
pub fn open() { java::open(); java::begin(); }
pub fn keep(name: &str, does: Does) { java::keep(name, match does { Does::Is(on) => on as i32, Does::Opens => 2 }); }
pub fn take() -> bool { PRESSED.swap(false, Relaxed) }
pub fn offer() -> bool { java::offer(1) != 0 }
pub fn can_offer() -> bool { java::offer(0) != 0 }
