use super::{Held, is};
use carb_android::news;
mod java {
    use super::*;
    carb_android::part! { "carb/pad/Pad"; java { fn work(on: i32); }
        rust {
            is(_e, a: i32, b: i32, c: i32, d: i32, l: i32, r: i32, buttons: i32) -> () { if super::is(Some(Held::new([a, b, c, d], [l, r], buttons as u32))) { news() } }
            none(_e) -> () { if super::is(None) { news() } }
        } }
}
pub use java::open;
pub fn look() {}
pub fn work(on: bool) -> bool { java::work(on as i32); on }
