use super::{MAY, May, hears};
use carb_android::java::JBuffer;
mod java {
    use super::*;
    carb_android::part! { "carb/mic/Mic"; java { fn state(); fn work(on: i32); fn ask(); }
        rust {
            // on a thread of its own
            heard(e, b: JBuffer, n: i32) -> i32 { e.seen(&b).get(..n.max(0) as usize).is_some_and(hears) as i32 }
        } }
}
pub use java::open;
pub fn look() { MAY.is(java::state() as u32) }
pub fn work(on: bool) -> bool { java::work(on as i32) != 0 }
pub fn ask() { MAY.is(May::ASKED); MAY.is(java::ask() as u32) }
