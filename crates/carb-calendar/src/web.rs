use crate::{Event, file};
use carb_web::{Word::S, give};
pub fn open() {}
pub fn add(e: &Event) -> bool { give("calendar", &[S(file::NAME)], file::of(e).into_bytes()); true }
