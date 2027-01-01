//! Fingers, from outside: a small app, its window and nothing of the core's inside.
use carb_laws::Lines as _;
use carb::{Art, App, Build, Env, Inside, Len, Live, Look, Rect, Role, Touch, Window};
use carb_laws::{Rng, all, hold, lasts, look::look, same_at_any_rate, seeds};

/// What was asked for, in order.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Msg { Tap(u8), Double(u8), Hold(u8), Cell(u16), Far, Turn }
use Msg::*;
/// `ZOOMS`: the plan lies in a place that fingers make larger, else on the page itself. `WIDE`: how many cells are in a line.
#[derive(Default)]
struct Board<const ZOOMS: bool, const WIDE: u16 = 20> { said: Vec<Msg>, turned: u32, /** nothing that a single tap does not answer: what lights up promises that */ taps: bool }
/// The plan: cells, and each says which one it is.
const CELL: i16 = 30;
const HIGH: u16 = 16;
static LEAF: Art = carb::art!(100, "M0 0 100 0 0 100Z");
fn plan<const Z: bool, const W: u16, K: Copy + 'static>(u: &mut Build<Board<Z, W>, K, Msg>) {
    u.col(|u| {
        for y in 0..HIGH { u.row(|u| for x in 0..W { cell(u, y * W + x) }); }
        u.text(|b, _, t| { t.str("under the plan ").num(b.turned); });
    }).wide(Len::Dp(CELL * W as i16));
}
fn cell<const Z: bool, const W: u16, K: Copy + 'static>(u: &mut Build<Board<Z, W>, K, Msg>, n: u16) {
    let c = u.draw(CELL, CELL, |b, _| b.turned, |t, r, c| {
        c.fill(r, if t % 2 == 0 { Role::Card } else { Role::Well });
        c.round(r.inset(r.w / 8), r.w, 0, Role::Accent);
        c.round(r.inset(r.w / 5), r.w / 4, r.w / 9, Role::Text);
        c.icon(&LEAF, r.inset(r.w / 3), Role::Gold);
    });
    if n == 5 { c.tap(Cell(n)).double(Far) } else { c.tap_plain(Cell(n)) };
}
impl<const Z: bool, const W: u16> App for Board<Z, W> {
    type Msg = Msg;
    fn look() -> &'static Look { look() }
    fn screen(u: &mut Build<Self, (), Msg>) {
        u.scroll(|u| {
            u.text(|_, _, t| { t.str("tap"); }).pad(16, 16, 16, 16).tap(Tap(0));
            u.text(|_, _, t| { t.str("all three"); }).pad(16, 16, 16, 16).tap(Tap(1)).double(Double(1)).hold(Hold(1));
            u.when(|b, _| !b.taps, |u| { u.col(|u| {
                u.text(|_, _, t| { t.str("only a rest"); }).pad(16, 16, 16, 16).hold(Hold(2));
                u.text(|_, _, t| { t.str("only two"); }).pad(16, 16, 16, 16).double(Double(3));
            }); });
            u.text(|b, _, t| { t.str("turned ").num(b.turned); }).pad(16, 16, 16, 16).tap(Turn);
            if Z { u.zoom(8, plan::<Z, W, Inside>).high(300); } else { u.stack(plan::<Z, W, ()>).high(300); }
            u.boxed(10, 500);
        });
    }
    fn update(&mut self, m: Msg) { if m == Turn { self.turned += 1 } self.said.push(m) }
}

type P = (i32, i32);
/// A window, its clock, and how often it is refreshed.
struct Desk<A: App> { w: Window<A>, now: u32, rate: u32 }
impl<A: App> Desk<A> {
    fn new(app: A, rate: u32, dp: u16) -> Desk<A> {
        let mut d = Desk { w: Window::new(app), now: 0, rate };
        d.w.resize(Env { w: 360 * dp as i32 / 256, h: 640 * dp as i32 / 256, dp, sp: dp, ..Env::EMPTY });
        d.w.frame(0);
        d
    }
    fn wait(&mut self, ms: u32) { let end = self.now + ms; while self.now / self.rate < end / self.rate { self.now = (self.now / self.rate + 1) * self.rate; self.w.frame(self.now); } self.now = end }
    fn rest(&mut self) { for _ in 0..9000 { if !self.w.frame(self.now).again { return } self.now += 16 } panic!("it never rests") }
    fn finger(&mut self, id: i32, t: Touch, p: P) { self.w.touch(t, id, p.0, p.1, self.now) }
    fn tap(&mut self, p: P) { self.finger(0, Touch::Down, p); self.wait(30); self.finger(0, Touch::Up, p); self.wait(50) }
    /// Two fingers: from, by way of, to.
    fn two(&mut self, way: &[(P, P)]) {
        let [(a, b), .., (c, d)] = way else { panic!("from and to") };
        self.finger(0, Touch::Down, *a); self.wait(10); self.finger(1, Touch::Down, *b);
        for (a, b) in &way[1..] { self.wait(9); self.finger(0, Touch::Move, *a); self.finger(1, Touch::Move, *b) }
        self.wait(200);
        self.finger(1, Touch::Up, *d); self.finger(0, Touch::Up, *c);
        self.rest()
    }
    fn picture(&mut self) -> Vec<u32> {
        self.rest();
        let e = self.w.env();
        let kept: Vec<u32> = { let p = self.w.frame(self.now).screen; (0..p.h()).flat_map(|y| p.line(y)).collect() };
        // and painted from nothing, in low bands: what is large is drawn only where it is seen
        let mut anew = vec![0; kept.len()];
        for y in (0..e.h).step_by(9) { let h = 9.min(e.h - y); self.w.repaint(&mut anew[(y * e.w) as usize..][..(h * e.w) as usize], Rect::new(0, y, e.w, h)) }
        assert!(kept == anew, "law 1");
        kept
    }
}
type Zooms = Desk<Board<true>>;
fn board(rate: u32) -> Zooms { Desk::new(Board::default(), rate, 256) }
impl<const Z: bool, const W: u16> Desk<Board<Z, W>> {
    fn said(&mut self) -> Vec<Msg> { self.w.change(|b| std::mem::take(&mut b.said)) }
    /// Which cell is under this point.
    fn cell(&mut self, p: P) -> Option<u16> { self.said(); self.now += 1000; self.tap(p); self.now += 1000; self.said().iter().find_map(|m| if let Cell(n) = m { Some(*n) } else { None }) }
}
/// The lines above the plan, and the middle of a cell while the plan is as it was at first.
fn line(i: i32) -> P { (30, 27 + 54 * i) }
fn middle(x: i32, y: i32) -> P { (15 + 30 * x, 285 + 30 * y) }
fn off(p: P, x: i32, y: i32) -> P { (p.0 + x, p.1 + y) }

/// Taps, two taps and a finger that rests: what each sends, when, and that it is the same whatever is refreshed.
#[test]
fn a_finger_means_what_it_does() {
    for rate in [1, 16, 41, 1 << 30] {
        let mut d = board(rate);
        let mut says = |what: &str, want: &[Msg], f: &dyn Fn(&mut Zooms)| { d.wait(1000); f(&mut d); let s = d.said(); assert!(s == want, "{what}, a picture every {rate} ms: {s:?}, not {want:?}") };
        let quick = |i, n| move |d: &mut Zooms| for _ in 0..n { d.tap(line(i)) };
        says("a tap", &[Tap(1)], &quick(1, 1));
        says("two taps", &[Tap(1), Double(1)], &quick(1, 2));
        says("four taps", &[Tap(1), Double(1), Tap(1), Double(1)], &quick(1, 4));
        says("two taps where two are nothing special", &[Tap(0), Tap(0)], &quick(0, 2));
        says("one tap where only two mean something", &[], &quick(3, 1));
        says("two taps where only two mean something", &[Double(3)], &quick(3, 2));
        says("the first tap is not held back", &[Tap(1)], &|d| { d.finger(0, Touch::Down, line(1)); d.finger(0, Touch::Up, line(1)) });
        says("two slow taps", &[Tap(1), Tap(1)], &|d| { d.tap(line(1)); d.wait(500); d.tap(line(1)) });
        says("two taps far from each other", &[Tap(1), Tap(1)], &|d| { d.tap(line(1)); d.tap(off(line(1), 60, 0)) });
        for (by, ms, want) in [(16, 399, Double(1)), (17, 100, Tap(1)), (-16, 100, Double(1)), (-17, 100, Tap(1)), (0, 400, Tap(1))] {
            says("the second tap as far and as late as it may be, and no more", &[Tap(1), want], &|d| {
                for (p, ms) in [(line(1), ms), (off(line(1), by, 0), 50)] { d.finger(0, Touch::Down, p); d.finger(0, Touch::Up, p); d.wait(ms) }
            });
        }
        // the edge between the two is at 54
        says("two taps beside each other, on two things", &[Tap(0), Tap(1)], &|d| { d.tap((30, 50)); d.tap((30, 58)) });
        says("a tap here and a tap there", &[Tap(1), Tap(0)], &|d| { d.tap(off(line(1), 0, -20)); d.tap(off(line(0), 0, 20)) });

        for (to, want) in [(line(1), &[Tap(1)] as &[Msg]), (line(3), &[])] {
            says("another finger comes and goes meanwhile", want, &|d| {
                for (id, t, p) in [(1, Touch::Down, line(1)), (0, Touch::Down, line(0)), (0, Touch::Up, line(0)), (1, Touch::Move, to), (1, Touch::Up, to)] { d.finger(id, t, p) }
            });
        }

        let rests = |i, ms: u32, by| move |d: &mut Zooms| { d.finger(0, Touch::Down, line(i)); d.wait(ms / 2); d.finger(0, Touch::Move, off(line(i), by, 0)); d.wait(ms - ms / 2); d.finger(0, Touch::Up, off(line(i), by, 0)) };
        says("a finger that rests", &[Hold(1)], &rests(1, 420, 0));
        says("one that trembles", &[Hold(1)], &rests(1, 420, 5));
        says("one that leaves before", &[Tap(1)], &rests(1, 390, 0));
        says("one that goes away", &[], &rests(1, 700, 30));
        says("one that rests where that means nothing", &[Tap(0)], &rests(0, 1500, 0));
        says("a tap where only rest means something", &[], &quick(2, 1));
        says("rest where only that means something", &[Hold(2)], &rests(2, 500, 0));
        says("a finger taken away", &[], &|d| { d.finger(0, Touch::Down, line(1)); d.wait(100); d.finger(0, Touch::Cancel, line(1)); d.wait(900) });
        says("a tap after a quick movement", &[Tap(1)], &|d| { let p = line(1); for (t, x) in [(Touch::Down, 0), (Touch::Move, 40), (Touch::Move, 0), (Touch::Up, 0)] { d.finger(0, t, off(p, x, 0)); d.wait(20) } d.tap(p) });
        says("let go at another place", &[], &|d| { d.finger(0, Touch::Down, line(1)); d.wait(300); d.finger(0, Touch::Up, off(line(1), 0, 100)) });
        says("the other button", &[Hold(1), Hold(2)], &|d| for i in 0..4 { d.finger(0, Touch::Menu, line(i)); d.finger(0, Touch::Up, line(i)) });
        says("a mouse that rests with its button down", &[Tap(1)], &|d| { d.finger(0, Touch::Press(false), line(1)); d.wait(900); d.finger(0, Touch::Up, line(1)) });
        says("a second finger beside it", &[Tap(1)], &|d| { d.finger(0, Touch::Down, line(1)); d.finger(1, Touch::Down, line(0)); d.wait(50); d.finger(1, Touch::Up, line(0)); d.finger(0, Touch::Up, line(1)) });
        says("a second finger beside it, whose number is the first one", &[Tap(1)], &|d| { d.finger(1, Touch::Down, line(1)); d.finger(0, Touch::Down, line(0)); d.wait(50); d.finger(0, Touch::Up, line(0)); d.finger(1, Touch::Up, line(1)) });
        says("a second finger that stays", &[Tap(1)], &|d| { d.finger(0, Touch::Down, line(1)); d.finger(1, Touch::Down, line(0)); d.wait(50); d.finger(0, Touch::Up, line(1)); d.finger(1, Touch::Up, line(0)) });
    }
    // while the finger is still down: it is felt, the light goes out, and the finger moves nothing any more
    let mut d = board(1);
    d.finger(0, Touch::Down, line(1));
    d.wait(399);
    assert!(d.said().is_empty() && !d.w.knocks());
    d.wait(1);
    assert!(d.said() == [Hold(1)] && d.w.knocks() && !d.w.knocks());
    let still = d.picture();
    assert!(!d.w.lights());
    d.finger(0, Touch::Move, off(line(1), 0, -200));
    d.finger(0, Touch::Up, off(line(1), 0, -200));
    assert!(d.picture() == still && d.said().is_empty());
}
#[test]
fn what_is_under_two_fingers_goes_with_them() {
    let cases = all(48, |seed| {
        let (mut r, mut d) = (Rng::new(seed), board(16));
        let (a, b) = (middle(3 + r.below(6) as i32, 2 + r.below(6) as i32), middle(3 + r.below(6) as i32, 2 + r.below(6) as i32));
        let far = (a.0 - b.0).abs().max((a.1 - b.1).abs());
        if far < 60 { return false }
        let (ca, cb) = (d.cell(a), d.cell(b));
        assert!(ca.is_some() && cb.is_some() && ca != cb);
        // straight away from each other: each keeps its own cell
        let k = 2 + r.below(3) as i32;
        let m = ((a.0 + b.0) / 2, (a.1 + b.1) / 2);
        let from = |p: P, k: i32| (m.0 + (p.0 - m.0) * k, m.1 + (p.1 - m.1) * k);
        d.two(&[(a, b), (from(a, k), from(b, k))]);
        let seen = |p: P| p.0 > 0 && p.0 < 360 && p.1 > 270 && p.1 < 570;
        for (p, c) in [(from(a, k), ca), (from(b, k), cb)] { if seen(p) { assert!(d.cell(p) == c, "seed {seed}: {p:?}") } }
        // both to the side: what was in the middle goes with them, and one finger does the same
        let was = d.cell(m);
        let by = (r.below(60) as i32 - 30, r.below(60) as i32 - 30);
        d.two(&[(off(m, -50, 0), off(m, 50, 0)), (off(m, by.0 - 50, by.1), off(m, by.0 + 50, by.1))]);
        assert!(d.cell(off(m, by.0, by.1)) == was, "seed {seed}: {by:?}");
        // one of them leaves: the other goes on
        d.finger(0, Touch::Down, off(m, by.0 - 60, by.1)); d.finger(1, Touch::Down, off(m, by.0, by.1));
        d.finger(0, Touch::Up, off(m, by.0 - 60, by.1)); d.finger(1, Touch::Move, m);
        d.wait(200);
        d.finger(1, Touch::Up, m);
        assert!(d.cell(m) == was, "seed {seed}: the finger that is left moves nothing");
        true
    }).into_iter().filter(|c| *c).count();
    assert!(cases > 20, "{cases}");
}
/// Only where the fingers are counts, not how they came there, and a third finger is nobody's.
#[test]
fn the_way_of_the_fingers_does_not_matter() {
    let (a, b) = (((150, 400), (190, 430)), ((90, 380), (260, 480)));
    let end = |rate: u32, way: &[(P, P)], third: bool| {
        let mut d = board(rate);
        if third { d.finger(0, Touch::Down, a.0); d.finger(1, Touch::Down, a.1); d.finger(2, Touch::Down, (10, 300)); d.finger(2, Touch::Move, (300, 300)); d.finger(2, Touch::Up, (300, 300)); d.finger(1, Touch::Up, a.1); d.finger(0, Touch::Up, a.0); d.wait(1000) }
        d.two(&[&[a], way, &[b]].concat());
        d.picture()
    };
    let want = end(16, &[], false);
    assert!(want != board(16).picture());
    let steps: Vec<(P, P)> = (0..40).map(|i| ((150 - i, 400 - i), (190 + 3 * i, 430 + i))).collect();
    for rate in [1, 16, 41] { for way in [&[][..], &steps, &[((0, 0), (900, 900))], &[((170, 415), (170, 415))]] { assert!(end(rate, way, false) == want, "a picture every {rate} ms, by way of {way:?}") } }
    assert!(end(16, &[], true) == want, "the third finger");
}
/// A zoom that nobody has touched paints what the same things paint without it, and two taps lead there and back.
#[test]
fn a_zoom_at_rest_is_not_there() {
    for dp in [128, 256, 401, 672, 900] {
        let k = |p: P| (p.0 * dp as i32 / 256, p.1 * dp as i32 / 256);
        let (mut a, mut b) = (Desk::new(Board::<true, 11>::default(), 16, dp), Desk::new(Board::<false, 11>::default(), 16, dp));
        let same = |a: &mut Desk<Board<true, 11>>, b: &mut Desk<Board<false, 11>>, what: &str| { let (p, q, w) = (a.picture(), b.picture(), a.w.env().w as usize); if let Some(i) = p.iter().zip(&q).position(|(p, q)| p != q) { panic!("{what}, dp {dp}: at {}, {}: {:x} {:x}, {} of them, last {:?}", i % w, i / w, p[i], q[i], p.iter().zip(&q).filter(|(a, b)| a != b).count(), p.iter().zip(&q).rposition(|(p, q)| p != q).map(|i| (i % w, i / w))) } };
        same(&mut a, &mut b, "at first");
        a.tap(k(line(4))); b.tap(k(line(4)));
        same(&mut a, &mut b, "after a change of what is in it");
        a.w.wheel(100, 100, (0, 40 << 8), false); b.w.wheel(100, 100, (0, 40 << 8), false);
        same(&mut a, &mut b, "while the page moves");
        a.now += 1000;
        // all of it is seen: smaller, or as it was; then nearer, then all again
        let p = k((200, 400));
        for _ in 0..2 { a.tap(p) }
        let all = a.picture();
        a.now += 1000;
        for _ in 0..2 { a.tap(p) }
        assert!(a.picture() != all);
        a.now += 1000;
        for _ in 0..2 { a.tap(p) }
        assert!(a.picture() == all, "two taps bring it back, dp {dp}");
    }
}
#[test]
fn two_taps_bring_nearer() {
    let end = |rate: u32| {
        let mut d = board(rate);
        let p = middle(5, 4);
        // first all of it, then this place
        for _ in 0..2 { d.tap(p) }
        d.rest();
        let was = d.cell(p);
        for _ in 0..2 { d.tap(p) }
        let mut frames = 0;
        while d.w.frame(d.now).again { d.now += rate; frames += 1 }
        assert!(rate > 50 || frames > 100 / rate, "it does not jump: {frames} pictures of {rate} ms");
        assert!(d.cell(p) == was && was.is_some(), "what is tapped stays where it is");
        d.picture()
    };
    let want = end(16);
    assert!(end(1) == want && end(41) == want, "the end depends on the refresh rate");
    // what has its own use for two taps keeps it
    let mut d = board(16);
    let still = d.picture();
    d.said();
    for _ in 0..2 { d.tap(middle(5, 0)) }
    assert!(d.said() == [Cell(5), Far] && d.picture() == still);
}
#[test]
fn it_has_its_limits() {
    let end = |to: i32| { let mut d = board(16); d.two(&[((160, 420), (200, 420)), ((180 - to, 420), (180 + to, 420))]); (d.picture(), d) };
    let (near, _) = end(20 * 8);
    assert!(near == end(20 * 30).0 && near != end(20 * 7).0, "eight times as large is the most");
    // two fingers cannot make it so small that it is lost: all of it is seen, and it stands in the middle
    let (_, mut d) = end(20);
    d.two(&[((10, 420), (350, 420)), ((179, 420), (181, 420))]);
    let mut seen: Vec<u16> = Vec::new();
    for y in (272..570).step_by(6) { for x in (1..360).step_by(6) { if let Some(c) = d.cell((x, y)) && !seen.contains(&c) { seen.push(c) } } }
    assert!(seen.len() == 20 * HIGH as usize, "{} cells are seen", seen.len());
}
#[test]
fn the_wheel_and_the_pad() {
    let mut d = board(16);
    let (p, still) = (middle(6, 4), d.picture());
    let was = d.cell(p);
    for _ in 0..5 { assert!(d.w.wheel(p.0, p.1, (0, -100 << 8), true)) }
    assert!(d.cell(p) == was && d.picture() != still, "what is under the mouse stays there");
    for _ in 0..40 { d.w.wheel(p.0, p.1, (0, 100 << 8), true); }
    assert!(!d.w.wheel(60, 60, (0, -100 << 8), true), "nothing there gets larger: the browser may");
    // a slow finger on a pad: less than a pixel at a time, and nothing is lost
    let scrolled = |n: i32, by: i32| { let mut d = board(16); for _ in 0..n { d.w.wheel(60, 60, (0, by), false); d.wait(16) } d.picture() };
    assert!(scrolled(120, 64) == scrolled(1, 120 * 64) && scrolled(120, 64) != still);
}
/// A finger goes `by` down from `y`, and rests there before it leaves.
fn drag(d: &mut Zooms, y: i32, by: i32) {
    d.now += 1000;
    d.finger(0, Touch::Down, (180, y));
    for i in 1..=40 { d.finger(0, Touch::Move, (180, y + by * i / 40)); d.wait(8) }
    d.wait(200);
    d.finger(0, Touch::Up, (180, y + by));
    d.rest();
}
/// Wherever a finger goes, it moves what it was put on.
#[test]
fn a_movement_stays_with_what_it_began_on() {
    let there = |d: &mut Zooms| { d.said(); d.now += 1000; d.tap(line(0)); d.said() == [Tap(0)] };
    // from the plan out over the page, and from the page in over the plan
    let mut d = board(16);
    let was = d.cell((100, 465));
    drag(&mut d, 280, -150);
    assert!(there(&mut d) && d.cell((100, 315)) == was && was.is_some(), "the plan goes, the page stays");
    let mut d = board(16);
    drag(&mut d, 600, -150);
    assert!(!there(&mut d) && d.cell((100, 315)) == was, "the page goes, and the plan with it");
}
/// What has no more on that side lets the page go on.
#[test]
fn a_zoom_at_its_end_lets_the_page_go_on() {
    let drag = |d: &mut Zooms, by: i32| drag(d, 420, by);
    let mut d = board(16);
    let there = |d: &mut Zooms| { d.said(); d.now += 1000; d.tap(line(0)); d.said() == [Tap(0)] };
    drag(&mut d, -100);
    assert!(there(&mut d), "the plan has more below, so it moves and the page stays");
    drag(&mut d, -400);
    assert!(!there(&mut d), "the plan is at its end");
    // all of it is seen: it holds no finger up
    let mut d = board(16);
    for _ in 0..2 { d.tap((180, 420)) }
    d.rest();
    drag(&mut d, -100);
    assert!(!there(&mut d));
}

/// Shapes a hundred times as large as they were laid out.
struct Large;
static HALF: Art = carb::art!(10, "M0 0 10 10 0 10Z");
impl App for Large {
    type Msg = ();
    fn look() -> &'static Look { look() }
    fn screen(u: &mut Build<Self, (), ()>) {
        u.zoom(100, |u| { u.col(|u| {
            u.draw(300, 300, |_, _| 0u32, |_, r, c| { c.fill(r, Role::Card); c.round(r, r.w, 0, Role::Accent); c.round(r.inset(r.w / 6), r.w, r.w / 60, Role::Text) });
            u.draw(300, 300, |_, _| 0u32, |_, r, c| { c.fill(r, Role::Card); c.icon(&HALF, r, Role::Gold) });
        }); });
    }
    fn update(&mut self, _: ()) {}
}
/// What is painted at a size nobody keeps ready is where geometry says it is.
#[test]
fn what_is_large_is_right() {
    let colour = |r: Role| { let [r, g, b, _] = (look().light)(r).map(u32::from); r | g << 8 | b << 16 | 255 << 24 };
    let mut edges = 0;
    // on the circle, on both sides of the ring, on the slope of the icon
    for (x, y) in [(256, 44), (44, 256), (150, 1), (150, 50), (79, 79), (150, 55), (200, 500), (30, 330)] { for k in [3, 20, 100] {
        let mut d = Desk::new(Large, 16, 256);
        d.two(&[((x - 16, y), (x + 16, y)), ((x - 16 * k, y), (x + 16 * k, y))]);
        let px = d.picture();
        let name = |r: Role| [Role::Card, Role::Accent, Role::Text, Role::Gold].into_iter().position(|o| colour(o) == colour(r));
        for (i, p) in px.iter().enumerate() {
            let (wx, wy) = ((i % 360) as f64 + 0.5, (i / 360) as f64 + 0.5);
            let (cx, cy) = (x as f64 + (wx - x as f64) / k as f64, y as f64 + (wy - y as f64) / k as f64);
            // how far, in pixels, from the nearest edge, and what lies there
            let (far, want) = if cy < 300.0 {
                let r = ((cx - 150.0).powi(2) + (cy - 150.0).powi(2)).sqrt();
                let far = [150.0, 100.0, 95.0].map(|e: f64| (r - e).abs()).into_iter().fold(f64::MAX, f64::min).min(300.0 - cy).min(cx.abs()).min((300.0 - cx).abs());
                (far, if r > 150.0 { Role::Card } else if r < 100.0 && r > 95.0 { Role::Text } else { Role::Accent })
            } else {
                let (u, v) = (cx, cy - 300.0);
                (((v - u).abs() / 2f64.sqrt()).min(v).min(300.0 - v).min(u.abs()).min((300.0 - u).abs()), if v > u { Role::Gold } else { Role::Card })
            };
            if cx < 0.0 || cx > 300.0 || cy < 0.0 || cy > 600.0 { continue }
            // a place is kept in whole pixels, so an edge may be one beside where it is
            if far * k as f64 > 2.5 { assert!(*p == colour(want), "{k} times, at {x}, {y}: the pixel {}, {} is {:x} and not {:?}", i % 360, i / 360, p, name(want)) } else { edges += 1 }
        }
    } }
    assert!(edges > 5000, "{edges}");
}
/// All the laws of a screen, with fingers that zoom, rest and tap twice.
#[test]
fn it_lasts() { all(4, |seed| lasts(|| Board::<true> { taps: true, ..Board::default() }, seed)); }
#[test]
fn the_laws_hold() {
    let seen = all(seeds(), |seed| hold(|| Board::<true> { taps: true, ..Board::default() }, |b, r| b.turned = r.below(9) as u32, seed, 400)).into_iter().reduce(|a, b| a + b).unwrap_or_default();
    println!("{seen:?}");
    assert!(seen.painted > 1000 && seen.presses > 100 && seen.moving > 1000 && seen.answered > 10, "a law had no case: {seen:?}");
}
#[test]
fn the_end_does_not_depend_on_the_refresh_rate() { all(16, |seed| same_at_any_rate(Board::<true>::default, seed)); }
/// Wherever one taps there is the same.
#[derive(Default)]
struct Same(Vec<Msg>);
impl App for Same {
    type Msg = Msg;
    fn look() -> &'static Look { look() }
    fn screen(u: &mut Build<Self, (), Msg>) { u.scroll(|u| for i in 0..60 { u.space().wide(carb::Len::Fill).high(100).bg(if i % 2 == 0 { Role::Card } else { Role::Well }).tap(Tap(1)).double(Double(1)).hold(Hold(1)); }); }
    fn update(&mut self, m: Msg) { self.0.push(m) }
}
/// A page that runs is stopped by a finger, and that is all this finger means: it lights nothing up, it is no tap, nor the first of two.
#[test]
fn a_finger_that_stops_a_page_means_only_that() {
    fn now(d: &Desk<Same>) -> Vec<u32> { (0..640).map(|y| Live::picture(&d.w).line(y)[9]).collect() }
    let mut d = Desk::new(Same::default(), 16, 256);
    d.wait(1000);
    for i in 0..6 { d.finger(0, if i == 0 { Touch::Down } else { Touch::Move }, (200, 500 - i * 40)); d.wait(16) }
    d.finger(0, Touch::Up, (200, 300));
    d.wait(200);
    let runs = now(&d);
    d.wait(16);
    assert!(now(&d) != runs, "nothing runs");
    d.finger(0, Touch::Down, (30, 300));
    d.wait(16);
    let stands = now(&d);
    d.wait(100);
    assert!(now(&d) == stands && !d.w.lights());
    d.finger(0, Touch::Up, (30, 300));
    d.wait(50);
    assert!(now(&d) == stands && d.w.app().0.is_empty(), "it stopped the page, and more");
    // the three after it are three
    for want in [&[Tap(1)][..], &[Tap(1), Double(1)], &[Tap(1), Double(1), Tap(1)]] { d.tap((30, 300)); assert_eq!(d.w.app().0, want) }
}
/// Over a list lies a place that scrolls too, if it is full; as long as it is not, and is not painted, the finger means what is seen under it.
#[test]
fn what_has_nothing_to_scroll_holds_no_finger() {
    struct Two { full: bool }
    impl App for Two {
        type Msg = ();
        fn look() -> &'static Look { look() }
        fn screen(u: &mut Build<Self, (), ()>) {
            u.stack(|u| {
                u.scroll(|u| { for _ in 0..20 { u.draw(300, 60, |_, _| 0, |_, r, c| c.fill(r.inset(5), Role::Gold)); } }).full();
                u.scroll(|u| { u.draw(20, 40, |_, _| 0, |_, _, _| {}); u.when(|p, _| p.full, |u| { u.draw(20, 1000, |_, _| 0, |_, r, c| c.fill(r.inset(5), Role::Blue)); }); }).full();
            }).full();
        }
        fn update(&mut self, (): ()) {}
    }
    for full in [false, true] {
        let mut w = Window::new(Two { full });
        w.resize(Env { w: 300, h: 500, ..Env::EMPTY });
        let mut now = 0;
        let mut rest = |w: &mut Window<Two>| { while w.frame(now).again { now += 16 } (0..500).flat_map(|y| Live::picture(w).line(y).to_vec()).collect::<Vec<u32>>() };
        let was = rest(&mut w);
        w.touch(Touch::Down, 0, 200, 400, 5000);
        for y in 1..9 { w.touch(Touch::Move, 0, 200, 400 - y * 20, 5000 + 40 * y as u32) }
        w.touch(Touch::Cancel, 0, 200, 240, 5400);
        let is = rest(&mut w);
        // the list has its things at the right, where nothing of what lies over it is
        let list = (0..500).any(|y| was[y * 300 + 200] != is[y * 300 + 200]);
        let over = full && (0..500).any(|y| was[y * 300 + 10] != is[y * 300 + 10]);
        assert!(list != full && over == full, "full: {full}; the list has moved: {list}, what is over it: {over}");
    }
}
