use crate::{Event, file};
use alloc::boxed::Box;
use carb_linux::{aside, news, path, put, shown};
use core::sync::atomic::Ordering::Relaxed;
pub fn open() {}
// some desktops say that it is open only when the person has closed it: nothing may wait for that
pub fn add(e: &Event) -> bool { let s = file::of(e); aside(Box::new(move || if !path(file::NAME).is_some_and(|to| put(&to, s.as_bytes(), false) && shown(&to)) { crate::FAILED.store(true, Relaxed); news() })); true }
