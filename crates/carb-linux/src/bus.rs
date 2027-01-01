//! D-Bus, by hand: the one line on which the programs of a desktop speak to each other. What a person has set for all of them
//! comes from here, and notices go out.
use crate::sys::{self, Fd};
use alloc::vec::Vec;
use carb::Grow;
#[cfg(feature = "parts")] use core::sync::atomic::{AtomicU32, Ordering::Relaxed};

/// What is said, value after value; each begins where its own size asks for.
#[derive(Default)]
pub struct Put(Vec<u8>, /** what goes over beside the words */ #[cfg(feature = "parts")] Vec<Fd>);
impl Put {
    fn pad(&mut self, n: usize) { while !self.0.len().is_multiple_of(n) { self.0.add(0) } }
    pub fn b(&mut self, v: u8) -> &mut Put { self.0.add(v); self }
    pub fn u(&mut self, v: u32) -> &mut Put { self.pad(4); self.0.add(v.to_le_bytes().as_slice()); self }
    /// A string, and the path of an object.
    pub fn s(&mut self, s: &str) -> &mut Put { self.u(s.len() as u32); self.0.add(s.as_bytes()); self.0.add(0); self }
    /// An open file, which is the other side's from then on.
    #[cfg(feature = "parts")]
    pub fn h(&mut self, f: Fd) -> &mut Put { let n = self.1.len(); self.1.add(f); self.u(n as u32) }
    #[cfg(feature = "parts")] fn files(&mut self) -> Vec<Fd> { core::mem::take(&mut self.1) }
    #[cfg(not(feature = "parts"))] fn files(&mut self) -> Vec<Fd> { Vec::new() }
    /// What kind of value comes next.
    pub fn g(&mut self, s: &str) -> &mut Put { self.0.add(s.len() as u8); self.0.add(s.as_bytes()); self.0.add(0); self }
    /// Many of a kind, which begin at a multiple of `size`.
    pub fn many(&mut self, size: usize, f: impl FnOnce(&mut Put)) -> &mut Put {
        self.u(0);
        let at = self.0.len();
        self.pad(size);
        let from = self.0.len();
        f(self);
        let n = (self.0.len() - from) as u32;
        if let Some(to) = self.0.get_mut(at - 4..at) { to.iter_mut().zip(n.to_le_bytes()).for_each(|(a, b)| *a = b) }
        self
    }
    /// One of several values that belong together.
    pub fn one(&mut self) -> &mut Put { self.pad(8); self }
}
/// What was said. Past its end everything is zero and empty.
#[derive(Clone, Copy)]
pub struct Get<'a> { all: &'a [u8], at: usize }
impl<'a> Get<'a> {
    fn some(&mut self, size: usize, n: usize) -> &'a [u8] {
        let from = self.at.next_multiple_of(size);
        self.at = from.saturating_add(n).min(self.all.len());
        self.all.get(from..self.at).filter(|b| b.len() == n).unwrap_or(&[])
    }
    pub fn b(&mut self) -> u8 { self.some(1, 1).first().copied().unwrap_or(0) }
    pub fn u(&mut self) -> u32 { self.some(4, 4).as_array().map_or(0, |b| u32::from_le_bytes(*b)) }
    /// Eight bytes: a large number, or one with a fraction (`f64::from_bits`).
    #[cfg(feature = "parts")]
    pub fn t(&mut self) -> u64 { self.some(8, 8).as_array().map_or(0, |b| u64::from_le_bytes(*b)) }
    fn text(&mut self, n: usize) -> &'a str { let b = self.some(1, n.saturating_add(1)); core::str::from_utf8(b.get(..n).unwrap_or(&[])).unwrap_or("") }
    pub fn s(&mut self) -> &'a str { let n = self.u() as usize; self.text(n) }
    pub fn g(&mut self) -> &'a str { let n = self.b() as usize; self.text(n) }
    /// A number that may lie in several wrappings.
    pub fn number(&mut self) -> Option<u32> { for _ in 0..4 { match self.g() { "v" => {} "u" | "b" | "i" => return Some(self.u()), _ => return None } } None }
}
/// A message to us. `answers`: which of ours.
pub struct Msg<'a> { /** who asks us for something, by which number, and what it is about */ #[cfg(feature = "stays")] pub asks: Option<(&'a str, u32)>, #[cfg(feature = "stays")] pub about: &'a str, pub answers: u32, pub failed: bool, pub member: &'a str, pub path: &'a str, pub body: Get<'a> }

#[cfg(feature = "parts")]
impl Msg<'_> {
    /// Has whoever is watched gone, or another one come? `None`: it is about something else.
    pub fn leaves(&self) -> Option<bool> { let mut b = self.body; (self.member == "NameOwnerChanged").then(|| { b.s(); b.s(); b.s().is_empty() }) }
}
pub struct Bus { sock: Fd, out: Vec<u8>, got: Vec<u8>, /** the lines before the two understand each other, and then the first word */ lines: u8, serial: u32, /** open files for the last of what is to be said */ with: Vec<Fd> }
/// A line that is open as long as something works, and whoever hears what comes over it, on a thread aside. When it is cut the
/// thread is through at once: it finds the line at its end. The service on the other side then forgets us.
#[cfg(feature = "parts")]
pub struct Line { sock: carb::Last<Fd>, /** each line has a number: one that was cut has nothing to say about the next */ turn: AtomicU32 }
#[cfg(feature = "parts")]
impl Line {
    pub const fn new() -> Line { Line { sock: carb::Last::new(), turn: AtomicU32::new(0) } }
    /// `lost`: it came to its end by itself. `false`: there is nobody to speak to.
    pub fn open(&'static self, bus: Option<Bus>, hears: impl FnOnce(Bus) + Send + 'static, lost: fn()) -> bool {
        self.cut();
        let Some((b, f)) = bus.and_then(|b| { let f = b.sock.again()?; Some((b, f)) }) else { return false };
        self.sock.put(f);
        let turn = self.turn.load(Relaxed);
        sys::aside(alloc::boxed::Box::new(move || { hears(b); if self.turn.load(Relaxed) == turn { lost() } }));
        true
    }
    pub fn cut(&self) { self.turn.fetch_add(1, Relaxed); if let Some(f) = self.sock.take() { f.hang_up() } }
}
/// Whom to ask, about what, and by which name.
pub type To<'a> = [&'a str; 4];
const BUS: &str = "org.freedesktop.DBus";
impl Bus {
    pub fn session() -> Option<Bus> {
        let all = sys::env(c"DBUS_SESSION_BUS_ADDRESS").and_then(|a| a.to_str().ok()).unwrap_or("");
        let sock = all.split(';').filter_map(|a| a.strip_prefix("unix:")).flat_map(|a| a.split(',')).find_map(|a| {
            let mut p = Vec::new();
            if let Some(name) = a.strip_prefix("abstract=") { p.add(0); p.add(name.as_bytes()); } else { p.add(a.strip_prefix("path=")?.as_bytes()); }
            Fd::dial(&p)
        }).or_else(|| { let mut p = Vec::new(); p.add(sys::env(c"XDG_RUNTIME_DIR")?.to_bytes()); p.add(b"/bus".as_slice()); Fd::dial(&p) })?;
        Some(Bus::on(sock))
    }
    /// The line of the machine and not of the person: its battery, its networks, where it is. Every Linux has it there.
    #[cfg(feature = "parts")]
    pub fn system() -> Option<Bus> { Fd::dial(b"/run/dbus/system_bus_socket").or_else(|| Fd::dial(b"/var/run/dbus/system_bus_socket")).map(Bus::on) }
    fn on(sock: Fd) -> Bus {
        // who we are the kernel tells the other side; the number is only repeated, letter by letter
        let mut out = Vec::new();
        out.add(b"\0AUTH EXTERNAL ".as_slice());
        let (mut n, mut digits) = (sys::who(), Vec::new());
        loop { digits.add(b'0' + (n % 10) as u8); n /= 10; if n == 0 { break } }
        for d in digits.iter().rev() { out.add([b'3', *d].as_slice()); }
        out.add(b"\r\nNEGOTIATE_UNIX_FD\r\nBEGIN\r\n".as_slice());
        let mut b = Bus { sock, out, got: Vec::new(), lines: 0, serial: 0, with: Vec::new() };
        b.call([BUS, "/org/freedesktop/DBus", BUS, "Hello"], "", Put::default());
        b
    }
    pub fn sock(&self) -> &Fd { &self.sock }
    /// Has it more to say than the other side takes at once?
    #[cfg(feature = "parts")] pub fn stuffed(&self) -> bool { !self.out.is_empty() }
    pub fn send(&mut self) -> bool { self.sock.send(&mut self.out, &mut self.with) }
    /// Says what is to be said, and waits so many milliseconds for something to hear; below 0: as long as it takes. `None`: there
    /// is nobody any more.
    #[cfg(feature = "parts")]
    pub fn waits(&mut self, ms: i32) -> Option<bool> { self.send().then(|| sys::wait(&[(&self.sock, !self.out.is_empty())], ms) != 0) }
    /// Says it; the answer comes with this number. `kinds`: one letter for each value. With a file in it it is the first thing
    /// that is asked: answers to others are not heard.
    #[inline(never)]
    pub fn call(&mut self, to: To<'_>, kinds: &str, mut body: Put) -> u32 {
        self.serial += 1;
        let with = body.files();
        // files go with the first byte of what speaks about them; and until the bus has said its first word it reads without
        // them: they would be gone, and it hangs up
        if !with.is_empty() { while (self.lines < 3 || !self.out.is_empty()) && self.send() { sys::wait(&[(&self.sock, !self.out.is_empty())], -1); if !self.hear(|_| {}) { break } } }
        self.out.add(letter(self.serial, to, kinds, &body.0, with.len() as u32).as_slice());
        if !with.is_empty() { self.with = with }
        self.serial
    }
    /// Answers whoever has asked (`Msg::asks`).
    #[cfg(feature = "stays")]
    pub fn answer(&mut self, (who, n): (&str, u32), kinds: &str, body: Put) {
        self.serial += 1;
        let mut m = Put::default();
        m.b(b'l').b(2).b(1).b(1).u(body.0.len() as u32).u(self.serial);
        m.many(8, |m| { m.one().b(5).g("u").u(n).one().b(6).g("s").s(who); if !kinds.is_empty() { m.one().b(8).g("g").g(kinds); } }).one();
        for b in [&m.0, &body.0] { self.out.add(b.as_slice()); }
    }
    /// From now on what everybody hears comes here too, if it fits.
    pub fn listen(&mut self, what: &str) { let mut b = Put::default(); b.s(what); self.call([BUS, "/org/freedesktop/DBus", BUS, "AddMatch"], "s", b); }
    /// Whether somebody of this name is there: every time that changes there is a message (`Msg::leaves`).
    #[cfg(feature = "parts")]
    pub fn watch(&mut self, who: &str) { self.listen(&carb::one(&["type='signal',sender='", BUS, "',member='NameOwnerChanged',arg0='", who, "'"])) }
    /// Reads what has come; `false`: there is no bus any more, and this was the last of it.
    pub fn hear(&mut self, mut f: impl FnMut(Msg<'_>)) -> bool {
        let there = self.sock.take(&mut self.got, &mut Vec::new());
        let got = core::mem::take(&mut self.got);
        let mut rest = got.as_slice();
        while self.lines < 2 && let Some(n) = rest.windows(2).position(|w| w == b"\r\n") {
            if self.lines == 0 && !rest.starts_with(b"OK") { return false }
            self.lines += 1;
            rest = rest.get(n + 2..).unwrap_or(&[]);
        }
        while self.lines >= 2 && let Some(n) = whole(rest) {
            self.lines = 3;
            let (m, more) = rest.split_at_checked(n).unwrap_or((rest, &[]));
            if let Some(m) = read(m) { f(m) }
            rest = more;
        }
        self.got.add(rest);
        there
    }
}
/// Lists, and what nobody has asked for.
#[cfg(any(feature = "parts", test))]
impl<'a> Get<'a> {
    /// The next of several values that belong together; `false`: there is none.
    pub fn one(&mut self) -> bool { self.some(8, 0); self.at < self.all.len() }
    /// The list that comes next, whose values begin at a multiple of `size`.
    pub fn many(&mut self, size: usize) -> Get<'a> {
        let n = self.u() as usize;
        let from = self.at.next_multiple_of(size);
        self.at = from.saturating_add(n).min(self.all.len());
        Get { all: self.all.get(..self.at).unwrap_or(&[]), at: from }
    }
    /// Passes a value by, and the rest of its kind: what comes after it. `deep`: no further into each other than that.
    pub fn skip<'k>(&mut self, kind: &'k str, deep: u32) -> Option<&'k str> {
        let (first, mut rest) = kind.split_at_checked(1)?;
        let deep = deep.checked_sub(1)?;
        match first {
            "y" => { self.some(1, 1); }
            "n" | "q" => { self.some(2, 2); }
            "b" | "u" | "i" | "h" => { self.some(4, 4); }
            "x" | "t" | "d" => { self.some(8, 8); }
            "s" | "o" => { self.s(); }
            "g" => { self.g(); }
            // one of no kind is in an empty list, which only tells what could be in it
            "v" => { let k = self.g(); if !k.is_empty() { self.skip(k, deep)?; } }
            "a" => {
                self.many(match rest.as_bytes().first()? { b'y' | b'g' | b'v' => 1, b'n' | b'q' => 2, b'x' | b't' | b'd' | b'(' | b'{' => 8, _ => 4 });
                // its kind, but nothing of it: past the end everything is empty
                rest = Get { all: &[], at: 0 }.skip(rest, deep)?;
            }
            "(" | "{" => { self.some(8, 0); while !rest.starts_with([')', '}']) { rest = self.skip(rest, deep)? } rest = rest.get(1..)?; }
            _ => return None,
        }
        Some(rest)
    }
}
/// Asks the portal of the desktop for what a person decides in its window, and waits for that on a line of its own: not on the
/// thread that draws. `f` reads the answer: 0, and what has come of it; 1, the person has turned away; 2, nothing came of it.
/// `None`: there is no such portal.
#[cfg(feature = "parts")]
pub fn portal<T>(about: &str, what: &str, kinds: &str, body: Put, f: impl Fn(Get<'_>) -> T) -> Option<T> {
    let (mut bus, [who, path, _]) = (Bus::session()?, PORTAL);
    bus.listen("type='signal',interface='org.freedesktop.portal.Request',member='Response'");
    // with its window open it may end
    bus.watch(who);
    let (asked, mut request, mut said) = (bus.call([who, path, about, what], kinds, body), alloc::string::String::new(), None);
    loop {
        if !bus.send() { return None }
        sys::wait(&[(bus.sock(), false)], -1);
        let ok = bus.hear(|mut m| {
            if m.leaves() == Some(true) { said = Some(None) }
            else if m.answers == asked { if m.failed { said = Some(None) } else { request.add(m.body.s()); } }
            else if m.member == "Response" && !request.is_empty() && m.path == request { said = Some(Some(f(m.body))) }
        });
        if let Some(s) = said { return s }
        if !ok { return None }
    }
}
fn letter(serial: u32, [who, path, about, what]: To<'_>, kinds: &str, body: &[u8], files: u32) -> Vec<u8> {
    let mut m = Put::default();
    m.b(b'l').b(1).b(0).b(1).u(body.len() as u32).u(serial);
    m.many(8, |m| {
        for (key, kind, v) in [(1, "o", path), (6, "s", who), (2, "s", about), (3, "s", what)] { m.one().b(key).g(kind).s(v); }
        if !kinds.is_empty() { m.one().b(8).g("g").g(kinds); }
        if files > 0 { m.one().b(9).g("u").u(files); }
    }).one();
    m.0.add(body);
    m.0
}
/// How long the first message is, if all of it is here.
fn whole(b: &[u8]) -> Option<usize> {
    let mut g = Get { all: b.get(..16)?, at: 4 };
    let (body, _, head) = (g.u() as usize, g.u(), g.u() as usize);
    Some((16 + head).next_multiple_of(8) + body).filter(|n| *n <= b.len())
}
fn read(b: &[u8]) -> Option<Msg<'_>> {
    // the other order of bytes is that of processors nobody runs a desktop on
    if b.first() != Some(&b'l') { return None }
    let mut g = Get { all: b, at: 12 };
    let end = 16 + g.u() as usize;
    let mut m = Msg { #[cfg(feature = "stays")] asks: None, #[cfg(feature = "stays")] about: "", answers: 0, failed: b.get(1) == Some(&3), member: "", path: "", body: Get { all: b.get(end.next_multiple_of(8)..)?, at: 0 } };
    while g.at.next_multiple_of(8) < end {
        g.some(8, 0);
        let (key, kind) = (g.b(), g.g());
        #[cfg(feature = "stays")] match (key, kind) { (7, "s") if b.get(1) == Some(&1) => { m.asks = Some((g.s(), Get { all: b, at: 8 }.u())); continue } (2, "s") => { m.about = g.s(); continue } _ => {} }
        match (key, kind) { (_, "g") => { g.g(); } (5, "u") => m.answers = g.u(), (_, "u") => { g.u(); } (1, "o") => m.path = g.s(), (3, "s") => m.member = g.s(), (_, "s" | "o") => { g.s(); } _ => return None }
    }
    Some(m)
}

/// What the person has set for all programs: dark or light, and whether things may move.
pub struct Wishes { bus: Bus, asked: [u32; 3], pub dark: bool, /** each of two keys says it */ stills: [bool; 2] }
const PORTAL: [&str; 3] = ["org.freedesktop.portal.Desktop", "/org/freedesktop/portal/desktop", "org.freedesktop.portal.Settings"];
/// By which names they go. The second is of GNOME, the third newer and of everybody.
const KEYS: [[&str; 2]; 3] = [["org.freedesktop.appearance", "color-scheme"], ["org.gnome.desktop.interface", "enable-animations"], ["org.freedesktop.appearance", "reduced-motion"]];
impl Wishes {
    pub fn ask() -> Option<Wishes> {
        let mut bus = Bus::session()?;
        let [who, path, about] = PORTAL;
        bus.listen("type='signal',interface='org.freedesktop.portal.Settings',member='SettingChanged'");
        let asked = KEYS.map(|k| { let mut b = Put::default(); b.s(k[0]).s(k[1]); bus.call([who, path, about, "Read"], "ss", b) });
        bus.send();
        Some(Wishes { bus, asked, dark: false, stills: [false; 2] })
    }
    pub fn sock(&self) -> &Fd { self.bus.sock() }
    /// Waits a moment for the first answer: a dark window should not begin with a light picture.
    pub fn first(&mut self) { let until = sys::now().wrapping_add(80); while self.asked[0] != 0 && let left @ 1.. = until.wrapping_sub(sys::now()) as i32 { if sys::wait(&[(self.sock(), false)], left) == 0 || self.hear().is_none() { return } } }
    /// Has anything changed? `None`: nobody will tell any more.
    pub fn hear(&mut self) -> Option<bool> {
        let (was, asked) = ((self.dark, self.still()), &mut self.asked);
        let (dark, [a, b]) = (&mut self.dark, &mut self.stills);
        let mut set = |i: usize, v: u32| match i { 0 => *dark = v == 1, 1 => *a = v == 0, _ => *b = v == 1 };
        let ok = self.bus.hear(|mut m| {
            let which = if m.answers != 0 { let i = asked.iter().position(|a| *a == m.answers); if let Some(a) = i.and_then(|i| asked.get_mut(i)) { *a = 0 } i.filter(|_| !m.failed) } else if m.member == "SettingChanged" { let k = [m.body.s(), m.body.s()]; KEYS.iter().position(|n| *n == k) } else { None };
            if let Some(i) = which && let Some(v) = m.body.number() { set(i, v) }
        });
        ok.then_some((self.dark, self.still()) != was)
    }
    pub fn still(&self) -> bool { self.stills != [false; 2] }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn sent(kinds: &str, f: impl FnOnce(&mut Put)) -> Vec<u8> { let mut b = Put::default(); f(&mut b); letter(5, ["to.whom", "/a/path", "about.what", "Do"], kinds, &b.0, 0) }
    /// Two keys may say that nothing is to move, and it moves again when neither does.
    #[test]
    fn the_person_lets_things_move_again() {
        let (ours, desk) = crate::tests::two("carb.trial.still");
        let mut w = Wishes { bus: Bus::on(ours), asked: [0; 3], dark: false, stills: [false; 2] };
        assert!(desk.put(b"OK 0123\r\nAGREE_UNIX_FD\r\n"));
        let mut says = |[about, key]: [&str; 2], kind: &str, v: u32| {
            let mut b = Put::default();
            b.s(about).s(key).g(kind).u(v);
            assert!(desk.put(&letter(7, ["", "/a", "org.freedesktop.portal.Settings", "SettingChanged"], "ssv", &b.0, 0)));
            (w.hear(), w.still(), w.dark)
        };
        let [dark, moves, less] = KEYS;
        assert_eq!([says(moves, "b", 0), says(moves, "b", 1), says(less, "u", 1), says(dark, "u", 1), says(less, "u", 0), says(dark, "u", 0)],
            [(Some(true), true, false), (Some(true), false, false), (Some(true), true, false), (Some(true), true, true), (Some(true), false, true), (Some(true), false, false)]);
        assert_eq!((says(moves, "b", 0).1, says(less, "u", 1).0, says(less, "u", 0)), (true, Some(false), (Some(false), true, false)), "one of two still says so");
    }
    /// By the rules of D-Bus: each value begins at a multiple of its size, a list says its length without the room before it.
    #[test]
    fn a_letter_is_what_the_bus_expects() {
        let is = letter(1, ["b.c", "/a", "b.c", "D"], "", &[], 0);
        let mut want = std::vec![b'l', 1, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 58, 0, 0, 0];
        want.extend(b"\x01\x01o\0\x02\0\0\0/a\0\0\0\0\0\0\x06\x01s\0\x03\0\0\0b.c\0\0\0\0\0\x02\x01s\0\x03\0\0\0b.c\0\0\0\0\0\x03\x01s\0\x01\0\0\0D\0\0\0\0\0\0\0");
        want.truncate(want.len() - 6);
        want.resize(want.len().next_multiple_of(8), 0);
        assert_eq!(is, want);
        let mut p = Put::default();
        p.b(7).many(8, |p| { p.one().s("x").one().s("y"); });
        assert_eq!(p.0, [7, 0, 0, 0, 14, 0, 0, 0, 1, 0, 0, 0, b'x', 0, 0, 0, 1, 0, 0, 0, b'y', 0]);
    }
    #[test]
    fn a_letter_is_read_as_it_was_written() {
        let all = sent("usv", |b| { b.u(9).s("да").g("v").g("u").u(77); });
        assert_eq!(whole(&all), Some(all.len()));
        for cut in 0..all.len() { assert_eq!(whole(&all[..cut]), None, "{cut}") }
        let mut m = read(&all).unwrap();
        assert_eq!((m.member, m.path, m.answers, m.failed), ("Do", "/a/path", 0, false));
        assert_eq!((m.body.u(), m.body.s(), m.body.number(), m.body.u(), m.body.s()), (9, "да", Some(77), 0, ""));
    }
    #[test]
    fn what_nobody_asked_for_is_passed_by() {
        let all = sent("ua{sv}", |b| { b.u(0).many(8, |b| {
            b.one().s("choices").g("a(ss)").many(8, |b| { b.one().s("a").s("b"); b.one().s("c").s("d"); });
            b.one().s("filter").g("(sa(us))").one().s("x").many(8, |b| { b.one().u(1).s("*.txt"); });
            b.one().s("more").g("a{sv}").many(8, |b| { b.one().s("a").g("s").s("b"); });
            b.one().s("deep").g("v").g("v").g("ay").many(1, |b| { b.b(1).b(2).b(3); });
            b.one().s("uris").g("as").many(4, |b| { b.s("file:///a").s("file:///b%20c"); });
            b.one().s("writable").g("b").u(1);
        }); });
        let mut m = read(&all).unwrap();
        m.body.u();
        let (mut l, mut seen) = (m.body.many(8), Vec::new());
        while l.one() { let (key, kind) = (l.s(), l.g()); if key == "uris" { let mut u = l.many(4); assert_eq!((u.s(), u.s(), u.s()), ("file:///a", "file:///b%20c", "")) } else { assert_eq!(l.skip(kind, 9), Some(""), "{key}") } seen.push(key) }
        assert_eq!(seen, ["choices", "filter", "more", "deep", "uris", "writable"]);
        assert_eq!(Get { all: &[1; 99], at: 0 }.skip("vvvvvv", 3).and(Some(())), None, "no further into each other");
    }
    /// Whatever comes, it is read in steps that end.
    #[test]
    fn nonsense_is_passed_by() {
        let good = sent("us", |b| { b.u(9).s("word"); });
        let mut x = 1u32;
        let mut next = || { x ^= x << 13; x ^= x >> 17; x ^= x << 5; x };
        for _ in 0..50_000 {
            let mut b = good.clone();
            for _ in 0..next() % 4 + 1 { let i = next() as usize % b.len(); b[i] = next() as u8 }
            if let Some(n) = whole(&b) { assert!(n >= 16 && n <= b.len()) }
            if let Some(mut m) = read(&b) { for _ in 0..4 { m.body.s(); m.body.number(); m.body.g(); let mut l = m.body.many(8); for _ in 0..4 { if l.one() { l.s(); let k = l.g(); l.skip(k, 9); } } } }
        }
    }
}
