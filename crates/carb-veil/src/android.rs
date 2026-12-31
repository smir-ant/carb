mod java { carb_android::part! { "carb/veil/Veil"; java { fn work(on: i32); } rust {} } }
pub use java::open;
pub fn work(on: bool) -> bool { java::work(on as i32) != 0 }
