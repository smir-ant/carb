mod java { carb_android::part! { "carb/full/Full"; java { fn is(); fn set(on: i32); } rust {} } }
pub use java::open;
pub fn is() -> Option<bool> { Some(java::is() != 0) }
pub fn set(on: bool) { java::set(on as i32); }
