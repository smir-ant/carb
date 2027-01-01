//! Files, clocks and the one job on its way to the disk: by the calls Android and Linux share.
#![cfg(unix)]
#![no_std]
#![allow(unsafe_code)]
extern crate alloc;
use alloc::vec::Vec;
use carb::Grow;
use carb_store::{Files, Slot};

#[link(name = "c")] unsafe extern "C" {
    fn open(path: *const u8, how: i32, ...) -> i32;
    fn read(f: i32, to: *mut u8, n: usize) -> isize;
    fn write(f: i32, from: *const u8, n: usize) -> isize;
    fn poll(p: *mut [i32; 2], n: usize, ms: i32) -> i32;
    fn rename(from: *const u8, to: *const u8) -> i32;
    fn clock_gettime(c: i32, t: *mut [i64; 2]) -> i32;
    fn localtime_r(t: *const i64, to: *mut [i64; 7]) -> *mut i64;
    safe fn tzset();
    safe fn fsync(f: i32) -> i32;
    safe fn close(f: i32) -> i32;
    #[cfg_attr(not(target_os = "android"), link_name = "__errno_location")] safe fn __errno() -> *mut i32;
}
/// For writing, made if it is not there, closed when the process turns into another program; at the end, or emptied.
const ADD: i32 = 0o2002101;
pub const ANEW: i32 = 0o2001101;
pub const LOOK: i32 = 0o2000000;
/// What the kernel has against the last call: there is nothing now, later there may be; it was only interrupted.
pub const LATER: i32 = 11;
pub const INTERRUPTED: i32 = 4;
// SAFETY: every thread has its own, for as long as it lives.
pub fn errno() -> i32 { unsafe { *__errno() } }

fn clock(which: i32) -> i64 { let mut t = [0; 2]; unsafe { clock_gettime(which, &mut t) }; t[0] * 1000 + t[1] / 1_000_000 }
/// Milliseconds of the clock that only goes forward: it stamps touches and refreshes.
pub fn now() -> u32 { clock(1) as u32 }
/// Milliseconds since 1970, as the device believes.
pub fn wall() -> u64 { clock(0) as u64 }
/// The same on the clock of the person, who may have come to another country meanwhile.
pub fn here() -> u64 {
    let (ms, mut t) = (clock(0), [0; 7]);
    tzset();
    // SAFETY: into a place as large as the structure is; its sixth word says how many seconds it is ahead of the whole world.
    unsafe { localtime_r(&(ms / 1000), &mut t) };
    (ms + t[5] * 1000).max(0) as u64
}

/// A path out of its parts, as the kernel takes it: with a zero at its end.
pub fn path(parts: &[&[u8]]) -> Vec<u8> { let mut p = Vec::new(); for b in parts { p.add(*b) } p.add(0); p }
/// What comes next out of `f`, a number of the kernel that another program may have given; 0: nothing any more.
pub fn more(f: i32, to: &mut Vec<u8>) -> Option<usize> {
    let mut part = [0; 1 << 14];
    loop {
        // SAFETY: into an array of that size.
        match unsafe { read(f, part.as_mut_ptr(), part.len()) } {
            n @ 0.. => { to.add(part.get(..n as usize)?); return Some(n as usize) }
            _ => if errno() != INTERRUPTED { return None },
        }
    }
}
/// All of it into `f`, a number like that, however long the other side takes.
pub fn put(f: i32, mut b: &[u8]) -> bool {
    while !b.is_empty() {
        // SAFETY: from a slice of that length; one question of the kernel, which wants a number and two halves of another.
        match unsafe { write(f, b.as_ptr(), b.len()) } {
            n @ 1.. => b = b.get(n as usize..).unwrap_or(&[]),
            _ => match errno() { INTERRUPTED => {} LATER => { unsafe { poll(&mut [f, 4], 1, 1000) }; } _ => return false },
        }
    }
    true
}
/// Something open in the kernel.
pub struct Fd(i32);
impl Drop for Fd { fn drop(&mut self) { close(self.0); } }
impl Fd {
    /// What a call of the kernel has given, if it has given anything.
    pub fn new(f: i32) -> Option<Fd> { (f >= 0).then(|| Fd(f)) }
    pub fn n(&self) -> i32 { self.0 }
    /// `may`: the rights of a new file.
    pub fn open(parts: &[&[u8]], how: i32, may: i32) -> Option<Fd> {
        let p = path(parts);
        // SAFETY: a string with its end.
        Fd::new(unsafe { open(p.as_ptr(), how, may) })
    }
    pub fn more(&self, to: &mut Vec<u8>) -> Option<usize> { more(self.0, to) }
    pub fn put(&self, b: &[u8]) -> bool { put(self.0, b) }
    pub fn sync(&self) -> bool { fsync(self.0) == 0 }
}
/// All of a file.
pub fn file(parts: &[&[u8]]) -> Option<Vec<u8>> {
    let (f, mut all) = (Fd::open(parts, LOOK, 0)?, Vec::new());
    while f.more(&mut all)? > 0 {}
    Some(all)
}
pub fn moves(from: &[&[u8]], to: &[&[u8]]) -> bool {
    // SAFETY: two strings with their ends.
    unsafe { rename(path(from).as_ptr(), path(to).as_ptr()) == 0 }
}

/// The path is the app's own folder; where there is none, nothing can be read and nothing is written.
pub static SLOT: Slot<Vec<u8>> = Slot::new();
fn ours(name: &[u8], how: i32) -> Option<Fd> { Fd::open(&[SLOT.place()?, name], how, 0o600) }
/// All of the main file: empty if there is none, `None` if it cannot be read.
pub fn all() -> Option<Vec<u8>> { let dir = SLOT.place()?; file(&[dir, b"/facts"]).or_else(|| (errno() == 2).then(Vec::new)) }
#[derive(Default)] pub struct Disk(Option<Fd>);
impl Files for Disk {
    fn open(&mut self, spare: bool) -> bool { self.0 = if spare { ours(b"/facts.new", ANEW) } else { ours(b"/facts", ADD) }; self.0.is_some() }
    fn write(&mut self, b: &[u8]) -> bool { self.0.as_ref().is_some_and(|f| f.put(b)) }
    fn sync(&mut self) -> bool { self.0.as_ref().is_some_and(Fd::sync) }
    fn rename(&mut self) -> bool { self.0 = None; SLOT.place().is_some_and(|dir| moves(&[dir, b"/facts.new"], &[dir, b"/facts"])) }
    fn sync_names(&mut self) -> bool { ours(b"", LOOK).is_some_and(|f| f.sync()) }
}
