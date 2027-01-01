use crate::Notice;
pub const WAIT_FOR_US: bool = false;
pub fn open() {}
pub fn show(_: &Notice<'_>) {}
pub fn hide(_: u32) {}
pub fn opened() -> Option<u32> { None }
pub fn allowed() -> bool { false }
pub fn ask() {}
