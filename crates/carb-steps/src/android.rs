use super::MAY;
mod java {
    carb_android::part! { "carb/steps/Steps"; java { fn state(); fn work(on: i32); fn ask(); }
        rust { counted(_e, n: i32) -> () { crate::counted(n as u32); carb_android::news() } } }
}
pub use java::open;
pub fn look() { MAY.is(java::state() as u32) }
pub fn work(on: bool) -> bool { java::work(on as i32) != 0 }
pub fn ask() { MAY.is(carb::May::ASKED); MAY.is(java::ask() as u32) }
