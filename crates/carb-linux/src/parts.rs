//! For the parts of the system an app may take: what the app is called, its folder, another copy of its program.
use crate::{app, bell, disk, exe, sys::{self, Fd}, utf8};
use alloc::{boxed::Box, string::String, vec::Vec};
use carb::{Grow, Once, Out};
use carb_desk::Turn;
use core::sync::atomic::{AtomicBool, AtomicU32, Ordering::Relaxed};

/// A copy of the program that has no window begins with this word: the part it is for goes on in its own `open`, and leaves
/// there.
pub const KEEP: &str = "keep";
/// A program that begins with this one, where the person logs in, has its window only if nothing else would bring it.
pub const AWAY: &str = "away";
static TOLD: [AtomicU32; 2] = [const { AtomicU32::new(0) }; 2];
/// What stands before the number an app is opened with: `notice:7`.
pub const NOTICE: &str = "notice";
pub const SHORTCUT: &str = "shortcut";
const WORDS: [&str; 2] = [NOTICE, SHORTCUT];
/// Wakes the window, where there is one.
static WAKE: Once<Fd> = Once::new();
pub(crate) const NEWS: u8 = 1;
pub(crate) fn wakes(f: Option<Fd>) { if let Some(f) = f { WAKE.set(f) } }
/// A part has something new: the app hears it on the thread of its window. From any thread.
pub fn news() { if let Some(f) = WAKE.get() { f.put(&[NEWS]); } }
/// It hears what another copy of the program was started with: the folder it stood in, and its words with a zero between them.
pub type Ear = carb_desk::Ear<fn(&[u8], &[u8])>;
static EARS: Once<&'static Ear> = Once::new();
pub fn ear(e: &'static Ear) { e.joins(&EARS) }
/// The number the app was opened with after this word, now or before; said once.
pub fn opened_with(word: &str) -> Option<u32> { WORDS.iter().zip(&TOLD).find(|w| *w.0 == word)?.1.swap(0, Relaxed).checked_sub(1) }
/// From a word this program was started with, or another copy has sent.
pub(crate) fn told(word: &[u8]) {
    let Some((w, n)) = core::str::from_utf8(word).ok().and_then(|w| w.split_once(':')) else { return };
    if let (Some(t), Ok(n)) = (WORDS.iter().zip(&TOLD).find(|k| *k.0 == w), n.parse::<u32>()) { t.1.store(n.wrapping_add(1), Relaxed) }
}
/// The word with a number that this program was started with, or nothing.
pub(crate) fn word() -> Vec<u8> { sys::words(|w| w.contains(&b':').then(|| carb::gather(w.iter().copied()))).unwrap_or_default() }
/// The same, and then where this program stands and all it was started with, each with a zero before it.
pub(crate) fn words() -> Vec<u8> {
    let mut all = word();
    all.add(0);
    all.add(sys::leads(c"/proc/self/cwd").as_slice());
    sys::words(|w| -> Option<()> { if !w.is_empty() { all.add(0); all.add(w); } None });
    all
}
pub(crate) fn given(all: &[u8]) { let mut s = all.splitn(3, |b| *b == 0).skip(1); if let (Some(dir), Some(words)) = (s.next(), s.next()) { Ear::each(&EARS, |f| { f(dir, words); None::<()> }); } }
#[cfg(feature = "drops")] static DROPS: Once<fn(&[u8])> = Once::new();
/// `f` hears what is dropped onto the window: addresses, one in each line. On the thread of the window.
#[cfg(feature = "drops")] pub fn drops(f: fn(&[u8])) { DROPS.set(f) }
#[cfg(feature = "drops")] pub(crate) fn dropped(list: &[u8]) { if let Some(f) = DROPS.get() { f(list) } }
/// `f` hears how hard a pen is pressed, when, and whether it is turned round: before the window hears where it is.
#[cfg(feature = "pen")] static PEN: Once<fn(u32, u8, bool)> = Once::new();
#[cfg(feature = "pen")] pub fn pen(f: fn(u32, u8, bool)) { PEN.set(f) }
#[cfg(feature = "pen")] pub(crate) fn pressed(when: u32, press: u8, turned: bool) { if let Some(f) = PEN.get() { f(when, press, turned) } }
/// Is the screen to stay lit though nobody touches anything; and has the desktop a word for that?
static LIT: AtomicBool = AtomicBool::new(false);
static CAN: AtomicBool = AtomicBool::new(false);
/// From any thread, and `news` after it. Does the desktop hold it lit as long as the window is seen?
pub fn lit(on: bool) -> bool { LIT.store(on, Relaxed); on && CAN.load(Relaxed) }
pub(crate) fn lights(can: bool) { CAN.store(can, Relaxed) }
pub(crate) fn is_lit() -> bool { LIT.load(Relaxed) }
/// The person closes the window, and the program goes on without one. Whoever says so has to bring it back: `opens`.
#[cfg(feature = "stays")] static STAYS: AtomicBool = AtomicBool::new(false);
#[cfg(feature = "stays")] static ENDS: AtomicBool = AtomicBool::new(false);
#[cfg(feature = "stays")] static WANTED: carb::Last<String> = carb::Last::new();
#[cfg(feature = "stays")] pub fn stays(on: bool) { STAYS.store(on, Relaxed); news() }
#[cfg(feature = "stays")] pub(crate) fn is_to_stay() -> bool { STAYS.load(Relaxed) }
/// From any thread: the window comes to the front, or a new one opens. `token`: with it the desktop lets it come forward.
#[cfg(feature = "stays")] pub fn opens(token: String) { WANTED.put(token); news() }
/// `gone`: there is no window. If nobody would bring it back any more, it comes by itself.
#[cfg(feature = "stays")] pub(crate) fn wanted(gone: bool) -> Option<String> { WANTED.take().or_else(|| (gone && !is_to_stay()).then(String::new)) }
/// The program ends, as if the window was closed for good.
#[cfg(feature = "stays")] pub fn ends() { ENDS.store(true, Relaxed); news() }
#[cfg(feature = "stays")] pub(crate) fn has_ended() -> bool { ENDS.load(Relaxed) }
static TURN: Turn = Turn::new();
/// Does it away from the window, after all that was given before it; the program does not end before.
pub fn turn(f: impl FnOnce() + Send + 'static) { TURN.add(Box::new(f), sys::aside) }
/// Opens the app, or calls the window it has to the front, and tells it the word. `token`: with it the desktop lets a window
/// come forward.
pub fn open_app(token: &str, word: &str) { if !crate::ring(app()[1], token.as_bytes(), word.as_bytes()) { sys::start(&exe(), &[word], Some(token), None); } }
/// The path of a file in the folder of the app.
pub fn path(name: &str) -> Option<String> { let mut p = utf8(disk::SLOT.place()?); p.add('/'); p.add(name); Some(p) }
/// The address of a file.
pub fn url(path: &str) -> String {
    let mut s = String::new();
    Out(&mut s).str("file://").plain(path);
    s
}
/// Where a socket of this app is, which nobody but this person can reach.
pub fn place(name: &str) -> Option<Vec<u8>> { bell(app()[1], name) }
