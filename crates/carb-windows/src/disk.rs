//! Files; the app's folder, `%LOCALAPPDATA%\<id>`, and what it keeps there. A thread of the system's pool writes that.
#![allow(unsafe_code)]
use crate::sys::{Hwnd, wide};
#[cfg(feature = "parts")] use alloc::string::String;
use alloc::vec::Vec;
use carb::{Grow, gather};
use carb_store::{Files, Slot};
use core::{ffi::c_void, ptr::null_mut};

type P = *mut c_void;
#[link(name = "kernel32", kind = "raw-dylib")] unsafe extern "system" {
    fn GetEnvironmentVariableW(name: *const u16, to: *mut u16, n: u32) -> u32;
    fn CreateDirectoryW(path: *const u16, who: P) -> i32;
    fn CreateFileW(path: *const u16, access: u32, share: u32, who: P, how: u32, flags: u32, like: P) -> P;
    fn ReadFile(f: P, to: *mut u8, n: u32, got: *mut u32, later: P) -> i32;
    fn WriteFile(f: P, from: *const u8, n: u32, put: *mut u32, later: P) -> i32;
    fn FlushFileBuffers(f: P) -> i32;
    fn CloseHandle(f: P) -> i32;
    fn MoveFileExW(from: *const u16, to: *const u16, how: u32) -> i32;
    #[cfg(feature = "parts")] fn GetFileType(f: P) -> u32;
    #[cfg(feature = "parts")] fn GetFileAttributesW(path: *const u16) -> u32;
    #[cfg(feature = "parts")] fn DeleteFileW(path: *const u16) -> i32;
    #[cfg(feature = "parts")] fn RemoveDirectoryW(path: *const u16) -> i32;
    #[cfg(feature = "parts")] fn GetDiskFreeSpaceExW(path: *const u16, ours: *mut u64, all: *mut u64, free: *mut u64) -> i32;
    safe fn GetLastError() -> u32;
    fn CreateThreadpoolWork(f: unsafe extern "system" fn(P, P, P), with: P, env: P) -> P;
    fn SubmitThreadpoolWork(w: P);
    fn WaitForThreadpoolWorkCallbacks(w: P, cancel: i32);
}
/// What to do with the file, who else may have it open meanwhile, and what if it is not there.
type How = (u32, u32, u32);
pub const LOOK: How = (0x8000_0000, 7, 3);
/// At the end, or emptied; made if it is not there.
const ADD: How = (4, 1, 4);
pub const ANEW: How = (0x4000_0000, 1, 2);
/// For this process alone.
const LOCK: How = (0x4000_0000, 0, 4);

/// A place among the files, as the system takes it: units and their end.
#[derive(Clone)] pub struct Path(pub Vec<u16>);
impl Path {
    #[cfg(feature = "parts")] pub fn of(s: &str) -> Path { Path(wide(s)) }
    /// Out of its parts.
    #[cfg(feature = "parts")]
    pub fn new(all: &[&str]) -> Path { Path(gather(all.iter().flat_map(|s| s.encode_utf16()).chain([0]))) }
    /// SAFETY: a string with its end.
    #[cfg(feature = "parts")] pub unsafe fn copy(mut p: *const u16) -> Path { let mut v = Vec::new(); while let c = unsafe { *p } && c != 0 { v.add(c); p = unsafe { p.add(1) }; } v.add(0); Path(v) }
    pub fn units(&self) -> impl Iterator<Item = u16> + '_ { self.0.iter().copied().take_while(|c| *c != 0) }
    pub fn and(&self, more: &str) -> Path { Path(gather(self.units().chain(more.encode_utf16()).chain([0]))) }
    pub fn at(&self) -> *const u16 { self.0.as_ptr() }
    #[cfg(feature = "parts")] pub fn text(&self) -> String { carb::utf16(&mut self.units()) }
    // SAFETY of these five: strings with their ends. What cannot be done is not: whoever cares looks afterwards.
    pub fn folder(&self) { unsafe { CreateDirectoryW(self.at(), null_mut()) }; }
    /// In the place of what is there; flushed, for what takes the place of a file is to be on the disk before that one is gone.
    pub fn moves(&self, to: &Path) -> bool { unsafe { MoveFileExW(self.at(), to.at(), 9) != 0 } }
    #[cfg(feature = "parts")] pub fn is_there(&self) -> bool { unsafe { GetFileAttributesW(self.at()) != !0 } }
    #[cfg(feature = "parts")] pub fn remove(&self) { unsafe { DeleteFileW(self.at()) }; }
    /// With what lies in it, but no folder.
    #[cfg(feature = "parts")] pub fn clear(&self) { for f in self.within() { self.and("\\").and(&f).remove(); } unsafe { RemoveDirectoryW(self.at()) }; }
    /// The names in a folder.
    #[cfg(feature = "parts")]
    pub fn within(&self) -> Vec<String> {
        #[repr(C)] struct Found { no: [u32; 11], name: [u16; 260], short: [u16; 14] }
        #[link(name = "kernel32", kind = "raw-dylib")] unsafe extern "system" {
            fn FindFirstFileW(what: *const u16, f: *mut Found) -> P;
            fn FindNextFileW(h: P, f: *mut Found) -> i32;
            fn FindClose(h: P) -> i32;
        }
        let (mut all, mut f) = (Vec::new(), Found { no: [0; 11], name: [0; 260], short: [0; 14] });
        // SAFETY: a string with its end, and a structure of the size the system writes.
        unsafe {
            let h = FindFirstFileW(self.and("\\*").at(), &mut f);
            if h as isize == -1 { return all }
            loop {
                let s = carb::utf16(&mut f.name.iter().copied().take_while(|c| *c != 0));
                if s != "." && s != ".." { all.add(s); }
                if FindNextFileW(h, &mut f) == 0 { FindClose(h); return all }
            }
        }
    }
    /// `b` in this place: what stood there stays until all of it is written beside; where nothing can be put beside it, over it.
    #[cfg(feature = "parts")]
    pub fn put(&self, b: &[u8]) -> bool {
        let mut part = self.and(".part");
        let f = loop { match File::open(&part, (0x4000_0000, 0, 1)) {
            Ok(f) => break f,
            // the name is taken, by somebody else or since the power has failed: another one
            Err(80) => part = part.and(".part"),
            Err(_) => return File::open(self, (0x4000_0000, 0, 2)).is_ok_and(|f| f.write(b) && f.sync()),
        } };
        let ok = f.write(b) && f.sync() && { drop(f); part.moves(self) };
        if !ok { part.remove() }
        ok
    }
}
pub struct File(P);
// SAFETY: a handle is a number that is good on every thread.
unsafe impl Send for File {}
impl Drop for File { fn drop(&mut self) { unsafe { CloseHandle(self.0) }; } }
impl File {
    /// Or why not, by the numbers of the system.
    pub fn open(p: &Path, (access, share, how): How) -> Result<File, u32> {
        // SAFETY: a string with its end.
        let f = unsafe { CreateFileW(p.at(), access, share, null_mut(), how, 0x80, null_mut()) };
        if f as isize == -1 { Err(GetLastError()) } else { Ok(File(f)) }
    }
    /// It is a file, and not the wire of a printer or of another program.
    #[cfg(feature = "parts")] pub fn is_on_a_disk(&self) -> bool { unsafe { GetFileType(self.0) == 1 } }
    /// What comes next; 0: nothing any more; `None`: it cannot be read.
    pub fn more(&self, to: &mut Vec<u8>) -> Option<usize> {
        let (mut part, mut n) = ([0; 1 << 12], 0);
        // SAFETY: into an array of that size.
        if unsafe { ReadFile(self.0, part.as_mut_ptr(), part.len() as u32, &mut n, null_mut()) } == 0 { return None }
        to.add(part.get(..n as usize)?);
        Some(n as usize)
    }
    pub fn write(&self, b: &[u8]) -> bool {
        let mut n = 0;
        // SAFETY: from slices of that length; a file on a disk takes all of one or fails.
        b.chunks(1 << 20).all(|b| unsafe { WriteFile(self.0, b.as_ptr(), b.len() as u32, &mut n, null_mut()) != 0 } && n as usize == b.len())
    }
    pub fn sync(&self) -> bool { unsafe { FlushFileBuffers(self.0) != 0 } }
}

/// The path is the app's own folder; where there is none, nothing can be read and nothing is written.
pub static SLOT: Slot<Path> = Slot::new();
/// Makes the folder and holds it until the process ends. `true`: another one of us holds it.
pub fn enter(id: &str) -> bool {
    let (name, mut dir) = (wide("LOCALAPPDATA"), Vec::new());
    // SAFETY: strings with their ends, and room of the length that is said. The first call says how much is needed.
    unsafe {
        carb::fill(&mut dir, core::iter::repeat_n(0, GetEnvironmentVariableW(name.as_ptr(), null_mut(), 0) as usize));
        let n = GetEnvironmentVariableW(name.as_ptr(), dir.as_mut_ptr(), dir.len() as u32) as usize;
        if n == 0 || n >= dir.len() { return false }
    }
    let dir = Path(dir).and("\\").and(id);
    // that it is there already is no trouble, and any other shows in the next step
    dir.folder();
    match File::open(&dir.and("\\lock"), LOCK) { Ok(f) => { core::mem::forget(f); SLOT.at(dir); false } Err(e) => e == 32 }
}
fn ours(name: &str) -> Option<Path> { Some(SLOT.place()?.and(name)) }
/// All of the main file: empty if there is none, `None` if it cannot be read.
pub fn all() -> Option<Vec<u8>> {
    let f = match File::open(&ours("\\facts")?, LOOK) { Ok(f) => f, Err(2) => return Some(Vec::new()), Err(_) => return None };
    let mut all = Vec::new();
    while f.more(&mut all)? > 0 {}
    Some(all)
}

/// How many bytes this person may still write where the app's folder is.
#[cfg(feature = "parts")]
pub fn room() -> Option<u64> {
    let mut n = 0;
    // SAFETY: a string with its end, and one number.
    (unsafe { GetDiskFreeSpaceExW(SLOT.place()?.at(), &mut n, null_mut(), null_mut()) } != 0).then_some(n)
}
/// The app's folder, and a place in it.
#[cfg(feature = "parts")]
pub fn home() -> Option<&'static Path> { SLOT.place() }
#[cfg(feature = "parts")]
pub fn place(name: &str) -> Option<Path> { ours("\\").map(|p| p.and(name)) }
/// A picture for the system. It remembers one by its place, whatever is put there later: so each has a place of its own, `kind`,
/// `mark` and `name`, and those of the kind with another mark go. Made once and as a whole. Where it is.
#[cfg(feature = "parts")]
pub fn once(kind: &str, mark: u32, name: &str, make: impl FnOnce() -> Vec<u8>) -> Option<String> {
    let mut ours = String::new();
    carb::Out(&mut ours).str(kind).str("-").num(mark.max(1)).str("-");
    let is = place(&ours)?.and(name);
    if !is.is_there() {
        for old in home()?.within().iter().filter(|f| f.strip_prefix(kind).is_some_and(|f| f.starts_with('-')) && !f.starts_with(ours.as_str())) { place(old)?.remove() }
        if !is.put(&make()) { return None }
    }
    Some(is.text())
}
#[derive(Default)] pub struct Disk(Option<File>);
impl Files for Disk {
    fn open(&mut self, spare: bool) -> bool { self.0 = ours(if spare { "\\facts.new" } else { "\\facts" }).and_then(|p| File::open(&p, if spare { ANEW } else { ADD }).ok()); self.0.is_some() }
    fn write(&mut self, b: &[u8]) -> bool { self.0.as_ref().is_some_and(|f| f.write(b)) }
    fn sync(&mut self) -> bool { self.0.as_ref().is_some_and(File::sync) }
    fn rename(&mut self) -> bool { self.0 = None; ours("\\facts.new").zip(ours("\\facts")).is_some_and(|(from, to)| from.moves(&to)) }
    /// No folder can be flushed here: flushing the file under its new name takes the journal of the names with it.
    fn sync_names(&mut self) -> bool { self.open(false) && self.sync() }
}
/// Does what lies in `SLOT` on another thread, then wakes the window.
pub struct Worker(P);
impl Worker {
    /// `None`: the system gave none.
    pub fn new(w: Hwnd) -> Option<Worker> {
        unsafe extern "system" fn go(_: P, w: P, _: P) { SLOT.save(Disk::default()); Hwnd::from(w).ring() }
        // SAFETY: the window's handle is only a number here, and a message to a window that is gone is lost without harm.
        let p = unsafe { CreateThreadpoolWork(go, w.into(), null_mut()) };
        (!p.is_null()).then(|| Worker(p))
    }
    pub fn go(&self) { unsafe { SubmitThreadpoolWork(self.0) } }
    /// Until nothing is under way.
    pub fn wait(&self) { unsafe { WaitForThreadpoolWorkCallbacks(self.0, 0) } }
}
/// On a real disk, by a real thread of the pool, in a folder of its own.
#[test]
fn the_file_is_written_and_read_back() {
    extern crate std;
    use carb::Job;
    // the lock stays open to the end, so a folder stays behind: beside the test, and the next one takes its place
    let home = std::env::current_exe().expect("the test itself").with_extension("home");
    let _ = std::fs::remove_dir_all(&home);
    std::fs::create_dir_all(&home).expect("a folder for the test");
    // SAFETY: no other test of this crate reads the environment.
    unsafe { std::env::set_var("LOCALAPPDATA", &home) };
    assert!(!enter("app.test") && SLOT.place().is_some() && enter("app.test"), "one window at a time");
    assert_eq!(all(), Some(Vec::new()), "no file yet");
    #[cfg(feature = "parts")] assert!(room().is_some_and(|n| n > 0), "there is room");
    let w = Worker::new(Hwnd::from(null_mut())).expect("the pool");
    let go = |whole, b: &[u8]| { assert!(SLOT.offer(Job { whole, bytes: b.to_vec() })); w.go(); w.wait(); SLOT.ended() };
    for (whole, b, then) in [(true, "one", "one"), (false, " two", "one two"), (true, "three", "three"), (false, " four", "three four")] {
        assert_eq!((go(whole, b.as_bytes()), all()), (Some(true), Some(then.as_bytes().to_vec())));
    }
    // a folder in the place of the file: nothing can be read or written, and it is said
    let file = home.join("app.test/facts");
    std::fs::remove_file(&file).expect("the file of the test");
    std::fs::create_dir(&file).expect("a folder in its place");
    assert_eq!((go(false, b"five"), all()), (Some(false), None));
    let _ = std::fs::remove_dir_all(&home);
}
