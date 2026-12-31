mod java { carb_android::part! { "carb/corner/Corner"; java { fn is(); fn set(wide: i32, high: i32); } rust {} } }
pub use java::open;
pub fn is() -> Option<bool> { let is = java::is(); (is >= 0).then_some(is == 1) }
pub fn set(wide: u16, high: u16) { java::set(wide as i32, high as i32); }
