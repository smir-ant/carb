mod java { carb_android::part! { "carb/bright/Bright"; java { fn work(much: i32); } rust {} } }
pub use java::open;
pub fn work(much: i32) -> bool { java::work(much) != 0 }
