use super::{May, is};
mod java {
    carb_android::part! { "carb/place/Place"; java { fn state(); fn work(on: i32); fn ask(); }
        rust { found(_e, lat: i32, lon: i32, near: f32, when: i32) -> () { crate::found(lat as f64 / 1e7, lon as f64 / 1e7, near as f64, when as u32); carb_android::news() } } }
}
pub use java::open;
pub fn look() { is(java::state() as u32) }
pub fn work(on: bool) -> bool { java::work(on as i32) != 0 }
pub fn ask() { is(May::ASKED); is(java::ask() as u32) }
