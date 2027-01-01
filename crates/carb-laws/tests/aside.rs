//! A screen laid out aside, for a widget (`Aside`): the system has the fingers there, and what it is told of the places must be
//! what a window with the same screen does.
use carb_laws::Lines as _;
use carb::{App, Aside, Build, Drawing, Env, Live, Look, Out, Rect, Role, Touch, Window};
use carb_laws::{Rng, look::look};
use std::{cell::Cell, collections::HashMap};

/// `LIST`: what moves is a list, or a scroll with the same rows.
#[derive(Clone)]
struct Page<const LIST: bool> { rows: u32, said: Vec<Msg>, /** this row says more than the others */ lit: u32, /** how often a row was asked what it says */ asked: Cell<u32> }
impl<const L: bool> Page<L> {
    fn of(rows: u32) -> Self { Page { rows, said: Vec::new(), lit: u32::MAX, asked: Cell::new(0) } }
    fn says(&self, i: u32, t: &mut Out) { self.asked.set(self.asked.get() + 1); t.str("row ").num(i); if self.lit == i { t.str("!"); } }
}
#[derive(Clone, Copy, PartialEq, Debug)]
enum Msg { Head, Less, More, Row(u32), Edge(u32), /** beside both, and below them */ Whole(u32) }
type Ui<const L: bool, K = ()> = Build<Page<L>, K, Msg>;
impl<const L: bool> App for Page<L> {
    type Msg = Msg;
    fn look() -> &'static Look { look() }
    fn screen(u: &mut Ui<L>) { screen(u) }
    fn update(&mut self, m: Msg) { self.said.push(m) }
}
fn screen<const L: bool>(u: &mut Ui<L>) {
    u.col(|u| {
        u.text(|_, _, t| { t.str("head"); }).pad(10, 14, 10, 14).bg(Role::Well).tap(Msg::Head);
        u.row(|u| { u.text(|_, _, t| { t.str("-"); }).pad(12, 16, 12, 16).tap(Msg::Less); u.text(|p, _, t| { t.num(p.rows); }).pad(12, 4, 12, 4); u.text(|_, _, t| { t.str("+"); }).pad(12, 16, 12, 16).tap(Msg::More); });
        if L { u.list(|p, _| p.rows, |_, _, i| i, |u| { u.row(|u| { u.text(|p, i, t| p.says(i, t)).pad(9, 14, 9, 14).tap_with(Msg::Row); u.space(); u.text(|_, _, t| { t.str("x"); }).pad(9, 14, 9, 14).tap_with(Msg::Edge); }).pad(3, 0, 3, 0).tap_with(Msg::Whole); }); }
        else { u.scroll(|u| { row::<L, 0>(u); row::<L, 1>(u); row::<L, 2>(u); row::<L, 3>(u); row::<L, 4>(u); row::<L, 5>(u); row::<L, 6>(u); row::<L, 7>(u); row::<L, 8>(u); }); }
    }).full().pad(12, 14, 12, 14).gap(6);
}
fn row<const L: bool, const N: u32>(u: &mut Ui<L>) { u.when(|p, _| p.rows > N, |u| { u.row(|u| { u.text(|p, _, t| p.says(N, t)).pad(9, 14, 9, 14).tap(Msg::Row(N)); u.space(); u.text(|_, _, t| { t.str("x"); }).pad(9, 14, 9, 14).tap(Msg::Edge(N)); }).pad(3, 0, 3, 0); }); }

fn told<const L: bool>(e: Env, rows: u32) {
    let p = Page::<L>::of(rows);
    let (mut w, mut a) = (Window::new(p.clone()), Aside::new(&p, screen, e));
    w.resize(e);
    w.frame(0);
    let places = a.places(&p, Rect::new(0, 0, e.w, e.h));
    // what is not told, and how much of it a finger finds
    let (mut now, mut thin) = (0, Vec::<(Msg, [i32; 4])>::new());
    // whatever a finger does there in a window comes from the place that is told, and the other way round
    for y in (1..e.h).step_by(5) { for x in (1..e.w).step_by(7) {
        now += 5000;
        for t in [Touch::Down, Touch::Up] { w.touch(t, 0, x, y, now); now += 20; w.frame(now); }
        let sends = w.change(|p| std::mem::take(&mut p.said)).pop();
        // what is told later lies above
        let here = places.iter().rfind(|p| x >= p.r.x && x < p.r.right() && y >= p.r.y && y < p.r.bottom());
        if let (None, Some(m)) = (here, sends) {
            match thin.iter_mut().find(|t| t.0 == m) { Some((_, [l, t, r, b])) => (*l, *t, *r, *b) = (x.min(*l), y.min(*t), x.max(*r), y.max(*b)), None => thin.push((m, [x, y, x, y])) }
        } else { assert_eq!(here.map(|p| p.sends), sends, "at {x} {y} of {e:?}, {rows} rows") }
    } }
    let least = 8 * e.dp as i32 / 256;
    for (m, [l, t, r, b]) in thin { assert!(r - l < least || b - t < least, "nobody is told of {m:?} at {l} {t} {r} {b} of {e:?}") }
    for q in &places { assert_eq!(Aside::sends(&p, screen, q.name), Some(q.sends), "by its name") }
    // its parts are the picture of the window
    now += 5000;
    let whole: Vec<u32> = { while w.frame(now).again { now += 16 } let s = w.frame(now).screen; (0..e.h).flat_map(|y| s.line(y)).collect() };
    let mut r = Rng::new(rows as u64 + e.w as u64);
    for _ in 0..9 {
        let (x, y) = (r.below(e.w as u64) as i32, r.below(e.h as u64) as i32);
        let part = Rect::new(x, y, 1 + r.below((e.w - x) as u64) as i32, 1 + r.below((e.h - y) as u64) as i32);
        let cut: Vec<u32> = (part.y..part.bottom()).flat_map(|y| whole[(y * e.w + part.x) as usize..][..part.w as usize].to_vec()).collect();
        let d = a.drawing(&p, part, 0);
        assert!(d.px() == cut, "the part {part:?} is another picture");
        let round = r.below(40) as i32;
        let same = Drawing::new(look(), false, part.w, part.h, |all, c| c.picture(&d, all, round));
        assert!(a.drawing(&p, part, round).px() == same.px(), "{part:?}: other corners of {round}");
    }
    // what moves, and from where to where that goes in a window that is high enough; what has room for all of it does not move
    let all = Rect::new(0, 0, e.w, e.h);
    let mut high = Aside::new(&p, screen, Env { h: e.h + 2000, ..e });
    let rows: Vec<Rect> = high.places(&p, Rect::new(0, 0, e.w, e.h + 2000)).iter().filter(|p| matches!(p.sends, Msg::Row(_) | Msg::Edge(_) | Msg::Whole(_))).map(|p| p.r).collect();
    let (first, last) = (rows.iter().map(|r| r.y).min(), rows.iter().map(|r| r.bottom()).max());
    let moves = a.moves(&p, screen, 2000);
    // the system moves it over this picture: there it is as if there were none of it, and all around as before
    let r = moves.as_ref().map_or(Rect::ZERO, |m| m.0);
    let (left, none) = (a.drawing(&p, all, 0), Aside::new(&Page::<L>::of(0), screen, e).drawing(&p, all, 0));
    for (i, now) in left.px().iter().enumerate() {
        let (x, y) = (i as i32 % e.w, i as i32 / e.w);
        assert!(*now == if r.holds(x, y) { none.px()[i] } else { whole[i] }, "at {x} {y} of {e:?}, {} rows: what moves lies in {r:?}, and the picture below it is wrong", p.rows)
    }
    match moves.map(|m| (m.2, m.3)) {
        Some((from, to)) => {
            let air = (first.unwrap_or(from) - from, to - last.unwrap_or(to));
            assert!((0..9).contains(&air.0) && (0..9).contains(&air.1) && (from < to) == first.is_some(), "what moves goes from {from} to {to}, the rows from {first:?} to {last:?}")
        }
        // or it has no room at all: not a line of it is seen
        None => { let end = e.h - 12 * e.dp as i32 / 256; assert!(last.is_none_or(|b| b <= end) || first.is_some_and(|t| t + 8 > end), "the rows from {first:?} to {last:?} go beyond {end}, and nothing moves") }
    }
}
#[test]
fn what_the_system_is_told_is_what_a_window_does() {
    for (w, h, dp) in [(171, 196, 256), (260, 120, 256), (342, 392, 448), (90, 90, 256)] {
        for rows in [0, 1, 5, 9] { let e = Env { w, h, dp, sp: dp, still: true, ..Env::EMPTY }; told::<true>(e, rows); told::<false>(e, rows) }
    }
}
/// The home screen takes no list without an end. What it does not get is known.
#[test]
fn a_long_list_goes_on_beyond_what_is_there() {
    let e = Env { w: 260, h: 300, dp: 256, sp: 256, still: true, ..Env::EMPTY };
    let goes = |rows, most| { let p = Page::<true>::of(rows); Aside::new(&p, screen, e).moves(&p, screen, most).map_or(0, |m| m.3 - m.2) };
    let row = goes(20, 4000) / 20;
    for most in [500, 2000] {
        assert_eq!(goes(most as u32 / row as u32, most), most / row * row, "all of it is there");
        assert!(goes(500, most) > most, "it goes on, and nobody knows");
    }
}
/// A widget is not painted when its number is the one it had. So another picture has another number, and the same screen the same.
#[test]
fn another_picture_has_another_number() {
    fn all<const L: bool>(e: Env) -> impl Iterator<Item = (u64, Vec<u32>)> {
        (0..10).flat_map(move |rows| [(false, 256), (true, 256), (false, 300)].map(|(dark, sp)| {
            let (p, e) = (Page::<L>::of(rows), Env { dark, sp, ..e });
            let mut a = Aside::new(&p, screen, e);
            assert_eq!(a.looks(), Aside::new(&p, screen, e).looks(), "the same screen has two numbers");
            (a.looks(), a.drawing(&p, Rect::new(0, 0, e.w, e.h), 0).px().to_vec())
        }))
    }
    for (w, h) in [(171, 196), (260, 700)] {
        let e = Env { w, h, dp: 256, sp: 256, still: true, ..Env::EMPTY };
        let all: Vec<_> = all::<true>(e).chain(all::<false>(e)).collect();
        let mut same = 0;
        for (i, (n, px)) in all.iter().enumerate() { for (m, other) in &all[..i] { assert!(n != m || px == other, "two pictures have one number"); same += (px == other) as u32 } }
        assert!(all.len() == 60 && same < 200, "{same} of them look the same");
    }
}
/// Of a tap mostly one row changes. Only that is painted then, and what is put together of old and new is what all of it painted
/// anew would be. And however many places a finger tries, a row is asked but a few times what it says.
#[test]
fn only_what_has_changed_is_painted_again() {
    fn all<const L: bool>(rows: u32) {
        let e = Env { w: 260, h: 300, dp: 256, sp: 256, still: true, ..Env::EMPTY };
        let mut kept = HashMap::<u64, Vec<u32>>::new();
        // how many were painted, how many there are, how far they go and where the end is
        let mut runs = |p: &Page<L>, most: i32, room: usize| {
            let [Some((r, mut day, from, end)), Some((_, mut night, ..))] = [false, true].map(|dark| Aside::new(p, screen, Env { dark, ..e }).moves(p, screen, 2000)) else { panic!("nothing moves") };
            let (mut painted, mut parts) = (0, Vec::new());
            let to = Aside::strips(p, [&mut day, &mut night], Rect { y: from, h: most.min(end - from), ..r }, end, 32, |look, d| { kept.entry(look).or_insert_with(|| { painted += 1; d().px().to_vec() }); }, |looks, part, _| { parts.push((part, looks)); parts.len() < room });
            let mut y = from;
            for (part, looks) in &parts {
                assert_eq!((part.x, part.y, part.w), (r.x, y, r.w), "between two strips something is missing");
                y = part.bottom();
                assert!(day.places(p, *part).iter().all(|q| q.r.y >= part.y && q.r.bottom() <= part.bottom()), "what answers a finger is cut in two");
                for (a, look) in [&mut day, &mut night].into_iter().zip(looks) { assert!(kept[look] == a.drawing(p, *part, 0).px(), "a strip shows what was there before") }
            }
            assert_eq!(y, to, "it goes as far as it says");
            (painted, parts.len(), to, end)
        };
        let mut p = Page::<L>::of(rows);
        let (painted, n, to, end) = runs(&p, 2000, 99);
        assert!(painted == 2 * n && to == end && n as u32 >= rows, "{painted} of 2 x {n}");
        assert_eq!(runs(&p, 2000, 99).0, 0, "nothing has changed, and it is painted");
        for lit in [0, 3, rows - 1] { p.lit = lit; assert_eq!(runs(&p, 2000, 99).0, 2, "one row has changed: by day and by night there is one strip to paint") }
        p.asked.set(0);
        runs(&p, 2000, 99);
        assert!(p.asked.get() < 9 * rows, "{} times {rows} rows were asked", p.asked.get());
        // no more than there is room for, and what is left out is known
        let (_, n, to, end) = runs(&p, 100, 99);
        assert!((1..=3).contains(&n) && to < end, "{n} up to {to} of {end}");
        assert_eq!(runs(&p, 2000, 2).1, 2);
    }
    all::<true>(40);
    all::<false>(9);
}
/// The strips of one screen: other pictures have other numbers, also where only the width or the place in it is another one.
#[test]
fn another_part_has_another_number() {
    let (e, p) = (Env { w: 200, h: 300, dp: 256, sp: 256, still: true, ..Env::EMPTY }, Page::<true>::of(5));
    let (mut a, mut r) = (Aside::new(&p, screen, e), Rng::new(5));
    let all: Vec<_> = (0..400).map(|_| {
        let (x, y) = (r.below(4) as i32 * 40, r.below(200) as i32);
        let part = Rect::new(x, y, (1 + r.below(4) as i32) * 10, 8);
        (a.looks_in(part), a.drawing(&p, part, 0).px().to_vec(), part.w)
    }).collect();
    let mut same = 0;
    for (i, (n, px, w)) in all.iter().enumerate() { for (m, other, v) in &all[..i] { assert!(n != m || px == other && w == v, "two pictures have one number"); same += (n == m) as u32 } }
    assert!(same > 9, "no two of them are alike")
}
