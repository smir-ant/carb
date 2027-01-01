//! Windows asks the person itself where there is no program for it.
use crate::{Event, file};
use carb_windows::{ANEW, File, place, turn, visit};
pub fn open() {}
pub fn add(e: &Event) -> bool { let s = file::of(e); turn(move || if let Some(to) = place(file::NAME) && File::open(&to, ANEW).is_ok_and(|f| f.write(s.as_bytes())) { visit(to.text()) }); true }
