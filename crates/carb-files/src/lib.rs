//! Files of the person, and only those the person gives: picked in the system's own window, dropped onto ours, sent by
//! another app; and one of ours, put where the person says.
//!
//! ```ignore
//! page.files.pick(Pick::Pictures);
//! page.files.save("plan.txt", bytes);
//! while let Some(f) = page.files.take() { … }       // in `news`: whole, with its name
//! ```
//! A file is read away from the thread that draws and is handed over when all of it is here; one that is larger than the app
//! allows (`up_to`) is not. No right is asked for: the person has chosen it. Android offers the app to others ("share",
//! "open with") only if its Cargo.toml says for what: `files = { sent = ["text/plain", "image/*"] }`.
//!
//! Where there is none: `said` is `Failed`, as with a file that cannot be read.
#![cfg_attr(not(test), no_std)]
#![cfg_attr(not(any(target_os = "android", target_arch = "wasm32", windows, target_os = "linux")), expect(dead_code, reason = "a system it does not know asks for nothing"))]
extern crate alloc;
use alloc::{string::String, vec::Vec};
use carb::Grow;
use carb::Last;
use carb::named;
use core::sync::atomic::{AtomicU32, AtomicUsize, Ordering::Relaxed};
#[cfg(any(target_os = "linux", test))] mod address;
carb::sys!(android web windows linux);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
/// Which files the window of the system offers.
pub enum Pick { Any, Pictures, /** by how their names end, without the dot: `&["txt", "md"]` */ Ending(&'static [&'static str]) }
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
/// How a file came.
pub enum How { Picked, /** onto the window */ Dropped, /** by another app, or with the word that started ours */ Sent, /** by another app, and it is a text: its name is a title, or empty */ Text }
/// `name` is a name and never a path, without the signs that some system has no place for in one. What is in `bytes` nobody
/// has looked at.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct File { pub name: String, pub bytes: Vec<u8>, pub how: How }
/// What became of the last wish; a file that was dropped or sent is one too. Of several files the worst is said.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default, Debug)]
pub enum Said { /** or the person has turned away */ #[default] Nothing, /** the person chooses, or it is on its way */ Waits, Done, /** than the app allows */ TooLarge, Failed }

/// `default()`: files nobody ever gives, for the laws.
#[derive(Default)]
pub struct Files { live: bool, said: Said, came: Vec<File> }
impl Files {
    /// Those of this machine, up to 32 MB each. Once, where the app starts.
    pub fn open() -> Files { Files::up_to(32 << 20) }
    /// The same, for files of so many bytes.
    pub fn up_to(most: usize) -> Files { MOST.store(most, Relaxed); sys::open(); Files { live: true, ..Files::default() } }
    /// The person picks one. In a browser this has to come of a tap.
    pub fn pick(&mut self, what: Pick) { self.wish(|n| sys::pick(n, what, false)) }
    /// One or several.
    pub fn pick_some(&mut self, what: Pick) { self.wish(|n| sys::pick(n, what, true)) }
    /// The person says where to; a browser puts it where it puts everything.
    pub fn save(&mut self, name: &str, bytes: Vec<u8>) { let name = named(name); self.wish(|n| sys::save(n, name, bytes)) }
    fn wish(&mut self, f: impl FnOnce(u32)) { self.said = Said::Waits; if self.live { f(begin()) } }
    /// What has come, one after another; in `news`.
    pub fn take(&mut self) -> Option<File> { if self.live && self.came.is_empty() { self.came = letters(&CAME) } self.came.pop() }
    /// What became of the last `pick` or `save`.
    pub fn said(&self) -> Said { if self.live { of(LAST.load(Relaxed)) } else { self.said } }
}

static MOST: AtomicUsize = AtomicUsize::new(0);
static CAME: Last<Vec<File>> = Last::new();
/// All of them, the last one first: `pop` gives them as they came.
fn letters<T>(of: &Last<Vec<T>>) -> Vec<T> { carb::gather(of.take().into_iter().flatten().rev()) }
/// Which wish was the last, and in three bits how it stands: what comes of an older one is not said any more.
static LAST: AtomicU32 = AtomicU32::new(0);
fn of(n: u32) -> Said { match n & 7 { 0 => Said::Nothing, 1 => Said::Waits, 2 => Said::Done, 3 => Said::TooLarge, _ => Said::Failed } }
/// A new wish waits. On the app's thread.
fn begin() -> u32 { let n = (LAST.load(Relaxed) | 7).wrapping_add(1) | Said::Waits as u32; LAST.store(n, Relaxed); n }
/// The wish `n` has come to this; on any thread.
fn end(n: u32, how: Said) { let _ = LAST.compare_exchange(n, n & !7 | how as u32, Relaxed, Relaxed); }
/// All that `more` adds, step by step: `Some(0)`, there is no more; `None`, it cannot be read. How large a file is, it alone
/// knows: one may grow meanwhile, and another says something else than it is.
#[cfg(not(target_arch = "wasm32"))]
fn whole(mut more: impl FnMut(&mut Vec<u8>) -> Option<usize>) -> Result<Vec<u8>, Said> {
    let (mut all, most) = (Vec::new(), MOST.load(Relaxed));
    loop {
        let n = more(&mut all).ok_or(Said::Failed)?;
        if all.len() > most { return Err(Said::TooLarge) }
        if n == 0 { return Ok(all) }
    }
}
/// Hands it over, by the last part of its name if that is a path; the app hears of it with the next `news`.
fn came(name: &str, how: How, all: Result<Vec<u8>, Said>) -> Said {
    match all { Ok(bytes) => { let name = named(name.rsplit(['/', '\\']).next().unwrap_or(name)); CAME.add(File { name, bytes, how }); Said::Done } Err(why) => why }
}
/// The endings of what is picked, one after another, `before` each and `between` two.
fn endings(what: Pick, before: &str, between: &str) -> String {
    let mut s = String::new();
    let all: &[&str] = match what { Pick::Any => &[], Pick::Pictures => &["png", "jpg", "jpeg", "gif", "webp", "bmp", "heic", "avif", "tif", "tiff"], Pick::Ending(all) => all };
    for e in all { if !s.is_empty() { s.add(between); } s.add(before); s.add(*e); }
    s
}
#[cfg(all(test, target_os = "linux"))] #[path = "../../carb-linux/src/pretend.rs"] mod pretend;
#[cfg(test)]
mod tests {
    use super::*;
    /// What is said and what has come belong to the program, and tests run side by side.
    pub static ONE: std::sync::Mutex<()> = std::sync::Mutex::new(());
    pub fn alone() -> std::sync::MutexGuard<'static, ()> { ONE.lock().unwrap_or_else(|e| e.into_inner()) }
    pub fn files(most: usize) -> Files { MOST.store(most, Relaxed); CAME.take(); end(begin(), Said::Nothing); Files { live: true, ..Files::default() } }

    #[test]
    fn a_file_is_whole_or_not_there() {
        let _one = alone();
        files(10);
        let read = |parts: &[&[u8]], fails: bool| { let mut i = 0; whole(|to| { let Some(p) = parts.get(i) else { return (!fails).then_some(0) }; i += 1; to.add(*p); Some(p.len()) }) };
        assert_eq!(read(&[b"12345", b"67890"], false), Ok(b"1234567890".to_vec()), "as many as the app allows");
        assert_eq!(read(&[b"12345", b"67890", b"1"], false), Err(Said::TooLarge), "one more");
        assert_eq!(read(&[b"12345"], true), Err(Said::Failed), "half of it is nothing");
        let mut n = 0;
        assert_eq!(whole(|to| { n += 1; assert!(n < 9, "a file that never ends is read for ever"); to.add(&[0; 4][..]); Some(4) }), Err(Said::TooLarge));
    }
    #[test]
    fn what_is_said_is_of_the_last_wish() {
        let _one = alone();
        let f = files(10);
        let old = begin();
        assert_eq!(f.said(), Said::Waits);
        let new = begin();
        end(old, Said::Failed);
        assert_eq!(f.said(), Said::Waits, "an old wish speaks for the new one");
        end(new, Said::Nothing);
        assert_eq!(f.said(), Said::Nothing, "the person has turned away");
        end(new, Said::Done);
        assert_eq!(f.said(), Said::Nothing, "a wish ends once");
    }
    #[test]
    fn files_come_in_their_order_from_other_threads() {
        let _one = alone();
        let mut f = files(10);
        std::thread::spawn(|| for n in ["/etc/a", "..\\..\\b", "c/"] { assert_eq!(came(n, How::Dropped, Ok(n.as_bytes().to_vec())), Said::Done) }).join().expect("the other thread");
        assert_eq!(came("d", How::Dropped, Err(Said::TooLarge)), Said::TooLarge);
        let all: Vec<_> = core::iter::from_fn(|| f.take()).map(|f| (f.name, f.bytes, f.how)).collect();
        assert_eq!(all, [("a", "/etc/a"), ("b", "..\\..\\b"), ("file", "c/")].map(|(n, b)| (n.to_owned(), b.as_bytes().to_vec(), How::Dropped)));
    }
    #[test]
    fn endings_are_said_as_each_system_wants_them() {
        assert_eq!(endings(Pick::Ending(&["txt", "md"]), "*.", ";"), "*.txt;*.md");
        assert_eq!(endings(Pick::Any, ".", ","), "");
        assert!(endings(Pick::Pictures, ".", ",").starts_with(".png,.jpg,"));
    }
    #[test]
    fn files_for_the_laws_touch_nothing() {
        let mut f = Files::default();
        f.pick(Pick::Any);
        assert_eq!((f.said(), f.take()), (Said::Waits, None));
    }
}
