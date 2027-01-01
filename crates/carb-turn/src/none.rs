pub fn open() {}
pub fn work(_: u32) { super::HELD.store(false, super::Relaxed) }
