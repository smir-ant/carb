pub fn open() {}
pub fn is() -> Option<bool> { Some(carb_linux::FULL.is()) }
pub fn set(on: bool) { carb_linux::FULL.wants(on as u32); carb_linux::news() }
