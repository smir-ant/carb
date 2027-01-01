//! What a screen becomes on paper, whoever prints it.
use crate::{EDGE, Pages, Print, Size, laid, svg::Svg};
use carb::{Art, Align, App, Build, Drawing, Face, Len::*, Look, Made, Many, Paper, Rect, Role::*, Sheet};
use std::{collections::BTreeMap, format, string::String, sync::OnceLock, vec::Vec};

/// 800 by 1120 points of 96 to an inch, 60 of them free at each edge.
pub const PAGE: Size = Size { w: 6400, h: 8960, edges: [480; 4] };
/// The letters of the laws, dark on a light page.
pub fn look() -> &'static Look {
    static L: OnceLock<Look> = OnceLock::new();
    fn light(r: carb::Role) -> [u8; 4] { match r { Text | Dim => [24, 26, 32, 255], Accent | Blue | Green => [62, 84, 190, 255], Glass => [250, 251, 255, 140], Page => [244, 245, 248, 255], Card | OnAccent => [255, 255, 255, 255], _ => [236, 238, 245, 255] } }
    fn dark(r: carb::Role) -> [u8; 4] { let [a, b, c, d] = light(r); [!a, !b, !c, d] }
    L.get_or_init(|| Look { light, dark, text: face(), bold: face() })
}
pub fn face() -> &'static Face {
    static F: OnceLock<Face> = OnceLock::new();
    F.get_or_init(|| carb_laws::look::round_of((' '..='~').chain('а'..='я').chain('А'..='Я').chain(['ё', 'Ё'])))
}
pub struct Page { pub photo: Drawing, pub rows: u32, pub print: Print }
static SIGN: Art = carb::art!(24, "M4 18 20 18 18 15 18 10 15 5 12 4 9 5 6 10 6 15ZM10 20 14 20 12 22Z");
/// Everything there is to draw with, and then rows, some of them higher.
pub fn paper(u: &mut Build<Page, (), ()>) { all(u); }
fn all(u: &mut Build<Page, (), ()>) -> Made<'_, Page, (), (), Many> {
    u.col(|u| {
        u.text(|_, _, t| { t.str("Задачи <на> неделю & ещё"); }).font(28, 36).bold();
        u.text(|_, _, t| { t.str("Съешь же ещё этих мягких французских булок, да выпей чаю. Чего в шрифте нет, видно и на бумаге: 漢."); }).ink(Dim).lines(4);
        u.row(|u| {
            u.picture(|p, _| Some(&p.photo)).size(Dp(200), Dp(120)).radius(16);
            u.draw(120, 120, |_, _| false, |_, r, c| { c.round(r, r.w / 10, 0, Accent); c.round(r.inset(r.w / 12), r.w / 10, (r.w / 24).max(1), OnAccent); c.icon(&SIGN, r.inset(r.w / 3), OnAccent) });
            u.text(|_, _, t| { t.str("Сквозь неё видно"); }).pad(8, 12, 8, 12).bg(Glass).radius(8);
        }).gap(12).pad(12, 12, 12, 12).bg(Well).align(Align::Center);
        u.list(|p, _| p.rows, |_, _, i| i, |u| {
            u.row(|u| {
                u.draw(20, 20, |_, i| i % 3 == 0, |on, r, c| c.round(r, r.w, if on { 0 } else { r.w / 10 }, if on { Accent } else { Dim }));
                u.text(|_, i, t| { t.str("Дело ").num(i + 1); if i % 7 == 4 { t.str(", о котором написано так подробно, что в одну строку оно никак не влезает и переходит на вторую, а то и на третью"); } }).wide(Fill).lines(9);
            }).gap(10).pad(10, 12, 10, 12).bg_by(|_, i| if i % 5 == 0 { Well } else { Card }).radius(10);
        });
    }).gap(12).full()
}
impl App for Page {
    type Msg = ();
    fn look() -> &'static Look { look() }
    fn screen(u: &mut Build<Self, (), ()>) { all(u).pad(60, 60, 60, 60); }
    fn update(&mut self, _: ()) {}
    fn dark(&mut self, _: bool) -> bool { false }
    fn news(&mut self) { self.print.pages(self, paper) }
}
pub fn page(rows: u32) -> Page {
    let photo = Drawing::new(Page::look(), false, 600, 360, |r, c| { c.fill(r, Gold); for i in 0..6 { c.round(Rect::new(i * 100, i * 60, 150, 100), 30, 0, if i % 2 == 0 { Blue } else { Green }) } });
    Page { photo, rows, print: Print::default() }
}

/// Writes down what is on each page: how far down, how high, and which text; a box without one.
#[derive(Default)]
struct Told { pages: Vec<(Rect, Vec<(Rect, String)>)> }
impl Pages for Told { fn page(&mut self, _: Size, part: Rect) { self.pages.push((part, Vec::new())) } }
impl Told { fn add(&mut self, clip: Rect, r: Rect, t: &str) { if !r.meet(clip).is_empty() { self.pages.last_mut().unwrap().1.push((r, t.into())) } } }
impl Paper for Told {
    fn shape(&mut self, clip: Rect, r: Rect, _: i32, _: i32, c: u32) { if c >> 24 > 0 { self.add(clip, r, "") } }
    fn text(&mut self, clip: Rect, _: &'static Face, _: i32, r: Rect, _: i32, t: &str, _: u32) { self.add(clip, r, t) }
    fn icon(&mut self, clip: Rect, _: &'static Art, r: Rect, _: u32) { self.add(clip, r, "") }
    fn picture(&mut self, clip: Rect, _: &Drawing, _: Rect, r: Rect, _: i32) { self.add(clip, r, "") }
}
fn told(app: &Page, screen: fn(&mut Build<Page, (), ()>), size: Size) -> Told { let mut t = Told::default(); laid(app, screen, size, &mut t); t }
/// Whatever the paper: every row is there once, on one page, whole, and no page is empty or ends long before it must.
#[test]
fn no_line_is_cut_and_none_is_lost() {
    for size in [PAGE, Size::A4, Size::LETTER, Size { w: 8980, h: 6350, edges: [EDGE; 4] }, Size { w: 3150, h: 4465, edges: [300; 4] }, Size { w: 6000, h: 5123, edges: [100, 333, 1000, 777] }] {
        let (rows, high) = (300, size.h - size.edges[0] - size.edges[2]);
        let t = told(&page(rows), paper, size);
        let mut seen = BTreeMap::new();
        let mut at = 0;
        for (i, (part, all)) in t.pages.iter().enumerate() {
            assert!(part.y >= at && part.h <= high && part.h > 0, "{size:?}: page {i} begins at {} after {at} and is {} high", part.y, part.h);
            at = part.bottom();
            assert!(!all.is_empty(), "{size:?}: page {i} is empty");
            // a row is 42 or, with some lines, up to 130 units high
            if i + 1 < t.pages.len() { assert!(part.h > high - 130 * 8, "{size:?}: page {i} ends at {} of {high}", part.h) }
            for (r, text) in all {
                // the ground of all pages is one box
                assert!(r.y >= part.y && r.bottom() <= part.bottom() || r.h > high, "{size:?}: page {i} cuts {text:?}, {r:?} of {part:?}");
                if let Some(n) = text.strip_prefix("Дело ") { *seen.entry(n.trim_end_matches(|c: char| !c.is_ascii_digit()).split(',').next().unwrap().parse::<u32>().unwrap()).or_insert(0) += 1 }
            }
        }
        assert_eq!(seen, (1..=rows).map(|n| (n, 1)).collect(), "{size:?}: every row once");
    }
}
/// What is higher than a page has to be cut: a text between two of its lines, a picture where the page ends.
#[test]
fn what_is_higher_than_a_page_goes_on_on_the_next() {
    fn long(u: &mut Build<Page, (), ()>) { u.col(|u| { u.text(|_, _, t| { for i in 0..900 { t.str("слово").num(i).str(" "); } }).lines(9999).wide(Fill); u.picture(|p, _| Some(&p.photo)).wide(Fill).high(3000); }).wide(Fill); }
    let t = told(&page(0), long, PAGE);
    let words: String = t.pages.iter().flat_map(|p| p.1.iter().map(|l| l.1.clone() + " ")).collect();
    for (i, w) in words.split_whitespace().enumerate() { assert_eq!(w, format!("слово{i}"), "every word once, and in order") }
    assert_eq!(words.split_whitespace().count(), 900);
    for (part, all) in &t.pages { for (r, w) in all.iter().filter(|l| !l.1.is_empty()) { assert!(r.y >= part.y && r.bottom() <= part.bottom(), "{w:?} is cut") } }
    let (all, end) = (t.pages.iter().map(|p| p.0.h).sum::<i32>(), t.pages.last().unwrap().0.bottom());
    assert!(all == end && end >= 3000 * 8 && t.pages.len() < 8, "{all} of {end} on {} pages", t.pages.len());
}
/// Pages of any screen, found once more by trying every point. A page begins where something begins; it ends at the last point nothing goes across: no line,
/// no picture, and nothing that belongs together, unless that takes half of the page away; what is higher than a page is cut where it ends. And the
/// last page goes to the end of what is there.
#[test]
fn a_page_ends_between_two_things() {
    /// Heights of the rows, by their kind; `head`: something above, in a place of its own that would scroll, and something below what goes on.
    struct Rows { rows: Vec<u8>, head: bool, photo: Drawing }
    fn row(u: &mut Build<Rows, u8, ()>) {
        fn ink(u: &mut Build<Rows, u8, ()>, h: i16) { u.draw(0, h, |_, _| 0u32, |_, r, c| c.fill(r, Accent)).wide(Fill); }
        fn lines(u: &mut Build<Rows, u8, ()>) { u.text(|_, _, t| { t.str("some words that take more than one line of it, and one more"); }).lines(9).wide(Fill); }
        u.when(|_, k| k == 0, |u| ink(u, 7));
        u.when(|_, k| k == 1, |u| ink(u, 90));
        u.when(|_, k| k == 2, |u| ink(u, 260));
        u.when(|_, k| k == 3, |u| { u.space().high(35); });
        u.when(|_, k| k == 4, |u| { u.space().high(330); });
        u.when(|_, k| k == 5, |u| lines(u));
        u.when(|_, k| k == 6, |u| { u.col(|u| { lines(u); ink(u, 30); lines(u) }).pad(9, 9, 9, 9).bg(Card).wide(Fill); });
        u.when(|_, k| k == 7, |u| { u.col(|u| { ink(u, 60); u.space().high(20); lines(u); ink(u, 60) }).bg(Card).wide(Fill); });
        u.when(|_, k| k == 8, |u| { u.picture(|s, _| Some(&s.photo)).wide(Fill).high(230); });
        // two beside each other, whose things do not end together
        u.when(|_, k| k == 9, |u| { u.row(|u| {
            u.col(|u| for _ in 0..5 { ink(u, 61) }).wide(Fill);
            u.col(|u| { ink(u, 33); for _ in 0..4 { ink(u, 68) } }).wide(Fill);
        }).wide(Fill); });
    }
    impl App for Rows {
        type Msg = ();
        fn look() -> &'static Look { look() }
        fn screen(u: &mut Build<Self, (), ()>) {
            u.col(|u| {
                u.when(|s, _| s.head, |u| { u.scroll(|u| { u.draw(0, 21, |_, _| 0u32, |_, r, c| c.fill(r, Blue)).wide(Fill); }).high(21); }).wide(Fill);
                u.list(|s, _| s.rows.len() as u32, |s, _, i| s.rows.get(i as usize).copied().unwrap_or(0), row).pad(5, 0, 17, 0);
                u.when(|s, _| s.head, |u| { u.draw(0, 33, |_, _| 0u32, |_, r, c| c.fill(r, Blue)).wide(Fill); }).wide(Fill);
            }).full();
        }
        fn update(&mut self, _: ()) {}
    }
    /// What is seen; what is as white as the paper; what no page may cut; what it had better not.
    #[derive(Default)]
    struct Things { seen: Vec<Rect>, white: Vec<Rect>, one: Vec<Rect>, whole: Vec<Rect> }
    impl Paper for Things {
        fn shape(&mut self, clip: Rect, r: Rect, _: i32, _: i32, c: u32) { if c == !0 { self.white.push(r) } else if c >> 24 > 0 { self.seen.push(r.meet(clip)) } }
        fn text(&mut self, clip: Rect, _: &'static Face, _: i32, r: Rect, _: i32, _: &str, _: u32) { self.seen.push(r.meet(clip)); self.one.push(r) }
        fn icon(&mut self, _: Rect, _: &'static Art, _: Rect, _: u32) {}
        fn picture(&mut self, clip: Rect, _: &Drawing, _: Rect, r: Rect, _: i32) { self.seen.push(r.meet(clip)); self.one.push(r) }
        fn whole(&mut self, r: Rect) { self.whole.push(r) }
    }
    let (mut many, mut halves, mut cuts, mut gaps) = (0, 0, 0, 0);
    for seed in 0..300 {
        let mut r = carb_laws::Rng::new(seed + 1);
        // and now and then a list with nothing in it
        let app = Rows { rows: if seed % 50 == 1 || seed % 50 == 3 { Vec::new() } else { (0..r.below(24)).map(|_| r.below(10) as u8).chain([1]).collect() }, head: seed % 3 == 0, photo: Drawing::new(look(), false, 9, 9, |r, c| c.fill(r, Gold)) };
        let (w, h) = (150 + r.below(200) as i32, 180 + r.below(500) as i32);
        let was = carb_laws::held();
        let mut sheet = Sheet::new(&app, Rows::screen, [w, h], 256);
        // the letters it has met are among that
        assert!(carb_laws::held() - was < 200_000, "a sheet of {} things takes {} B", app.rows.len(), carb_laws::held() - was);
        let mut all = Things::default();
        sheet.tell(&app, Rect::new(0, 0, w, 1 << 20), &mut all);
        all.seen.retain(|r| !r.is_empty());
        let rows = all.seen.iter().filter(|r| r.h == 90).map(|r| r.bottom()).max().unwrap_or(5 + if app.head { 21 } else { 0 });
        let high = (rows + 17 + if app.head { 33 } else { 0 }).max(h);
        // the points something goes across
        let over = |all: &[Rect], most: i32| { let mut on = std::vec![false; (high + h) as usize]; for r in all.iter().filter(|r| r.h <= most) { on[r.y as usize + 1..r.bottom() as usize].fill(true) } on };
        let (one, whole) = (over(&all.one, i32::MAX), over(&all.whole, h / 2));
        let (mut want, mut at) = (Vec::new(), 0);
        while at < high {
            if at > 0 { let Some(y) = all.seen.iter().filter(|r| r.bottom() > at).map(|r| r.y.max(at)).chain(all.white.iter().map(|r| r.y).filter(|y| *y >= at)).min() else { break }; gaps += u32::from(y > at); at = y }
            let last = at + h;
            let end = |together: bool| (at + 1..=last).rev().find(|y| !one[*y as usize] && !(together && whole[*y as usize]));
            let to = if last >= high { high } else if let Some(y) = end(true).filter(|y| *y > at + h / 2) { y } else { halves += 1; end(false).unwrap_or_else(|| { cuts += 1; last }) };
            want.push(Rect::new(0, at, w, to - at));
            at = to;
        }
        let mut is = Vec::new();
        while let Some(r) = sheet.next(&app) { is.push(r) }
        assert_eq!(is, want, "seed {seed}: {:?} in {w} by {h}, all of it {high}", app.rows);
        many += is.len();
    }
    assert!(many > 1000 && halves > 100 && cuts > 50 && gaps > 100, "{many} {halves} {cuts} {gaps}");
}
/// Paper is white, however the app looks on the screen now; and a short screen is one page.
#[test]
fn paper_is_white() {
    struct Dark;
    impl App for Dark { type Msg = (); fn look() -> &'static Look { Page::look() } fn screen(u: &mut Build<Self, (), ()>) { u.text(|_, _, t| { t.str("а"); }).pad(8, 8, 8, 8).bg(Page).full(); } fn update(&mut self, _: ()) {} fn dark(&mut self, _: bool) -> bool { true } }
    #[derive(Default)] struct Dyes(Vec<u32>, u32);
    impl Pages for Dyes { fn page(&mut self, _: Size, _: Rect) { self.1 += 1 } }
    impl Paper for Dyes {
        fn shape(&mut self, _: Rect, _: Rect, _: i32, _: i32, c: u32) { self.0.push(c) }
        fn text(&mut self, _: Rect, _: &'static Face, _: i32, _: Rect, _: i32, _: &str, c: u32) { self.0.push(c) }
        fn icon(&mut self, _: Rect, _: &'static Art, _: Rect, _: u32) {}
        fn picture(&mut self, _: Rect, _: &Drawing, _: Rect, _: Rect, _: i32) {}
    }
    let mut d = Dyes::default();
    laid(&Dark, Dark::screen, Size::A4, &mut d);
    let ([ground @ .., ink], 1) = (&d.0[..], d.1) else { panic!("{:x?} on {} pages", d.0, d.1) };
    assert!(ground.iter().all(|c| *c == !0) && ink & 0xff < 0x40, "{:x?}", d.0);
}
/// A picture in colours of its own is drawn for a paper anew, eight points for each one of the page, to its very edges: made larger it would
/// have steps.
#[test]
fn a_picture_is_fine_on_paper() {
    struct Flag;
    impl App for Flag { type Msg = (); fn look() -> &'static Look { look() } fn screen(u: &mut Build<Self, (), ()>) { u.draw(41, 30, |_, _| 0u32, |_, r, c| c.art(&SIGN, r, 3)); } fn update(&mut self, _: ()) {} }
    #[derive(Default)] struct Seen(Vec<([i32; 2], Rect, Rect, i32)>);
    impl Pages for Seen { fn page(&mut self, _: Size, _: Rect) {} }
    impl Paper for Seen {
        fn shape(&mut self, _: Rect, _: Rect, _: i32, _: i32, _: u32) {}
        fn text(&mut self, _: Rect, _: &'static Face, _: i32, _: Rect, _: i32, _: &str, _: u32) {}
        fn icon(&mut self, _: Rect, _: &'static Art, _: Rect, _: u32) {}
        fn picture(&mut self, _: Rect, d: &Drawing, at: Rect, r: Rect, round: i32) { self.0.push(([d.w(), d.h()], at, r, round)) }
    }
    let mut s = Seen::default();
    laid(&Flag, Flag::screen, Size::A4, &mut s);
    let [([w, h], at, r, round)] = s.0[..] else { panic!("{:?}", s.0) };
    assert!(at == r && r.w * 30 == r.h * 41 && [w, h] == [r.w * 8, r.h * 8] && round > 0, "{w} by {h} points in {at:?}, seen in {r:?}, {round} round");
}
/// What a system says of its paper may be anything.
#[test]
fn a_paper_is_never_all_edge() {
    for (size, edges) in [([0, 0], [0; 4]), ([-5, i32::MAX], [i32::MAX; 4]), ([6350, 8980], [-9; 4]), ([800, 800], [454; 4])] {
        let s = Size::said(size, edges);
        assert!(s.w - s.edges[1] - s.edges[3] >= s.w / 2 && s.h - s.edges[0] - s.edges[2] >= s.h / 2 && s.edges.iter().all(|e| *e > 0), "{s:?}");
    }
    assert_eq!(Size::said([6350, 8980], [0, 500, 10, 0]), Size { w: 6350, h: 8980, edges: [454, 500, 454, 454] }, "15 mm at least");
}
/// For the laws: pages are made as for a real window, once for each `show`, and nothing happens with them.
#[test]
fn a_window_for_the_laws_shows_nothing() {
    let mut p = page(3);
    p.news();
    p.print.show("Задачи");
    assert!(p.print.can() && p.print.asked.get());
    p.news();
    assert!(!p.print.asked.get());
}

/// What the browser gets for all the pages: as many as there are, each as large as the paper, every sign that opens closes, and
/// each font has the letters that are written in it.
#[test]
fn the_pages_of_a_browser_are_whole() {
    let (mut p, app) = (Svg::new(), page(60));
    let many = laid(&app, paper, PAGE, &mut p);
    let all = p.file("");
    let (mut open, mut texts, mut rest) = (Vec::new(), Vec::new(), all.as_str());
    while let Some((before, after)) = rest.split_once('<') {
        let (sign, next) = after.split_once('>').unwrap();
        if open.last() == Some(&"text") && !before.is_empty() { texts.push(before.replace("&lt;", "<").replace("&amp;", "&")) }
        if let Some(name) = sign.strip_prefix('/') { assert_eq!(open.pop(), Some(name)) } else if !sign.ends_with('/') { open.push(sign.split(' ').next().unwrap()) }
        rest = next;
    }
    assert!(many > 1 && open.is_empty() && rest.trim().is_empty());
    assert_eq!(all.matches("<svg viewBox=\"0 0 6400 8960\" style=\"width:calc(1in*6400/768);height:calc(1in*8960/768)\">").count(), many as usize);
    assert_eq!((texts.iter().filter(|t| t.starts_with("Дело ")).count(), texts[0].as_str()), (60, "Задачи <на> неделю & ещё"));
    // as many fonts as are named, and none is empty
    let named = |n: usize| all.contains(&format!("font-family=\"paper{n}\""));
    let fonts = all.split("@font-face{font-family:paper").skip(1).collect::<Vec<_>>();
    assert!((0..fonts.len()).all(named) && !named(fonts.len()) && fonts.iter().all(|f| f.contains("base64,AAEAAAA") && f.len() > 2000), "{} fonts", fonts.len());
}
