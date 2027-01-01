//! How much memory this thread has taken and not given back.
#![allow(unsafe_code)]
use std::{alloc::{GlobalAlloc, Layout, System}, cell::Cell};
thread_local! { static HELD: Cell<isize> = const { Cell::new(0) } }
/// In bytes, as they were asked for.
pub fn held() -> isize { HELD.with(Cell::get) }
fn more(n: isize) { let _ = HELD.try_with(|h| h.set(h.get() + n)); }
struct Counts;
#[global_allocator]
static ALL: Counts = Counts;
// SAFETY: all of it is done by the allocator of the system; here is only counted.
unsafe impl GlobalAlloc for Counts {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 { more(l.size() as isize); unsafe { System.alloc(l) } }
    unsafe fn alloc_zeroed(&self, l: Layout) -> *mut u8 { more(l.size() as isize); unsafe { System.alloc_zeroed(l) } }
    unsafe fn realloc(&self, p: *mut u8, l: Layout, n: usize) -> *mut u8 { more(n as isize - l.size() as isize); unsafe { System.realloc(p, l, n) } }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) { more(-(l.size() as isize)); unsafe { System.dealloc(p, l) } }
}
