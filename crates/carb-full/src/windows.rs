pub fn open() {}
pub fn is() -> Option<bool> { Some(carb_windows::FULL.is()) }
pub fn set(on: bool) { carb_windows::FULL.wants(on as u32); carb_windows::news() }
