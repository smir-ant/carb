//! What is seen through frosted glass, from outside.
use std::cell::Cell;
use carb_laws::Lines as _;
use carb::{App, Build, Edge, Env, Len::*, Live, Look, Rect, Role, Window};
use carb_laws::{all, hold, lasts, look::look, seeds};

struct Page { rows: u32, bar: u32, sheet: bool, turned: bool, high: bool }
#[derive(Clone, Copy, PartialEq)]
enum Msg { Row(u32), Bar, Sheet }
// How often what stands beside the bar was painted: only the glass looks so far.
thread_local! { static BESIDE: Cell<u32> = const { Cell::new(0) } }
const BAR: i32 = 80;
impl App for Page {
    type Msg = Msg;
    fn look() -> &'static Look { look() }
    fn screen(u: &mut Build<Self, (), Msg>) {
        u.list(|s, _| s.rows, |_, _, i| i, |u| { u.row(|u| { u.text(|_, i, t| { t.str("row ").num(i); }); u.space(); u.draw(40, 40, |_, i| i, |i, r, c| c.fill(r, [Role::Red, Role::Green, Role::Blue][i as usize % 3])); }).high(48).tap_with(Msg::Row); });
        u.stack(|u| { u.draw(0, 0, |s, _| s.turned, |t, r, c| {
            BESIDE.set(BESIDE.get() + (c.clip().bottom() > BAR + 1) as u32);
            let half = Rect { w: r.w / 2, ..r };
            c.fill(half, if t { Role::Blue } else { Role::Red });
            c.fill(Rect { x: r.x + half.w, ..half }, if t { Role::Red } else { Role::Blue });
        }).size(Fill, Dp(200)); });
        u.row(|u| { u.text(|s, _, t| { t.num(s.bar); }); }).high(BAR as i16).bg(Role::Glass).blur(20).tap(Msg::Bar);
        // it comes from the other end of the window, over all that is there
        u.slide(Edge::Bottom, |s, _| s.high, |u| { u.row(|_| {}).high(90).blur(12).radius(20).bg(Role::Glass); }).full();
        u.slide(Edge::Bottom, |s, _| s.sheet, |u| { u.space().full().blur(10).radius(30).bg(Role::Glass).tap(Msg::Sheet); });
    }
    fn update(&mut self, m: Msg) { match m { Msg::Row(i) => self.rows = i, Msg::Bar => self.bar += 1, Msg::Sheet => self.sheet = !self.sheet } }
}
fn page() -> Page { Page { rows: 40, bar: 0, sheet: false, turned: false, high: false } }
const W: i32 = 400;
fn window(p: Page) -> Window<Page> {
    let mut w = Window::new(p);
    w.resize(Env { w: W, h: 600, still: true, ..Env::EMPTY });
    w.frame(0);
    w
}
fn part(px: u32) -> [i32; 4] { px.to_le_bytes().map(|v| v as i32) }
/// A colour as it is seen through the glass.
fn through(r: Role) -> [i32; 4] {
    let ([a, g, b, _], [x, y, z, o]) = ((look().light)(r).map(|v| v as i32), (look().light)(Role::Glass).map(|v| v as i32));
    [(a, x), (g, y), (b, z), (255, 255)].map(|(v, s)| (v * (255 - o) + s * o) / 255)
}
fn near(a: [i32; 4], b: [i32; 4], by: i32) -> bool { a.iter().zip(b).all(|(a, b)| (a - b).abs() <= by) }

#[test]
fn an_edge_below_becomes_soft_and_the_rest_stays() {
    let w = window(page());
    let row = |y| Live::picture(&w).line(y).iter().map(|p| part(*p)).collect::<Vec<_>>();
    let (glass, sharp) = (row(BAR - 5), row(BAR + 50));
    assert_ne!(sharp[(W / 2 - 1) as usize], sharp[(W / 2) as usize]);
    assert!(near(glass[(W / 2 - 70) as usize], through(Role::Red), 2) && near(glass[(W / 2 + 70) as usize], through(Role::Blue), 2), "far from the edge nothing changes: {:?} and {:?}", glass[(W / 2 - 70) as usize], through(Role::Red));
    let (a, b) = (through(Role::Red), through(Role::Blue));
    let k = (0..3).max_by_key(|k| (a[*k] - b[*k]).abs()).expect("three colours");
    let (far, up) = ((b[k] - a[k]).abs(), (b[k] - a[k]).signum());
    let share = |x: i32| (glass[x as usize][k] - a[k]) * up * 100 / far;
    let steps = (W / 2 - 70..W / 2 + 70).map(share).collect::<Vec<_>>();
    assert!(steps.windows(2).all(|s| (0..=6).contains(&(s[1] - s[0]))), "it goes in steps: {steps:?}");
    // as the bell curve has it: a sixth, a half, five sixths
    for (x, want) in [(-20, 16), (0, 50), (20, 84)] { assert!((share(W / 2 + x) - want).abs() < 6, "{} of 100 at {x}", share(W / 2 + x)) }
}
#[test]
fn it_is_made_again_for_what_is_below_only() {
    let mut w = window(page());
    let made = |w: &mut Window<Page>, f: fn(&mut Page)| { let n = BESIDE.get(); w.change(f); w.frame(16); BESIDE.get() - n };
    assert_eq!(made(&mut w, |_| {}), 0);
    assert_eq!(made(&mut w, |p| p.bar += 1), 0, "what stands on the glass has changed, and all below was painted again");
    let was = Live::picture(&w).line(5);
    assert!(made(&mut w, |p| p.turned = true) > 0);
    assert_ne!(Live::picture(&w).line(5)[20..80], was[20..80], "below all is new, and the glass shows the old");
}
/// While it comes, nothing below it moves: one picture is enough for the whole way.
#[test]
fn it_is_made_once_for_all_its_way() {
    let mut w = window(page());
    w.resize(Env { still: false, ..w.env() });
    w.frame(0);
    w.change(|p| p.sheet = true);
    w.frame(1000);
    let (n, mut t) = (BESIDE.get(), 1000);
    while { t += 16; w.frame(t).again } { assert!(t < 1300) }
    // the page itself is painted as far as the sheet has not covered it yet, once a frame
    assert!(BESIDE.get() - n <= 16, "{} times", BESIDE.get() - n);
}
/// The bell curve itself, asked for point by point and far too slowly to be shown: `blur(20)` is one of 20. Below lie squares of all colours,
/// and the glass does not end with a whole number of whatever it is counted in.
#[test]
fn it_shows_what_the_bell_curve_shows() {
    #[derive(Clone, Copy)]
    struct Pane { plain: bool, high: i16, down: i16 }
    fn square(x: i32, y: i32) -> Role { Role::Own((x as u32 / 37 * 7 + y as u32 / 31 * 5) % 11) }
    impl App for Pane {
        type Msg = ();
        fn look() -> &'static Look { look() }
        fn screen(u: &mut Build<Self, (), ()>) {
            u.stack(|u| {
                u.draw(0, 0, |s, _| s.plain, |plain, r, c| for y in (0..r.h).step_by(31) { for x in (0..r.w).step_by(37) {
                    c.fill(Rect::new(r.x + x, r.y + y, 37, 31).meet(r), if plain { Role::Own(3) } else { square(x, y) })
                } }).full();
                u.col(|u| {
                    u.when(|s, _| s.down > 0, |u| { u.space().high(150); });
                    u.row(|_| {}).wide(Fill).high(60).blur(20);
                    u.when(|s, _| s.high > 60, |u| { u.row(|_| {}).wide(Fill).high(60).blur(20); });
                });
            }).full();
        }
        fn update(&mut self, _: ()) {}
    }
    let colour = |r: Role| (look().light)(r).map(|v| v as f64);
    for (w, h) in [(331, 400), (320, 397), (337, 403)] {
        let pane = |p: Pane| { let mut win = Window::new(p); win.resize(Env { w, h, still: true, ..Env::EMPTY }); win.frame(0); win };
        // of one colour it shows that colour, to its last row and column
        for (high, down) in [(60, 0), (120, 0), (60, 1), (120, 1)] {
            let win = pane(Pane { plain: true, high, down });
            let p = Live::picture(&win);
            for y in 0..h { assert!(p.line(y).iter().all(|c| near(part(*c), colour(Role::Own(3)).map(|v| v as i32), 0)), "{w}x{h}, row {y}") }
        }
        let win = pane(Pane { plain: false, high: 60, down: 1 });
        let p = Live::picture(&win);
        let bell: Vec<f64> = (-80..=80).map(|d| (-(d * d) as f64 / 800.0).exp()).collect();
        for y in (150..210).step_by(9) { for x in (80..w - 80).step_by(13) {
            let (mut sum, mut all) = ([0.0; 4], 0.0);
            for (dy, a) in (-80..).zip(&bell) { for (dx, b) in (-80..).zip(&bell) {
                let c = colour(square(x + dx, y + dy));
                for k in 0..4 { sum[k] += c[k] * a * b }
                all += a * b
            } }
            let want = sum.map(|s| (s / all).round() as i32);
            let is = part(p.line(y)[x as usize]);
            assert!(near(is, want, 6), "{w}x{h}, at {x} {y}: {is:?}, and the curve says {want:?}");
        } }
    }
}
/// On its way from any side, and back there, it shows at every step what lies below it then.
#[test]
fn it_shows_what_it_passes() {
    thread_local! { static AT: Cell<Rect> = const { Cell::new(Rect::ZERO) } }
    struct Way(Edge, bool);
    fn square(x: i32, y: i32) -> Role { Role::Own((x as u32 / 23 * 7 + y as u32 / 19 * 5) % 11) }
    impl App for Way {
        type Msg = ();
        fn look() -> &'static Look { look() }
        fn screen(u: &mut Build<Self, (), ()>) {
            fn glass(u: &mut Build<Way, (), ()>) { u.stack(|u| { u.draw(0, 0, |_, _| 0u32, |_, r, _| AT.set(r)).full(); }).size(Dp(150), Dp(120)).blur(8); }
            // to the corner that is furthest from where it comes from
            fn far(u: &mut Build<Way, (), ()>) { u.col(|u| { u.space(); u.row(|u| { u.space(); glass(u) }); }).full(); }
            u.stack(|u| {
                u.draw(0, 0, |_, _| 0u32, |_, r, c| for y in (0..r.h).step_by(19) { for x in (0..r.w).step_by(23) { c.fill(Rect::new(r.x + x, r.y + y, 23, 19).meet(r), square(x, y)) } }).full();
                u.slide(Edge::Left, |s, _| s.0 == Edge::Left && s.1, far).full();
                u.slide(Edge::Top, |s, _| s.0 == Edge::Top && s.1, far).full();
                u.slide(Edge::Right, |s, _| s.0 == Edge::Right && s.1, glass).full();
                u.slide(Edge::Bottom, |s, _| s.0 == Edge::Bottom && s.1, glass).full();
            }).full();
        }
        fn update(&mut self, _: ()) {}
    }
    let bell: Vec<f64> = (-32..=32).map(|d| (-(d * d) as f64 / 128.0).exp()).collect();
    let (w, h) = (400, 330);
    for edge in [Edge::Left, Edge::Top, Edge::Right, Edge::Bottom] {
        let mut win = Window::new(Way(edge, false));
        win.resize(Env { w, h, ..Env::EMPTY });
        win.frame(0);
        let (mut t, mut seen) = (0, 0);
        for on in [true, false] {
            win.change(|s| s.1 = on);
            while { t += 16; AT.set(Rect::ZERO); win.frame(t).again } {
                let at = AT.get();
                if at.is_empty() { continue }
                let (glass, p) = (at, Live::picture(&win));
                for y in (2..h).step_by(13) { for x in (3..w).step_by(17) {
                    if !glass.inset(1).holds(x, y) { continue }
                    let (mut sum, mut all) = ([0.0; 4], 0.0);
                    for (dy, a) in (-32..).zip(&bell) { for (dx, b) in (-32..).zip(&bell) {
                        // past the edge of the window it is as in a mirror
                        let back = |v: i32, end: i32| if v < 0 { -1 - v } else if v < end { v } else { 2 * end - 1 - v };
                        let c = (look().light)(square(back(x + dx, w), back(y + dy, h)));
                        for k in 0..4 { sum[k] += c[k] as f64 * a * b }
                        all += a * b
                    } }
                    let (is, want) = (part(p.line(y)[x as usize]), sum.map(|s| (s / all).round() as i32));
                    assert!(near(is, want, 9), "from {edge:?}, on: {on}, it lies at {} {}; at {x} {y}: {is:?}, and the curve says {want:?}", at.x, at.y);
                    seen += 1;
                } }
            }
        }
        assert!(seen > 200, "from {edge:?} it was seen at {seen} points");
    }
}
/// What it was laid out over is no more what is there when it has gone away.
#[test]
fn it_is_not_made_while_it_is_away() {
    let mut w = window(page());
    let go = |w: &mut Window<Page>, f: fn(&mut Page)| { w.change(f); w.frame(16); let p = Live::picture(&*w); (0..600).map(|y| p.line(y).to_vec()).collect::<Vec<_>>() };
    let was = go(&mut w, |p| p.sheet = true);
    go(&mut w, |p| (p.sheet, p.turned) = (false, true));
    w.forget();
    w.repaint(&mut vec![0; (W * 600) as usize], Rect::new(0, 0, W, 600));
    assert!(go(&mut w, |p| (p.sheet, p.turned) = (true, false)) == was, "the glass is back, and shows what was there while it was away");
}
#[test]
fn it_lasts() { all(4, |seed| lasts(page, seed)); }
#[test]
fn the_laws_hold() {
    let seen = all(seeds(), |seed| hold(page, |s, r| match r.below(6) { 0 => s.rows = r.below(60) as u32, 1 => s.bar += 1, 2 => s.sheet = !s.sheet, 3 => s.high = !s.high, _ => s.turned = !s.turned }, seed, 200)).into_iter().fold((0, 0), |n, s| (n.0 + s.moving, n.1 + s.painted));
    assert!(seen.0 > 1999 && seen.1 > 4999, "a law had no case: {seen:?}");
}
