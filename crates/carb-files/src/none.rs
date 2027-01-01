use crate::{Pick, Said, end};
use alloc::{string::String, vec::Vec};
pub fn open() {}
pub fn pick(n: u32, _: Pick, _: bool) { end(n, Said::Failed) }
pub fn save(n: u32, _: String, _: Vec<u8>) { end(n, Said::Failed) }
