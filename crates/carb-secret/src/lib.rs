//! What only this app of this person may read: a password, a key, a token. All else that an app remembers lies in a file of its
//! own, and whoever has a copy of that reads it. A secret is encrypted with a key that the system has and gives to nobody: Android
//! keeps it in a chip of its own, Windows and Linux open theirs with the person's sign-in, a browser hands it to no script. It does
//! not go with a backup to another machine.
//!
//! ```ignore
//! page.secret.keep("token", b"…");      // `forget` takes it away
//! page.secret.ask("token");             // and later, in `news`:
//! if let Some((name, what)) = page.secret.take() { … }
//! ```
//! It keeps a stranger with a copy of the disk from reading, not whoever sits at the open machine: for that ask `carb::lock` first.
//!
//! Where there is none: `said` is `Cannot`: then nothing is kept, and nothing lies about in the open.
#![no_std]
#[cfg(test)] extern crate std;
extern crate alloc;
use alloc::{string::String, vec::Vec};
use carb::{Grow, Last};
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
carb::sys!(android web windows linux);

#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
/// What became of the last wish.
pub enum Said {
    #[default] Nothing,
    /// The system is at it, or asks the person to open what it keeps.
    Waits,
    /// It is kept, or forgotten.
    Done,
    /// It is there: `take`.
    Here,
    /// There is none of this name.
    None,
    /// The person did not open what the system keeps.
    No,
    /// The system has no place for secrets, or it takes nothing just now.
    Cannot,
    /// More than `MOST` bytes: that is a file and no secret.
    TooLong,
}
/// So many bytes a secret may have on every system: Windows takes no more than a little over that.
pub const MOST: usize = 2048;
/// `default()`: a place that is not real and forgets all when it goes, for the laws.
#[derive(Default)]
pub struct Secret { live: bool, said: Said, all: Vec<(String, Vec<u8>)>, came: Vec<(String, Vec<u8>)> }
impl Secret {
    /// That of this machine. Once, where the app starts; it asks nothing of anybody yet.
    pub fn open() -> Secret { sys::open(); Secret { live: true, ..Secret::default() } }
    /// Instead of what was there under this name.
    pub fn keep(&mut self, name: &str, what: &[u8]) {
        if what.len() > MOST { self.said = Said::TooLong; SAID.store(Said::TooLong as u32, Relaxed); return }
        self.wish(Some(what), name)
    }
    /// Takes it away.
    pub fn forget(&mut self, name: &str) { self.wish(None, name) }
    fn wish(&mut self, what: Option<&[u8]>, name: &str) {
        if self.live { SAID.store(Said::Waits as u32, Relaxed); return if let Some(b) = what { sys::keep(name, b) } else { sys::forget(name) } }
        self.all.retain(|s| s.0 != name);
        if let Some(b) = what { self.all.add(of(name, b)) }
        self.said = Said::Done
    }
    /// Asks for it. A Linux may want the person to open its keyring first, by a window of its own.
    pub fn ask(&mut self, name: &str) {
        if self.live { SAID.store(Said::Waits as u32, Relaxed); return sys::ask(name) }
        let one = self.all.iter().find(|s| s.0 == name).map(|s| of(name, &s.1));
        self.said = if one.is_some() { Said::Here } else { Said::None };
        if let Some(one) = one { self.came.add(one) }
    }
    /// What was asked for, once, by its name.
    pub fn take(&mut self) -> Option<(String, Vec<u8>)> { if self.live && self.came.is_empty() { self.came = CAME.take().unwrap_or_default() } self.came.pop() }
    /// What came of the last wish.
    pub fn said(&self) -> Said {
        if !self.live { return self.said }
        use Said::*;
        [Nothing, Waits, Done, Here, None, No, Cannot, TooLong].into_iter().find(|s| *s as u32 == SAID.load(Relaxed)).unwrap_or(Cannot)
    }
}
static SAID: AtomicU32 = AtomicU32::new(0);
static CAME: Last<Vec<(String, Vec<u8>)>> = Last::new();
fn of(name: &str, b: &[u8]) -> (String, Vec<u8>) { let (mut n, mut all) = (String::new(), Vec::new()); n.add(name); all.add(b); (n, all) }
#[allow(dead_code)]
fn said(s: Said) { SAID.store(s as u32, Relaxed) }
/// It is there.
#[allow(dead_code)]
fn came(name: &str, b: &[u8]) { CAME.with(|c| c.get_or_insert_default().add(of(name, b))); said(Said::Here) }
#[test]
fn what_is_kept_comes_back_until_it_is_forgotten() {
    let mut s = Secret::default();
    s.ask("a");
    assert_eq!((s.said(), s.take()), (Said::None, None));
    s.keep("a", b"one");
    s.keep("b", b"two");
    s.keep("a", b"three");
    s.keep("b", &[0; MOST + 1]);
    assert_eq!(s.said(), Said::TooLong);
    s.ask("a");
    assert_eq!((s.said(), s.take(), s.take()), (Said::Here, Some(of("a", b"three")), None));
    s.forget("a");
    s.ask("a");
    assert_eq!((s.said(), s.take()), (Said::None, None));
    s.ask("b");
    assert_eq!(s.take(), Some(of("b", b"two")), "what was too long has taken the place of the last one");
}
