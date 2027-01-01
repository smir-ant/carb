//! By Wayland no program has a word about where its window is, and over what.
pub fn open() {}
pub fn is() -> Option<bool> { carb_linux::above().then(|| carb_linux::CORNER.is()) }
pub fn set(wide: u16, high: u16) { carb_linux::CORNER.wants((wide as u32) << 16 | high as u32); carb_linux::news() }
