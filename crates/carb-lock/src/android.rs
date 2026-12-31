mod java {
    carb_android::part! { "carb/lock/Lock"; java { fn ask(why: &str); } rust { said(_e, n: i32) -> () { crate::SAID.store(n as u32, crate::Relaxed); carb_android::news() } } }
}
pub use java::open;
pub fn ask(why: &str) -> u32 { java::ask(why) as u32 }
