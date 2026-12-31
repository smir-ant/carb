//! `AudioTrack`, on a thread of Java: `Sound.java`. It finds its way to another device by itself.
use crate::{leaves, mix::Mix, over};
use alloc::vec::Vec;
use carb::Last;
static MIX: Last<Mix> = Last::new();
mod java {
    use carb_android::java::JInts;
    carb_android::part! { "carb/sound/Sound"; java { fn work(); }
        rust { frames(e, rate: i32, n: i32) -> JInts { e.ints(&super::frames(rate as u32, n)) } over(_e) -> i32 { super::over(); 0 } } }
}
pub use java::open;
pub fn start() -> bool { java::work(); true }
/// The next ones, the two sides of each in one number; none at all: there is nothing more to hear, and the thread ends.
fn frames(rate: u32, n: i32) -> Vec<u32> {
    MIX.with(|m| {
        let m = m.get_or_insert_with(|| Mix::new(rate));
        // the person may have put on headphones that go at another pace
        m.rate = rate;
        if m.rests() && leaves() { return Vec::new() }
        carb::gather((0..n).map(|_| { let [l, r] = m.next(); l as u16 as u32 | (r as u16 as u32) << 16 }))
    })
}
