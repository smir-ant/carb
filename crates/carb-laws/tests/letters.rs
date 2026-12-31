//! Letters, from outside: each one is drawn as its own outline says.
use carb::{App, Build, Drawing, Env, Face, Len, Live, Look, Out, Rect, Role, Window};
use carb_laws::{Lines as _, Rng, all, seeds};
use carb_laws::look::{face_of, look, round_of};
use std::{cell::Cell, thread_local};

const ALL: &str = " !09AZaz~абвгдежзийклмнопрстуфхцчшщъыьэюяАБЯ…";
thread_local! { static WITH: Cell<Option<&'static Look>> = const { Cell::new(None) } }
/// One letter, in a face that has these.
struct One(char);
impl App for One {
    type Msg = ();
    fn look() -> &'static Look { WITH.get().unwrap() }
    fn screen(u: &mut Build<Self, (), ()>) { u.text(|o, _, t| { t.0.push(o.0) }).font(60, 80).wide(Len::Dp(90)); }
    fn update(&mut self, (): ()) {}
}
fn picture(c: char, among: &str) -> Vec<u32> {
    let f = Box::leak(Box::new(face_of(among.chars())));
    WITH.set(Some(Box::leak(Box::new(Look { light: look().light, dark: look().dark, text: f, bold: f }))));
    let mut w = Window::new(One(c));
    w.resize(Env { w: 90, h: 80, ..Env::EMPTY });
    w.frame(0);
    let mut px = vec![0; 90 * 80];
    w.repaint(&mut px, Rect::new(0, 0, 90, 80));
    px
}
/// The drawings lie one after another. Alone in its face a letter has none beside it.
#[test]
fn a_letter_is_its_own() {
    let blank = picture(' ', " ");
    for c in ALL.chars() {
        let alone = picture(c, &c.to_string());
        assert!(picture(c, ALL) == alone, "{c:?} is drawn as another letter");
        assert!(c == ' ' || alone != blank, "{c:?} is not drawn");
    }
}

/// How much of each pixel is in a letter whose pen stands at `at`: its outline from the font, each curve in many small steps, and 32 lines through a
/// pixel, on each of which is known where the outline is crossed.
fn plainly(f: &Face, c: char, px: i32, at: (f64, f64), (w, h): (i32, i32)) -> Vec<f64> {
    let (mut lines, mut points, mut all) = (Vec::new(), Vec::new(), Vec::new());
    f.outline(c, &mut |p| match p { Some(p) => points.push(p), None => all.push(std::mem::take(&mut points)) });
    let k = px as f64 / f.upem as f64;
    for points in all {
        let to = |(x, y): (f64, f64)| (at.0 + x * k, at.1 - y * k);
        let n = points.len();
        let middle = |a: (i32, i32, bool), b: (i32, i32, bool)| ((a.0 + b.0) as f64 / 2.0, (a.1 + b.1) as f64 / 2.0);
        for i in 0..n {
            let (a, b, c) = (points[(i + n - 1) % n], points[i], points[(i + 1) % n]);
            if b.2 { if c.2 { lines.push((to((b.0 as f64, b.1 as f64)), to((c.0 as f64, c.1 as f64)))) } continue }
            // a point beside the curve bends it, from the one before to the one after, or from the middles between two such
            let (from, by, end) = (if a.2 { (a.0 as f64, a.1 as f64) } else { middle(a, b) }, (b.0 as f64, b.1 as f64), if c.2 { (c.0 as f64, c.1 as f64) } else { middle(b, c) });
            let on = |t: f64| { let u = 1.0 - t; to((u * u * from.0 + 2.0 * u * t * by.0 + t * t * end.0, u * u * from.1 + 2.0 * u * t * by.1 + t * t * end.1)) };
            let n = 48 + px / 8;
            for i in 0..n { lines.push((on(i as f64 / n as f64), on((i + 1) as f64 / n as f64))) }
        }
    }
    let mut much = vec![0.0; (w * h) as usize];
    for y in 0..h * 32 {
        let at = (y as f64 + 0.5) / 32.0;
        let mut met: Vec<(f64, i32)> = lines.iter().filter(|(a, b)| (a.1 <= at) != (b.1 <= at)).map(|(a, b)| (a.0 + (b.0 - a.0) * (at - a.1) / (b.1 - a.1), if a.1 < b.1 { 1 } else { -1 })).collect();
        met.sort_by(|a, b| a.0.total_cmp(&b.0));
        let (mut round, mut from) = (0, 0.0f64);
        for (x, way) in met {
            if round != 0 { for i in (from as i32).max(0)..=(x as i32).min(w - 1) { much[(y / 32 * w + i) as usize] += (x.min(i as f64 + 1.0) - from.max(i as f64)).max(0.0) / 32.0 } }
            (round, from) = (round + way, x)
        }
    }
    much
}
/// So near, of 255: a curve is drawn by lines never farther from it than a 45th of a point, and 32 lines see that much less.
const NEAR: f64 = 12.0;
#[test]
fn a_letter_is_what_its_font_says() {
    let mut worst = 0.0f64;
    for f in [&*Box::leak(Box::new(round_of(ALL.chars()))), look().text] { for px in [7, 11, 14, 16, 21, 30, 47, 90, 301] { for c in ALL.chars() {
        let (w, h) = (px * 5 / 4 + 9, px * 3 / 2 + 7);
        let d = Drawing::new(look(), false, w, h, |_, to| { to.line(f, px, 4 * 64, 0, h, &c.to_string(), Role::Text); });
        let high = |v: i16| v as f64 * px as f64 / f.upem as f64;
        let base = ((h as f64 - high(f.asc) - high(f.desc)) / 2.0 + high(f.asc)).round();
        for (i, (p, want)) in d.px().iter().zip(plainly(f, c, px, (4.0, base), (w, h))).enumerate() {
            let far = ((p >> 24) as f64 - want.min(1.0) * 255.0).abs();
            assert!(far < NEAR, "{c:?} of {px} px, at {} {}: {} of 255, and it is {}", i as i32 % w, i as i32 / w, p >> 24, want * 255.0);
            worst = worst.max(far)
        }
    } } }
    println!("the worst: {worst} of 255");
}
/// A letter larger than a window is drawn only where it is seen: there it is what its font says as well.
#[test]
fn of_a_large_letter_a_piece_is_seen() {
    let (f, w, h) = (&*Box::leak(Box::new(round_of("жS%o".chars()))), 90, 70);
    for px in [700, 1100] { for c in ['ж', 'S', '%', 'o'] { for n in 0..150 {
        // over all of it, a little farther each time
        let (over, up) = (n % 15 * px / 17, n / 15 * px / 11 + n);
        let d = Drawing::new(look(), false, w, h, |_, to| { to.line(f, px, -over * 64, -up, px, &c.to_string(), Role::Text); });
        let high = |v: i16| v as f64 * px as f64 / f.upem as f64;
        let base = ((px as f64 - high(f.asc) - high(f.desc)) / 2.0 + high(f.asc) - up as f64).round();
        for (i, (p, want)) in d.px().iter().zip(plainly(f, c, px, (-over as f64, base), (w, h))).enumerate() {
            let (is, want) = ((p >> 24) as f64, want.min(1.0) * 255.0);
            assert!((is - want).abs() < NEAR, "{c:?} of {px} px, {over} to the left and {up} up, at {} {}: {is} of 255, and it is {want}", i as i32 % w, i as i32 / w);
        }
    } } }
}

/// Signs as a person sees them, whatever they are made of.
const SIGNS: [&str; 14] = ["a", "W", "i", "ж", "ю", "0", ".", " ", " ", " ", "\n", "е\u{301}", "\u{1f469}\u{200d}\u{1f467}", "\u{1f1eb}\u{1f1f7}"];
/// The lines of a text, found plainly: each is the longest beginning of what is left that has a space or the end after it and is not too wide; where
/// there is none, as many signs of the first word as fit, and one at least. A space at the end of a line hangs over its edge.
fn broken(signs: &[&str], wide: &dyn Fn(&[&str]) -> i32, max: i32) -> Vec<String> {
    let mut all = Vec::new();
    let mut parts: Vec<&[&str]> = signs.split(|s| *s == "\n").collect();
    if parts.len() > 1 && parts.last().unwrap().is_empty() { parts.pop(); }
    for mut t in parts {
        loop {
            let fits = |n: usize| { let end = t[..n].iter().rposition(|s| *s != " ").map_or(0, |i| i + 1); end < 2 && n > 0 || wide(&t[..end]) <= max };
            let (n, next) = if fits(t.len()) { (t.len(), t.len()) }
                else if let Some(n) = (0..t.len()).rev().find(|n| t[*n] == " " && (*n == 0 || fits(*n))) { (n, n + 1) }
                else { let n = (1..t.len()).rev().find(|n| fits(*n)).unwrap(); (n, n) };
            all.push(t[..n].concat());
            t = &t[next..];
            if t.is_empty() { break }
        }
    }
    all
}
#[test]
fn a_text_is_broken_where_it_may_be() {
    let f = look().text;
    all(seeds() * 20, |seed| {
        let mut r = Rng::new(seed + 1);
        let signs: Vec<&str> = (0..r.below(40)).map(|_| SIGNS[r.below(SIGNS.len() as u64) as usize]).collect();
        let (t, px, max, most) = (signs.concat(), 8 + r.below(30) as i32, r.below(400) as i32 * 64, 1 + r.below(9) as i32);
        let wide = |s: &[&str]| f.width(&s.concat(), px);
        let want = broken(&signs, &wide, max);
        let mut got = Vec::new();
        let (widest, n) = f.lines(&t, px, max, most, |i, line, cut| { assert_eq!(i as usize, got.len()); got.push((line.to_string(), cut)) });
        assert_eq!(n as usize, got.len());
        let many = want.len().min(most as usize);
        for (i, w) in want.iter().take(many).enumerate() {
            let cut = i + 1 == many && many < want.len();
            // what is cut ends with dots, and has as many of its signs before them as there is room for
            let w = if !cut { w.clone() } else {
                let dots = f.width("…", px);
                let mut line = w.as_str();
                while !line.is_empty() && f.width(line, px) + dots > max {
                    let last = SIGNS.iter().filter(|s| line.ends_with(**s)).map(|s| s.len()).max().unwrap();
                    line = &line[..line.len() - last]
                }
                line.to_string()
            };
            assert_eq!(got.get(i), Some(&(w, cut)), "line {i} of {t:?}, {px} px, {max} wide, at most {most}");
        }
        assert_eq!(got.len(), many, "lines of {t:?}");
        assert_eq!(widest, got.iter().map(|(l, cut)| if *cut { max } else { f.width(l, px) }).max().unwrap(), "{t:?}");
        // a place as wide as the widest of them, and no wider than the room, breaks it where the room did
        let mut again = Vec::new();
        f.lines(&t, px, ((widest + 63) / 64 * 64).min(max), most, |_, line, cut| again.push((line.to_string(), cut)));
        assert_eq!(got, again, "{t:?}, {px} px, {max} wide");
    });
    // where some signs and the dots are as wide as the room, to the last bit of it, all of them are there
    for px in 8..40 { for n in 0..9 {
        let (t, line) = ("Wiжa".repeat(9), "Wiжa".repeat(3).chars().take(n).collect::<String>());
        f.lines(&t, px, f.width(&line, px) + f.width("…", px), 1, |_, l, cut| assert_eq!((l, cut), (line.as_str(), true), "{px} px"));
    } }
}
#[test]
fn numbers_are_written_as_they_are() {
    let said = |f: &dyn Fn(&mut Out)| { let mut s = String::new(); f(&mut Out(&mut s)); s };
    let mut r = Rng::new(3);
    for n in (0..200).chain([999, 1000, u32::MAX]).chain((0..1000).map(|i| (r.below(1 << 32) >> (i % 32)) as u32)) {
        assert_eq!(said(&|t| { t.num(n).str("-").two(n); }), format!("{n}-{n:02}"));
        assert_eq!(said(&|t| { t.hex(n as u8); }), format!("{:02X}", n as u8));
        let c = char::from_u32(n % 0x500).unwrap().to_string();
        let plain = if c.chars().all(|c| c.is_ascii_alphanumeric() || "-._~/".contains(c)) { c.clone() } else { c.bytes().map(|b| format!("%{b:02X}")).collect() };
        assert_eq!(said(&|t| { t.plain(&c); }), plain);
    }
}
/// A letter that a font does not have is a frame, as thick as one point and as wide as the pen goes on without what is between letters.
#[test]
fn a_letter_that_is_not_there_is_seen() {
    for px in 7..60 {
        let (w, h) = (px + 9, px * 3 / 2);
        let d = Drawing::new(look(), false, w, h, |_, to| { assert_eq!(to.line(look().text, px, 4 * 64, 0, h, "\u{4e00}", Role::Text), 4 * 64 + px * 40); });
        let on: Vec<(i32, i32)> = d.px().iter().enumerate().filter(|(_, p)| **p >> 24 > 0).map(|(i, _)| (i as i32 % w, i as i32 / w)).collect();
        let (x, y) = (on.iter().map(|p| p.0).max().unwrap(), (on[0].1, on.last().unwrap().1));
        assert_eq!((on[0].0, x), (4, 3 + px / 2), "{px}");
        assert_eq!(y.1 - y.0 + 1, px * 2 / 3, "{px}");
        for (i, p) in d.px().iter().enumerate() {
            let (a, b) = (i as i32 % w, i as i32 / w);
            let edge = (4..=x).contains(&a) && (y.0..=y.1).contains(&b) && (a == 4 || a == x || b == y.0 || b == y.1);
            assert_eq!(p >> 24, if edge { 255 } else { 0 }, "{px}: {a} {b}");
        }
    }
}
/// A text stands as far from the sides of its place as was said, line below line, cut where there is no more room; and what is struck through
/// is so from its first letter to its last.
#[test]
fn a_text_stands_in_its_place() {
    #[derive(Clone)]
    struct Page { t: String, struck: bool }
    const PAD: [i16; 4] = [7, 11, 5, 23];
    const HIGH: i32 = 26;
    const ASIDE: i16 = 13;
    impl App for Page {
        type Msg = ();
        fn look() -> &'static Look { look() }
        fn screen(u: &mut Build<Self, (), ()>) {
            u.col(|u| { let [t, r, b, l] = PAD; u.text(|p, _, t| { t.str(&p.t); }).font(17, HIGH as i16).lines(3).strike(|p, _| p.struck).pad(t, r, b, l).wide(Len::Fill); }).pad(0, 0, 0, ASIDE);
        }
        fn update(&mut self, (): ()) {}
    }
    let mut r = Rng::new(9);
    let (mut cuts, mut many) = (0, 0);
    for i in 0..seeds() {
        let t: String = (0..r.below(60)).map(|_| SIGNS[r.below(SIGNS.len() as u64) as usize]).collect();
        // and larger, as on a phone
        let of = 1 + r.below(3) as i32;
        let (w, h, struck) = ((120 + r.below(200) as i32) * of, 140 * of, i % 2 == 0);
        let mut win = Window::new(Page { t: t.clone(), struck });
        win.resize(Env { w, h, dp: 256 * of as u16, sp: 256 * of as u16, ..Env::EMPTY });
        win.frame(0);
        let mut px = vec![0; (w * h) as usize];
        win.repaint(&mut px, Rect::new(0, 0, w, h));
        let ([top, right, _, left], high, size) = (PAD.map(|p| p as i32 * of), HIGH * of, 17 * of);
        let left = left + ASIDE as i32 * of;
        let (f, mut lines) = (look().text, Vec::new());
        f.lines(&t, size, (w - left - right) * 64, 3, |_, l, cut| lines.push((l.to_string(), cut)));
        let want = Drawing::new(look(), false, w, h, |all, c| {
            c.fill(all, Role::Page);
            for (i, (l, cut)) in (0..).zip(&lines) {
                let y = top + i * high;
                let end = c.line(f, size, left * 64, y, high, &(l.clone() + if *cut { "…" } else { "" }), Role::Text);
                if struck { c.fill(Rect::new(left, y + high * 9 / 16, end / 64 - left, of), Role::Text) }
                (cuts, many) = (cuts + *cut as u32, many + 1);
            }
        });
        for (i, (a, b)) in px.iter().zip(want.px()).enumerate() { assert_eq!(a, b, "{t:?}, {w} wide, struck: {struck}, at {} {}", i as i32 % w, i as i32 / w) }
    }
    assert!(cuts > 9 && many > 99);
}
/// A text of another program comes with signs that are no letters: the ends of its lines in two bytes, its columns apart by a tabulator. No
/// one sees them.
#[test]
fn what_is_no_letter_is_not_seen() {
    struct Page(&'static str);
    impl App for Page {
        type Msg = ();
        fn look() -> &'static Look { look() }
        fn screen(u: &mut Build<Self, (), ()>) { u.text(|p, _, t| { t.str(p.0); }).font(24, 30).lines(9); }
        fn update(&mut self, (): ()) {}
    }
    let seen = |t: &'static str| {
        let mut w = Window::new(Page(t));
        w.resize(Env { w: 300, h: 200, ..Env::EMPTY });
        w.frame(0);
        (0..200).flat_map(|y| Live::picture(&w).line(y).to_vec()).collect::<Vec<u32>>()
    };
    for (theirs, ours) in [("one\r\ntwo\r\n\r\nlast\r\n", "one\ntwo\n\nlast\n"), ("one\ttwo\r\nlast\0", "one two\nlast"), ("one\ttwo\tone\ttwo\tone\ttwo\tone\ttwo", "one two one two one two one two")] {
        assert!(seen(theirs) == seen(ours), "{theirs:?} is not seen as {ours:?}");
    }
}
/// Bold is bolder: more is painted, and it is wider; in a field as well.
#[test]
fn bold_is_bolder() {
    struct Page(bool);
    impl App for Page {
        type Msg = ();
        fn look() -> &'static Look { look() }
        fn screen(u: &mut Build<Self, (), ()>) {
            u.when(|p, _| p.0, |u| { u.text(|_, _, t| { t.str("Hamburg"); }).font(24, 40).bold(); });
            u.when(|p, _| !p.0, |u| { u.text(|_, _, t| { t.str("Hamburg"); }).font(24, 40); });
        }
        fn update(&mut self, (): ()) {}
    }
    let [plain, bold] = [false, true].map(|b| {
        let mut w = Window::new(Page(b));
        w.resize(Env { w: 300, h: 40, ..Env::EMPTY });
        w.frame(0);
        let page = Live::picture(&w).line(39)[299];
        let dark = |p: &u32| (0..3).map(|i| (*p >> (8 * i) & 255).abs_diff(page >> (8 * i) & 255) as usize).sum::<usize>();
        let all: Vec<usize> = (0..40).flat_map(|y| Live::picture(&w).line(y).iter().map(dark).collect::<Vec<_>>()).collect();
        (all.iter().sum::<usize>(), (0..300).rfind(|x| (0..40).any(|y| all[y * 300 + x] > 0)).unwrap())
    });
    assert!(bold.0 > plain.0 && bold.1 > plain.1, "plain {plain:?}, bold {bold:?}");
}
/// However many letters pass by, and in however many sizes, their pictures take no more than a few megabytes; and what is seen after some of
/// them were let go is what it would be without all that.
#[test]
fn letters_that_have_passed_are_let_go() {
    #[derive(Clone, Copy)]
    struct Book { from: u32 }
    impl App for Book {
        type Msg = ();
        fn look() -> &'static Look { look() }
        fn screen(u: &mut Build<Self, (), ()>) { u.scroll(|u| { u.text(|b, _, t| for i in 0..60 { t.0.push(char::from_u32(0x4e00 + b.from + i).unwrap_or('?')); t.str(" "); }).font(40, 48).wide(Len::Fill).lines(60); u.text(|b, _, t| { t.str("page ").num(b.from); }).font(20, 28); }); }
        fn update(&mut self, (): ()) {}
    }
    let fresh = |from| { let mut w = Window::new(Book { from }); w.resize(Env { w: 400, h: 900, ..Env::EMPTY }); w.frame(0); w };
    let see = |w: &Window<Book>| (0..900).flat_map(|y| Live::picture(w).line(y).to_vec()).collect::<Vec<u32>>();
    let mut w = fresh(0);
    let (mut most, mut gone) = (0, 0);
    for i in 1..250 {
        let was = w.letters();
        w.change(|b| b.from = i * 60);
        w.frame(i);
        gone += usize::from(w.letters().0 < was.0);
        most = most.max(w.letters().1);
        if i % 25 == 0 { assert!(see(&w) == see(&fresh(i * 60)), "page {i} is another one after the others") }
    }
    assert!(most < 3 << 20, "the pictures of letters take {most} bytes");
    // to begin anew is dear: seldom
    assert!((1..20).contains(&gone), "it began anew {gone} times");
}
