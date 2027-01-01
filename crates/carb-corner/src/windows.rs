pub fn open() {}
pub fn is() -> Option<bool> { Some(carb_windows::CORNER.is()) }
pub fn set(wide: u16, high: u16) { carb_windows::CORNER.wants((wide as u32) << 16 | high as u32); carb_windows::news() }
