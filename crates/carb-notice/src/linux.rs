//! A desktop of Linux keeps nothing for later, and drops a tap whose program is gone. So another copy of the app, without a
//! window, holds the notices: it is there while something is to come or to be seen, sleeps in between, and the desktop
//! starts it again when the person logs in. No desktop shows a clock in a notice: it says until when.
use crate::{Notice, When};
use alloc::{string::String, vec::Vec};
use carb::{Drawing, Grow, Out};
use core::sync::atomic::{AtomicBool, Ordering::Relaxed};
use carb_linux::{Fd, KEEP, NOTICE, Timer, app, asked, at_login, bus::{Bus, Put}, clock_of, exe, file, leave, moment_of, moves_on, news, now, open_app, opened_with, path, place, put, remove, start, turn, url, utf8, wait, wall, within};
pub fn opened() -> Option<u32> { opened_with(NOTICE) }
pub const WAIT_FOR_US: bool = false;

const NAME: &str = "notices";
/// The keeper finds its socket where a program reads from: whoever could make the socket has started it, and only one can.
const GIVEN: &str = "given";
fn keeper() { if let Some(f) = door() { start(&exe(), &[KEEP, GIVEN], None, Some(&f)); } }
/// The socket, if nobody is there yet; whoever looks at the same moment looks after us.
fn door() -> Option<Fd> {
    let (_first, at) = (Fd::lock(path("notices.lock")?.as_bytes(), true).ok()?, place(NAME)?);
    if Fd::dial(&at).is_some() { None } else { Fd::listen(&at) }
}
pub fn open() {
    if asked(KEEP) { keep(); leave() }
    // something is to come, and this desktop has started nobody
    turn(|| if path(NAME).is_some_and(|p| file(p.as_bytes()).is_some()) { keeper() })
}
/// Hands it over and waits until it is taken: a keeper that is just leaving takes nothing, and there will be another. Away from
/// the window, for that may take seconds.
fn tell(note: &[u8], picture: &[u8]) {
    let mut b = Vec::new();
    for p in [&((note.len() + picture.len()) as u32).to_le_bytes(), note, picture] { b.add(p); }
    for _ in 0..4 {
        if let Some(f) = place(NAME).and_then(|p| Fd::dial(&p)) && f.put(&b) && wait(&[(&f, false)], 1000) != 0 && f.read(&mut Vec::new()).is_some_and(|n| n > 0) { if REFUSED.swap(false, Relaxed) { news() } return }
        keeper();
    }
    REFUSED.store(true, Relaxed);
    news()
}
/// Nobody has taken one: the person will not see it.
static REFUSED: AtomicBool = AtomicBool::new(false);
/// A picture is small there and has to be square, or some desktops press it into one: its middle, as a file has it.
fn middle(d: &Drawing) -> (i32, Vec<u32>) {
    let (w, h) = (d.w().max(1) as usize, d.px().len().checked_div(d.w().max(1) as usize).unwrap_or(0));
    let side = w.min(h);
    (side as i32, carb::gather(d.px().chunks(w).skip((h - side) / 2).take(side).flat_map(|r| r.iter().map(|p| carb_image::whole(*p)).skip((w - side) / 2).take(side))))
}
/// So many hundredths of a ring, clockwise from the top. A bar of the desktop's own would come instead of the text on some.
const SIDE: i32 = 96;
fn ring(full: u8, ink: u32) -> Vec<u32> {
    // in 1/256 px: how far the middle of the line lies from the centre, and half its width
    const FAR: i32 = 40 * 256;
    const HALF: i32 = 6 * 256;
    let turn = full.min(100) as i32 * 360;
    // where the line ends
    let end = (sine(turn), -sine(turn + 9000));
    let [b, g, r, _] = ink.to_le_bytes();
    carb::gather((0..SIDE * SIDE).map(|i| {
        let (x, y) = (i % SIDE * 256 - (SIDE - 1) * 128, i / SIDE * 256 - (SIDE - 1) * 128);
        let off = |x: i32, y: i32| (x * x + y * y).unsigned_abs().isqrt() as i32;
        // beside a line, in pixels of 256 parts
        let seen = |away: i32| (HALF + 128 - away).min(256).max(0);
        let round = seen((off(x, y) - FAR).abs());
        // to the right of the beginning, to the left of the end; past the half, one of the two is enough
        let (after, before) = (x >= 0, end.0 as i64 * y as i64 <= end.1 as i64 * x as i64);
        let within = turn >= 36_000 || if turn > 18_000 { after || before } else { after && before };
        let caps = if turn == 0 { 0 } else { seen(off(x, y + FAR)).max(seen(off(x - end.0 * FAR / 1000, y - end.1 * FAR / 1000))) };
        let line = if within { round } else { caps };
        // what is still missing shows faintly
        u32::from_le_bytes([r, g, b, line.max(round / 4).min(255) as u8])
    }))
}
/// In thousandths, of hundredths of a degree: a parabola of parabolas, never three thousandths off.
fn sine(a: i32) -> i32 { let (x, up) = (a.rem_euclid(18_000) as i64, if a.rem_euclid(36_000) < 18_000 { 1 } else { -1 }); let p = x * (18_000 - x); up * (4000 * p).checked_div(405_000_000 - p).unwrap_or(0) as i32 }
fn picture(id: u32) -> Option<String> { let mut s = String::new(); Out(&mut s).str("notice-").num(id).str(".png"); path(&s) }
pub fn show(n: &Notice<'_>) {
    let file = match n.picture {
        Some(p) => { let (side, px) = middle(p); carb_image::png_of(side, &px) }
        None if n.sign.is_empty() => Vec::new(),
        None => carb_image::png_of(SIDE, &ring(n.full, n.ink)),
    };
    let drawn = !file.is_empty();
    let (at, day, minute) = match n.when { When::In(s) => ((wall() / 1000) as u32 + s, 0, 0), When::At(d, m) => (0, d.max(1), m) };
    let mut s = String::new();
    for v in [n.id, at, day, minute, n.lasts, drawn as u32 | (n.rings as u32) << 1] { Out(&mut s).num(v).str("\0"); }
    for t in [n.title, n.text, n.end, n.sign] { for c in t.chars() { if c != '\0' { s.add(c); } } s.add('\0'); }
    turn(move || tell(s.as_bytes(), &file))
}
pub fn hide(id: u32) { let mut s = String::new(); Out(&mut s).num(id).str("\0"); turn(move || tell(s.as_bytes(), &[])) }
/// A desktop has no question before the first one: it shows them until the person switches them off, and does not say so.
pub fn allowed() -> bool { !REFUSED.load(Relaxed) }
pub fn ask() { let _ = [("gnome-control-center", "notifications"), ("systemsettings", "kcm_notifications"), ("xfce4-notifyd-config", "")].iter().any(|(f, w)| start(f, if w.is_empty() { &[] } else { core::slice::from_ref(w) }, None, None)); }

/// One notice as it is handed over and written down: numbers and texts, a zero after each. A first number alone takes it away.
struct Note { said: Vec<u8>, id: u32, at: i64, day: u32, minute: u32, lasts: u32, drawn: bool, rings: bool, /** its number on the desktop; 0: it is not there */ shown: u32, stage: Stage,
    /** the desktop was told to show it and has not answered yet: by which number */ call: u32, /** what comes after that */ then: Stage, /** and what it shows is to go at once */ shut: bool }
#[derive(Clone, Copy, PartialEq, Eq)] enum Stage { ToCome, There, /** the next time, and the last one */ Rings(i64, i64), /** its last words */ Over }
/// Seconds: from one ring to the next, and until it is quiet.
const AGAIN: i64 = 5;
const PATIENCE: i64 = 600;
const NUMBERS: usize = 6;
const FIELDS: usize = 10;
impl Note {
    fn of(b: &[u8]) -> Note {
        let mut n = b.split(|b| *b == 0).map(|w| w.iter().fold(0u32, |n, d| n.wrapping_mul(10).wrapping_add((d & 15) as u32)));
        let mut n = || n.next().unwrap_or(0);
        let (id, at, day, minute, lasts, how) = (n(), n() as i64, n(), n(), n(), n());
        Note { said: carb::gather(b.iter().copied()), id, at, day, minute, lasts, drawn: how & 1 != 0, rings: how & 2 != 0, shown: 0, stage: Stage::ToCome, call: 0, then: Stage::ToCome, shut: false }
    }
    /// The first note in this, and what comes after it.
    fn first(b: &[u8]) -> Option<(&[u8], &[u8])> { b.split_at_checked(b.iter().enumerate().filter(|b| *b.1 == 0).map(|b| b.0 + 1).nth(FIELDS - 1)?) }
    fn text(&self, i: usize) -> &str { core::str::from_utf8(self.said.split(|b| *b == 0).nth(NUMBERS + i).unwrap_or(&[])).unwrap_or("") }
    /// A day and its minute are another moment where the person is by now.
    fn begins(&self) -> i64 { if self.day != 0 { moment_of(self.day, self.minute) } else { self.at } }
    /// The person has seen it. If it is just being said again, the desktop makes another one of it.
    fn answered(&mut self) { if let Stage::Rings(..) = self.stage { (self.stage, self.then, self.shut) = (Stage::Over, Stage::Over, true) } }
    /// The second at which something is to be done.
    fn due(&self) -> Option<i64> { if self.call != 0 { return None } match self.stage { Stage::ToCome => Some(self.begins()), Stage::There if self.lasts > 0 => Some(self.begins() + self.lasts as i64), Stage::Rings(next, _) => Some(next), _ => None } }
}
enum Heard { Closed(u32), Tapped(u32), Token(String), /** which call, and the number of the notice; `None`: it was refused */ Answer(u32, Option<u32>), /** another desktop, or none any more */ Another }
struct Keeper { bus: Bus, all: Vec<Note>, heard: Vec<Heard>, token: String, /** the desktop has refused one: until when it is not asked again, unless another one comes */ rests: Option<u32> }
/// Milliseconds until then.
const REST: u32 = 60_000;
const DESKTOP: &str = "org.freedesktop.Notifications";
/// Until there is nothing more to do, or the person has logged out. What is still to come lies in the file then.
fn keep() -> Option<()> {
    let given = asked(GIVEN);
    let door = if given { carb_linux::given()? } else { door()? };
    // whoever has started it is about to say why
    let mut patience = if given { 2000 } else { 0 };
    let list = path(NAME)?;
    let (mut k, timer) = (Keeper { bus: Bus::session()?, all: Vec::new(), heard: Vec::new(), token: String::new(), rests: None }, Timer::new()?);
    k.bus.listen("type='signal',interface='org.freedesktop.Notifications'");
    k.bus.watch(DESKTOP);
    let zone = moves_on();
    let mut kept = file(list.as_bytes()).unwrap_or_default();
    let mut rest = kept.as_slice();
    while let Some((a, b)) = Note::first(rest) { k.all.add(Note::of(a)); rest = b; }
    // pictures of notices that went when the person logged out
    for f in within() { if f.strip_prefix("notice-").and_then(|f| f.strip_suffix(".png")?.parse().ok()).is_some_and(|id: u32| k.all.iter().all(|n| n.id != id)) && let Some(p) = path(&f) { remove(&p) } }
    loop {
        k.work();
        let mut list_now = Vec::new();
        for n in k.all.iter().filter(|n| n.call != 0 && !n.shut || n.due().is_some()) { list_now.add(n.said.as_slice()); }
        if list_now != kept {
            if list_now.is_empty() { remove(&list); at_login("", None) } else { put(&list, &list_now, true); if kept.is_empty() { at_login("", Some(KEEP)) } }
            kept = list_now;
        }
        if k.all.is_empty() && wait(&[(&door, false)], core::mem::take(&mut patience)) == 0 { return Some(()) }
        let rests = k.rests.map(|t| t.wrapping_sub(now()) as i32);
        timer.at(k.all.iter().filter_map(Note::due).min().filter(|_| rests.is_none()).map_or(0, |s| s.max(1) as u64 * 1000));
        if !k.bus.send() { return None }
        let has = wait(&[(k.bus.sock(), k.bus.stuffed()), (timer.fd(), false), (&door, false), (zone.as_ref().unwrap_or(&door), false)], rests.map_or(-1, |ms| ms.max(1)));
        if has & 1 != 0 && !k.hear() { return None }
        if has & 8 != 0 && let Some(z) = &zone { z.read(&mut Vec::new()); }
        if has & 4 != 0 && let Some(f) = door.accept() {
            let mut b = Vec::new();
            while b.first_chunk::<4>().is_none_or(|n| b.len() < 4 + u32::from_le_bytes(*n) as usize) && wait(&[(&f, false)], 1000) != 0 && f.read(&mut b).is_none_or(|n| n > 0) {}
            // somebody may only have looked whether we are here
            if let Some((n, b)) = b.split_first_chunk::<4>() && b.len() == u32::from_le_bytes(*n) as usize { f.put(&[1]); k.take(b) }
        }
    }
}
impl Keeper {
    /// Reads what the desktop has said; `false`: there is no bus any more.
    fn hear(&mut self) -> bool {
        let heard = &mut self.heard;
        self.bus.hear(|mut m| {
            if m.answers != 0 { return heard.add(Heard::Answer(m.answers, (!m.failed).then(|| m.body.u()))) }
            if m.leaves().is_some() { return heard.add(Heard::Another) }
            let n = m.body.u();
            match m.member { "NotificationClosed" => heard.add(Heard::Closed(n)), "ActionInvoked" => heard.add(Heard::Tapped(n)), "ActivationToken" => heard.add(Heard::Token(utf8(m.body.s().as_bytes()))), _ => {} }
        })
    }
    /// Asks the desktop for something; its answer comes with this number, some time.
    fn ask(&mut self, what: &str, kinds: &str, body: Put) -> u32 { self.bus.call([DESKTOP, "/org/freedesktop/Notifications", DESKTOP, what], kinds, body) }
    fn close(&mut self, shown: u32) { if shown != 0 { let mut b = Put::default(); b.u(shown); self.ask("CloseNotification", "u", b); } }
    /// A notice and its picture, or a word to take one away. Nobody else touches the pictures.
    fn take(&mut self, b: &[u8]) {
        let (note, drawn) = Note::first(b).unwrap_or((b, &[]));
        let mut n = Note::of(note);
        if let Some(w) = self.all.iter().find(|w| w.id == n.id) { (n.shown, n.call) = (w.shown, w.call) }
        self.all.retain(|w| w.id != n.id);
        if let Some(p) = picture(n.id) { if n.drawn { put(&p, drawn, false); } else { remove(&p) } }
        let goes = note.iter().filter(|b| **b == 0).count() < FIELDS;
        // what is to come later comes instead of the one that is there
        if goes || n.begins() > (wall() / 1000) as i64 { self.close(core::mem::take(&mut n.shown)); n.shut = true }
        if goes { (n.stage, n.then) = (Stage::Over, Stage::Over) }
        self.all.add(n);
    }
    /// Does all that was heard and all that is due.
    fn work(&mut self) {
        let mut all = core::mem::take(&mut self.all);
        for h in core::mem::take(&mut self.heard) {
            match h {
                Heard::Token(t) => self.token = t,
                Heard::Closed(s) => for n in all.iter_mut().filter(|n| n.shown == s) { n.shown = 0; n.answered() },
                Heard::Tapped(s) => for n in all.iter_mut().filter(|n| n.shown == s) {
                    let mut w = String::new();
                    Out(&mut w).str("notice:").num(n.id);
                    open_app(&core::mem::take(&mut self.token), &w);
                    n.answered();
                },
                Heard::Answer(call, said) => for n in all.iter_mut().filter(|n| n.call == call) {
                    n.call = 0;
                    match said {
                        Some(s) if n.shut => self.close(s),
                        Some(s) => (n.shown, n.stage) = (s, n.then),
                        None => self.rests = Some(now().wrapping_add(REST)),
                    }
                },
                // it knows nothing of what stood on the one before: what lasts comes again
                Heard::Another => { self.rests = None; for n in &mut all { n.shown = 0; if n.stage == Stage::There && n.lasts > 0 { n.stage = Stage::ToCome } } }
            }
        }
        if self.rests.is_some_and(|t| t.wrapping_sub(now()) as i32 <= 0) { self.rests = None }
        let now = (wall() / 1000) as i64;
        for n in &mut all {
            let Some(t) = n.due().filter(|t| *t <= now && self.rests.is_none()) else { continue };
            let over;
            (over, n.then) = if let Stage::Rings(_, last) = n.stage {
                // the sound of a desktop is short: said again, it comes again
                (n.lasts > 0, if now < last { Stage::Rings(now + AGAIN, last) } else { Stage::Over })
            } else {
                let over = n.stage == Stage::There || n.lasts > 0 && t + n.lasts as i64 <= now;
                if over && n.text(2).is_empty() { self.close(core::mem::take(&mut n.shown)); n.stage = Stage::Over; continue }
                let last = t + n.lasts as i64 * (over && n.stage != Stage::There) as i64 + PATIENCE;
                (over, if n.rings && (over || n.lasts == 0) && now < last { Stage::Rings(now + AGAIN, last) } else if over { Stage::Over } else { Stage::There })
            };
            (n.call, n.shut) = (self.show(n, over), false);
        }
        // what will not be seen again needs no picture
        all.retain(|n| { let stays = n.shown != 0 || n.call != 0 || n.due().is_some(); if !stays && n.drawn && let Some(p) = picture(n.id) { remove(&p) } stays });
        self.all = all;
    }
    /// The number of the call.
    fn show(&mut self, n: &Note, over: bool) -> u32 {
        let (mut body, sign) = (String::new(), n.text(3));
        // first of all, for of a long text some desktops show only how it begins
        if !over && !sign.is_empty() { plain(&mut body, sign); body.add('\n'); }
        if !over && n.lasts > 0 { let (h, m) = clock_of(n.begins() + n.lasts as i64); Out(&mut body).str("→ ").two(h).str(":").two(m).str("\n"); }
        plain(&mut body, n.text(if over { 2 } else { 1 }));
        let mut b = Put::default();
        b.s(app()[0]).u(n.shown).s("").s(n.text(0)).s(&body);
        // most desktops take a tap on the notice for this, one has a button for it
        b.many(4, |b| { b.s("default").s(app()[0]); });
        b.many(8, |b| {
            // whose it is: by that the desktop finds the page of the app, and in it the picture
            b.one().s("desktop-entry").g("s").s(app()[1]);
            if n.drawn && (!over || sign.is_empty()) && let Some(p) = picture(n.id) { b.one().s("image-path").g("s").s(&url(&p)); }
            // it waits for an answer; of others: shown anew, it goes on without a sound
            if n.rings && (over || n.lasts == 0) { b.one().s("urgency").g("y").b(2); b.one().s("sound-name").g("s").s("alarm-clock-elapsed"); }
            else if n.shown != 0 && !over { b.one().s("suppress-sound").g("b").u(1); } else { b.one().s("sound-name").g("s").s("message-new-instant"); }
        });
        // one with a clock and one that rings stay; how long the others do, the person has set
        b.u(if n.lasts > 0 && !over || n.rings { 0 } else { u32::MAX });
        self.ask("Notify", "susssasa{sv}i", b)
    }
}
/// The text may hold signs of markup.
fn plain(to: &mut String, s: &str) { for c in s.chars() { match c { '&' => to.add("&amp;"), '<' => to.add("&lt;"), '>' => to.add("&gt;"), c => to.add(c) }; } }
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_note_is_read_as_it_was_written() {
        let n = Note::of("3\x0017666000\x000\x000\x001800\x001\x00Скидка\x00Ещё\nдействует\x00Конец\x00\x00".as_bytes());
        assert_eq!((n.id, n.at, n.day, n.minute, n.lasts, n.drawn, n.begins()), (3, 17666000, 0, 0, 1800, true, 17666000));
        assert_eq!([0, 1, 2, 3, 4].map(|i| n.text(i)), ["Скидка", "Ещё\nдействует", "Конец", "", ""]);
        assert_eq!(n.due(), Some(17666000));
        let bad = Note::of(b"99999999999999999999\0\xff\xfe");
        assert_eq!((bad.lasts, bad.text(0)), (0, ""));
    }
    /// A half of a ring is its right half, and the line is as thick at every place.
    #[test]
    fn a_ring_is_as_full_as_it_says() {
        for a in (0..72_000).step_by(37) { assert!((sine(a) as f64 / 1000.0 - (a as f64 / 100.0).to_radians().sin()).abs() < 0.003, "{a}") }
        let lit = |full: u8| ring(full, 0xFF_00_00_00).iter().filter(|p| **p >> 24 > 128).count();
        let all = lit(100);
        assert_eq!(lit(0), 0);
        // the two round ends are a circle of 113 more
        for full in 1..100 { let (is, want) = (lit(full) as i32, all as i32 * full as i32 / 100); assert!((-20..130).contains(&(is - want)), "{full}: {is} of {all}") }
        let half = ring(50, 0xFF_00_00_00);
        for y in 14..82usize {
            let x = (1600.0 - (y as f64 - 47.5).powi(2)).sqrt();
            assert!(half[y * 96 + (47.5 + x) as usize] >> 24 > 128 && half[y * 96 + (47.5 - x) as usize] >> 24 < 128, "{y}")
        }
    }
}
