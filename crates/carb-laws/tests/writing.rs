//! Writing, from outside: a small app, its window and nothing of the core's inside. What a text must be after a key is said
//! by a model that knows only a row of signs; where a cursor must stand is found by trying every place.
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use std::time::{Duration, Instant};
use carb_laws::Lines as _;
use carb::{Act, Acts, App, Build, Clip, Drawing, Env, Hold, Key, Live, Look, Rect, Role, Touch, Window};
use carb_laws::{Rng, all, hold, lasts, look::{look, word}, same_at_any_rate, seeds};

/// The words of the menu over a text, as they stand in it.
const ACTS: [Act; 4] = [Act::Cut, Act::Copy, Act::Paste, Act::All];
/// `line`: like a chat, Enter sends it and it is empty again. `code`: kept in capitals, twelve signs at most. `long`: never
/// scrolls inside. `quick`: in a sheet, and whoever sees it is writing.
#[derive(Default)]
struct Notes { line: String, body: String, code: String, long: String, quick: String, sheet: bool, sent: Vec<String>, taps: u32 }
#[derive(Clone, Copy, PartialEq)]
enum Msg { Send, Tap, Open, Close, Keep }
impl Acts for Notes { fn word(&self, a: Act) -> &'static str { word(a) } }
impl App for Notes {
    type Msg = Msg;
    fn look() -> &'static Look { look() }
    fn screen(u: &mut Build<Self, (), Msg>) {
        u.scroll(|u| {
            u.text(|_, _, t| { t.str("Notes"); }).font(24, 30).pad(16, 16, 8, 16);
            u.write(|n, _, t| { t.str(&n.line); }, |n, t| n.line = t).hint(|_, _, t| { t.str("a line to send"); }).enter(Msg::Send).lines(2).pad(12, 16, 12, 16).bg(Role::Well);
            u.row(|u| { u.text(|_, _, t| { t.str("open"); }).pad(14, 20, 14, 20).tap(Msg::Open); u.space(); u.text(|n, _, t| { t.num(n.taps); }).pad(14, 20, 14, 20).tap(Msg::Tap); });
            u.write(|n, _, t| { t.str(&n.body); }, |n, t| n.body = t).hint(|_, _, t| { t.str("many words, and more of them than fit into one line"); }).lines(6).pad(8, 12, 8, 12).bg(Role::Card).radius(8);
            u.boxed(10, 200);
            u.write(|n, _, t| { t.str(&n.code); }, |n, t| n.code = t.to_uppercase().chars().filter(|c| *c != '\n').take(12).collect()).font(20, 28).bold().pad(6, 6, 6, 6);
            u.boxed(10, 120);
            u.write(|n, _, t| { t.str(&n.long); }, |n, t| n.long = t).pad(4, 9, 4, 9).ink(Role::Accent);
            u.boxed(10, 300);
        });
        u.sheet(|n, _| n.sheet, Msg::Close, |u| { u.write(|n, _, t| { t.str(&n.quick); }, |n, t| n.quick = t).enter(Msg::Keep).ready().lines(3).pad(10, 14, 10, 14).bg(Role::Well); }).pad(16, 16, 16, 16).bg(Role::Card);
    }
    fn update(&mut self, m: Msg) {
        match m {
            Msg::Send => self.sent.push(std::mem::take(&mut self.line)),
            Msg::Tap => self.taps += 1,
            Msg::Open => self.sheet = true,
            Msg::Close => self.sheet = false,
            Msg::Keep => { self.sheet = false; self.sent.push(std::mem::take(&mut self.quick)) }
        }
    }
}

const NO: Hold = Hold { shift: false, ctrl: false };
const SHIFT: Hold = Hold { shift: true, ctrl: false };
const CTRL: Hold = Hold { shift: false, ctrl: true };
/// What the system covers above.
const HEAD: i32 = 24;
/// A window, its clock and its clipboard.
struct Desk { w: Window<Notes>, now: u32, clip: String }
impl Desk {
    fn new(n: Notes, w: i32, h: i32) -> Desk {
        let mut d = Desk { w: Window::new(n), now: 0, clip: String::new() };
        d.w.resize(Env { w, h, still: true, safe: [HEAD, 0, 16, 0], ..Env::EMPTY });
        d.rest();
        d
    }
    /// Writing in the body, which has this text, with the cursor at its beginning.
    fn body(t: &str, w: i32) -> Desk { let mut d = Desk::new(Notes { body: t.into(), ..Notes::default() }, w, 700); d.find(t); d }
    /// Taps its way down the screen to the field that has this text and no Enter of its own.
    fn find(&mut self, t: &str) {
        let mut y = HEAD;
        while self.w.writes().is_none_or(|w| w.sends || w.text != t) { y += 10; assert!(y < self.w.env().h, "no such field"); self.tap(self.w.env().w / 3, y); if self.w.app().sheet { self.key(Key::Back, NO); self.rest() } }
        self.go(0);
    }
    fn frame(&mut self) -> bool { self.w.frame(self.now).again }
    fn rest(&mut self) { for _ in 0..500 { if !self.frame() { return } self.now += 16 } panic!("it never rests") }
    fn key(&mut self, k: Key, h: Hold) -> bool { let used = self.w.key(k, h); self.board(); used }
    fn board(&mut self) { match self.w.clip() { Some(Clip::Take(t)) => self.clip = t, Some(Clip::Give) => { let t = self.clip.clone(); self.w.paste(&t) } None => {} } }
    fn touch(&mut self, t: Touch, x: i32, y: i32) -> bool { let was = self.w.heard(); self.w.touch(t, 0, x, y, self.now); self.board(); self.now += 16; self.frame(); self.w.heard() > was }
    /// One quiet tap, long after the last one.
    fn tap(&mut self, x: i32, y: i32) { self.now += 1000; self.touch(Touch::Down, x, y); self.touch(Touch::Up, x, y); self.rest() }
    fn text(&mut self) -> String { self.w.writes().map(|w| w.text.to_string()).expect("nothing is written") }
    fn at(&mut self) -> [usize; 4] { self.w.writes().map(|w| w.at).expect("nothing is written") }
    fn cursor(&mut self) -> Rect { self.w.writes().map(|w| w.cursor).expect("nothing is written") }
    /// The place of the cursor in units, and where it then stands.
    fn go(&mut self, n: usize) -> Rect { let t = self.text(); self.w.told(&t, [n, n, 0, 0]); self.rest(); self.cursor() }
    /// Where every seventh letter is, seen from the first one; without a frame, so nothing scrolls meanwhile.
    fn lines(&mut self, t: &str) -> Vec<(i32, i32)> {
        let was = self.at();
        let mut at = |n| { self.w.told(t, [n, n, 0, 0]); self.cursor() };
        let first = at(0);
        let all = (0..=units(t)).step_by(7).map(at).map(|r| (r.x - first.x, r.y - first.y)).collect();
        self.w.told(t, was);
        all
    }
    fn press(&mut self, a: Act) { let r = self.w.menu().into_iter().find(|m| ACTS[m.0] == a).unwrap_or_else(|| panic!("the menu has no {}", word(a))).1; self.tap(r.x + r.w / 2, r.y + r.h / 2) }
}

/// What a person sees as one sign each.
const SIGNS: [&str; 24] = ["a", "b", "w", "i", "я", "Щ", "ж", "7", " ", " ", " ", "\n", ".", ",", "-", "(", "e\u{301}", "👍🏽", "👨‍👩‍👧", "🇷🇺", "🇺🇸", "1\u{fe0f}\u{20e3}", "日", "❤\u{fe0f}"];
fn sign(r: &mut Rng) -> String { SIGNS[r.below(SIGNS.len() as u64) as usize].into() }
fn signs(r: &mut Rng, n: u64) -> Vec<String> { (0..r.below(n)).map(|_| sign(r)).collect() }
fn units(t: &str) -> usize { t.encode_utf16().count() }
/// A text as a row of signs. Knows no bytes, no pixels and nothing of how the core does it.
#[derive(Clone, Default)]
struct Model { t: Vec<String>, from: usize, at: usize }
impl Model {
    fn text(&self) -> String { self.t.concat() }
    fn unit(&self, i: usize) -> usize { units(&self.t[..i].concat()) }
    fn ends(&self) -> (usize, usize) { (self.from.min(self.at), self.from.max(self.at)) }
    fn put(&mut self, new: &[String]) { let (a, b) = self.ends(); self.t.splice(a..b, new.iter().cloned()); (self.from, self.at) = (a + new.len(), a + new.len()) }
    fn part_of_word(&self, i: usize) -> bool { self.t.get(i).is_some_and(|s| !" \n.,-(".contains(s.as_str())) }
    fn left(&self, word: bool) -> usize {
        let mut i = self.at;
        if !word { return i.saturating_sub(1) }
        while i > 0 && !self.part_of_word(i - 1) { i -= 1 }
        while i > 0 && self.part_of_word(i - 1) { i -= 1 }
        i
    }
    fn right(&self, word: bool) -> usize {
        let mut i = self.at;
        if !word { return (i + 1).min(self.t.len()) }
        while self.part_of_word(i) { i += 1 }
        while i < self.t.len() && !self.part_of_word(i) { i += 1 }
        i
    }
    fn go(&mut self, to: usize, side: usize, h: Hold) { if h.shift { self.at = to } else { let to = if self.from != self.at && !h.ctrl { side } else { to }; (self.from, self.at) = (to, to) } }
    fn erase(&mut self, to: usize) { if self.from == self.at { self.from = to } self.put(&[]) }
}
/// Keys, the clipboard and a system's keyboard, in any order, with and without frames between them: the text, the cursor and
/// the selection are what the model says, and the app has the same text.
#[test]
fn a_text_is_what_was_written() {
    all(48, |seed| {
        let mut r = Rng::new(seed);
        let mut m = Model { t: signs(&mut r, 40), ..Model::default() };
        let mut d = Desk::body(&m.text(), 160 + r.below(500) as i32);
        for step in 0..900 {
            let h = Hold { shift: r.below(3) == 0, ctrl: r.below(3) == 0 };
            let what = r.below(20);
            match what {
                0..=5 => { let s = sign(&mut r); for c in s.chars() { if c == '\n' { d.key(Key::Enter, NO); } else { d.key(Key::Char(c), NO); } } m.put(&[s]) }
                6 => { let to = m.left(h.ctrl); d.key(Key::Erase, h); m.erase(to) }
                7 => { let to = m.right(h.ctrl); d.key(Key::Delete, h); m.erase(to) }
                8 | 9 => { let (to, side) = (m.left(h.ctrl), m.ends().0); d.key(Key::Left, h); m.go(to, side, h) }
                10 | 11 => { let (to, side) = (m.right(h.ctrl), m.ends().1); d.key(Key::Right, h); m.go(to, side, h) }
                12 => { let (h, end) = (Hold { ctrl: true, ..h }, r.below(2) == 0); d.key(if end { Key::End } else { Key::Home }, h); let to = if end { m.t.len() } else { 0 }; m.go(to, to, h) }
                13 => { let new = signs(&mut r, 12); let t = new.concat(); d.w.paste(&if r.below(2) == 0 { t.replace('\n', "\r\n") } else { t }); m.put(&new) }
                14 => { d.key(Key::Char('a'), CTRL); (m.from, m.at) = (0, m.t.len()) }
                15 | 16 => {
                    let (a, b) = m.ends();
                    let was = d.clip.clone();
                    d.key(Key::Char(if what == 15 { 'c' } else { 'x' }), CTRL);
                    assert_eq!(d.clip, if a == b { was } else { m.t[a..b].concat() }, "the clipboard, seed {seed} step {step}");
                    if what == 16 { m.put(&[]) }
                }
                // a keyboard of a system changes a word it still composes, and says where it is
                17 | 18 => {
                    let a = r.below(m.t.len() as u64 + 1) as usize;
                    let b = (a + r.below(5) as usize).min(m.t.len());
                    let new = signs(&mut r, 5);
                    m.t.splice(a..b, new.iter().cloned());
                    (m.from, m.at) = (r.below(m.t.len() as u64 + 1) as usize, r.below(m.t.len() as u64 + 1) as usize);
                    let at = [m.unit(m.from), m.unit(m.at), m.unit(a), m.unit(a + new.len())];
                    d.w.told(&m.text(), at);
                    assert_eq!(d.at(), at, "seed {seed} step {step}");
                }
                // another device changes a word: what was written stays, and the cursor stays at its letter
                _ => {
                    let at = r.below(m.t.len() as u64 + 1) as usize;
                    // unlike its neighbours: between two equal letters nobody could say which one is new
                    let new = ["Ы", "Ъ", "Э"].into_iter().find(|n| m.t.get(at).is_none_or(|t| t != n) && (at == 0 || m.t[at - 1] != *n)).expect("one of three");
                    m.t.insert(at, new.into());
                    (m.from, m.at) = (m.from + (m.from > at) as usize, m.at + (m.at > at) as usize);
                    d.w.change(|n| n.body = m.text());
                }
            }
            if r.below(3) == 0 { d.now += r.below(40) as u32; d.frame(); }
            assert_eq!(d.text(), m.text(), "seed {seed} step {step}: {what}");
            assert_eq!(d.w.app().body, m.text(), "the app has another text: seed {seed} step {step}: {what}");
            assert_eq!(d.at()[..2], [m.unit(m.from), m.unit(m.at)], "seed {seed} step {step}: {what} {h:?} in {:?}", m.text());
            // the lines of a text do not tell how it came to be
            if step % 9 == 0 { let t = m.text(); assert_eq!(d.lines(&t), Desk::body(&t, d.w.env().w).lines(&t), "the lines of a text that was changed are others: seed {seed} step {step}: {what} in {t:?}") }
            if m.t.len() > 120 { m = Model { t: m.t.split_off(100), ..Model::default() }; d.w.told(&m.text(), [0; 4]) }
        }
    });
}

/// However long a text is: a letter, a step of the cursor, a finger and the menu take less than it takes to break it into
/// lines once.
#[test]
fn a_long_text_holds_nobody_up() {
    let t = "a word and another, ".repeat(20_000);
    let mut d = Desk::body(&t, 400);
    d.w.told(&t, [t.len(), t.len(), 0, 0]);
    d.rest();
    let quick = |d: &mut Desk, f: &mut dyn FnMut(&mut Desk)| (0..7).map(|_| { let t = Instant::now(); f(d); d.frame(); d.at(); t.elapsed() }).min().expect("seven times");
    let once = quick(&mut d, &mut |_| { look().text.lines(&t, 16, 400 * 64, i32::MAX, |_, _, _| {}); });
    let (x, y) = d.w.field().map(|f| (f.x + 60, f.y + f.h / 2)).expect("a field");
    let mut all = vec![("a letter", quick(&mut d, &mut |d| { d.key(Key::Char('w'), NO); })), ("a step", quick(&mut d, &mut |d| { d.key(Key::Up, NO); }))];
    all.push(("a finger", quick(&mut d, &mut |d| { d.touch(Touch::Down, x, y); d.now += 600; d.frame(); d.touch(Touch::Move, x + 40, y); d.touch(Touch::Up, x + 40, y); })));
    assert!(!d.w.menu().is_empty() && d.w.grips().iter().any(|g| !g.is_empty()), "nothing is selected");
    all.push(("the menu", quick(&mut d, &mut |d| { d.frame(); })));
    for (what, took) in all { assert!(took < once, "{what} in a long text takes {took:?}, and breaking it into lines {once:?}") }
}

/// What the font has no end for: a hundred thousand skins on one letter, as many letters of flags, one word without a space.
#[test]
fn no_text_holds_anybody_up() {
    let breaks = |t: &str| { let from = Instant::now(); look().text.lines(t, 16, 400 * 64, i32::MAX, |_, _, _| {}); from.elapsed() };
    let plain = breaks(&"a word and another, ".repeat(5_000)).max(Duration::from_millis(5));
    for (what, t) in [("skins", "\u{1f3fb}"), ("marks", "\u{301}"), ("joiners", "\u{200d}"), ("flags", "\u{1f1e6}"), ("letters", "w"), ("spaces", " "), ("lines", "\n")] {
        let t = format!("a{}", t.repeat(100_000));
        let took = breaks(&t);
        assert!(took < plain * 40, "{what}: a text of 100 000 signs is broken into lines for {took:?}, and plain words for {plain:?}");
        let mut d = Desk::body(&t, 400);
        let from = Instant::now();
        d.rest();
        for k in [Key::Home, Key::End, Key::Left, Key::Right] { d.key(k, NO); d.key(k, CTRL); }
        let (x, y) = d.w.field().map(|f| (f.x + 60, f.y + f.h / 2)).expect("a field");
        for _ in 0..3 { d.touch(Touch::Down, x, y); d.touch(Touch::Up, x, y); }
        d.rest();
        assert!(from.elapsed() < Duration::from_secs(20), "{what}: a text of 100 000 signs is written in for {:?}", from.elapsed());
    }
}
/// Every place of a text is tried: where the cursor stands at each, line by line.
fn places(d: &mut Desk) -> Vec<(usize, Rect)> {
    let t = d.text();
    let mut n = 0;
    let mut all = vec![(0, d.go(0))];
    for c in t.chars() { n += c.len_utf16(); let r = d.go(n); assert!(!d.key(Key::Char('?'), CTRL), "no such command"); if stands(&t, n) { all.push((n, r)) } }
    all
}
/// May a person's cursor stand at unit `n`? Said by the signs the text was made of.
fn stands(t: &str, n: usize) -> bool {
    let mut at = 0;
    let mut rest = t;
    while at < n { let s = SIGNS.iter().filter(|s| rest.starts_with(**s)).max_by_key(|s| s.len()).expect("made of signs"); rest = &rest[s.len()..]; at += units(s) }
    at == n
}
/// The cursor and the finger agree about where every letter is, and so do the keys that go by lines.
#[test]
fn a_finger_finds_every_place() {
    let n: usize = all(32, |seed| {
        let mut r = Rng::new(seed);
        let t = format!("a{}", signs(&mut r, if seed % 4 == 0 { 25 } else { 90 }).concat());
        // so high that nothing scrolls
        let mut d = Desk::new(Notes { long: t.clone(), ..Notes::default() }, 120 + r.below(300) as i32, 3000);
        d.find(&t);
        let all = places(&mut d);
        for (n, at) in &all {
            assert_eq!(d.go(*n), *at, "seed {seed}: the same place is elsewhere");
            let same = |y: i32| all.iter().filter(move |p| p.1.y == y).map(|p| p.1.x);
            let best = |y: i32, x: i32| same(y).map(|p| (p - x).abs()).min();
            // up and down by the lines, and back again to where it came from
            for (k, back, by) in [(Key::Up, Key::Down, -at.h), (Key::Down, Key::Up, at.h)] {
                d.go(*n);
                d.key(k, NO);
                let got = d.cursor();
                let Some(near) = best(at.y + by, at.x) else { assert_eq!(d.at()[1], if k == Key::Up { 0 } else { units(&t) }, "seed {seed}: {k:?} at the edge"); continue };
                assert!(got.y == at.y + by && (got.x - at.x).abs() <= near + 1, "seed {seed}: {k:?} from {at:?} goes to {got:?}, {near} is nearest");
                d.key(back, NO);
                assert_eq!(d.cursor(), *at, "seed {seed}: {k:?} and back");
            }
            for (k, want) in [(Key::Home, same(at.y).min()), (Key::End, same(at.y).max())] { d.go(*n); d.key(k, NO); assert_eq!((Some(d.cursor().x), d.cursor().y), (want, at.y), "seed {seed}: {k:?} from {at:?}") }
            // a finger at the cursor means this place, one elsewhere in the line the nearest one
            for x in [at.x, r.below(d.w.env().w as u64) as i32] {
                d.go(*n);
                d.tap(x.max(0).min(d.w.env().w - 1), at.y + r.below(at.h as u64) as i32);
                let (got, near) = (d.cursor(), best(at.y, x).expect("its own line"));
                assert!(got.y == at.y && (got.x - x).abs() <= near + 1, "seed {seed}: a finger at {x} of the line {} finds {got:?}, {near} is nearest", at.y);
            }
        }
        all.len()
    }).into_iter().sum();
    assert!(n > 800, "too few places: {n}");
}
/// Where a field shows only a part, the part with the cursor is shown, and the finger finds it there.
#[test]
fn the_cursor_is_seen() {
    static LOST: AtomicU32 = AtomicU32::new(0);
    all(16, |seed| {
        let mut r = Rng::new(seed);
        let t = (0..100).map(|i| if i % 50 == 49 { "\n".repeat(7) } else { sign(&mut r) }).collect::<String>();
        let mut d = Desk::body(&t, 120 + r.below(300) as i32);
        let all = places(&mut d);
        for _ in 0..200 {
            let n = all[r.below(all.len() as u64) as usize].0;
            let now = d.go(n);
            let field = d.w.field().expect("a field");
            assert!(now.y >= field.y && now.bottom() <= field.bottom() && now.x >= field.x && now.x <= field.right() && field.bottom() <= 700 - 16 && field.y >= HEAD, "seed {seed}: at {n} the cursor {now:?} is outside of what is seen, {field:?}");
            d.tap(now.x.max(1), now.y + now.h / 2);
            assert_eq!(d.cursor(), now, "seed {seed}: a finger at the cursor moves it");
            // whatever a key does, the cursor is seen after it, even if the text was moved away from it
            let away = (r.below(3) as i32 - 1) * (r.below(900) as i32) << 8;
            d.w.wheel(field.x + field.w / 2, field.y + field.h / 2, (0, away), false);
            d.rest();
            let (now, field) = (d.cursor(), d.w.field().expect("a field"));
            LOST.fetch_add((now.y < field.y || now.bottom() > field.bottom()) as u32, Relaxed);
            d.key([Key::Up, Key::Down, Key::PageUp, Key::PageDown, Key::Enter, Key::Erase, Key::Char('w')][r.below(7) as usize], NO);
            d.rest();
            let (now, field) = (d.cursor(), d.w.field().expect("a field"));
            assert!(now.y >= field.y && now.bottom() <= field.bottom(), "seed {seed}: after a key the cursor {now:?} is outside of {field:?}");
            if d.text() != t { d.w.told(&t, [0; 4]); d.rest() }
        }
    });
    assert!(LOST.load(Relaxed) > 300, "the cursor is hardly ever out of sight: {LOST:?}");
}
/// A keyboard comes over a window, however low that is, and goes again. Whoever has scrolled away from what is written stays there.
#[test]
fn a_keyboard_covers_nothing_that_is_written() {
    let mut d = Desk::body("the last line", 360);
    let room = |d: &mut Desk, left: i32| {
        let e = d.w.env();
        d.w.resize(Env { safe: [HEAD, 0, e.h - HEAD - left, 0], ..e });
        d.rest();
        let c = d.w.writes().expect("nothing is written").cursor;
        c.y >= HEAD && c.bottom() <= HEAD + left
    };
    for left in [400, 90, 60, 300, 40] { assert!(room(&mut d, left), "{left} units are left, and the cursor is not in them") }
    assert!(room(&mut d, 300));
    d.touch(Touch::Down, 350, 290);
    for y in 1..=12 { d.touch(Touch::Move, 350, 290 - y * 20); }
    d.touch(Touch::Up, 350, 50);
    assert!(!room(&mut d, 301) && !room(&mut d, 200), "a finger has scrolled away, and it comes back by itself");
    d.key(Key::Char('x'), NO);
    d.rest();
    assert!(room(&mut d, 60), "who writes does not see where");
}
/// Middle of the line at unit `n`, a little to the right: on the letter that begins there.
fn on(d: &mut Desk, n: usize) -> (i32, i32) { let (a, b) = (d.go(n), d.go(n + 1)); d.go(0); (a.x + (b.x - a.x) / 4, a.y + a.h / 2) }
fn picked(d: &mut Desk) -> String { let [a, b, ..] = d.at(); let t: Vec<u16> = d.text().encode_utf16().collect(); String::from_utf16(&t[a.min(b)..a.max(b)]).expect("whole letters") }
/// Whatever is done to a field with a finger or a mouse, one writes in it from then on, and the keyboard is asked for once the finger is gone;
/// what was written in before is that no more.
#[test]
fn every_hand_opens_a_field() {
    for how in ["a tap", "a finger that rests", "a mouse", "its other button", "a finger that is taken away", "one that goes by"] {
        // where the other field is
        let mut d = Desk::body("one two three", 400);
        let (x, y) = on(&mut d, 5);
        let mut d = Desk::new(Notes { line: "a line".into(), body: "one two three".into(), ..Notes::default() }, 400, 700);
        let line = 100;
        d.tap(133, line);
        assert_eq!(d.text(), "a line", "{how}");
        while d.w.calls() {}
        d.now += 1000;
        let t = match how { "a mouse" => Touch::Press(false), "its other button" => Touch::Menu, _ => Touch::Down };
        d.touch(t, x, y);
        if t == Touch::Down { assert!(!d.w.calls() && d.text() == "a line", "{how}: before it is known what the finger means") }
        match how {
            "a finger that rests" => { for _ in 0..30 { d.now += 16; d.frame(); } assert!(!d.w.calls(), "a keyboard comes under the finger") }
            "one that goes by" => { d.touch(Touch::Move, x, y - 40); }
            _ => {}
        }
        let (end, opens) = match how { "a finger that is taken away" => (Touch::Cancel, false), "one that goes by" => (Touch::Up, false), _ => (Touch::Up, true) };
        d.touch(end, x, if how == "one that goes by" { y - 40 } else { y });
        assert_eq!((d.w.calls(), d.w.calls()), (opens, false), "{how}: the keyboard is asked for");
        d.rest();
        assert_eq!(d.text(), if opens { "one two three" } else { "a line" }, "{how}");
        d.w.paste("!");
        assert_eq!((d.w.app().body.contains('!'), d.w.app().line.contains('!')), (opens, !opens), "{how}");
    }
}
/// Under what a keyboard composes goes a line, as long as that is and no longer; and the cursor is a stroke that one sees, at its place.
#[test]
fn what_is_composed_is_underlined() {
    let t = "one two three four five six seven";
    for dp in [256u16, 512, 768] {
        let big = |v: i32| v * dp as i32 / 256;
        let mut d = Desk::new(Notes { body: t.into(), ..Notes::default() }, big(200), big(500));
        d.w.resize(Env { w: big(200), h: big(500), dp, sp: dp, still: true, ..Env::EMPTY });
        d.rest();
        let mut y = 0;
        while d.w.writes().is_none_or(|w| w.sends || w.text != t) { y += big(10); assert!(y < big(500)); d.tap(big(60), y); if d.w.app().sheet { d.key(Key::Back, NO); } }
        let see = |d: &mut Desk, at: [usize; 4]| { d.w.told(t, at); d.rest(); (0..big(500)).flat_map(|y| Live::picture(&d.w).line(y).to_vec()).collect::<Vec<u32>>() };
        let r = d.w.field().unwrap();
        // it stands at the end, on the last line, in both
        let end = t.len();
        let plain = see(&mut d, [end, end, 0, 0]);
        for (a, b) in [(4, 7), (0, 3), (19, 23), (4, 18), (end - 5, end)] {
            let is = see(&mut d, [end, end, a, b]);
            // each line of what is composed, from its first to its last letter
            let mut want: Vec<Rect> = Vec::new();
            for i in a..b {
                let (from, to) = (d.go(i), d.go(i + 1));
                let to = if to.y == from.y { to.x } else { i32::MAX };
                match want.last_mut() { Some(l) if l.y == from.y => l.w = to.min(r.right()) - l.x, _ => want.push(Rect { x: from.x, y: from.y, w: to.min(r.right()) - from.x, h: from.h }) }
            }
            let line = |r: &Rect| Rect { y: r.y + r.h * 7 / 8, h: big(16) / 14, ..*r };
            let mut seen = 0;
            for (i, (p, q)) in (0..).zip(plain.iter().zip(&is)) {
                let (x, y) = (i % big(200), i / big(200));
                let under = want.iter().any(|w| line(w).holds(x, y));
                assert!(p == q || under, "at {dp}, {a} to {b}: something is painted at {x} {y}, and nothing is composed there");
                seen += usize::from(p != q);
            }
            // all of it but where a space hangs over the end of a line, or a letter is
            let all: i32 = want.iter().map(|w| line(w).area() as i32).sum();
            assert!(seen as i32 > all * 3 / 4, "at {dp}, {a} to {b}: {seen} of {all} points are underlined");
        }
        // the cursor: as wide as an eighth of the letters
        let (at, far) = (d.go(1), d.go(end));
        let (one, two) = (see(&mut d, [1, 1, 0, 0]), see(&mut d, [end, end, 0, 0]));
        let row = |y: i32| (y * big(200)) as usize;
        let y = at.y + at.h / 2;
        let wide = one[row(y)..row(y + 1)].iter().zip(&two[row(y)..]).filter(|(a, b)| a != b).count() as i32;
        assert!(at.y != far.y && wide == (big(16) / 8).max(2), "at {dp}: the cursor is {wide} wide");
    }
}
/// What was written in is closed: at that moment nothing is written any more, and nobody waits for a picture first. A keyboard or a clipboard that
/// comes too late changes nothing.
#[test]
fn a_closed_field_is_deaf_at_once() {
    let mut d = Desk::new(Notes { quick: "quick".into(), body: "body".into(), sheet: true, ..Notes::default() }, 400, 700);
    assert_eq!(d.text(), "quick");
    d.w.change(|n| n.sheet = false);
    d.w.told("late", [4, 4, 0, 0]);
    d.w.paste("later");
    assert!(d.w.writes().is_none() && !d.w.calls());
    d.rest();
    assert!(d.w.writes().is_none());
    assert_eq!((d.w.app().quick.as_str(), d.w.app().body.as_str()), ("quick", "body"));
}
/// A finger that the system takes away from a word of the menu, or from a selection, leaves neither lit nor led.
#[test]
fn a_finger_taken_away_leaves_no_light() {
    let mut d = Desk::body("one two three", 400);
    let two = on(&mut d, 5);
    d.now += 1000;
    d.touch(Touch::Menu, two.0, two.1);
    d.touch(Touch::Up, two.0, two.1);
    d.rest();
    let see = |d: &Desk| (0..700).flat_map(|y| Live::picture(&d.w).line(y).to_vec()).collect::<Vec<u32>>();
    let still = see(&d);
    let r = d.w.menu()[0].1;
    d.touch(Touch::Down, r.x + 5, r.y + 5);
    assert!(d.w.lights() && see(&d) != still);
    d.touch(Touch::Cancel, r.x + 5, r.y + 5);
    d.rest();
    assert!(!d.w.lights() && see(&d) == still, "it stays lit");
}
/// A finger that rests takes a word, and going on takes more; the grips change what is taken, the menu does what it says.
#[test]
fn a_finger_selects() {
    let t = "one two three\nfour five";
    let mut d = Desk::body(t, 400);
    let (two, three, four, five) = (on(&mut d, 5), on(&mut d, 10), on(&mut d, 15), on(&mut d, 20));
    // a keyboard composes the last word meanwhile
    d.w.told(t, [23, 23, 19, 23]);
    d.now += 1000;
    d.touch(Touch::Down, two.0, two.1);
    d.now += 300;
    assert!(d.frame() && picked(&mut d).is_empty(), "too early");
    d.now += 100;
    d.frame();
    assert_eq!(picked(&mut d), "two");
    // and hears that the finger is elsewhere: it repeats that, and composes no more
    d.w.told(t, [4, 7, 0, 0]);
    d.rest();
    assert!(d.w.grips().iter().all(|g| !g.is_empty()), "the keyboard takes the grips from under the finger");
    d.touch(Touch::Move, three.0, three.1);
    assert_eq!(picked(&mut d), "two three", "whole words after a word");
    d.touch(Touch::Move, four.0, four.1);
    assert_eq!(picked(&mut d), "two three\nfour");
    assert!(d.w.menu().is_empty(), "the menu is in the way while the finger moves");
    d.touch(Touch::Move, two.0, two.1);
    assert_eq!(picked(&mut d), "two", "and back");
    d.touch(Touch::Up, two.0, two.1);
    d.rest();
    let offers = |d: &Desk| d.w.menu().iter().map(|m| word(ACTS[m.0])).collect::<Vec<_>>().join(" ");
    assert_eq!(offers(&d), "Cut Copy Paste All");
    d.press(Act::Copy);
    assert_eq!((d.clip.clone().as_str(), picked(&mut d).as_str(), offers(&d).as_str()), ("two", "two", ""));

    // the right grip goes over the left one, and never leaves nothing
    let [_, r] = d.w.grips();
    let (x, y) = (r.x + r.w / 2, r.y + r.h / 2);
    d.now += 1000;
    d.touch(Touch::Down, x, y);
    d.touch(Touch::Move, five.0, five.1 + y - two.1);
    assert_eq!(picked(&mut d), "two three\nfour f", "the letters are above the finger");
    let one = on_screen(&mut d, 1);
    d.touch(Touch::Move, one.0, one.1 + y - two.1);
    assert_eq!(picked(&mut d), "ne ");
    d.touch(Touch::Up, one.0, one.1 + y - two.1);
    d.rest();
    d.press(Act::Cut);
    assert_eq!((d.clip.clone().as_str(), d.text().as_str(), d.at()[..2] == [1, 1]), ("ne ", "otwo three\nfour five", true));

    // a tap where the cursor stands asks for the menu, another one sends it away
    let c = d.cursor();
    d.tap(c.x, c.y + 5);
    assert_eq!(offers(&d), "", "the finger has just come here");
    d.tap(c.x, c.y + 5);
    assert_eq!(offers(&d), "Paste All");
    d.tap(c.x, c.y + 5);
    assert_eq!(offers(&d), "");
    let [_, r] = d.w.grips();
    d.tap(r.x + r.w / 2, r.y + r.h / 2);
    assert_eq!(offers(&d), "Paste All", "its grip asks for it as well");
    d.press(Act::Paste);
    assert_eq!((d.text().as_str(), d.at()[1]), ("one two three\nfour five", 4));
    assert_eq!(d.w.grips(), [Rect::ZERO; 2], "nothing to hold after writing");
    // the lone grip leads the cursor
    let c = d.cursor();
    d.tap(c.x, c.y + 5);
    let [_, r] = d.w.grips();
    let (x, y) = (r.x + r.w / 2, r.y + r.h / 2);
    d.now += 1000;
    d.touch(Touch::Down, x, y);
    d.touch(Touch::Move, five.0, five.1 + y - two.1);
    d.touch(Touch::Up, five.0, five.1 + y - two.1);
    assert_eq!(d.at()[..2], [20, 20]);
    d.tap(five.0, five.1);
    d.press(Act::All);
    assert_eq!((picked(&mut d).as_str(), offers(&d).as_str()), (t, "Cut Copy Paste"));

    // a finger that rests beside a grip takes the word under it, on the grip it only waits
    let c = d.go(6);
    d.tap(c.x, c.y + 3);
    let [_, r] = d.w.grips();
    for (x, y, want) in [(r.x + r.w / 2, r.y + r.h / 2, ""), (c.x + 9, c.bottom() - 2, "two")] {
        d.now += 1000;
        d.touch(Touch::Down, x, y);
        d.now += 500;
        d.frame();
        assert_eq!(picked(&mut d), want);
        d.touch(Touch::Up, x, y);
    }

    // two taps: the word; three: the paragraph
    d.now += 1000;
    for want in ["", "three", "one two three"] { d.touch(Touch::Down, three.0, three.1); d.touch(Touch::Up, three.0, three.1); assert_eq!(picked(&mut d), want) }
    // a finger that moves on scrolls and selects nothing
    let was = d.at();
    d.now += 1000;
    d.touch(Touch::Down, one.0, one.1);
    d.touch(Touch::Move, one.0, one.1 + 60);
    d.now += 600;
    d.frame();
    d.touch(Touch::Up, one.0, one.1 + 60);
    assert_eq!(d.at(), was);
}
/// As `on`, without going there.
fn on_screen(d: &mut Desk, n: usize) -> (i32, i32) { let was = d.at(); let t = d.text(); let mut at = |n| { d.w.told(&t, [n, n, 0, 0]); d.cursor() }; let (a, b) = (at(n), at(n + 1)); d.w.told(&t, was); (a.x + (b.x - a.x) / 4, a.y + a.h / 2) }
/// A word above a field goes away, or is not there: the field is one like others all the same, and does not take the keyboard twice.
#[test]
fn what_leaves_beside_a_field_is_not_the_field() {
    struct Page { there: bool, one: String, two: String }
    impl Acts for Page { fn word(&self, a: Act) -> &'static str { word(a) } }
    impl App for Page {
        type Msg = ();
        fn look() -> &'static Look { look() }
        fn screen(u: &mut Build<Self, (), ()>) {
            u.col(|u| {
                u.write(|p, _, t| { t.str(&p.one); }, |p, t| p.one = t).wide(carb::Len::Fill).high(30);
                u.fade(|p, _| p.there, |u| { u.text(|_, _, t| { t.str("word"); }).high(30); });
                u.write(|p, _, t| { t.str(&p.two); }, |p, t| p.two = t).wide(carb::Len::Fill).high(30).ready();
            });
        }
        fn update(&mut self, (): ()) {}
    }
    let page = |there| { let mut w = Window::new(Page { there, one: "one".into(), two: "two".into() }); w.resize(Env { w: 200, h: 140, ..Env::EMPTY }); for t in 0..40 { w.frame(t * 16); } w };
    let who = |w: &mut Window<Page>| w.writes().map(|w| w.text.to_string());
    assert_eq!(who(&mut page(false)).as_deref(), Some("two"), "a word that is not there keeps the keyboard away");
    let mut w = page(true);
    assert_eq!(who(&mut w).as_deref(), Some("two"), "it was to be ready");
    w.touch(Touch::Down, 0, 40, 15, 640);
    w.touch(Touch::Up, 0, 40, 15, 650);
    w.frame(660);
    assert_eq!(who(&mut w).as_deref(), Some("one"));
    w.change(|p| p.there = false);
    for t in 42..100 { w.frame(t * 16); assert_eq!(who(&mut w).as_deref(), Some("one"), "at {}", t * 16) }
    // and it is written in as before
    w.touch(Touch::Down, 0, 40, 45, 1700);
    w.touch(Touch::Up, 0, 40, 45, 1710);
    w.frame(1720);
    assert_eq!(who(&mut w).as_deref(), Some("two"));
    w.key(Key::Char('x'), NO);
    w.frame(1740);
    assert_eq!((w.app().two.len(), who(&mut w)), (4, Some(w.app().two.clone())));
}
/// A field on its way out is written in no more, though there is another one, and its text stands where it stood.
#[test]
fn a_field_that_leaves_stands_as_it_stood() {
    #[derive(Clone)]
    struct Page { there: bool, long: String, other: String }
    impl Acts for Page { fn word(&self, a: Act) -> &'static str { word(a) } }
    impl App for Page {
        type Msg = ();
        fn look() -> &'static Look { look() }
        fn screen(u: &mut Build<Self, (), ()>) {
            u.col(|u| {
                u.write(|p, _, t| { t.str(&p.other); }, |p, t| p.other = t).high(30);
                u.fade(|p, _| p.there, |u| { u.write(|p, _, t| { t.str(&p.long); }, |p, t| p.long = t).ready().font(16, 20).lines(4); });
            });
        }
        fn update(&mut self, (): ()) {}
    }
    let long = (0..12).map(|i| format!("line {i}\n")).collect::<String>();
    let mut w = Window::new(Page { there: true, long: long.clone(), other: "other".into() });
    w.resize(Env { w: 200, h: 140, ..Env::EMPTY });
    for t in 0..40 { w.frame(t * 16); }
    let end = units(&long);
    w.told(&long, [end, end, 0, 0]);
    for t in 40..80 { w.frame(t * 16); }
    // without the last line, where the cursor is
    let see = |w: &Window<Page>| (30..90).flat_map(|y| Live::picture(w).line(y).iter().flat_map(|p| p.to_le_bytes()).collect::<Vec<_>>()).collect::<Vec<u8>>();
    let was = see(&w);
    assert_eq!(w.writes().map(|w| (w.text == long, w.cursor.y)), Some((true, 90)));
    w.change(|p| p.there = false);
    // the first moments of its way out: a little paler, and nothing has moved
    for t in [1280, 1281, 1284] {
        assert!(w.frame(t).again && w.writes().is_none(), "it is on its way out, and is written in");
        let far = was.iter().zip(see(&w)).map(|(a, b)| a.abs_diff(b)).max();
        assert!(far < Some(60), "{t}: the text has jumped, {far:?}");
    }
    assert!(!w.key(Key::Char('x'), NO));
    for t in 81..200 { w.frame(t * 16); }
    assert!(w.writes().is_none() && w.app().long == long && w.app().other == "other");
}
/// A finger moves the field it is on while there is more of the text on that side, and then the page the field is in.
#[test]
fn a_field_at_its_end_lets_the_page_go_on() {
    let mut d = Desk::body(&"line\n".repeat(14), 360);
    let mut drag = |by: i32| {
        let (f, c) = (d.w.field().expect("a field"), d.cursor());
        let (x, y) = (f.x + f.w / 2, f.y + f.h / 2);
        d.now += 1000;
        d.touch(Touch::Down, x, y);
        for i in 1..=10 { d.touch(Touch::Move, x, y + by * i / 10); }
        // it stands before it leaves, so nothing is thrown
        d.now += 300;
        d.touch(Touch::Up, x, y + by);
        d.rest();
        let (g, k) = (d.w.field().expect("a field"), d.cursor());
        // how far the page went, and the text in the field
        (g.y - f.y, k.y - g.y - (c.y - f.y))
    };
    assert_eq!(drag(60), (0, 0), "there is nothing before the first line, and nothing above the page");
    let (page, text) = drag(-60);
    assert!(page == 0 && text < -30, "the text did not move first: the page {page}, the text {text}");
    for _ in 0..9 { drag(-40); }
    let (page, text) = drag(-60);
    assert!(page <= 0 && text == 0, "the text went on past its end: {text}");
    let (page, text) = (0..9).map(|_| drag(40)).fold((0, page), |a, b| (a.0 + b.0, a.1 + b.1));
    assert!(text > 100 && page > 40, "back again both must move: the page {page}, the text {text}");
}
/// A mouse presses, draws over letters, and has a menu under its other button.
#[test]
fn a_mouse_selects() {
    let mut d = Desk::body("one two three\nfour five", 400);
    let (one, two, five) = (on(&mut d, 1), on(&mut d, 5), on(&mut d, 20));
    d.now += 1000;
    assert!(d.touch(Touch::Press(false), two.0, two.1) && d.at()[..2] == [5, 5], "at once, not when the button goes up");
    d.touch(Touch::Move, five.0, five.1);
    d.touch(Touch::Up, five.0, five.1);
    assert_eq!((picked(&mut d).as_str(), d.w.grips(), d.w.menu().len()), ("wo three\nfour f", [Rect::ZERO; 2], 0));
    d.now += 1000;
    d.touch(Touch::Press(true), one.0, one.1);
    d.touch(Touch::Up, one.0, one.1);
    assert_eq!(picked(&mut d), "ne t", "with Shift the other end stays");
    d.touch(Touch::Menu, two.0 - 6, two.1);
    d.touch(Touch::Up, two.0 - 6, two.1);
    assert_eq!((picked(&mut d).as_str(), d.w.menu().len()), ("ne t", 4), "the menu is about what is selected");
    d.press(Act::Copy);
    assert_eq!(d.clip, "ne t");
    // so it is up to either end, and beyond it no more
    let ends = [0, 1, 5, 6].map(|n| d.go(n));
    for (i, c) in ends.into_iter().enumerate() {
        let t = d.text();
        d.w.told(&t, [1, 5, 0, 0]);
        d.touch(Touch::Menu, c.x, c.y + 5);
        d.touch(Touch::Up, c.x, c.y + 5);
        assert_eq!(d.at()[..2], [[0, 0], [1, 5], [1, 5], [6, 6]][i]);
        d.key(Key::Back, NO);
    }
    // a word that was taken goes on from its beginning, also after the hand has shaken a little
    d.go(0);
    d.now += 1000;
    for _ in 0..2 { d.touch(Touch::Press(false), two.0, two.1); }
    d.touch(Touch::Move, two.0 - 2, two.1);
    d.touch(Touch::Up, two.0 - 2, two.1);
    d.key(Key::Right, SHIFT);
    assert_eq!(picked(&mut d), "two ");
    let t = d.text();
    d.w.told(&t, [1, 5, 0, 0]);
    d.touch(Touch::Menu, five.0, five.1);
    assert_eq!((d.at()[..2].to_vec(), d.w.menu().len()), (vec![20, 20], 2), "elsewhere it is about that place");
    d.key(Key::Char('v'), CTRL);
    assert_eq!((d.text().as_str(), d.w.menu().len()), ("one two three\nfour fne tive", 0));
    d.key(Key::Char('z'), CTRL);
    d.now += 1000;
    for want in ["", "two", "one two three"] { d.touch(Touch::Press(false), two.0, two.1); d.touch(Touch::Up, two.0, two.1); assert_eq!(picked(&mut d), want) }
    d.now += 1000;
    for _ in 0..2 { d.touch(Touch::Press(false), two.0, two.1); }
    d.touch(Touch::Move, five.0, five.1);
    assert_eq!(picked(&mut d), "two three\nfour five", "by words after two presses");
    d.touch(Touch::Up, five.0, five.1);
    d.w.mouse(Some(two));
    d.rest();
    assert_eq!(d.w.over(), 1, "over a text");
    d.w.mouse(Some((2, HEAD + 2)));
    d.rest();
    assert_eq!(d.w.over(), 0, "beside it");
}
/// Where both grips are near a finger, the nearer one goes with it. No menu is in its way while it goes, and one comes when it lets go. A key, a letter
/// and a mouse take all of that away.
#[test]
fn grips_and_a_menu_come_and_go() {
    let t = "i one two three";
    let twice = |d: &mut Desk| {
        let c = d.go(0);
        d.now += 1000;
        for _ in 0..2 { d.touch(Touch::Down, c.x + 1, c.y + 5); d.touch(Touch::Up, c.x + 1, c.y + 5); }
        d.rest();
        assert_eq!((picked(d).as_str(), d.w.menu().len()), ("i", 4));
    };
    let mut d = Desk::body(t, 400);
    let (a, b, far) = (d.go(0), d.go(1), d.go(12));
    let mut led = [0; 2];
    for x in a.x - 20..b.x + 21 {
        let side = (a.x + b.x).cmp(&(2 * x)) as i32;
        if side == 0 { continue }
        twice(&mut d);
        assert!(d.w.grips().iter().all(|g| g.w == 22));
        d.touch(Touch::Down, x, a.bottom() + 11);
        d.touch(Touch::Move, far.x + 1, a.bottom() + 11);
        assert_eq!((d.at()[..2].to_vec(), d.w.menu().len()), (vec![(side > 0) as usize, 12], 0), "a finger at {x} between {} and {}", a.x, b.x);
        d.touch(Touch::Up, far.x + 1, a.bottom() + 11);
        assert_eq!(d.w.menu().len(), 4);
        led[(side > 0) as usize] += 1;
    }
    assert!(led[0] > 15 && led[1] > 15, "{led:?}");
    // also when what is written is what was there
    for how in 0..6 {
        twice(&mut d);
        d.now += 1000;
        match how {
            0 => { d.key(Key::Right, NO); }
            1 => { d.key(Key::End, SHIFT); }
            2 => { d.key(Key::Char('i'), NO); }
            3 => { d.w.paste("i"); }
            4 => { d.key(Key::Erase, NO); d.key(Key::Char('i'), NO); }
            _ => { d.touch(Touch::Press(false), far.x, far.y + 5); d.touch(Touch::Up, far.x, far.y + 5); }
        }
        d.rest();
        assert_eq!((d.w.grips(), d.w.menu().len()), ([Rect::ZERO; 2], 0), "{how}");
    }
    // a word of the menu is pressed by who lets go of it, and not by who has gone away from it in between
    for (by, does) in [(0, true), (7, true), (9, false), (40, false)] { for (dx, dy) in [(by, 0), (-by, 0), (0, by), (0, -by)] {
        twice(&mut d);
        d.clip.clear();
        let r = d.w.menu()[1].1;
        let (x, y) = (r.x + r.w / 2, r.y + r.h / 2);
        d.now += 1000;
        d.touch(Touch::Down, x, y);
        d.touch(Touch::Move, x + dx, y + dy);
        d.touch(Touch::Move, x, y);
        d.touch(Touch::Up, x, y);
        assert_eq!(d.clip == "i", does, "gone away by {dx} {dy}");
    } }
}
/// A key that goes by pages goes by as many lines as are seen, but one: what was the last one is the first one then.
#[test]
fn a_page_is_what_is_seen() {
    let t = "ab\n".repeat(30);
    for (long, seen) in [(false, 6), (true, 31)] {
        let mut d = Desk::new(if long { Notes { long: t.clone(), ..Notes::default() } } else { Notes { body: t.clone(), ..Notes::default() } }, 400, 1600);
        d.find(&t);
        for from in [0, 1, 7, 20, 29] { for (k, side) in [(Key::PageDown, 1), (Key::PageUp, -1)] { for h in [NO, SHIFT] {
            d.go(from * 3 + 1);
            d.key(k, h);
            d.rest();
            let to = from as i32 + side * (seen - 1);
            // past the first line and past the last one there is their end
            let to = if to < 0 { 0 } else if to > 30 { 90 } else if to == 30 { 90 } else { to as usize * 3 + 1 };
            assert_eq!(d.at()[..2], [if h.shift { from * 3 + 1 } else { to }, to], "from {from} by {k:?}, and {seen} lines are seen");
        } } }
    }
}
/// The menu lies in the window whatever the window is, over the cursor or under it, each thing in it is large enough for a finger and does not lie on
/// another, and what is selected can be read while it is there. Its words have air around them, a line stands between two
/// of them, and all its lines are of one width.
#[test]
fn the_menu_has_a_place() {
    let (mut seen, mut sides, mut middle) = (0, [0; 2], 0);
    for w in [90, 130, 200, 360, 900] { for (dp, h, sp) in [(256, 700, 256), (256, 700, 512), (512, 1400, 512), (128, 350, 128), (128, 350, 180)] {
        let n = Notes { body: "one two three four\n\n\n\n\nlast one".into(), ..Notes::default() };
        let mut d = Desk::new(Notes::default(), w, h);
        d.w.resize(Env { w: w * dp as i32 / 256, h, dp, sp, still: true, safe: [HEAD, 0, 16, 0], ..Env::EMPTY });
        d.w.change(|a| a.body = n.body.clone());
        d.rest();
        d.find(&n.body);
        for at in [0, 9, 18, 21, 23, 30] {
            // in the middle of the page, with all of it selected, and scrolled to the upper edge
            for (all, high) in [(false, false), (true, false), (false, true)] {
                d.go(at);
                let mut c = d.cursor();
                if high {
                    d.w.wheel(2, HEAD + 2, (0, c.y - HEAD - 3 << 8), false);
                    d.rest();
                    c = d.cursor();
                }
                d.tap(c.x, c.y + c.h / 2);
                if d.w.menu().is_empty() { d.tap(c.x, c.y + c.h / 2) }
                if all { d.press(Act::All) }
                let (e, menu, c) = (d.w.env(), d.w.menu(), d.cursor());
                let room = Rect::new(0, HEAD, e.w, e.h - HEAD - 16);
                assert!(menu.len() >= 2);
                for (i, (a, r)) in menu.iter().enumerate() {
                    assert!(r.meet(room) == *r || e.w * 256 / (dp as i32) < 100, "{} at {r:?} is outside of {e:?}", word(ACTS[*a]));
                    assert!(r.h >= 44 * dp as i32 / 256 && r.w > 0);
                    assert!(menu[..i].iter().all(|(_, o)| o.meet(*r).is_empty()), "two things at one place");
                    assert!(all || r.meet(Rect { w: 1, ..c }).is_empty(), "{} lies on the cursor {c:?}: {r:?} in {e:?}", word(ACTS[*a]));
                }
                if e.w * 256 / (dp as i32) < 200 { seen += 1; continue }
                let (d1, px, p) = (|v: i32| v * dp as i32 / 256, (14 * sp as i32 + 128) >> 8, carb::Live::picture(&d.w));
                let (left, right) = (menu.iter().map(|m| m.1.x).min(), menu.iter().map(|m| m.1.right()).max());
                if !all {
                    // its middle is over the cursor while there is room to the sides; it is above it, or, without room there, below its grip
                    let (l, r, top, end) = (left.unwrap(), right.unwrap(), menu[0].1.y, menu[menu.len() - 1].1.bottom());
                    // nearer to it only where the upper edge does not let it go further
                    let (mid, above) = ((l + r) / 2, c.y - end == d1(8) || top == HEAD + d1(8) && (0..d1(8)).contains(&(c.y - end)));
                    assert!(l <= d1(8) + 1 || r >= e.w - d1(8) - 1 || (mid - c.x).abs() <= 1, "its middle is at {mid}, and that of the cursor at {} in {e:?}", c.x);
                    assert!(l <= c.x + d1(24) && r >= c.x - d1(24), "it lies beside the cursor at {}: from {l} to {r} in {e:?}", c.x);
                    assert!(above || top == c.bottom() + d1(22) + d1(8), "it is from {top} to {end}, and the cursor from {} to {} in {e:?}", c.y, c.bottom());
                    assert_eq!(above, c.y - d1(8) - (end - top) >= HEAD, "above while there is room, and {} is the first line of it, {end} its end in {e:?}", top);
                    sides[above as usize] += 1;
                }
                if all {
                    // about several lines: over the middle of what is written, while there is room to the sides
                    let (l, r, f) = (left.unwrap(), right.unwrap(), d.w.field().expect("a field"));
                    assert!(l <= d1(8) + 1 || r >= e.w - d1(8) - 1 || ((l + r) / 2 - f.x - f.w / 2).abs() <= 1, "from {l} to {r}, and the field is {f:?} in {e:?}");
                    middle += u32::from(l > d1(8) + 1)
                }
                for (a, r) in &menu {
                    let long = look().text.width(word(ACTS[*a]), px) + 63 >> 6;
                    assert!(r.w - long >= d1(24) - 2 && r.h - (20 * sp as i32 >> 8) >= d1(24) - 2, "no air around {} in {r:?}: {e:?}", word(ACTS[*a]));
                    let row = || menu.iter().filter(|m| m.1.y == r.y);
                    assert_eq!((row().map(|m| m.1.x).min(), row().map(|m| m.1.right()).max()), (left, right), "a ragged edge in {e:?}");
                    if Some(r.x) != left { let y = p.line(r.y + r.h / 2); assert!(y[r.x as usize] != y[(r.x - d1(6)) as usize], "no line before {} in {e:?}", word(ACTS[*a])) }
                    if r.y != menu[0].1.y { let x = (r.x + r.w / 2) as usize; assert!(p.line(r.y)[x] != p.line(r.y - d1(3))[x], "no line over {} in {e:?}", word(ACTS[*a])) }
                }
                seen += 1;
            }
        }
    } }
    assert!(seen == 450 && sides.iter().all(|n| *n > 30) && middle > 9, "{seen} {sides:?} {middle}");
    // above to the last dot of the room there
    for (room, above) in [(0, true), (-1, false)] {
        let mut d = Desk::body("one two three", 360);
        let opens = |d: &mut Desk| { let c = d.cursor(); for _ in 0..2 { if d.w.menu().is_empty() { d.tap(c.x, c.y + 5) } } let m = d.w.menu(); (d.cursor().y, m[0].1.y, m[m.len() - 1].1.bottom()) };
        let (y, top, end) = opens(&mut d);
        d.w.wheel(2, HEAD + 2, (0, y - (HEAD + 8 + end - top + room) << 8), false);
        d.key(Key::Back, NO);
        d.rest();
        let (y, top, end) = opens(&mut d);
        assert!(y - 8 - (end - top) == HEAD + room && (top < y) == above, "{room}: the cursor is at {y}, its menu from {top} to {end}");
    }
}
/// However narrow the window is: nothing of a menu stands beside it, so nothing of it stays when it goes.
#[test]
fn the_menu_leaves_nothing_behind() {
    let mut seen = 0;
    for w in 40..=140 { for h in [98, 300] {
        let mut d = Desk::body("one two three", 360);
        d.w.resize(Env { w, h, dp: 685, sp: 685, still: true, safe: [12, 0, 3, 0], ..Env::EMPTY });
        d.go(5);
        let c = d.cursor();
        d.tap(c.x, c.y + c.h / 2);
        if d.w.menu().is_empty() { d.tap(c.x, c.y + c.h / 2) }
        if d.w.menu().iter().any(|m| ACTS[m.0] == Act::All) { d.press(Act::All) }
        seen += (d.w.menu().len() > 2) as u32;
        // beside it: of all there is only the menu goes
        d.touch(Touch::Down, 1, h / 2);
        assert!(d.w.menu().is_empty());
        let (mut anew, e) = (vec![0; (w * h) as usize], d.w.env());
        let kept: Vec<u32> = (0..h).flat_map(|y| carb::Live::picture(&d.w).line(y)).collect();
        d.w.forget();
        d.w.repaint(&mut anew, Rect::new(0, 0, w, h));
        if let Some(i) = (0..kept.len()).find(|i| kept[*i] != anew[*i]) { panic!("a menu was here: {:?} in {e:?}", (i as i32 % w, i as i32 / w)) }
    } }
    assert!(seen > 150, "it was seen {seen} times");
}
/// A field in what scrolls, in a page that scrolls, with others of both beside it: whoever writes sees it, wherever each of them stands.
#[test]
fn it_is_seen_in_all_that_scrolls() {
    #[derive(Default)]
    struct Deep([String; 3]);
    impl Acts for Deep { fn word(&self, a: Act) -> &'static str { word(a) } }
    impl App for Deep {
        type Msg = ();
        fn look() -> &'static Look { look() }
        fn screen(u: &mut Build<Self, (), ()>) {
            fn some(u: &mut Build<Deep, (), ()>, high: i16, f: fn(&mut Build<Deep, (), ()>)) { u.boxed(9, high); u.col(|u| { u.scroll(|u| { u.boxed(9, 300); f(u); u.boxed(9, 300); }); }).high(120); }
            u.scroll(|u| {
                some(u, 400, |u| { u.write(|s, _, t| { t.str(&s.0[0]); }, |s, t| s.0[0] = t).high(30); });
                some(u, 40, |u| { u.write(|s, _, t| { t.str(&s.0[1]); }, |s, t| s.0[1] = t).high(30); });
                some(u, 40, |u| { u.boxed(9, 90); });
                u.write(|s, _, t| { t.str(&s.0[2]); }, |s, t| s.0[2] = t).high(30);
                some(u, 200, |u| { u.boxed(9, 90); });
            });
        }
        fn update(&mut self, (): ()) {}
    }
    let mut w = Window::new(Deep::default());
    let e = Env { w: 200, h: 300, still: true, ..Env::EMPTY };
    w.resize(e);
    w.frame(0);
    let mut r = Rng::new(3);
    let mut seen = [0; 3];
    for i in 0..400 {
        for _ in 0..3 { w.wheel(r.below(200) as i32, r.below(300) as i32, (0, (r.below(500) as i32 - 250) << 8), false); w.frame(i * 100); }
        // whatever field the finger finds
        if w.writes().is_none() || r.below(3) == 0 {
            for y in (0..300).step_by(10) { let t = i * 100 + 20; w.touch(Touch::Down, 0, 100, y, t); w.touch(Touch::Up, 0, 100, y, t + 5); w.frame(t + 9); if w.writes().is_some() { break } }
            continue
        }
        w.key(Key::Char('a'), NO);
        w.frame(i * 100 + 50);
        let c = w.writes().expect("a field").cursor;
        assert!(c.y >= 0 && c.bottom() <= 300, "{i}: the cursor is at {c:?}");
        // it is painted there, and nothing lies over it
        let accent = u32::from_le_bytes((look().light)(Role::Accent));
        assert_eq!(Live::picture(&w).line(c.y + c.h / 2)[c.x as usize], accent, "{i}: the cursor is not seen at {c:?}");
        w.change(|s| for (n, t) in seen.iter_mut().zip(&mut s.0) { *n += t.len(); t.clear() });
    }
    assert!(seen.iter().all(|n| *n > 5), "{seen:?}");
}
/// Everything written can be taken back, step by step, and made again; each step was the text once.
#[test]
fn what_was_written_can_be_taken_back() {
    all(48, |seed| {
        let mut r = Rng::new(seed);
        let first = signs(&mut r, 30).concat();
        let mut d = Desk::body(&first, 300);
        let mut was = vec![first.clone()];
        let mut keys = 0;
        for _ in 0..r.below(120) {
            match r.below(8) {
                0..=3 => { for c in sign(&mut r).chars() { d.key(if c == '\n' { Key::Enter } else { Key::Char(c) }, NO); was.push(d.text()) } }
                4 => { d.key(if r.below(2) == 0 { Key::Erase } else { Key::Delete }, if r.below(3) == 0 { CTRL } else { NO }); }
                5 => { let n = r.below(units(&d.text()) as u64 + 1) as usize; d.go(n); }
                6 => { let t = signs(&mut r, 9).concat(); d.w.paste(&t) }
                _ => { d.key(Key::Left, SHIFT); }
            }
            keys += 1;
            was.push(d.text());
        }
        let last = d.text();
        let mut steps = 0;
        while d.text() != first || steps == 0 {
            d.key(Key::Char('z'), CTRL);
            if r.below(2) == 0 { d.rest() }
            let t = d.text();
            assert!(was.contains(&t), "seed {seed}: taken back to what never was: {t:?}");
            assert_eq!(d.w.app().body, t);
            steps += 1;
            assert!(steps <= 2 * keys + 1, "seed {seed}: {keys} keys, and the first text does not come back");
        }
        for _ in 0..steps + 1 { let y = r.below(2) == 0; d.key(Key::Char(if y { 'y' } else { 'z' }), Hold { ctrl: true, shift: !y }); }
        assert_eq!(d.text(), last, "seed {seed}: made again");
    });
    // a word is one step, and so is what was pasted
    let mut d = Desk::body("", 300);
    for c in "two words".chars() { d.key(Key::Char(c), NO); }
    d.w.paste(" and more");
    d.key(Key::Char('!'), NO);
    let mut seen = Vec::new();
    for _ in 0..5 { d.key(Key::Char('z'), CTRL); seen.push(d.text()) }
    assert_eq!(seen, ["two words and more", "two words", "two", "", ""]);
    for c in "word".chars() { d.key(Key::Char(c), NO); }
    for _ in 0..3 { d.key(Key::Erase, NO); }
    d.key(Key::Char('z'), CTRL);
    assert_eq!(d.text(), "word", "what was erased letter by letter comes back at once");
}
/// What is seen of a field, painted here a second time by hand: its lines, what is selected under them, a line under what a keyboard is still
/// putting together, and the cursor.
#[test]
fn a_field_shows_what_it_holds() {
    #[derive(Default)]
    struct One(String);
    impl Acts for One { fn word(&self, a: Act) -> &'static str { word(a) } }
    impl App for One {
        type Msg = ();
        fn look() -> &'static Look { look() }
        fn screen(u: &mut Build<Self, (), ()>) { u.write(|s, _, t| { t.str(&s.0); }, |s, t| s.0 = t).ready().font(17, 26).lines(9).pad(3, 11, 5, 23).size(carb::Len::Fill, carb::Len::Dp(98)); }
        fn update(&mut self, (): ()) {}
    }
    const HIGH: i32 = 26;
    let [lines_picked, under, cursors, scrolled, drops] = [const { AtomicU32::new(0) }; 5];
    let one = |n: &AtomicU32| { n.fetch_add(1, Relaxed); };
    all(seeds() * 4, |seed| {
        let mut r = Rng::new(seed);
        let mut text: Vec<String> = signs(&mut r, 40);
        if r.below(3) == 0 { text.insert(0, "\n".into()) }
        let t = text.concat();
        let env = Env { w: 60 + r.below(200) as i32, h: 130, still: true, ..Env::EMPTY };
        let mut w = Window::new(One(t.clone()));
        w.resize(env);
        w.frame(0);
        // some places between two signs, as a system counts them
        let mut place = || { let n = r.below(text.len() as u64 + 1) as usize; (text[..n].concat().len(), units(&text[..n].concat())) };
        let (from, at, (a, b)) = (place(), place(), (place(), place()));
        let from = if seed % 3 == 0 { at } else { from };
        w.told(&t, [from.1, at.1, a.1.min(b.1), a.1.max(b.1)]);
        w.frame(16);
        let (picked, comp) = ((from.0.min(at.0), from.0.max(at.0)), (a.0.min(b.0), a.0.max(b.0)));
        let (f, x0, y0, wide, room) = (look().text, 23, 3, env.w - 34, 90);
        // each line, and where it stands in the text
        let mut lines: Vec<(usize, usize, usize)> = Vec::new();
        f.lines(&t, 17, wide * 64, i32::MAX, |_, l, _| { let a = l.as_ptr() as usize - t.as_ptr() as usize; if let Some(was) = lines.last_mut() { was.2 = a } lines.push((a, a + l.len(), t.len())) });
        // whoever writes a break at the end goes on in a line below
        if t.ends_with('\n') { lines.push((t.len(), t.len(), t.len())) }
        // it went no further than to the line of the cursor
        let line = |at: usize| lines.iter().rposition(|l| l.0 <= at).unwrap_or(0) as i32 * HIGH;
        let sees = |was: i32, at: usize| was.min(line(at)).max(line(at) + HIGH - room);
        let is_so = |w: &Window<One>, picked: (usize, usize), comp: (usize, usize), at: usize, scroll: i32, grips: bool| {
            let x = |l: &(usize, usize, usize), i: usize| x0 + ((f.width(&t[l.0..i.clamp(l.0, l.1)], 17) + 32) >> 6);
            // the upper end of a place in the text
            let stands = |at: usize| (x(&lines[(line(at) / HIGH) as usize], at).min(x0 + wide), y0 + line(at) - scroll);
            let want = Drawing::new(look(), false, env.w, env.h, |all, c| {
                c.fill(all, Role::Page);
                c.within(Rect::new(0, y0, env.w, room), |c| {
                    for (i, l @ (a, b, next)) in (0..).zip(&lines) {
                        let y = y0 + i * HIGH - scroll;
                        let last = i as usize + 1 == lines.len();
                        if picked.0 < picked.1 && picked.0 < (*next).max(b + last as usize) && picked.1 > *a {
                            let more = if picked.1 > *b { 17 / 3 } else { 0 };
                            one(&lines_picked);
                            c.shape(Rect::new(x(l, picked.0), y, x(l, picked.1) - x(l, picked.0) + more, HIGH), 0, 0, Role::Accent, 1024 * 3 / 10)
                        }
                        c.line(f, 17, x0 * 64, y, HIGH, &t[*a..*b], Role::Text);
                        if comp.0 < comp.1 && comp.0 < *b && comp.1 > *a { one(&under); c.fill(Rect::new(x(l, comp.0), y + HIGH * 7 / 8, x(l, comp.1) - x(l, comp.0), 1), Role::Text) }
                    }
                    if picked.0 == picked.1 { one(&cursors); let (x, y) = stands(at); c.fill(Rect::new(x - 1, y + 2, 2, HIGH - 2 - if grips { 0 } else { 2 }), Role::Accent) }
                });
                if !grips || t.is_empty() { return }
                // a drop of 22 hangs by its corner at each end of what is selected, or by its middle at the cursor
                for (i, at) in [picked.0, picked.1].into_iter().enumerate().skip((picked.0 == picked.1) as usize) {
                    let (x, y) = stands(at);
                    let y = y + HIGH;
                    if y <= y0 || y > y0 + room { continue }
                    one(&drops);
                    let left = if picked.0 == picked.1 { x - 11 } else if i == 0 { x - 22 } else { x };
                    c.round(Rect::new(left, y, 22, 22), 11, 0, Role::Accent);
                    c.fill(if picked.0 == picked.1 { Rect::new(x - 1, y, 2, 11) } else { Rect::new(if i == 0 { x - 11 } else { x }, y, 11, 11) }, Role::Accent)
                }
            });
            let is = Live::picture(w);
            for y in 0..env.h { for (x, (is, want)) in is.line(y).into_iter().zip(&want.px()[(y * env.w) as usize..]).enumerate() {
                assert_eq!(is, *want, "seed {seed}: {t:?}, {} wide, selected {picked:?}, put together {comp:?}, cursor {at}, grips: {grips}, at {x} {y}", env.w)
            } }
        };
        // first it showed its end
        let scroll = sees((lines.len() as i32 * HIGH - room).max(0), at.0);
        if scroll > 0 { one(&scrolled) }
        is_so(&w, picked, comp, at.0, scroll, false);
        // a finger comes: it taps, or rests and has a word
        let (x, y, rests) = (r.below(env.w as u64) as i32, 1 + r.below(96) as i32, seed % 2 == 0);
        w.told(&t, [at.1, at.1, 0, 0]);
        w.touch(Touch::Down, 0, x, y, 32);
        for t in 3..if rests { 40 } else { 4 } { w.frame(t * 16); }
        if !rests { w.touch(Touch::Up, 0, x, y, 80); w.frame(96); }
        let [from, at, ..] = w.writes().expect("it is written in").at;
        let bytes = |n: usize| { let mut left = n; t.char_indices().find(|(_, c)| if left == 0 { true } else { left -= c.len_utf16(); false }).map_or(t.len(), |(i, _)| i) };
        let [from, at] = [from, at].map(bytes);
        let (picked, scroll) = ((from.min(at), from.max(at)), sees(scroll, at));
        is_so(&w, picked, (0, 0), at, scroll, true);
        // what is written is moved away from under it
        let by = r.below(120) as i32 - 60;
        w.wheel(50, 50, (0, by << 8), false);
        w.frame(720);
        is_so(&w, picked, (0, 0), at, (scroll + by).min(lines.len() as i32 * HIGH - room).max(0), true);
    });
    for n in [lines_picked, under, cursors, scrolled, drops] { assert!(n.into_inner() > 9) }
}
/// As long as a field is empty it shows what is to be written in it, in lines as well, and as the app says it now.
#[test]
fn an_empty_field_says_what_it_is_for() {
    struct One(String, String);
    impl Acts for One { fn word(&self, a: Act) -> &'static str { word(a) } }
    impl App for One {
        type Msg = ();
        fn look() -> &'static Look { look() }
        fn screen(u: &mut Build<Self, (), ()>) { u.col(|u| { u.write(|s, _, t| { t.str(&s.0); }, |s, t| s.0 = t).hint(|s, _, t| { t.str(&s.1); }).font(17, 26).lines(4).pad(3, 11, 5, 23).wide(carb::Len::Fill).bg(Role::Card); u.boxed(10, 20); }).full(); }
        fn update(&mut self, (): ()) {}
    }
    let mut r = Rng::new(7);
    let mut w = Window::new(One(String::new(), String::new()));
    w.resize(Env { w: 200, h: 200, still: true, ..Env::EMPTY });
    for i in 0..60 {
        let (hint, text) = (signs(&mut r, 50).concat(), if i % 4 == 3 { signs(&mut r, 9).concat() } else { String::new() });
        w.change(|s| (s.0, s.1) = (text.clone(), hint.clone()));
        w.frame(i * 16);
        let (t, ink) = if text.is_empty() { (&hint, Role::Dim) } else { (&text, Role::Text) };
        let mut lines = Vec::new();
        look().text.lines(t, 17, (200 - 34) * 64, i32::MAX, |_, l, _| lines.push(l.to_string()));
        if lines.is_empty() || t.ends_with('\n') { lines.push(String::new()) }
        let want = Drawing::new(look(), false, 200, 200, |all, c| {
            c.fill(all, Role::Page);
            let high = lines.len().min(4) as i32 * 26;
            c.fill(Rect::new(0, 0, 200, high + 8), Role::Card);
            c.within(Rect::new(0, 3, 200, high), |c| for (i, l) in (0..).zip(&lines) { c.line(look().text, 17, 23 * 64, 3 + i * 26, 26, l, ink); });
        });
        let is = Live::picture(&w);
        for y in 0..200 { assert!(is.line(y)[..] == want.px()[y as usize * 200..][..200], "{text:?} and {hint:?}, the line {y}") }
    }
}
/// What can be gone back to is what was written here and now, and nothing else.
#[test]
fn nothing_comes_back_from_elsewhere() {
    let write = |d: &mut Desk, t: &str| for c in t.chars() { d.key(Key::Char(c), NO); };
    let back = |d: &mut Desk| { d.key(Key::Char('z'), CTRL); d.text() };
    // what was pasted is a step of its own on both sides
    let mut d = Desk::new(Notes { body: "body".into(), code: "CODE".into(), ..Notes::default() }, 300, 700);
    d.find("body");
    write(&mut d, "x");
    d.w.paste("ab");
    write(&mut d, "y");
    assert_eq!([back(&mut d), back(&mut d), back(&mut d)], ["xabbody", "xbody", "body"]);
    // whoever has gone back and writes there has left the way he came by
    write(&mut d, "z");
    assert!(!d.key(Key::Char('y'), CTRL) || d.text() == "zbody", "made again what is not to be there: {}", d.text());
    // another field knows nothing of what was done in this one, and this one nothing of it later
    d.find("CODE");
    assert_eq!(back(&mut d), "CODE");
    // the app makes three bytes of these two: what is written after that belongs to the same word
    write(&mut d, "\u{149}a");
    assert_eq!(d.text(), "\u{2bc}NACODE");
    assert_eq!(back(&mut d), "CODE");
    d.find("zbody");
    assert_eq!(back(&mut d), "zbody");
    // the app has another text there now, and nobody wrote that: there is no way back to what was before it, nor on from it
    write(&mut d, "w");
    d.w.change(|n| n.body = "from elsewhere".into());
    d.w.frame(d.now);
    assert_eq!(back(&mut d), "from elsewhere");
    assert!(!d.key(Key::Char('y'), CTRL) || d.text() == "from elsewhere", "{}", d.text());
    // of a very long text only so much is kept
    let long = "a word ".repeat(150_000);
    let mut d = Desk::body(&long, 300);
    for _ in 0..12 { d.w.paste("bb") }
    let mut steps = 0;
    while { let was = d.text().len(); back(&mut d).len() != was } { steps += 1 }
    assert!((2..9).contains(&steps), "{steps} texts of a megabyte were kept");
}
/// The app has the last word about its text, at once: a filter, a chat that empties its line, a field that is gone.
#[test]
fn the_app_has_the_last_word() {
    all(24, |seed| {
        let mut r = Rng::new(seed);
        let mut d = Desk::new(Notes { code: "ABC".into(), ..Notes::default() }, 300, 900);
        d.find("ABC");
        for _ in 0..80 {
            match r.below(7) {
                6 => for _ in 0..2 { d.key(Key::Left, SHIFT); },
                0..=2 => { d.key(Key::Char(['q', 'ß', 'ж', ' '][r.below(4) as usize]), NO); }
                3 => { d.key(Key::Erase, NO); }
                4 => { let n = r.below(20) as usize; d.go(n); }
                _ => { let t = signs(&mut r, 8).concat(); d.w.paste(&t) }
            }
            if r.below(2) == 0 { d.rest() }
            let (t, n) = (d.text(), d.at()[1]);
            assert_eq!(d.w.app().code, t, "seed {seed}");
            assert!(t.chars().count() <= 12 && t == t.to_uppercase() && n <= units(&t), "seed {seed}: {t:?} at {n}");
        }
        // no step back is one that does nothing: what the filter has refused was never there
        while { let was = d.text(); d.key(Key::Char('z'), CTRL); d.text() != was } {}
        assert_eq!(d.text(), "ABC", "seed {seed}: a filter keeps the first text from coming back");
    });
    let mut d = Desk::new(Notes { line: "a".into(), ..Notes::default() }, 300, 700);
    d.tap(40, 100);
    d.key(Key::End, NO);
    // no frame between these: a slow phone, a fast hand
    for k in [Key::Char('b'), Key::Enter, Key::Char('c'), Key::Enter, Key::Char('d')] { assert!(d.key(k, NO)) }
    assert_eq!((d.w.app().sent.join("|").as_str(), d.w.app().line.as_str()), ("ab|c", "d"));
    d.key(Key::Enter, SHIFT);
    assert_eq!(d.text(), "d\n", "Enter with Shift is a line");
    // a sheet comes: whoever sees it writes in it, and when it is gone nobody writes
    d.w.change(|n| n.sheet = true);
    d.rest();
    assert!(d.w.writes().is_some_and(|w| w.text.is_empty() && w.sends));
    for k in [Key::Char('x'), Key::Enter, Key::Char('y')] { d.key(k, NO); }
    assert_eq!((d.w.app().sent.join("|").as_str(), d.w.app().quick.as_str(), d.w.app().line.as_str()), ("ab|c|x", "", "d\n"), "a letter went to a field that was gone");
    assert!(d.w.writes().is_none());
    assert!(!d.key(Key::Char('z'), NO) && !d.key(Key::Left, NO), "nobody has a use for it");
    // what is in it already is there to be written on: the cursor stands at its end, however often it opens
    d.rest();
    for t in ["one", "", "three words now", "two words"] {
        d.w.change(|n| (n.sheet, n.quick) = (true, t.into()));
        d.rest();
        assert_eq!((d.text().as_str(), &d.at()[..2]), (t, &[units(t); 2][..]), "a sheet with a text in it");
        d.w.change(|n| n.sheet = false);
        d.rest();
    }
    // and one that comes back while it still goes away
    d.w.resize(Env { still: false, ..d.w.env() });
    for on in [true, false, true] { d.w.change(|n| n.sheet = on); for _ in 0..4 { d.now += 16; d.frame(); } assert_eq!(d.w.writes().is_some(), on, "a sheet on its way") }
    d.w.change(|n| (n.sheet, n.quick) = (false, String::new()));
    d.rest();
    // the keyboard of a system may be late and wrong about everything
    d.w.told("late", [9; 4]);
    d.w.paste("late");
    d.rest();
    assert_eq!((d.w.app().quick.as_str(), d.w.app().line.as_str()), ("", "d\n"));
}
/// Whatever a system says about its cursor, it stands in the text.
#[test]
fn a_keyboard_may_be_wrong() {
    all(24, |seed| {
        let mut r = Rng::new(seed);
        let mut d = Desk::body("begin", 250);
        for step in 0..400 {
            let mut t = signs(&mut r, 30).concat();
            if r.below(5) == 0 { d.w.told(&format!("{t}\r\n\t{t}\r"), [3; 4]); t = format!("{t}\n {t}\n"); assert_eq!(d.text(), t, "what no line can show") }
            if r.below(5) == 0 { d.w.told("a\r\nb\r\nc", [r.below(9) as usize, 7, 4, 3]); let [a, b, c, e] = d.at(); assert!(a <= 5 && [b, c, e] == [5, 2, 3], "counted with both signs of an end of line: {:?}", d.at()) }
            let at = [0; 4].map(|_: usize| match r.below(8) { 0 => usize::MAX, 1 => 1 << 31, _ => r.below(50) as usize });
            d.w.told(&t, at);
            let [a, b, c, e] = d.at();
            assert!(d.text() == t && d.w.app().body == t && a.max(b).max(e) <= units(&t) && c <= e, "seed {seed} step {step}: {at:?} became {:?}", d.at());
            picked(&mut d);
            for k in [Key::Left, Key::Erase, Key::Char('!'), Key::Down] { if r.below(2) == 0 { d.key(k, NO); } }
            if r.below(3) == 0 { d.rest() }
        }
    });
}
/// All the laws of a screen, with the writing on it.
#[test]
fn it_lasts() { all(4, |seed| lasts(Notes::default, seed)); }
#[test]
fn the_laws_hold() {
    fn poke(n: &mut Notes, r: &mut Rng) { match r.below(5) { 0 => n.sheet = !n.sheet, 1 => n.body = signs(r, 200).concat(), 2 => n.line.clear(), 3 => n.long = signs(r, 60).concat(), _ => n.taps += 1 } }
    let seen = all(seeds(), |seed| hold(Notes::default, poke, seed, 600)).into_iter().reduce(|a, b| a + b).unwrap_or_default();
    println!("{seen:?}");
    assert!(seen.painted > 0 && seen.presses > 150 && seen.moving > 200 && seen.answered > 10 && seen.called > 200 && seen.written > 500 && seen.picked > 1000 && seen.menus > 100, "a law had no case: {seen:?}");
}
#[test]
fn the_end_does_not_depend_on_the_refresh_rate() { all(16, |seed| same_at_any_rate(Notes::default, seed)); }
/// Something else opens a menu of its own: the one over the text is gone at that moment, and does not come back when the other one goes.
#[test]
fn one_menu_at_a_time() {
    struct Both(String);
    impl Acts for Both { fn word(&self, a: Act) -> &'static str { word(a) } }
    impl App for Both {
        type Msg = u32;
        fn look() -> &'static Look { look() }
        fn screen(u: &mut Build<Self, (), u32>) {
            u.write(|n, _, t| { t.str(&n.0); }, |n, t| n.0 = t).pad(100, 9, 4, 9);
            u.text(|_, _, t| { t.str("a thing"); }).pad(20, 20, 20, 20).bg(Role::Card).menu(|_, _, m| { m.item("take it", 7); });
        }
        fn update(&mut self, _: u32) {}
    }
    for how in [Touch::Down, Touch::Press(false)] {
        let mut w = Window::new(Both("some words".into()));
        w.resize(Env { w: 400, h: 700, still: true, ..Env::EMPTY });
        let mut now = 0;
        let mut wait = |w: &mut Window<Both>, ms: u32| { for _ in 0..ms / 16 { now += 16; w.frame(now); } now };
        let t = wait(&mut w, 100);
        for i in 0..2 { w.touch(Touch::Down, 0, 20, 110, t + i * 50); w.touch(Touch::Up, 0, 20, 110, t + i * 50 + 20) }
        let t = wait(&mut w, 1000);
        assert!(w.menu().len() > 2 && !w.has_over(), "{:?}", w.menu());
        let y = (0..700).rfind(|y| w.answers(20, *y).1[2]).expect("the thing with a menu");
        if how == Touch::Down { w.touch(how, 0, 20, y, t); wait(&mut w, 1000); } else { w.touch(Touch::Menu, 0, 20, y, t) }
        let t = wait(&mut w, 32);
        assert!(w.has_over() && w.menu().len() == 1, "{how:?}: {:?}", w.menu());
        if how == Touch::Down { w.touch(Touch::Up, 0, 20, y, t) }
        w.key(Key::Back, NO);
        wait(&mut w, 1000);
        assert!(!w.has_over() && w.menu().is_empty(), "{how:?}: it came back");
    }
}
