//! The Linux shell. `sys` is all that touches the kernel; the desktop is spoken to by its own words, without a library.
//!
//! What a part takes from here is told; all else is for the shell and the parts of carb, and may change. The C library is `musl`, inside of
//! the program: a part names a call of it in its own `extern "C"`. Libraries of the desktop cannot be had: one program goes everywhere.
#![cfg(target_os = "linux")]
#![cfg_attr(not(test), no_std)]
#![deny(unsafe_code)]
extern crate alloc;
#[doc(hidden)] #[cfg(feature = "parts")] pub mod bus;
#[cfg(not(feature = "parts"))] mod bus;
mod keys;
mod marks;
mod names;
mod page;
#[cfg(feature = "parts")] mod parts;
mod rim;
mod sys;
mod wayland;
mod wire;
mod x11;
use alloc::{boxed::Box, string::String, vec::Vec};
use carb::{Clip, Grow, Rect, Screen, Writes};
use carb_desk::{AGAIN, Button, Disk, Event, Then, Win};
use carb_posix as disk;
use carb_store::Start;
use keys::Typed;
#[cfg(feature = "parts")] pub use {parts::news, sys::{aside, env, file, thread}};
#[doc(hidden)] #[cfg(feature = "parts")] pub use sys::Fd;
#[cfg(not(feature = "parts"))] use sys::{Fd, Timer};
#[doc(hidden)] #[cfg(feature = "parts")] pub use {carb_desk::{Runs, Turn, busy}, page::{answers, app, at_login, exe, login, offers}, parts::{AWAY, Ear, KEEP, NOTICE, SHORTCUT, ear, lit, open_app, opened_with, path, place, turn, url}};
#[doc(hidden)] #[cfg(feature = "full")] pub use carb_desk::FULL;
#[doc(hidden)] #[cfg(feature = "corner")] pub use {carb_desk::CORNER, x11::above};
#[doc(hidden)] #[cfg(feature = "drops")] pub use parts::drops;
#[doc(hidden)] #[cfg(feature = "stays")] pub use {page::picture, parts::{ends, opens, stays}};
#[cfg(feature = "drops")] use parts::dropped;
#[cfg(not(feature = "drops"))] fn dropped(_: &[u8]) {}
#[doc(hidden)] #[cfg(feature = "pen")] pub use parts::pen;
#[doc(hidden)] #[cfg(feature = "parts")] pub use sys::{Theirs, Timer, asked, clock_of, given, leave, look, memory, moment_of, moves_on, now, put, remove, room, save, shown, start, wait, wall, within, words};
#[doc(hidden)] pub use sys::{Heap, hole};

/// The one line of an app: `main!(start)`, where `start` makes the app: see `carb::store::Start`. The other line is
/// the program's own, `program!`.
#[macro_export]
macro_rules! main { ($start:path) => { pub fn run() {
    static ICON: $crate::Art = $crate::icon!();
    $crate::run([env!("CARGO_PKG_NAME"), $crate::id!()], &ICON, $start)
} } }
#[doc(hidden)] pub use {carb::Art, carb_desk::{icon, id}};

/// Files, as one program hands them to another: an address in each line.
const LIST: &str = "text/uri-list";
/// So many bytes at most are taken of what another program gives.
const MOST: usize = 1 << 24;
/// What a desktop says. The places are pixels of the window.
#[doc(hidden)] pub enum Said {
    Is(Event), /** how large a unit is, in 1/256 px */ Dp(u32), Close, /** the mouse is over something else */ Shape, /** over the whole screen, or not */ #[cfg(feature = "full")] Full(bool),
    /** the mouse is on the strip at the top */ Strip((i32, i32)), /** something was pressed there; when, by the clock of the desktop */ Press { at: (i32, i32), now: u32, menu: bool },
    Paste(String), /** an input method wants to know what is written, or no longer */ Asks(bool),
    /** what it composes, with the cursor in it; what is written for good; how many bytes before and after the cursor go */ Composed { mark: Option<(String, [i32; 2])>, put: Option<String>, cut: [u32; 2] },
}
/// A desktop and our window on it.
trait Host {
    /// The window is closed.
    #[cfg(feature = "stays")] fn is_gone(&self) -> bool { false }
    fn sock(&self) -> &Fd;
    /// Something else to wait for: what another program sends.
    fn more(&self) -> Option<&Fd>;
    /// Reads what has come; `false`: the desktop is gone.
    fn hears(&mut self, said: &mut Vec<Said>) -> bool;
    fn has_more(&mut self, said: &mut Vec<Said>);
    fn send(&mut self) -> bool;
    /// Not everything could be sent.
    fn stuffed(&self) -> bool;
    /// A key that is held types again; when it will the next time.
    fn repeats(&mut self, now: u32, said: &mut Vec<Said>) -> Option<u32>;
    /// The desktop would show another picture now.
    fn ready(&self) -> bool;
    /// Shows `part` of the picture, and `bits` where it meets `own`.
    fn put(&mut self, s: &Screen, part: Rect, own: Rect, bits: &[u32]);
    fn frame(&mut self, dark: bool);
    /// `false`: the program is to end.
    fn does(&mut self, b: Button) -> bool;
    /// The person takes the window along.
    fn moves(&mut self);
    /// The desktop's own menu for a window.
    fn menu(&mut self, at: (i32, i32));
    /// The sign of the mouse: over a text, or not.
    fn shape(&mut self, text: bool);
    /// The clipboard: takes this, or is asked for what it has.
    fn take(&mut self, t: String);
    fn give(&mut self, said: &mut Vec<Said>);
    fn writes(&mut self, w: Option<Writes<'_>>);
    /// Comes to the front, by the word another program was given for it.
    fn raise(&mut self, token: &str);
    /// The screen stays lit as long as the window is seen, or no longer. `false`: the desktop has no word for it.
    #[cfg(feature = "parts")] fn lit(&mut self, on: bool) -> bool;
    /// Over the whole screen, or no longer: the desktop says `Said::Full` when it is so.
    #[cfg(feature = "full")] fn full(&mut self, on: bool);
    /// Small, so many units wide and high, and over all others; 0: as it was. Only where `above` says so.
    #[cfg(feature = "corner")] fn corner(&mut self, _: u32) {}
}
/// In the place of a window that is closed. Nothing ever comes from it.
#[cfg(feature = "stays")]
struct Gone(Fd, Fd);
#[cfg(feature = "stays")]
impl Gone { fn new() -> Option<Gone> { let (f, held) = Fd::pipe()?; Some(Gone(f, held)) } }
#[cfg(feature = "stays")]
impl Host for Gone {
    fn is_gone(&self) -> bool { let _held = &self.1; true }
    fn sock(&self) -> &Fd { &self.0 }
    fn more(&self) -> Option<&Fd> { None }
    fn hears(&mut self, _: &mut Vec<Said>) -> bool { true }
    fn has_more(&mut self, _: &mut Vec<Said>) {}
    fn send(&mut self) -> bool { true }
    fn stuffed(&self) -> bool { false }
    fn repeats(&mut self, _: u32, _: &mut Vec<Said>) -> Option<u32> { None }
    fn ready(&self) -> bool { false }
    fn put(&mut self, _: &Screen, _: Rect, _: Rect, _: &[u32]) {}
    fn frame(&mut self, _: bool) {}
    fn does(&mut self, _: Button) -> bool { true }
    fn moves(&mut self) {}
    fn menu(&mut self, _: (i32, i32)) {}
    fn shape(&mut self, _: bool) {}
    fn take(&mut self, _: String) {}
    fn give(&mut self, _: &mut Vec<Said>) {}
    fn writes(&mut self, _: Option<Writes<'_>>) {}
    fn raise(&mut self, _: &str) {}
    fn lit(&mut self, _: bool) -> bool { false }
    #[cfg(feature = "full")] fn full(&mut self, _: bool) {}
    #[cfg(feature = "corner")] fn corner(&mut self, _: u32) {}
}
/// Something may go to the clipboard or come from there, or be dragged here.
pub(crate) const GIVES: bool = carb::WRITES || cfg!(feature = "drops");
/// What a key came to, as events; `false`: nothing.
fn typed(t: Typed, said: &mut Vec<Said>) -> bool {
    match t {
        Typed::Nothing => return false,
        Typed::Text(t) => for c in t.chars() { said.add(Said::Is(Event::Char(c))); },
        Typed::Stroke(k, h) => { said.add(Said::Is(Event::Stroke(k, h))); }
    }
    true
}
/// The byte at which the `n`th half of UTF-16 stands, and back.
fn byte(t: &str, n: usize) -> usize { let mut left = n; for (i, c) in t.char_indices() { if left == 0 { return i } left = left.saturating_sub(c.len_utf16()) } t.len() }
fn half(t: &str, byte: usize) -> usize { t.get(..byte).unwrap_or(t).chars().map(char::len_utf16).sum() }
/// A text as other programs send it: what is no letter gets a sign that says so.
#[doc(hidden)] pub use carb::utf8;
/// Copies `r` of the window into the picture of a surface `w` wide, where the window begins at `at`; bytes B, G, R, A. The
/// place `own` has pixels of its own.
fn copy(to: &mut [u32], w: i32, at: (i32, i32), s: &Screen, r: Rect, own: Rect, bits: &[u32]) {
    let n = r.w.max(0) as usize;
    for y in r.y..r.bottom() {
        let from = ((y + at.1) * w + r.x + at.0).max(0) as usize;
        let Some(row) = to.get_mut(from..).and_then(|t| t.get_mut(..n)) else { return };
        s.row(y, r.x, row);
        if y >= own.y && y < own.bottom() && r.right() > own.x {
            let skip = (r.x - own.x).max(0);
            let from = ((y - own.y) * own.w + skip) as usize;
            for (p, b) in row.iter_mut().skip((own.x - r.x).max(0) as usize).zip(bits.iter().skip(from).take((own.w - skip).max(0) as usize)) { *p = *b }
        }
        carb_desk::turn(row)
    }
}
#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    /// Both ends of a socket: ours, and that of the desktop.
    pub(crate) fn two(name: &str) -> (Fd, Fd) {
        let p = bell(name, WINDOW).expect("a place for them");
        let l = Fd::listen(&p).expect("a socket");
        let ours = Fd::dial(&p).expect("somebody is there");
        (ours, l.accept().expect("a caller"))
    }
    use std::{format, fs, os::{linux::net::SocketAddrExt, unix::{fs::PermissionsExt, net::{SocketAddr, UnixListener, UnixStream}}}, path::Path};
    #[test]
    fn nobody_else_comes_to_our_sockets() {
        let p = bell("carb.trial.bell", WINDOW).expect("a place for them");
        let folder = Path::new(core::str::from_utf8(&p).expect("a path")).parent().expect("a folder");
        assert_eq!(fs::metadata(folder).expect("the folder").permissions().mode() & 0o777, 0o700, "whoever uses this computer comes to our sockets");
        // the second time what the first one has left is in the way
        for _ in 0..2 {
            let door = Fd::listen(&p).expect("a socket");
            let caller = Fd::dial(&p).expect("somebody is there");
            assert!(caller.put(b"a") && door.accept().is_some_and(|f| f.read(&mut Vec::new()) == Some(1)));
            drop(door);
            assert!(Fd::dial(&p).is_none(), "who is gone still answers");
        }
        assert!(Fd::listen(b"\0carb.trial").is_none(), "a socket that anybody can call");
        // a name that is no file, and one of ours
        let name = format!("carb.trial.{}", std::process::id());
        let _ours = UnixListener::bind_addr(&SocketAddr::from_abstract_name(&name).expect("a name")).expect("a socket");
        assert!(Fd::dial(format!("\0{name}").as_bytes()).is_some(), "a line of this person is not found");
        // one that somebody else has: the guest of the check has it
        if UnixStream::connect_addr(&SocketAddr::from_abstract_name("carb.stranger").expect("a name")).is_err() { println!("there is no such service: a stranger") }
        assert!(Fd::dial(b"\0carb.stranger").is_none(), "somebody else is believed to be the system");
        fs::remove_dir_all(folder).expect("nothing is left of it");
    }
}
/// A folder of this person: where the system says, or else there.
fn home(says: &core::ffi::CStr, or: &str) -> Option<Vec<u8>> {
    let mut dir = Vec::new();
    match sys::env(says).filter(|d| d.to_bytes().starts_with(b"/")) { Some(d) => { dir.add(d.to_bytes()); } None => { dir.add(sys::env(c"HOME")?.to_bytes()); dir.add(or.as_bytes()); } }
    dir.add(b'/');
    Some(dir)
}
/// That of the app, `~/.local/share/<id>`.
fn folder(id: &str) -> Option<Vec<u8>> { let mut dir = home(c"XDG_DATA_HOME", "/.local/share")?; dir.add(id.as_bytes()); sys::make(&dir); Some(dir) }
/// The only right to it: a second window would write over what the first one has. Whoever has it hears at once who else comes.
enum Door { Ours(Fd, Option<Fd>), Taken, Shut }
fn enter(id: &str) -> Door {
    let Some(dir) = folder(id) else { return Door::Shut };
    let mut lock = Vec::new();
    for p in [dir.as_slice(), b"/lock"] { lock.add(p); }
    match Fd::lock(&lock, false) { Ok(f) => { disk::SLOT.at(dir); Door::Ours(f, bell(id, WINDOW).and_then(|p| Fd::listen(&p))) } Err(true) => Door::Taken, Err(false) => Door::Shut }
}
/// Says it to the window there is. `false`: there is none, or none any more, and nobody has heard it.
fn ring(id: &str, token: &[u8], word: &[u8]) -> bool {
    let mut b = Vec::new();
    for p in [token, b"\n", word] { b.add(p); }
    bell(id, WINDOW).and_then(|p| Fd::dial(&p)).is_some_and(|f| { f.over_with(&b) && sys::wait(&[(&f, false)], 10_000) != 0 && f.read(&mut Vec::new()).is_some_and(|n| n > 0) })
}
/// A socket of this app and this person: it lies in a folder that nobody else can enter. At `WINDOW` the second window of an
/// app calls the first.
fn bell(id: &str, name: &str) -> Option<Vec<u8>> {
    let mut p = home(c"XDG_RUNTIME_DIR", "/.local/share")?;
    p.add(id.as_bytes());
    sys::make(&p);
    for part in ["/", name, ".sock"] { p.add(part.as_bytes()); }
    Some(p)
}
const WINDOW: &str = "window";
#[doc(hidden)] pub fn run<H, S: Start<H>>([title, id]: [&'static str; 2], icon: &'static Art, start: S) {
    sys::begin();
    page::is([title, id], icon);
    // nothing kept and one moment for ever: the same on every machine
    #[cfg(feature = "proof")]
    if sys::asked("proof") { return sys::say(&carb::proof::hex(carb::proof::play(&mut *start.window(|| Some(Default::default()), || 1 << 40)))) }
    #[cfg(feature = "parts")]
    if { parts::told(&parts::word()); sys::asked(KEEP) } { let dir = folder(id); if let Some(d) = dir { disk::SLOT.at(d) } start.window(|| None, sys::wall); return }
    let from = sys::now();
    let (_lock, bell) = loop {
        match if S::KEEPS || cfg!(feature = "parts") { enter(id) } else { Door::Shut } {
            Door::Ours(f, bell) => break (Some(f), bell),
            Door::Shut => break (None, None),
            Door::Taken => {
                // the one that is there is not called by the start of a desk
                #[cfg(feature = "parts")] if sys::asked(parts::AWAY) { return }
                // the desktop has given the word to the one that was started
                let token = sys::env(c"XDG_ACTIVATION_TOKEN").map_or(b"".as_slice(), |t| t.to_bytes());
                #[cfg(feature = "parts")] let words = parts::words();
                #[cfg(not(feature = "parts"))] let words = Vec::new();
                // the first one may be about to end, and then this one takes its place
                if ring(id, token, &words) || sys::now().wrapping_sub(from) > 20_000 { return }
                sys::wait(&[], 20);
            }
        }
    };
    let Some(clock) = Timer::new() else { return sys::say(b"no clock to wait for\n") };
    carb::clock(sys::here);
    // asked before the window is, so that the answer is here when it comes
    let mut wishes = bus::Wishes::ask();
    let (win, mut said) = (Win::new(start.window(disk::all, sys::wall)), Vec::new());
    page::known();
    #[cfg(feature = "stays")] let away = if sys::asked(parts::AWAY) { Gone::new().map(|g| Box::new(g) as Box<dyn Host>) } else { None };
    #[cfg(not(feature = "stays"))] let away = None;
    let Some(host) = away.or_else(|| opened([title, id], icon, &mut said)) else { return sys::say(b"no desktop to show a window on\n") };
    if let Some(w) = &mut wishes { w.first() }
    let wake = Fd::pipe();
    #[cfg(feature = "parts")] if let Some((_, w)) = &wake { parts::wakes(w.again()) }
    Window { host, wishes, win, bits: Vec::new(), own: Rect::ZERO, asks: false, last: None, clock, late: None, again: None, text: false, #[cfg(feature = "parts")] lit: false, bell, wake }.live(said);
}
fn opened([title, id]: [&'static str; 2], icon: &'static Art, said: &mut Vec<Said>) -> Option<Box<dyn Host>> {
    if let Some(w) = wayland::Wayland::open(title, id, said) { return Some(Box::new(w)) }
    Some(Box::new(x11::X11::open(title, id, icon, said)?))
}
struct Window {
    host: Box<dyn Host>, win: Win, wishes: Option<bus::Wishes>, /** the buttons of the window as they are */ bits: Vec<u32>, own: Rect, /** there is an input method */ asks: bool,
    /** the last press on the strip */ last: Option<((i32, i32), u32)>, /** when the app wants to look again */ clock: Timer, /** since when a picture waits for a desktop that does not want one */ late: Option<u32>, /** when to try the disk again */ again: Option<u32>, /** the mouse is over a text */ text: bool,
    /** the desktop was told to keep the screen lit */ #[cfg(feature = "parts")] lit: bool, bell: Option<Fd>, wake: Option<(Fd, Fd)>,
}
impl Window {
    fn live(mut self, mut said: Vec<Said>) {
        #[cfg(feature = "parts")] parts::lights(self.host.lit(false));
        self.looks(256);
        // it has begun without a window: if no sign is there to bring it, it comes
        #[cfg(feature = "stays")] if self.host.is_gone() { parts::news() }
        loop {
            for s in core::mem::take(&mut said) { if !self.on(s) { #[cfg(feature = "stays")] if self.hides() { said.clear(); break } return self.drain() } }
            self.clip(&mut said);
            self.keep();
            self.draw();
            #[cfg(feature = "full")] if let Some(on) = FULL.wanted() { self.host.full(on != 0) }
            #[cfg(feature = "corner")] if let Some(size) = CORNER.wanted() { self.host.corner(size) }
            #[cfg(feature = "parts")] if core::mem::replace(&mut self.lit, parts::is_lit()) != self.lit { self.host.lit(self.lit); }
            if carb::WRITES && self.asks { let w = self.win.live.writes(); self.host.writes(w) }
            let now = sys::now();
            let mut next: Option<u32> = None;
            let mut due = |t: u32| if next.is_none_or(|n| (t.wrapping_sub(n) as i32) < 0) { next = Some(t) };
            if let Some(t) = self.again { due(t) }
            if let Some(t) = self.host.repeats(now, &mut said) { due(t) }
            if !said.is_empty() { continue }
            // something moves, and the desktop has no word for when the next picture is due
            if self.win.dirty && self.host.ready() { due(now.wrapping_add(8)) }
            if let Some(t) = self.late && carb::is_seen() { due(t.wrapping_add(1001)) }
            if !self.host.send() { return self.drain() }
            let ms = next.map_or(-1, |n| (n.wrapping_sub(now) as i32).max(0));
            let mut all: Vec<(&Fd, bool)> = Vec::new();
            all.add((self.host.sock(), self.host.stuffed()));
            for f in [self.host.more(), self.bell.as_ref(), self.wake.as_ref().map(|w| &w.0), self.wishes.as_ref().map(|w| w.sock()), Some(self.clock.fd())] { all.add((f.unwrap_or(self.host.sock()), false)); }
            let has = sys::wait(&all, ms);
            if has & 1 != 0 && !self.host.hears(&mut said) { return self.drain() }
            if has & 2 != 0 { self.host.has_more(&mut said) }
            if has & 4 != 0 && let Some(f) = self.bell.as_ref().and_then(Fd::accept) { let mut t = Vec::new(); while t.len() < 1 << 20 && sys::wait(&[(&f, false)], 100) != 0 && f.read(&mut t) != Some(0) {} self.called(&t, &mut said); f.put(&[1]); }
            if has & 8 != 0 && let Some((f, _)) = &self.wake {
                let mut b = Vec::new();
                f.read(&mut b);
                #[cfg(feature = "parts")] if b.contains(&parts::NEWS) { self.win.news() }
                #[cfg(feature = "stays")] if parts::has_ended() { return self.drain() }
                #[cfg(feature = "stays")] if let Some(token) = parts::wanted(self.host.is_gone()) { self.comes(&token, &mut said) }
            }
            if has & 16 != 0 && let Some(w) = &mut self.wishes { match w.hear() { Some(true) => self.looks(self.win.env.dp as u32), Some(false) => {} None => self.wishes = None } }
            if has & 32 != 0 { self.clock.at(0); self.win.news() }
        }
    }
    /// Another copy of the program was opened, or a notice: a token of the desktop, and what was opened.
    fn called(&mut self, t: &[u8], said: &mut Vec<Said>) {
        #[cfg(feature = "parts")] let (t, words) = t.split_at_checked(t.iter().position(|b| *b == 0).unwrap_or(t.len())).unwrap_or((t, &[]));
        let mut t = t.split(|b| *b == b'\n');
        self.comes(core::str::from_utf8(t.next().unwrap_or(&[])).unwrap_or(""), said);
        #[cfg(feature = "parts")] { parts::told(t.next().unwrap_or(&[])); parts::given(words); self.win.news() }
    }
    /// To the front; one that was closed is made anew.
    fn comes(&mut self, token: &str, _said: &mut Vec<Said>) {
        #[cfg(feature = "stays")]
        if self.host.is_gone() && let Some((app, icon)) = page::whose() && let Some(h) = opened(app, icon, _said) {
            self.host = h;
            // of this window nothing is painted yet, and it is as large as any
            #[cfg(feature = "full")] self.win.full(false);
            self.win.hears(Event::Paint, sys::now());
            self.looks(256);
            parts::lights(self.host.lit(false));
            self.lit = false;
        }
        self.host.raise(token)
    }
    /// The person has closed the window, and the program goes on without one. `false`: it is to end.
    #[cfg(feature = "stays")]
    fn hides(&mut self) -> bool {
        let Some(g) = parts::is_to_stay().then(Gone::new).flatten() else { return false };
        (self.host, self.asks, self.late) = (Box::new(g), false, None);
        #[cfg(feature = "corner")] CORNER.so(false);
        // nobody looks: whoever works for the screen rests
        self.win.hears(Event::Left, sys::now());
        carb::seen(false);
        true
    }
    fn looks(&mut self, dp: u32) { let (dark, still) = self.wishes.as_ref().map_or((false, false), |w| (w.dark, w.still())); self.win.looks(dp, dark, still) }
    fn hears(&mut self, e: Event) -> bool {
        match self.win.hears(e, sys::now()) {
            Then::Usual | Then::Nothing => {}
            Then::Draw => self.draw(),
            Then::Does(b) => { if !self.host.does(b) { return false } self.draw() }
        }
        true
    }
    /// `false`: the program ends.
    fn on(&mut self, s: Said) -> bool {
        match s {
            Said::Is(e) => {
                let moved = matches!(e, Event::Mouse(..));
                if !self.hears(e) { return false }
                if moved && core::mem::replace(&mut self.text, carb::WRITES && self.win.live.over() == 1) != self.text { self.host.shape(self.text) }
            }
            Said::Dp(dp) => self.looks(dp),
            #[cfg(feature = "full")] Said::Full(is) => { self.win.full(is); if is { self.own = Rect::ZERO } }
            Said::Close => return false,
            Said::Shape => { self.text = carb::WRITES && self.win.live.over() == 1; self.host.shape(self.text) }
            Said::Strip((x, y)) => { self.hears(Event::Left); self.hears(Event::Over(self.win.button(x, y))); }
            Said::Press { at, now, menu } => match self.win.button(at.0, at.1) {
                Some(b) if !menu => { self.hears(Event::Held(b)); }
                _ if menu => self.host.menu(at),
                _ => {
                    let near = |a: i32, b: i32| (a - b).abs() <= self.win.env.dp as i32 >> 5;
                    if self.last.take().is_some_and(|(l, t)| near(l.0, at.0) && near(l.1, at.1) && now.wrapping_sub(t) < 400) { self.host.does(Button::Most); }
                    else { self.last = Some((at, now)); self.host.moves() }
                }
            },
            Said::Paste(t) => self.win.paste(&t),
            Said::Asks(yes) => self.asks = yes,
            Said::Composed { mark, put, cut } => self.composed(mark, put, cut),
        }
        true
    }
    /// The clipboard, when the app wants it.
    fn clip(&mut self, said: &mut Vec<Said>) {
        match self.win.live.clip() { Some(Clip::Take(t)) => self.host.take(t), Some(Clip::Give) => self.host.give(said), None => {} }
    }
    /// What an input method makes of the text: first what it takes away, then what stays, then what it still composes.
    fn composed(&mut self, mark: Option<(String, [i32; 2])>, put: Option<String>, cut: [u32; 2]) {
        let Some(w) = self.win.live.writes() else { return };
        let t = w.text;
        // what was composed until now goes; without that, what was selected
        let at = w.at.map(|i| byte(t, i));
        // it repeats that there is nothing after each thing it was told
        if mark.is_none() && put.is_none() && cut == [0; 2] && at[2] >= at[3] { return }
        let (from, to) = if at[2] < at[3] { (at[2], at[3]) } else if put.is_some() || mark.is_some() { (at[0].min(at[1]), at[0].max(at[1])) } else { (at[1], at[1]) };
        let mut from = from.saturating_sub(cut[0] as usize);
        while !t.is_char_boundary(from) { from -= 1 }
        let mut to = (to + cut[1] as usize).min(t.len());
        while !t.is_char_boundary(to) { to += 1 }
        let (put, (mark, cursor)) = (put.unwrap_or_default(), mark.unwrap_or_default());
        let mut s = String::new();
        for p in [t.get(..from).unwrap_or(""), &put, &mark, t.get(to..).unwrap_or("")] { s.add(p); }
        let begins = from + put.len();
        let inside = |v: i32| begins + (v.max(0) as usize).min(mark.len());
        let [a, b] = if mark.is_empty() { [begins; 2] } else { [inside(cursor[0]), inside(cursor[1])] };
        let at = [a, b, begins, begins + mark.len()].map(|i| half(&s, i));
        self.win.live.told(&s, at);
        self.win.dirty = true;
    }
    /// Hands what is to be written to a thread that writes, and takes back how it ended.
    fn keep(&mut self) {
        let now = sys::now();
        if self.again.is_some_and(|t| t.wrapping_sub(now) as i32 <= 0) { self.again = None }
        match self.win.keep(&disk::SLOT) {
            Disk::Rests => {}
            Disk::Failed => self.again = Some(now.wrapping_add(AGAIN)),
            Disk::Go => { let bell = self.wake.as_ref().and_then(|w| w.1.again()); sys::aside(Box::new(move || { disk::SLOT.save(disk::Disk::default()); if let Some(b) = bell { b.put(&[0]); } })) }
        }
    }
    /// The person has closed it, or the desktop is gone: nobody sees it any more, and who calls it now begins anew.
    fn drain(self) {
        let Window { host, bell, wake, mut win, .. } = self;
        drop((host, bell));
        win.drain::<_, disk::Disk>(&disk::SLOT, sys::now, || if let Some((f, _)) = &wake { sys::wait(&[(f, false)], 50); f.read(&mut Vec::new()); });
        // what the parts still do comes after: it may hang
        #[cfg(feature = "parts")] carb_desk::rest(sys::now, || { sys::wait(&[], 5); });
    }
    fn draw(&mut self) {
        // no desktop says that nobody sees the window: it only wants no pictures of it
        if !self.host.ready() { if self.win.dirty { let from = *self.late.get_or_insert(sys::now()); if sys::now().wrapping_sub(from) > 1000 { carb::seen(false) } } return }
        self.late = None;
        if self.win.dirty { carb::seen(true) }
        let (host, mut part) = (&mut self.host, Rect::ZERO);
        let d = self.win.draw(sys::now(), |_, p, _| part = p);
        // while something works for the screen, it is tried now and then whether a picture is still wanted
        if let Some(ms) = d.wake { let ms = ms.min(if carb::works() { 3000 } else { u32::MAX }); self.clock.at(if ms == u32::MAX { 0 } else { sys::wall() + ms as u64 }) }
        if let Some((own, px)) = d.own { (self.own, self.bits) = (own, px) }
        if !part.is_empty() { host.put(self.win.live.picture(), part, self.own, &self.bits) }
        if let Some(dark) = d.dark { host.frame(dark) }
    }
}
