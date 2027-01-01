//! A window by the words of X11, for the desktops that have no other: said by hand over its socket.
use crate::{GIVES, Host, MOST, Said, keys::Keys, sys::{self, Fd, Shared}, wire::{In, words}};
use alloc::{rc::Rc, string::String, vec::Vec};
use carb::{Grow, Rect, Screen, Touch, Writes};
use carb_desk::{Button, Event, MOUSE, STEP};

/// The names the desktop has numbers for.
#[derive(Clone, Copy, PartialEq, Eq)]
enum N { Protocols, Delete, Ping, Name, Utf8, Motif, State, MostV, MostH, Full, Move, Change, Menu, Clipboard, Targets, Text, Incr, Mine, Active, Icon, Aware, Enter, Position, Status, Leave, Drop, Finished, Drag, Copy, Kinds, List }
const NAMES: [&str; 20] = ["WM_PROTOCOLS", "WM_DELETE_WINDOW", "_NET_WM_PING", "_NET_WM_NAME", "UTF8_STRING", "_MOTIF_WM_HINTS", "_NET_WM_STATE", "_NET_WM_STATE_MAXIMIZED_VERT", "_NET_WM_STATE_MAXIMIZED_HORZ",
    "_NET_WM_STATE_FULLSCREEN", "_NET_WM_MOVERESIZE", "WM_CHANGE_STATE", "_GTK_SHOW_WINDOW_MENU", "CLIPBOARD", "TARGETS", "text/plain;charset=utf-8", "INCR", "CARB", "_NET_ACTIVE_WINDOW", "_NET_WM_ICON"];
/// What a server may have beyond the words every one of them has.
const WORDS: &[&str] = if cfg!(feature = "parts") { &["MIT-SHM", "XKEYBOARD", "XInputExtension", "Present", "MIT-SCREEN-SAVER"] } else { &["MIT-SHM", "XKEYBOARD", "XInputExtension", "Present"] };
/// What another program that drags something says, and we to it. It is an agreement among programs, called XDND.
const DRAGS: &[&str] = if cfg!(feature = "drops") { &["XdndAware", "XdndEnter", "XdndPosition", "XdndStatus", "XdndLeave", "XdndDrop", "XdndFinished", "XdndSelection", "XdndActionCopy", "XdndTypeList", crate::LIST] } else { &[] };
/// The last of the names: over all other windows.
const OVER: &[&str] = if cfg!(feature = "corner") { &["_NET_WM_STATE_ABOVE"] } else { &[] };
/// What another program drags over the window. `files`: not known yet; `asked`: it waits to hear whether we take it.
struct Drag { from: u32, files: Option<bool>, asked: bool }
/// What an answer that is still to come is about.
#[derive(Clone, Copy, PartialEq, Eq)] enum Ask { State, Paste, Keys, Group, Kinds, #[cfg(feature = "corner")] Place(u32) }
/// How wide the edge is by which the window is pulled larger, in units.
const EDGE: i32 = 6;

struct Pix { seg: u32, mem: Shared, w: i32, h: i32 }
/// So much of a text goes in one request.
const PIECE: usize = 1 << 16;
struct Given { to: u32, place: u32, kind: u32, at: usize, text: Rc<String> }
pub struct X11 {
    sock: Fd, out: Vec<u8>, with: Vec<Fd>, got: Vec<u8>, serial: u16, next: u32, asks: Vec<(u16, Ask)>, names: [u32; NAMES.len() + DRAGS.len() + OVER.len()], #[cfg(feature = "corner")] /** where it was before it went to the corner, and whether as large as the screen */ stood: ([i32; 4], bool),
    root: u32, win: u32, gc: u32, /** pixels both sides see: the number of its words, and of the first of its events */ shm: Option<(u8, u8)>, /** and the keyboard */ xkb: Option<(u8, u8)>, /** and fingers */ glass: Option<(u8, u8)>, /** when the screen shows the next picture */ paces: Option<(u8, u8)>, /** and the last one is not shown yet */ beat: bool, /** what turns the screen off */ saver: Option<(u8, u8)>, /** the one that went down on the strip; where it has taken hold of the window */ strip: Option<(i32, Option<(i32, i32)>)>, pix: Option<Pix>, waits: bool, /** the person has put the window away */ away: bool, cursors: [u32; 9],
    dp: u32, size: (i32, i32), most: bool, keys: Keys, at: (i32, i32), root_at: (i32, i32), /** where a button went down last */ from: (i32, i32), time: u32, over: u32, pressed: bool, mine: Option<Rc<String>>, /** what goes to others piece by piece */ given: Vec<Given>, pasted: Vec<u8>, slow: bool,
    drag: Option<Drag>, /** whose files were dropped and are to come; whose are coming */ drops: [Option<u32>; 2],
}
/// Two halves of a word.
fn two(a: i32, b: i32) -> u32 { a as u32 & 0xffff | (b as u32) << 16 }

/// The desktop lets a window say that it is over the others.
#[cfg(feature = "corner")] static ABOVE: core::sync::atomic::AtomicBool = core::sync::atomic::AtomicBool::new(false);
#[cfg(feature = "corner")] pub fn above() -> bool { ABOVE.load(core::sync::atomic::Ordering::Relaxed) }
/// A window is at least so wide and high.
const LEAST: [i32; 2] = [240, 200];
impl X11 {
    pub fn open(title: &str, id: &str, icon: &'static carb::Art, said: &mut Vec<Said>) -> Option<X11> {
        // `:0`, `:1.0`, `unix:0`: on this computer; anything else is another one
        let place = sys::env(c"DISPLAY")?.to_str().ok()?;
        let (host, n) = place.split_once(':')?;
        if !matches!(host, "" | "unix") { return None }
        let n = n.split('.').next()?;
        let mut at = Vec::new();
        for p in [b"/tmp/.X11-unix/X".as_slice(), n.as_bytes()] { at.add(p); }
        let sock = Fd::dial(&at)?;
        let mut x = X11 { sock, out: Vec::new(), with: Vec::new(), got: Vec::new(), serial: 0, next: 0, asks: Vec::new(), names: [0; NAMES.len() + DRAGS.len() + OVER.len()], #[cfg(feature = "corner")] stood: ([0; 4], false), root: 0, win: 0, gc: 0, shm: None, xkb: None, glass: None, paces: None, beat: false, saver: None, strip: None, pix: None, waits: false, away: false, cursors: [0; 9],
            dp: 256, size: (0, 0), most: false, keys: Keys::default(), at: (0, 0), root_at: (0, 0), from: (0, 0), time: 0, over: 0, pressed: false, mine: None, given: Vec::new(), pasted: Vec::new(), slow: false, drag: None, drops: [None; 2] };
        let host = sys::file(b"/proc/sys/kernel/hostname").unwrap_or_default();
        let key = cookie(n, host.trim_ascii()).unwrap_or_default();
        const HOW: &[u8] = b"MIT-MAGIC-COOKIE-1\0\0";
        let m = if key.is_empty() { 0 } else { 18 };
        x.out.add(b"l\0\x0b\0\0\0".as_slice());
        x.out.add([m, 0, key.len() as u8, 0, 0, 0].as_slice());
        if m > 0 { x.out.add(HOW); x.out.add(key.as_slice()); while !x.out.len().is_multiple_of(4) { x.out.add(0) } }
        let hello = x.first(|b| Some(8 + In(b.get(6..8)?).h() as usize * 4))?;
        if hello.first() != Some(&1) { return None }
        let mut i = In(hello.get(12..)?);
        x.next = i.u();
        i.u(); i.u();
        let (maker, _, roots, formats) = (i.h() as usize, i.h(), i.b(), i.b() as usize);
        if roots == 0 { return None }
        i.some(10 + maker.next_multiple_of(4) + formats * 8);
        x.root = i.u();
        i.some(28);
        i.u();
        let (_, _, depth) = (i.b(), i.b(), i.b());
        if depth != 24 { return None }
        x.serial = 0;
        // the names, the extensions and what the person has set, all in one breath
        for n in NAMES.iter().chain(DRAGS).chain(OVER) { x.ask(16, 0, &[n.len() as u32], n.as_bytes()); }
        #[cfg(feature = "corner")] ABOVE.store(true, core::sync::atomic::Ordering::Relaxed);
        for n in WORDS { x.ask(98, 0, &[n.len() as u32], n.as_bytes()); }
        x.ask(20, 0, &[x.root, 23, 31, 0, 1 << 16], &[]);
        for i in 0..x.names.len() { let a = x.answer()?; if let Some(n) = x.names.get_mut(i) { *n = In(a.get(8..)?).u() } }
        let mut has = [None; 5];
        for (h, _) in has.iter_mut().zip(WORDS) { let a = x.answer()?; let mut i = In(a.get(8..)?); let (yes, word, event) = (i.b(), i.b(), i.b()); if yes == 1 { *h = Some((word, event)) } }
        [x.shm, x.xkb, x.glass, x.paces, x.saver] = has;
        let set = x.answer()?;
        let dpi = set.get(32..).unwrap_or(&[]).split(|b| *b == b'\n').find_map(|l| core::str::from_utf8(l.strip_prefix(b"Xft.dpi:")?).ok()?.trim().parse::<u32>().ok()).unwrap_or(96).max(48).min(960);
        x.dp = dpi * 256 / 96;
        if let Some(s) = x.shm { x.ask(s.0, 0, &[], &[]); let a = x.answer()?; let mut i = In(a.get(8..)?); if (i.h(), i.h()) < (1, 2) { x.shm = None } }
        if let Some((g, _)) = x.glass { x.ask(g, 47, &[2 | 2 << 16], &[]); let a = x.answer()?; let mut i = In(a.get(8..)?); if (i.h(), i.h()) < (2, 2) { x.glass = None } }
        if let Some((p, _)) = x.paces { x.ask(p, 0, &[1, 0], &[]); x.answer()?; }
        // the last ones, for not all of their answers are waited for
        if let Some((k, _)) = x.xkb { x.ask(k, 0, &[1], &[]); x.answer()?; x.ask(k, 1, &[0x100 | 7 << 16, 7 << 16, 0], &[]); let s = x.ask(k, 4, &[0x100], &[]); x.asks.add((s, Ask::Group)); x.layout(); }
        x.size = (400 * dpi as i32 / 96, 720 * dpi as i32 / 96);
        (x.win, x.gc) = (x.id(), x.id());
        // keys, buttons, the mouse and its coming and going, size, focus, properties
        let events = 1 | 2 | 4 | 8 | 16 | 32 | 64 | 1 << 15 | 1 << 17 | 1 << 21 | 1 << 22;
        x.ask(1, 0, &[x.win, x.root, 0, two(x.size.0, x.size.1), 1 << 16, 0, 0x800, events], &[]);
        x.ask(55, 0, &[x.gc, x.win, 0], &[]);
        if let Some((p, _)) = x.paces { let id = x.id(); x.ask(p, 3, &[id, x.win, 2], &[]); }
        // fingers of every glass: they come, move and go; without this they would play the mouse
        if let Some((g, _)) = x.glass { x.ask(g, 46, &[x.win, 1, 1 | 1 << 16, 7 << 18], &[]); }
        let n = |x: &X11, n: N| x.n(n);
        x.set(n(&x, N::Protocols), 4, &words(&[n(&x, N::Delete), n(&x, N::Ping)]));
        x.set(39, 31, title.as_bytes());
        x.set(n(&x, N::Name), n(&x, N::Utf8), title.as_bytes());
        // for the bar, and for where windows are chosen: the desktop makes the size it wants out of the nearest one
        let mut all = Vec::new();
        for side in [32, 128] { all.add(side as u32); all.add(side as u32); for p in carb::Drawing::art(icon, side, side).px() { all.add(carb::whole(*p).swap_bytes().rotate_right(8)); } }
        x.set(n(&x, N::Icon), 6, &words(&all));
        let mut class = Vec::new();
        for _ in 0..2 { class.add(id.as_bytes()); class.add(0); }
        x.set(67, 31, &class);
        // no frame of theirs
        x.set(n(&x, N::Motif), n(&x, N::Motif), &words(&[2, 0, 0, 0, 0]));
        if cfg!(feature = "drops") { x.set(n(&x, N::Aware), 4, &words(&[5])); }
        x.least(LEAST.map(|n| x.units(n)));
        x.arrows();
        x.ask(8, 0, &[x.win], &[]);
        said.add(Said::Dp(x.dp));
        said.add(Said::Is(Event::Size(x.size.0, x.size.1, false)));
        Some(x)
    }
    fn n(&self, n: N) -> u32 { self.names.get(n as usize).copied().unwrap_or(0) }
    fn id(&mut self) -> u32 { let id = self.next; self.next += 1; id }
    /// One request: the numbers of its body, and the bytes after them. Its serial number.
    #[inline(never)]
    fn ask(&mut self, what: u8, small: u8, body: &[u32], more: &[u8]) -> u16 {
        let n = 1 + body.len() + more.len().div_ceil(4);
        self.out.add([what, small, n as u8, (n >> 8) as u8].as_slice());
        for v in body { self.out.add(v.to_le_bytes().as_slice()); }
        self.out.add(more);
        while !self.out.len().is_multiple_of(4) { self.out.add(0) }
        self.serial = self.serial.wrapping_add(1);
        self.serial
    }
    /// A property of our window: numbers of 32 bits, or a string.
    fn set(&mut self, name: u32, kind: u32, v: &[u8]) { let wide = kind != 31 && kind != self.n(N::Utf8); self.put_property(self.win, name, kind, wide, v) }
    fn put_property(&mut self, w: u32, name: u32, kind: u32, wide: bool, v: &[u8]) { self.ask(18, 0, &[w, name, kind, if wide { 32 } else { 8 }, (if wide { v.len() / 4 } else { v.len() }) as u32], v); }
    /// Says something to the window manager.
    #[cfg(feature = "corner")] fn large(&mut self, on: bool) { self.tell(self.n(N::State), [on as u32, self.n(N::MostV), self.n(N::MostH), 1, 0]) }
    /// Over all others or not, and there.
    #[cfg(feature = "corner")]
    fn over(&mut self, on: bool, [x, y, w, h]: [i32; 4]) {
        carb_desk::CORNER.so(on);
        crate::news();
        let above = self.names.last().copied().unwrap_or(0);
        self.tell(self.n(N::State), [on as u32, above, 0, 1, 0]);
        self.least(if on { [w, h] } else { LEAST.map(|n| self.units(n)) });
        self.ask(12, 0, &[self.win, 15, x as u32, y as u32, w as u32, h as u32], &[]);
    }
    /// The person cannot make it smaller, and neither can we.
    fn least(&mut self, [w, h]: [i32; 2]) { let mut hints = [0; 18]; (hints[0], hints[5], hints[6]) = (16, w as u32, h as u32); self.set(40, 41, &words(&hints)) }
    fn tell(&mut self, what: u32, v: [u32; 5]) { let e = words(&[33 | 32 << 8, self.win, what, v[0], v[1], v[2], v[3], v[4]]); self.ask(25, 0, &[self.root, 0x18_0000], &e); }
    /// Waits for the first message there is; `how`: how long it is.
    fn first(&mut self, how: impl Fn(&[u8]) -> Option<usize>) -> Option<Vec<u8>> {
        loop {
            if let Some(n) = how(&self.got) && self.got.len() >= n { let rest = carb::gather(self.got.get(n..)?.iter().copied()); let mut m = core::mem::replace(&mut self.got, rest); m.truncate(n); return Some(m) }
            if !self.send() || sys::wait(&[(&self.sock, false)], 5000) == 0 || !self.sock.take(&mut self.got, &mut Vec::new()) { return None }
        }
    }
    /// The answer to the oldest question; what only happens meanwhile is not for a window that is not there yet.
    fn answer(&mut self) -> Option<Vec<u8>> { loop { let m = self.first(long)?; match m.first() { Some(1) => return Some(m), Some(0) => return None, _ => {} } } }
    fn arrows(&mut self) {
        let font = self.id();
        self.ask(45, 0, &[font, 6], b"cursor");
        for (i, sign) in [152, 138, 16, 70, 134, 12, 96, 136, 14].into_iter().enumerate() {
            let c = self.id();
            self.ask(94, 0, &[c, font, font, two(sign, sign + 1), 0, 0xffff_0000, 0xffff_ffff], &[]);
            if let Some(to) = self.cursors.get_mut(i) { *to = c }
        }
    }
    /// Asks what stands on the keys.
    fn layout(&mut self) { if let Some((k, _)) = self.xkb { let s = self.ask(k, 8, &[0x100 | 3 << 16, 0, 0, 0, 0, 0], &[]); self.asks.add((s, Ask::Keys)); } }
    fn units(&self, v: i32) -> i32 { v * self.dp as i32 / 256 }
    /// The edge under the mouse, as Wayland numbers them; 0: none.
    fn edge(&self, (x, y): (i32, i32)) -> u32 {
        if self.most { return 0 }
        let ((w, h), e) = (self.size, self.units(EDGE));
        let side = |c: i32| (if y < c { 1 } else if y >= h - c { 2 } else { 0 }) | if x < c { 4 } else if x >= w - c { 8 } else { 0 };
        if side(e) == 0 { 0 } else { side(2 * e) }
    }
    fn mouse(&mut self, mut m: In<'_>) { self.time = m.u(); m.some(12); self.root_at = (m.n(), m.n()); self.at = (m.n(), m.n()); let s = m.h() as u32; self.keys.hold(s & 0xff, if self.xkb.is_some() { self.keys.state().1 } else { s >> 13 & 3 }) }
    fn on(&mut self, m: &[u8], said: &mut Vec<Said>) -> bool {
        let kind = m.first().copied().unwrap_or(0) & 0x7f;
        let (small, serial) = (m.get(1).copied().unwrap_or(0), In(m.get(2..).unwrap_or(&[])).h());
        let mut i = In(m.get(4..).unwrap_or(&[]));
        match kind {
            0 => {
                self.asks.retain(|a| a.0 != serial);
                // it has said yes to a word and then to nothing said with it: from now on without, and the picture once more
                let word = m.get(10).copied();
                if word.is_some() && word == self.shm.map(|s| s.0) { (self.shm, self.pix, self.waits) = (None, None, false); said.add(Said::Is(Event::Paint)); }
                if word.is_some() && word == self.paces.map(|p| p.0) { (self.paces, self.beat) = (None, false) }
            }
            1 => if let Some((_, a)) = self.asks.iter().find(|a| a.0 == serial).copied() { self.asks.retain(|a| a.0 != serial); self.answered(a, small, m, said) },
            2 => { self.mouse(i); let t = self.keys.types(small as u32); crate::typed(t, said); }
            4 | 5 => {
                self.mouse(i);
                let (down, h) = (kind == 4, self.keys.holds());
                if down { self.from = self.root_at }
                if small >= 4 {
                    if !down { return true }
                    let (mut to, mut by) = match small { 4 => (0, -STEP), 5 => (0, STEP), 6 => (-STEP, 0), 7 => (STEP, 0), _ => return true };
                    if h.shift && to == 0 { (to, by) = (by, to) }
                    said.add(Said::Is(Event::Wheel(self.at.0, self.at.1, to, by, h.ctrl)));
                    return true
                }
                let edge = self.edge(self.at);
                if small == 1 { self.pressed = down && edge == 0 }
                said.add(match (small, down) {
                    (1, true) if edge != 0 => { let to = match edge { 5 => 0, 1 => 1, 9 => 2, 8 => 3, 10 => 4, 2 => 5, 6 => 6, _ => 7 }; self.drags(to); return true }
                    (1 | 3, true) if self.at.1 < self.units(32) => Said::Press { at: self.at, now: self.time, menu: small == 3 },
                    (1, true) => Said::Is(Event::Finger(Touch::Press(h.shift), MOUSE, self.at.0, self.at.1, self.time)),
                    (1, false) => Said::Is(Event::Finger(Touch::Up, MOUSE, self.at.0, self.at.1, self.time)),
                    (3, false) => Said::Is(Event::Finger(Touch::Menu, MOUSE, self.at.0, self.at.1, self.time)),
                    _ => return true,
                });
            }
            6 | 7 => {
                self.mouse(i);
                let e = if self.pressed { 0 } else { self.edge(self.at) };
                if e != self.over || kind == 7 { self.over = e; said.add(Said::Shape); }
                let strip = self.at.1 < self.units(32) && !self.pressed;
                // a finger takes the arrow along, and nothing is under a mouse then: one that is there also moves
                if kind == 6 { said.add(if e != 0 { Said::Is(Event::Left) } else if strip { Said::Strip(self.at) } else { Said::Is(Event::Mouse(self.at.0, self.at.1, self.time)) }); }
                if e != 0 { said.add(Said::Is(Event::Over(None))); }
            }
            8 => if !self.pressed { said.add(Said::Is(Event::Over(None))); said.add(Said::Is(Event::Left)); },
            9 | 10 => if small != 5 { said.add(Said::Is(Event::Front(kind == 9))); },
            12 => { said.add(Said::Is(Event::Paint)); }
            22 => { i.some(16); let size = (i.n(), i.n()); if size != self.size { self.size = size; said.add(Said::Is(Event::Size(size.0, size.1, self.most))); } }
            28 => {
                i.u();
                let (name, _, gone) = (i.u(), i.u(), i.b());
                if name == self.n(N::State) { let s = self.ask(20, 0, &[self.win, name, 0, 0, 32], &[]); self.asks.add((s, Ask::State)); }
                // the next piece of something long
                if GIVES && name == self.n(N::Mine) && gone == 0 && self.slow { self.fetch() }
                if GIVES && gone == 1 { self.piece(In(m.get(4..).unwrap_or(&[])).u(), name) }
            }
            // nobody sees it, and nothing is painted until it is back
            18 | 19 => { i.u(); if i.u() == self.win { self.away = kind == 18 } }
            // a window we were giving to is no more
            17 => { let (_, w) = (i.u(), i.u()); self.given.retain(|g| g.to != w) }
            29 => self.mine = None,
            30 if GIVES => { let (time, _, to, what, kind, place) = (i.u(), i.u(), i.u(), i.u(), i.u(), i.u()); self.hand_over(time, to, what, kind, place) }
            31 if GIVES => {
                i.some(8);
                let (what, _, place) = (i.u(), i.u(), i.u());
                let from = if cfg!(feature = "drops") && what == self.n(N::Drag) { self.drops[0].take() } else { None };
                if place != 0 { self.drops[1] = from; self.pasted.clear(); self.slow = false; self.fetch() } else if let Some(w) = from { self.taken(w, false) }
            }
            33 => {
                i.u();
                let (kind, what) = (i.u(), i.u());
                if cfg!(feature = "drops") { self.dragged(kind, what, [i.u(), i.u(), i.u(), i.u()]) }
                if kind == self.n(N::Protocols) && what == self.n(N::Delete) { said.add(Said::Close); }
                if kind == self.n(N::Protocols) && what == self.n(N::Ping) { let mut b = words(&[33 | 32 << 8, self.root]); b.add(m.get(8..).unwrap_or(&[])); self.ask(25, 0, &[self.root, 0x18_0000], &b); }
            }
            35 if self.glass.is_some_and(|g| g.0 == small) => { i.u(); self.touched(i, said) }
            35 if self.paces.is_some_and(|p| p.0 == small) => self.beat = false,
            k if Some(k) == self.shm.map(|s| s.1) => self.waits = false,
            // another layout, or another keyboard
            k if Some(k) == self.xkb.map(|s| s.1) => if small == 2 { i.some(5); let held = i.b(); i.some(3); self.keys.hold(held as u32, i.b() as u32) } else { self.layout() },
            _ => {}
        }
        true
    }
    fn touched(&mut self, mut m: In<'_>, said: &mut Vec<Said>) {
        let (what, _, now, id) = (m.h(), m.h(), m.u(), m.u() as i32 & 0xff_ffff | 1 << 24);
        m.some(12);
        let mut spot = || (m.u() as i32 >> 16, m.u() as i32 >> 16);
        let (on, at) = (spot(), spot());
        self.time = now;
        // on a button of the window it is its mouse
        let strip = self.strip.filter(|s| s.0 == id);
        said.add(match what {
            18 if at.1 < self.units(32) => { self.strip = Some((id, None)); self.at = at; Said::Press { at, now, menu: false } }
            18 => Said::Is(Event::Finger(Touch::Down, id, at.0, at.1, now)),
            19 => match strip {
                Some((_, Some(held))) => { if !self.most { self.ask(12, 0, &[self.win, 3, (on.0 - held.0) as u32, (on.1 - held.1) as u32], &[]); } return }
                Some(_) => Said::Is(Event::Mouse(at.0, at.1, now)),
                None => Said::Is(Event::Finger(Touch::Move, id, at.0, at.1, now)),
            },
            20 => { if strip.is_some() { self.strip = None } Said::Is(Event::Finger(Touch::Up, if strip.is_some() { MOUSE } else { id }, at.0, at.1, now)) }
            _ => return,
        });
    }
    fn fetch(&mut self) { let s = self.ask(20, 1, &[self.win, self.n(N::Mine), 0, 0, MOST as u32 / 4], &[]); self.asks.add((s, Ask::Paste)); }
    fn answered(&mut self, a: Ask, small: u8, m: &[u8], said: &mut Vec<Said>) {
        let mut i = In(m.get(8..).unwrap_or(&[]));
        match a {
            Ask::State => {
                let has = |n: N| m.get(32..).unwrap_or(&[]).as_chunks::<4>().0.iter().any(|b| u32::from_le_bytes(*b) == self.n(n));
                let most = has(N::Full) || has(N::MostV) && has(N::MostH);
                #[cfg(feature = "full")] said.add(Said::Full(has(N::Full)));
                if most != self.most { self.most = most; said.add(Said::Is(Event::Size(self.size.0, self.size.1, most))); }
            }
            #[cfg(feature = "corner")]
            Ask::Place(size) => {
                // the window on the screen, and its lower right corner is that of the small one
                i.u();
                let (was, most, [w, h]) = ([i.n(), i.n(), self.size.0, self.size.1], self.most, [size >> 16, (size & 0xffff) + 32].map(|n| self.units(n as i32)));
                self.stood = (was, most);
                if most { self.large(false) }
                self.over(true, [was[0] + was[2] - w, was[1] + was[3] - h, w, h]);
            }
            Ask::Paste if !GIVES => {}
            Ask::Paste => {
                let (kind, more, n) = (i.u(), i.u(), i.u() as usize * (small / 8) as usize);
                if kind == self.n(N::Incr) { self.slow = true; return }
                self.pasted.add(m.get(32..32 + n).unwrap_or(&[]));
                let long = more > 0 || self.pasted.len() > MOST;
                if self.slow && n > 0 && !long { return }
                self.slow = false;
                let b = core::mem::take(&mut self.pasted);
                // whoever says more than anybody has written is not heard to the end, and has said nothing
                if long { if let Some(w) = self.drops[1].take() { self.taken(w, false) } return }
                if let Some(w) = self.drops[1].take() { self.taken(w, true); crate::dropped(&b) } else { said.add(Said::Paste(crate::utf8(&b))); }
            }
            Ask::Kinds => { let list = self.n(N::List); if let Some(d) = &mut self.drag { d.files = Some(m.get(32..).unwrap_or(&[]).as_chunks::<4>().0.iter().any(|b| u32::from_le_bytes(*b) == list)) } self.takes() }
            Ask::Group => { let held = i.b(); i.some(3); self.keys.hold(held as u32, i.b() as u32) }
            Ask::Keys => {
                let at = |i: usize| m.get(i).copied().unwrap_or(0) as usize;
                let (first, kinds, count, mut k) = (at(17), at(15), at(20), In(m.get(40..).unwrap_or(&[])));
                let kinds: Vec<_> = carb::gather((0..kinds).map(|_| {
                    let (of, _, _, _, n, keeps, _) = (k.b() as u32, k.b(), k.h(), k.b(), k.b(), k.b() != 0, k.b());
                    // what is held, and to which level it leads; not while the keys for it are nowhere
                    let to = (0..n).filter_map(|_| { let (now, held, level) = (k.b(), k.b(), k.b()); k.some(5); (now != 0).then_some((held as u32, level)) });
                    let to = carb::gather(to);
                    if keeps { k.some(n as usize * 4); }
                    (of, to)
                }));
                let caps: Vec<_> = carb::gather((0..count).map(|_| {
                    let (kinds, groups, wide, n) = ([k.b(), k.b(), k.b(), k.b()], (k.b() & 15) as usize, k.b() as usize, k.h());
                    (kinds, groups, wide, carb::gather((0..n).map(|_| k.u())))
                }));
                let (held, group) = self.keys.state();
                self.keys = Keys::told(first, kinds.into_iter(), caps.into_iter());
                self.keys.hold(held, group);
            }
        }
    }
    /// Says something to a program that drags.
    fn says(&mut self, to: u32, what: N, v: [u32; 4]) { let e = words(&[33 | 32 << 8, to, self.n(what), self.win, v[0], v[1], v[2], v[3]]); self.ask(25, 0, &[to, 0], &e); }
    /// We have what was dropped, or could not have it.
    fn taken(&mut self, from: u32, ok: bool) { self.says(from, N::Finished, [ok as u32, if ok { self.n(N::Copy) } else { 0 }, 0, 0]) }
    /// Files we take, and nothing else.
    fn takes(&mut self) {
        let Some(d) = &mut self.drag else { return };
        if let (from, Some(files), true) = (d.from, d.files, d.asked) { d.asked = false; self.says(from, N::Status, [2 | files as u32, 0, 0, if files { self.n(N::Copy) } else { 0 }]) }
    }
    fn dragged(&mut self, word: u32, from: u32, v: [u32; 4]) {
        let is = |n: N| word == self.n(n);
        if is(N::Enter) {
            // three kinds have room in the word; more are kept by the other window
            let (files, more) = (v[1..].contains(&self.n(N::List)), v[0] & 1 != 0);
            self.drag = Some(Drag { from, files: (files || !more).then_some(files), asked: false });
            if more && !files { let s = self.ask(20, 0, &[from, self.n(N::Kinds), 4, 0, 1 << 12], &[]); self.asks.add((s, Ask::Kinds)); }
        } else if is(N::Position) {
            if let Some(d) = &mut self.drag { d.asked = true }
            self.takes()
        } else if is(N::Leave) { self.drag = None } else if is(N::Drop) {
            if self.drag.take().is_some_and(|d| d.files == Some(true)) { self.drops[0] = Some(from); self.ask(24, 0, &[self.win, self.n(N::Drag), self.n(N::List), self.n(N::Mine), v[1]], &[]); } else { self.taken(from, false) }
        }
    }
    /// Another program wants what we have copied.
    fn hand_over(&mut self, time: u32, to: u32, what: u32, kind: u32, place: u32) {
        let place = if place == 0 { kind } else { place };
        let text = [self.n(N::Utf8), self.n(N::Text), 31];
        let given = match self.mine.clone() {
            Some(t) if text.contains(&kind) => {
                if t.len() <= PIECE { self.put_property(to, place, kind, false, t.as_bytes()) } else {
                    // each piece goes when the one before has been taken away
                    self.ask(2, 0, &[to, 0x800, 1 << 17 | 1 << 22], &[]);
                    self.put_property(to, place, self.n(N::Incr), true, &words(&[t.len() as u32]));
                    self.given.retain(|g| (g.to, g.place) != (to, place));
                    self.given.add(Given { to, place, kind, at: 0, text: t });
                }
                true
            }
            Some(_) if kind == self.n(N::Targets) => { let all = words(&[kind, text[0], text[1], text[2]]); self.put_property(to, place, 4, true, &all); true }
            _ => false,
        };
        let e = words(&[31, time, to, what, kind, if given { place } else { 0 }, 0, 0]);
        self.ask(25, 0, &[to, 0], &e);
    }
    /// The last one is empty: that was all.
    fn piece(&mut self, to: u32, place: u32) {
        let Some(g) = self.given.iter_mut().find(|g| (g.to, g.place) == (to, place)) else { return };
        let (text, kind, at) = (g.text.clone(), g.kind, g.at);
        let some = text.as_bytes().get(at..).unwrap_or(&[]);
        let some = some.get(..PIECE).unwrap_or(some);
        g.at += some.len();
        if some.is_empty() { self.given.retain(|g| (g.to, g.place) != (to, place)) }
        self.put_property(to, place, kind, false, some);
    }
    /// The window manager takes over: moves (8), or pulls at an edge. The hand may be further by now: what counts is where it took hold.
    fn drags(&mut self, how: u32) { self.pressed = false; self.ask(27, 0, &[0], &[]); self.tell(self.n(N::Move), [self.from.0 as u32, self.from.1 as u32, how, 1, 1]) }
    fn fresh(&mut self, w: i32, h: i32) -> Option<()> {
        let word = self.shm?.0;
        if let Some(p) = self.pix.take() { self.ask(word, 2, &[p.seg], &[]); }
        let mut mem = Shared::new((w as usize).checked_mul(h as usize)?)?;
        let (seg, fd) = (self.id(), mem.fd.take()?);
        self.ask(word, 6, &[seg, 1], &[]);
        self.with.add(fd);
        self.pix = Some(Pix { seg, mem, w, h });
        Some(())
    }
}
/// How long the first message is. An answer, and an event of the newer kind, may be longer than the rest.
fn long(b: &[u8]) -> Option<usize> { let kind = b.first()? & 0x7f; Some(32 + if kind == 1 || kind == 35 { In(b.get(4..8)?).u() as usize * 4 } else { 0 }) }
/// The word that lets this person's programs in, from the file the desktop keeps it in: that for this computer, or for any; the
/// file may have those of others, and of what this computer was called before.
fn cookie(display: &str, host: &[u8]) -> Option<Vec<u8>> {
    let mut p = Vec::new();
    match sys::env(c"XAUTHORITY") { Some(f) => { p.add(f.to_bytes()); } None => { p.add(sys::env(c"HOME")?.to_bytes()); p.add(b"/.Xauthority".as_slice()); } }
    key(&sys::file(&p)?, display, host)
}
fn key(mut b: &[u8], display: &str, host: &[u8]) -> Option<Vec<u8>> {
    let mut best = None;
    while !b.is_empty() {
        let mut part = |n: usize| { let (a, c) = b.split_at_checked(n).unwrap_or((&[], &[])); b = c; a };
        let whose = part(2);
        let mut word = || { let n = part(2).as_array().map_or(0, |n| u16::from_be_bytes(*n)); part(n as usize) };
        let (place, n, how, key) = (word(), word(), word(), word());
        if !(n.is_empty() || n == display.as_bytes()) || how != b"MIT-MAGIC-COOKIE-1" { continue }
        let ours = whose == [0xff, 0xff] || whose == [1, 0] && place == host;
        if ours || best.is_none() { best = Some(key) }
        if ours { break }
    }
    best.map(|k| carb::gather(k.iter().copied()))
}
impl Host for X11 {
    fn sock(&self) -> &Fd { &self.sock }
    fn more(&self) -> Option<&Fd> { None }
    fn hears(&mut self, said: &mut Vec<Said>) -> bool {
        if !self.sock.take(&mut self.got, &mut Vec::new()) { return false }
        let got = core::mem::take(&mut self.got);
        let mut rest = got.as_slice();
        while let Some((m, more)) = long(rest).and_then(|n| rest.split_at_checked(n)) { if !self.on(m, said) { return false } rest = more }
        self.got.add(rest);
        true
    }
    fn has_more(&mut self, _: &mut Vec<Said>) {}
    fn send(&mut self) -> bool { self.sock.send(&mut self.out, &mut self.with) }
    fn stuffed(&self) -> bool { !self.out.is_empty() }
    // the server repeats the key itself
    fn repeats(&mut self, _: u32, _: &mut Vec<Said>) -> Option<u32> { None }
    fn ready(&self) -> bool { !self.waits && !self.beat && !self.away }
    fn put(&mut self, s: &Screen, part: Rect, own: Rect, bits: &[u32]) {
        let (w, h) = (s.w(), s.h());
        let mut r = part.meet(s.window());
        // it says when the screen begins anew: before that nobody would see another one
        if let Some((p, _)) = self.paces { self.ask(p, 2, &[self.win, 0, 0, 0, 0, 1, 0, 0, 0], &[]); self.beat = true }
        if self.shm.is_some() && self.pix.as_ref().is_none_or(|p| (p.w, p.h) != (w, h)) { self.fresh(w, h); r = s.window() }
        if let (Some(p), Some(shm)) = (&mut self.pix, self.shm) {
            crate::copy(p.mem.px(), w, (0, 0), s, r, own, bits);
            let seg = p.seg;
            self.ask(shm.0, 3, &[self.win, self.gc, two(w, h), two(r.x, r.y), two(r.w, r.h), two(r.x, r.y), 24 | 2 << 8 | 1 << 16, seg, 0], &[]);
            self.waits = true;
            return
        }
        // through the socket, as many rows at once as a request may hold
        let most = 60_000i32.checked_div(r.w).unwrap_or(1).max(1);
        while r.h > 0 {
            let some = Rect { h: r.h.min(most), ..r };
            let mut px = carb::points(some.area() as usize);
            crate::copy(&mut px, some.w, (-some.x, -some.y), s, some, own, bits);
            self.ask(72, 2, &[self.win, self.gc, two(some.w, some.h), two(some.x, some.y), 24 << 8], &words(&px));
            (r.y, r.h) = (r.y + some.h, r.h - some.h);
        }
    }
    fn frame(&mut self, _: bool) {}
    fn does(&mut self, b: Button) -> bool {
        match b {
            Button::Least => self.tell(self.n(N::Change), [3, 0, 0, 0, 0]),
            #[cfg(feature = "corner")] Button::Most if carb_desk::CORNER.is() => self.corner(0),
            Button::Most => self.tell(self.n(N::State), [2, self.n(N::MostV), self.n(N::MostH), 1, 0]),
            Button::Close => return false,
        }
        true
    }
    // a finger that is ours stays ours: the window manager would wait for a mouse
    fn moves(&mut self) { if let Some(s) = &mut self.strip { s.1 = Some(self.at) } else { self.drags(8) } }
    fn menu(&mut self, _: (i32, i32)) { self.ask(27, 0, &[0], &[]); self.tell(self.n(N::Menu), [2, self.root_at.0 as u32, self.root_at.1 as u32, 0, 0]) }
    fn shape(&mut self, text: bool) {
        // none: the arrow of the desktop
        let i = match self.over { 0 if text => 0, 0 => usize::MAX, 1 => 1, 2 => 2, 4 => 3, 5 => 4, 6 => 5, 8 => 6, 9 => 7, _ => 8 };
        self.ask(2, 0, &[self.win, 0x4000, self.cursors.get(i).copied().unwrap_or(0)], &[]);
    }
    fn take(&mut self, t: String) { if !carb::WRITES { return } self.mine = Some(Rc::new(t)); self.ask(22, 0, &[self.win, self.n(N::Clipboard), self.time], &[]); }
    fn give(&mut self, said: &mut Vec<Said>) {
        if !carb::WRITES { return }
        if let Some(t) = &self.mine { said.add(Said::Paste(carb::own(t))); return }
        self.ask(24, 0, &[self.win, self.n(N::Clipboard), self.n(N::Utf8), self.n(N::Mine), self.time], &[]);
    }
    fn writes(&mut self, _: Option<Writes<'_>>) {}
    fn raise(&mut self, _: &str) { self.tell(self.n(N::Active), [2, 0, 0, 0, 0]) }
    #[cfg(feature = "full")] fn full(&mut self, on: bool) { self.tell(self.n(N::State), [on as u32, self.n(N::Full), 0, 1, 0]) }
    #[cfg(feature = "corner")]
    fn corner(&mut self, size: u32) {
        if (size != 0) == carb_desk::CORNER.is() { return }
        if size != 0 { let s = self.ask(40, 0, &[self.win, self.root, 0], &[]); self.asks.add((s, Ask::Place(size))); return }
        self.over(false, self.stood.0);
        if self.stood.1 { self.large(true) }
    }
    // whoever says it is forgotten when the line ends
    #[cfg(feature = "parts")]
    fn lit(&mut self, on: bool) -> bool { if let Some((s, _)) = self.saver { self.ask(s, 5, &[on as u32], &[]); } self.saver.is_some() }
}
/// Two computers, one of them with an older name, and a word for any: the one for this computer, wherever it stands.
#[cfg(test)]
#[test]
fn the_word_is_that_of_this_computer() {
    let entry = |family: u16, host: &str, n: &str, key: &str| { let mut b = family.to_be_bytes().to_vec(); for w in [host, n, "MIT-MAGIC-COOKIE-1", key] { b.extend((w.len() as u16).to_be_bytes()); b.extend(w.as_bytes()); } b };
    let all = |some: &[Vec<u8>]| key(&some.concat(), "1", b"now").map(|k| String::from_utf8(k).expect("a word"));
    let [old, other, ours, any] = [entry(256, "before", "1", "old"), entry(256, "now", "0", "other"), entry(256, "now", "1", "ours"), entry(0xffff, "", "", "any")];
    assert_eq!(all(&[old.clone(), other.clone(), ours, any.clone()]).as_deref(), Some("ours"));
    assert_eq!(all(&[old.clone(), any]).as_deref(), Some("any"));
    assert_eq!((all(&[other.clone(), old]).as_deref(), all(&[other]), key(b"\x01\0\0\x09x", "1", b"")), (Some("old"), None, None), "better one that may be old than none");
}
