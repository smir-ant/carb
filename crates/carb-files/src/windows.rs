//! The dialogs of the system, each on a thread of its own, which then reads or writes what was chosen. What is dropped comes
//! by OLE: only so the cursor says whether it can be. What another program sends is a file on the command line.
#![allow(unsafe_code)]
use crate::{How, Pick, Said, begin, came, end, endings, whole};
use alloc::{boxed::Box, string::String, vec::Vec};
use carb::{Grow, gather};
use carb_windows::{Ear, ear, File, Hwnd, LOOK, Path, busy, line, news, objects, other, rt::{self, Any, Got, Id, OLD, Object, Ptr as P, Put, aside, hold, lent, named}, window};
use core::{ptr::null_mut, sync::atomic::{AtomicBool, Ordering::Relaxed}};

#[link(name = "kernel32", kind = "raw-dylib")] unsafe extern "system" {
    fn LocalFree(p: P) -> P;
}
#[link(name = "shell32", kind = "raw-dylib")] unsafe extern "system" {
    fn CommandLineToArgvW(line: *const u16, n: *mut i32) -> *mut *const u16;
    fn DragQueryFileW(h: P, i: u32, to: *mut u16, n: u32) -> u32;
}
#[link(name = "ole32", kind = "raw-dylib")] unsafe extern "system" {
    fn OleInitialize(nothing: P) -> i32;
    fn RegisterDragDrop(w: Hwnd, t: *const Target) -> i32;
    fn RevokeDragDrop(w: Hwnd) -> i32;
    fn ReleaseStgMedium(m: *mut Medium);
}

objects! {
    Open(0xd57c_7288, 0xd4ad, 0x4768, [0xbe, 0x02, 0x9d, 0x96, 0x95, 0x32, 0xd9, 0x60]) { 27 results() -> Items; }
    Dialog(0x42f8_5136, 0xdb7e, 0x439c, [0x85, 0xf1, 0xe4, 0x07, 0x5d, 0x13, 0x5f, 0xc8]) { 3 show(over: Hwnd); 4 kinds(n: u32, k: &Kind); 9 set(how: u32); 10 how() -> u32; 15 name(s: &Path); 20 result() -> Item; 22 ending(s: &Path); }
    Items(0xb63e_a76d, 0x1f85, 0x456f, [0xa1, 0x9c, 0x48, 0x15, 0x9e, 0xfa, 0x85, 0x8b]) { 7 count() -> u32; 8 get(i: u32) -> Item; }
    Item(0x4382_6d1e, 0xe718, 0x42ee, [0xbc, 0x55, 0xa1, 0xe2, 0x61, 0xc3, 0x7b, 0xfe]) { 5 path(how: u32) -> Path; }
    Data(0x0000_010e, 0, 0, [0xc0, 0, 0, 0, 0, 0, 0, 0x46]) { 3 give(f: &'static Format) -> Medium; 5 has(f: &'static Format); }
}
const OPEN: Id = Id(0xdc1c_5a9c, 0xe88a, 0x4dde, [0xa5, 0xa1, 0x60, 0xf8, 0x2a, 0x20, 0xae, 0xf7]);
const SAVE: Id = Id(0xc0b4_e2f3, 0xba21, 0x4773, [0x8d, 0xba, 0x33, 0x5e, 0xc9, 0x46, 0xeb, 0x8b]);

/// Seen from a folder, if it does not say where it is.
fn from(p: Path, dir: &Path) -> Path { if matches!(p.0.as_slice(), [0x2f | 0x5c, ..] | [_, 0x3a, ..]) { p } else { Path(gather(dir.units().chain([0x5c]).chain(p.units()).chain([0]))) } }
/// What a dialog shows: how the person reads it, and how names end.
#[repr(C)] struct Kind { name: *const u16, ends: *const u16 }
unsafe impl Put for &Kind { type Raw = *const Kind; fn put(self) -> *const Kind { self } }
#[repr(C)] struct Format { kind: u16, device: usize, aspect: u32, index: i32, how: u32 }
/// Files, as a list in memory.
static FILES: Format = Format { kind: 15, device: 0, aspect: 1, index: -1, how: 1 };
unsafe impl Put for &'static Format { type Raw = *const Format; fn put(self) -> *const Format { self } }
#[repr(C)] #[derive(Clone, Copy)] struct Raw { how: u32, h: P, whose: P }
#[repr(transparent)] struct Medium(Raw);
impl Drop for Medium { fn drop(&mut self) { unsafe { ReleaseStgMedium(self) } } }
unsafe impl Got for Medium { type Raw = Raw; const NONE: Raw = Raw { how: 0, h: null_mut(), whose: null_mut() }; unsafe fn got(r: Raw) -> Option<Medium> { Some(Medium(r)) } }

/// All of a file, whoever else has it.
fn all(f: Result<File, Said>) -> Result<Vec<u8>, Said> { let f = f?; whole(|to| f.more(to)) }
fn look(p: &Path) -> Result<File, Said> { File::open(p, LOOK).ok().filter(File::is_on_a_disk).ok_or(Said::Failed) }

fn over(n: u32, how: Said) { end(n, how); news() }
/// Reads them one after another, and hands over each as soon as it is here.
fn bring(n: u32, how: How, files: impl Iterator<Item = (Path, Result<File, Said>)>) {
    let mut said = Said::Nothing;
    for (p, f) in files { said = said.max(came(&p.text(), how, all(f))); news() }
    over(n, said)
}
fn opened(p: Path) -> (Path, Result<File, Said>) { let f = look(&p); (p, f) }

/// `Err(Nothing)`: the person has turned away.
fn dialog<T: Object>(class: &'static Id, kinds: &str, how: u32, f: impl FnOnce(&Dialog)) -> Result<T, Said> {
    let d = rt::create::<Dialog>(class).ok_or(Said::Failed)?;
    let k = Path::of(kinds);
    if !kinds.is_empty() { d.kinds(1, &Kind { name: k.at(), ends: k.at() }); }
    // places that are files, and the folder of the program stays what it is
    d.set(d.how().unwrap_or(0) | 0x48 | how);
    f(&d);
    d.show(window()).ok_or(Said::Nothing)?;
    rt::to(&d).ok_or(Said::Failed)
}
const PATH: u32 = 0x8005_8000;
pub fn pick(n: u32, what: Pick, some: bool) {
    aside(Box::new(move || match dialog::<Open>(&OPEN, &endings(what, "*.", ";"), if some { 0x200 } else { 0 }, |_| {}) {
        Ok(d) => { let all = d.results(); bring(n, How::Picked, (0..all.as_ref().and_then(Items::count).unwrap_or(0)).filter_map(|i| all.as_ref()?.get(i)?.path(PATH)).map(opened)) }
        Err(how) => over(n, how),
    }))
}
pub fn save(n: u32, name: String, bytes: Vec<u8>) {
    aside(Box::new(move || {
        let ending = name.rsplit_once(['.']).map_or("", |(_, e)| e);
        let mut kinds = String::new();
        if !ending.is_empty() { kinds.add("*."); kinds.add(ending); }
        let to = dialog::<Dialog>(&SAVE, &kinds, 0, |d| { d.name(&Path::of(&name)); d.ending(&Path::of(ending)); }).and_then(|d| d.result().and_then(|i| i.path(PATH)).ok_or(Said::Failed));
        busy(true);
        let how = to.map_or_else(|how| how, |p| if p.put(&bytes) { Said::Done } else { Said::Failed });
        busy(false);
        over(n, how)
    }))
}

static EAR: Ear = Ear::new(hears);
pub fn open() { ear(&EAR) }
fn hears(w: Hwnd, m: u32, _: usize, b: isize) -> Option<isize> {
    static MET: AtomicBool = AtomicBool::new(false);
    // the first word since the shell knows the window: from now on `news` finds it
    if P::from(w) == P::from(window()) && !MET.swap(true, Relaxed) {
        // SAFETY: the window is of this thread, and the target is there for ever.
        unsafe { OleInitialize(null_mut()); RegisterDragDrop(w, &DROP) };
        sent(line().as_ptr(), &Path::of("."));
    }
    if let Some([dir, line]) = other(m, b) { sent(line.as_ptr(), &Path(dir)) }
    if m == 0x0002 { unsafe { RevokeDragDrop(w) }; }
    None
}
/// What a command line names besides the program, if it is there: an address of the app is no file.
fn sent(line: *const u16, dir: &Path) {
    let (mut n, mut all) = (0, Vec::new());
    // SAFETY: a string with its end; it gives as many as it says, in one block.
    unsafe {
        let v = CommandLineToArgvW(line, &mut n);
        if v.is_null() { return }
        for i in 1..n.max(0) as usize { all.add(from(Path::copy(*v.add(i)), dir)); }
        LocalFree(v.cast());
    }
    all.retain(Path::is_there);
    if all.is_empty() { return }
    let n = begin();
    aside(Box::new(move || bring(n, How::Sent, all.into_iter().map(opened))));
    news()
}

/// Where files can be dropped. One for ever: nobody counts it.
#[repr(C)] struct Target { table: &'static Table }
#[repr(C)] struct Table {
    ask: unsafe extern "system" fn(P, *const Id, *mut P) -> i32, hold: extern "system" fn(P) -> u32, drop: extern "system" fn(P) -> u32,
    enter: unsafe extern "system" fn(P, P, u32, i64, *mut u32) -> i32, over: unsafe extern "system" fn(P, u32, i64, *mut u32) -> i32,
    leave: extern "system" fn(P) -> i32, dropped: unsafe extern "system" fn(P, P, u32, i64, *mut u32) -> i32,
}
static DROP: Target = Target { table: &Table { ask, hold, drop: hold, enter, over: above, leave, dropped } };
/// What hangs over the window are files.
static CAN: AtomicBool = AtomicBool::new(false);
extern "system" fn leave(_: P) -> i32 { 0 }
unsafe extern "system" fn ask(this: P, id: *const Id, out: *mut P) -> i32 {
    // SAFETY: the system hands this object, a name and a place for the answer.
    unsafe { named((*id == Any::ID || *id == Id(0x122, 0, 0, OLD)).then_some(this), out) }
}
/// SAFETY of all three: `data` is an object of that kind, lent for the call, and `effect` a number: what the other side allows,
/// and then what it will be. A copy or nothing.
unsafe extern "system" fn enter(this: P, data: P, keys: u32, at: i64, effect: *mut u32) -> i32 {
    CAN.store(unsafe { lent::<Data>(data) }.is_some_and(|d| d.has(&FILES).is_some()), Relaxed);
    unsafe { above(this, keys, at, effect) }
}
unsafe extern "system" fn above(_: P, _: u32, _: i64, effect: *mut u32) -> i32 { unsafe { *effect &= CAN.load(Relaxed) as u32 }; 0 }
unsafe extern "system" fn dropped(this: P, data: P, keys: u32, at: i64, effect: *mut u32) -> i32 {
    let mut all = Vec::new();
    if let Some(m) = unsafe { lent::<Data>(data) }.and_then(|d| d.give(&FILES)) {
        // SAFETY: a list of files; each says how long its name is.
        unsafe {
            for i in 0..DragQueryFileW(m.0.h, !0, null_mut(), 0) {
                let mut p: Vec<u16> = gather(core::iter::repeat_n(0, DragQueryFileW(m.0.h, i, null_mut(), 0) as usize + 1));
                DragQueryFileW(m.0.h, i, p.as_mut_ptr(), p.len() as u32);
                // now: who has unpacked it for this drop takes it away right after
                all.add(opened(Path(p)));
            }
        }
    }
    let n = begin();
    aside(Box::new(move || bring(n, How::Dropped, all.into_iter())));
    news();
    unsafe { above(this, keys, at, effect) }
}

/// On a real disk and with what the system itself hands over; no window is shown.
#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Files, tests::{alone, files}};
    use std::{format, fs, path::PathBuf, time::{Duration, Instant}};
    #[link(name = "shell32", kind = "raw-dylib")] unsafe extern "system" {
        fn SHParseDisplayName(name: *const u16, with: P, out: *mut P, ask: u32, got: *mut u32) -> i32;
        fn SHCreateShellItemArrayFromIDLists(n: u32, ids: *const P, out: *mut P) -> i32;
    }
    objects! { All(0xb63e_a76d, 0x1f85, 0x456f, [0xa1, 0x9c, 0x48, 0x15, 0x9e, 0xfa, 0x85, 0x8b]) { 3 data(with: i64, how: &'static Id, id: &'static Id) -> Data; } }
    /// A folder for one test, gone with it.
    struct Folder(PathBuf);
    impl Folder {
        fn new(name: &str) -> Folder { let d = std::env::temp_dir().join(format!("carb-files-{name}-{}", std::process::id())); fs::create_dir_all(&d).expect("a folder for the test"); Folder(d) }
        fn file(&self, name: &str, b: &[u8]) -> Path { let p = self.0.join(name); fs::write(&p, b).expect("a file for the test"); self.path(name) }
        fn path(&self, name: &str) -> Path { Path::of(self.0.join(name).to_str().expect("a name")) }
        fn read(&self, name: &str) -> Vec<u8> { fs::read(self.0.join(name)).expect("the file") }
    }
    impl Drop for Folder { fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); } }
    fn ended(f: &mut Files) -> (Said, Vec<crate::File>) {
        let until = Instant::now() + Duration::from_secs(20);
        while f.said() == Said::Waits { assert!(Instant::now() < until, "it waits for ever"); std::thread::sleep(Duration::from_millis(2)) }
        (f.said(), core::iter::from_fn(|| f.take()).collect())
    }
    fn file(name: &str, b: &[u8], how: How) -> crate::File { crate::File { name: name.into(), bytes: b.to_vec(), how } }

    #[test]
    fn a_file_is_written_whole_or_the_old_one_stays() {
        let d = Folder::new("put");
        assert!(d.path("a.txt").put(b"one") && d.path("a.txt").put(b"two"));
        assert_eq!(d.read("a.txt"), b"two");
        assert_eq!(fs::read_dir(&d.0).expect("the folder").count(), 1, "something is left beside it");
        // somebody holds it, and will not let it be replaced
        let held = File::open(&d.path("a.txt"), (0x8000_0000, 1, 3));
        assert!(held.is_ok() && !d.path("a.txt").put(b"three"));
        drop(held);
        assert_eq!((d.read("a.txt"), fs::read_dir(&d.0).expect("the folder").count()), (b"two".to_vec(), 1));
        // a file of the person that has the name we would take for a moment
        d.file("a.txt.part", b"mine");
        assert!(d.path("a.txt").put(b"four"));
        assert_eq!((d.read("a.txt"), d.read("a.txt.part")), (b"four".to_vec(), b"mine".to_vec()));
        // and then too what stood there stays, if it cannot be replaced
        let held = File::open(&d.path("a.txt"), (0x8000_0000, 3, 3));
        assert!(held.is_ok() && !d.path("a.txt").put(b"five"));
        drop(held);
        assert_eq!((d.read("a.txt"), fs::read_dir(&d.0).expect("the folder").count()), (b"four".to_vec(), 2), "written over the old one");
    }
    #[test]
    fn what_is_dropped_comes_as_a_copy() {
        let (_one, d, mut f) = (alone(), Folder::new("drop"), files(100));
        let names = [d.file("один.txt", b"first"), d.file("two.bin", &[7; 100]), d.file("large.bin", &[7; 101])];
        rt::begin();
        // SAFETY: strings with their ends, and an object that is what it was asked for as.
        let data: Data = unsafe {
            let ids = names.each_ref().map(|n| { let mut id = null_mut(); assert_eq!(SHParseDisplayName(n.0.as_ptr(), null_mut(), &mut id, 0, null_mut()), 0); id });
            let mut all = null_mut();
            assert_eq!(SHCreateShellItemArrayFromIDLists(3, ids.as_ptr(), &mut all), 0);
            for i in ids { rt::free(i) }
            static DATA: Id = Id(0xb8c0_bd9f, 0xed24, 0x455c, [0x83, 0xe6, 0xd5, 0x39, 0x0c, 0x4f, 0xe8, 0xc4]);
            All::got(all).expect("the files as one").data(0, &DATA, &Data::ID).expect("what the shell drags")
        };
        let (this, t, data) = ((&raw const DROP).cast_mut().cast(), DROP.table, data.obj().raw());
        // SAFETY: as OLE calls it.
        unsafe {
            let mut effect = 7;
            assert_eq!(((t.enter)(this, data, 0, 0, &mut effect), effect), (0, 1), "a copy, whatever else there could be");
            effect = 2;
            assert_eq!(((t.over)(this, 0, 0, &mut effect), effect), (0, 0), "the other side wants to give it away for good");
            effect = 7;
            assert_eq!(((t.dropped)(this, data, 0, 0, &mut effect), effect), (0, 1));
            for n in ["один.txt", "two.bin", "large.bin"] { fs::remove_file(d.0.join(n)).expect("who dropped it takes it away") }
        }
        assert_eq!(ended(&mut f), (Said::TooLarge, [file("один.txt", b"first", How::Dropped), file("two.bin", &[7; 100], How::Dropped)].to_vec()));
    }
    #[test]
    fn a_command_line_names_files_and_other_things() {
        let (_one, d, mut f) = (alone(), Folder::new("sent"), files(100));
        d.file("a b.txt", b"here");
        let line = |s: &str| Path::of(s);
        sent(line("\"C:\\some where\\app.exe\" app.id:5 proof").0.as_ptr(), &d.path("."));
        assert_eq!(f.said(), Said::Nothing, "an address and a word are no files");
        sent(line(&format!("app.exe \"a b.txt\" \"{}\"", d.path("a b.txt").text())).0.as_ptr(), &d.path("."));
        assert_eq!(ended(&mut f), (Said::Done, [file("a b.txt", b"here", How::Sent), file("a b.txt", b"here", How::Sent)].to_vec()));
        sent(line("app.exe .").0.as_ptr(), &d.path("."));
        assert_eq!(ended(&mut f), (Said::Failed, Vec::new()), "a folder is no file");
        // the wire of the printer, and of whoever listens
        sent(line("app.exe NUL").0.as_ptr(), &d.path("."));
        assert_ne!(ended(&mut f).0, Said::Done);
    }
}
