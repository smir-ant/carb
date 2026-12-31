//! Music and films. The system plays them, so an app has no decoder of its own, and can play whatever the machine can: a
//! recording, a song or a film that the person has chosen.
//!
//! Music goes on when the app is not on the screen and when the screen is dark; the person rests it from the locked screen, by
//! their headphones or by the keys of a keyboard. It rests by itself for a call, and when the headphones are pulled out. A film is
//! what somebody looks at: the screen stays lit for it, and it rests when the page has it no more or nobody sees the window.
//!
//! ```ignore
//! p.player.put(file.bytes, &file.name); p.player.go(true);
//! u.text(|p, _, t| { let [at, long] = p.player.at(); … });
//! u.when(|p, _| p.player.see().is_some(), |u| { u.picture(|p, _| p.player.see()).wide(Fill).high(200); });
//! page.player.news();        // in `news`: always, for it brings what `see` shows
//! ```
//!
//! Where there is none: `said` is `Cannot`, as with a file that this system cannot play.
#![no_std]
#[cfg(test)] extern crate std;
extern crate alloc;
use alloc::borrow::Cow;
use carb::{Drawing, Last, Shown};
use carb_awake::Awake;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
carb::sys!(android web windows linux);

#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
/// How it stands.
pub enum Said {
    /// There is nothing to play.
    #[default] Nothing,
    /// The system looks at the file.
    Begins,
    Plays,
    /// It rests where it is: at the beginning, where it was put to rest, or at the end.
    Rests,
    /// This system cannot play such a file.
    Cannot,
}
/// `default()`: a player that is not real and plays everything, a minute long, for the laws.
#[derive(Default)]
pub struct Player { live: bool, said: Said, at: u32, now: Option<Drawing>, awake: Awake }
impl Player {
    /// That of this machine. Once, where the app starts.
    pub fn open() -> Player { sys::open(); Player { live: true, awake: Awake::open(), ..Player::default() } }
    /// This file from now on, whole and in memory; it waits for `go`. `name`: what the locked screen says of it.
    pub fn put(&mut self, file: impl Into<Cow<'static, [u8]>>, name: &str) {
        (self.said, self.at, self.now) = (Said::Rests, 0, None);
        if !self.live { return }
        is(Said::Begins as u32, 0, 0);
        sys::put(file.into(), name);
        WHICH.fetch_add(1, Relaxed);
    }
    /// It goes on, or rests. What has come to its end begins anew.
    pub fn go(&mut self, on: bool) { if self.live { sys::go(on) } else if self.said != Said::Nothing { self.said = if on { Said::Plays } else { Said::Rests } } }
    /// To this place, in milliseconds.
    pub fn to(&mut self, ms: u32) { if self.live { AT.store(ms, Relaxed); sys::to(ms) } else { self.at = ms } }
    /// How it stands: whether it plays, and why not.
    pub fn said(&self) -> Said {
        if !self.live { return self.said }
        match IS.load(Relaxed) { 0 => Said::Nothing, 1 => Said::Begins, 2 => Said::Plays, 3 => Said::Rests, _ => Said::Cannot }
    }
    /// Where it is, and how long it is, in milliseconds.
    pub fn at(&self) -> [u32; 2] {
        if !self.live { return [self.at, if self.said == Said::Nothing { 0 } else { 60_000 }] }
        if self.said() == Said::Plays { carb::again(250); sys::look() }
        [&AT, &LONG].map(|n| n.load(Relaxed))
    }
    /// What a film shows now; nothing of music. The page that reads this shows it, and when none does any more it rests.
    pub fn see(&self) -> Option<&Drawing> {
        if self.live { EYE.read() }
        if self.now.is_some() && self.said() == Said::Plays { self.awake.hold(); }
        self.now.as_ref()
    }
    /// Always in `news`: from now on `see` has the newest picture.
    pub fn news(&mut self) { if let Some((of, d)) = NEW.take() && of == WHICH.load(Relaxed) { self.now = Some(d) } }
}
static IS: AtomicU32 = AtomicU32::new(0);
static AT: AtomicU32 = AtomicU32::new(0);
static LONG: AtomicU32 = AtomicU32::new(0);
/// Which file it is, by number. A player shows the last picture of a film, on its own thread, while the next file already comes.
static WHICH: AtomicU32 = AtomicU32::new(1);
/// The newest picture of a film, on its way to the window; and which file was a film last.
static NEW: Last<(u32, Drawing)> = Last::new();
static FILM: AtomicU32 = AtomicU32::new(0);
/// Somebody looks, and a film wants a place for its pictures.
static EYE: Shown = Shown::new(|on| { if !cfg!(test) { sys::eye(on); if !on && FILM.load(Relaxed) == WHICH.load(Relaxed) { sys::go(false) } } true });
/// How it stands: a number of `Said`, and two of `at`.
fn is(said: u32, at: u32, long: u32) { IS.store(said, Relaxed); AT.store(at, Relaxed); LONG.store(long, Relaxed) }
#[allow(dead_code)]
fn sees(of: u32, d: Drawing) { FILM.store(of, Relaxed); NEW.put((of, d)) }
#[cfg(test)]
#[test]
fn it_says_what_the_system_has_said() {
    let mut p = Player { live: true, ..Player::default() };
    assert_eq!((p.said(), p.at()), (Said::Nothing, [0, 0]));
    is(2, 1500, 9000);
    carb::seen(true);
    assert!(p.said() == Said::Plays && p.at()[1] == 9000);
    for (n, said) in [(0, Said::Nothing), (1, Said::Begins), (3, Said::Rests), (4, Said::Cannot)] { is(n, 1, 2); assert_eq!((p.said(), p.at()), (said, [1, 2])) }
    sees(1, Drawing::solid(1, std::vec![0xFF00_0001]));
    p.news();
    assert_eq!(p.see().map(|d| d.px()[0]), Some(0xFF00_0001));
    WHICH.fetch_add(1, Relaxed);
    p.now = None;
    sees(1, Drawing::solid(1, std::vec![0xFF00_0001]));
    p.news();
    assert!(p.see().is_none(), "a picture of the last film lies over the next file");
}
