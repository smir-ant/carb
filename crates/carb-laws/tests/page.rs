//! A page that goes on under the finger takes its picture along, from outside.
use std::cell::Cell;
use carb_laws::Lines as _;
use carb::{App, Build, Env, Len::*, Live, Look, Rect, Role, Touch, Window};
use carb_laws::{all, hold, lasts, look::look, seeds};

struct Page { striped: bool, framed: bool, bar: bool, long: bool, tall: bool, on: u32 }
#[derive(Clone, Copy, PartialEq)]
enum Msg { On, Long }
// How many points of the page were painted, all in all.
thread_local! { static PAINTED: Cell<i64> = const { Cell::new(0) } }
type Ui = Build<Page, (), Msg>;
fn part<const N: i32>(u: &mut Ui) {
    u.draw(0, 40, |s, _| s.on, |on, r, c| {
        PAINTED.set(PAINTED.get() + c.clip().area());
        c.fill(Rect { x: r.x + N * 20, w: 60 + (on % 5) as i32, h: 30, ..r }, [Role::Red, Role::Green, Role::Blue][N as usize % 3]);
    }).wide(Fill);
}
impl App for Page {
    type Msg = Msg;
    fn look() -> &'static Look { look() }
    fn screen(u: &mut Ui) {
        // one colour may go along with the page, and this is none
        u.when(|s, _| s.striped, |u| { u.draw(0, 0, |_, _| false, |_, r, c| for y in 0..r.h / 20 { c.fill(Rect { y: r.y + y * 20, h: 10, ..r }, Role::Gold) }).size(Fill, Fill); }).full();
        u.when(|s, _| s.framed, |u| { u.space().full().bg(Role::Red).ring(4); }).full();
        u.scroll(|u| {
            for _ in 0..4 { part::<0>(u); part::<1>(u); part::<2>(u); part::<3>(u); part::<4>(u); part::<5>(u) }
            u.when(|s, _| s.long, |u| { part::<9>(u); u.row(|u| { u.text(|s, _, t| { t.num(s.on); }); }).high(50).bg(Role::Card).radius(12).tap(Msg::On); });
            u.scroll(|u| for _ in 0..2 { part::<7>(u); part::<8>(u); part::<6>(u) }).high(100);
            for _ in 0..2 { part::<3>(u); part::<4>(u); part::<5>(u) }
        }).pad(9, 0, 5, 0);
        // these lie over it and stay
        u.when(|s, _| s.tall, |u| { u.row(|_| {}).size(Dp(50), Dp(200)).bg(Role::Card).radius(20); });
        u.col(|u| { u.space(); u.row(|u| { u.text(|_, _, t| { t.str("+"); }); }).size(Dp(60), Dp(60)).bg(Role::Accent).radius(16).tap(Msg::Long); }).full();
        u.when(|s, _| s.bar, |u| { u.row(|_| {}).high(120).bg(Role::Glass).blur(24); });
    }
    fn update(&mut self, m: Msg) { match m { Msg::On => self.on += 1, Msg::Long => self.long = !self.long } }
}
fn page() -> Page { Page { striped: false, framed: false, bar: false, long: true, tall: false, on: 0 } }

#[test]
fn only_what_comes_in_is_painted() { goes(false) }
#[test]
fn and_glass_over_it_goes_along() { goes(true) }
fn goes(bar: bool) {
    let mut w = Window::new(Page { bar, ..page() });
    w.resize(Env { w: 400, h: 600, still: true, ..Env::EMPTY });
    w.frame(0);
    assert!(PAINTED.get() > 200_000, "the whole window at first");
    w.touch(Touch::Down, 0, 300, 500, 0);
    w.touch(Touch::Move, 0, 300, 440, 16);
    w.frame(16);
    // what comes in, the rows of the button, which stays, and the lower edge of the glass
    let rows = 7 + 60 + if bar { 7 } else { 0 };
    for i in 1..30 {
        let (was, n) = (Live::picture(&w).line(300), PAINTED.get());
        w.touch(Touch::Move, 0, 300, 440 - i * 7, 16 + i as u32 * 16);
        w.frame(16 + i as u32 * 16);
        assert!(Live::picture(&w).line(293) == was, "the picture has not gone along: step {i}");
assert!(PAINTED.get() - n <= rows * 400, "{} points of the page were painted, and {rows} rows of 400 are other ones", PAINTED.get() - n);
    }
}
/// A line of the page goes by itself, as that of an alarm that has rung: the finger is on its way to a thing, and gets that one.
#[test]
fn what_comes_and_goes_above_leaves_the_rest_where_it_is() {
    // the 50 rows of what goes begin 969 below the top: it is above all that is seen; its beginning is; and it is seen itself
    for (from, still) in [(1080, 0..200), (1000, 20..200), (900, 0..60)] {
        let mut w = Window::new(page());
        w.resize(Env { w: 400, h: 200, still: true, ..Env::EMPTY });
        w.frame(0);
        let rows = |w: &Window<Page>| still.clone().map(|y| Live::picture(w).line(y)).collect::<Vec<_>>();
        let top = rows(&w);
        w.wheel(200, 100, (0, from << 8), false);
        w.frame(1);
        let was = rows(&w);
        assert!(was != top, "the wheel has not turned the page");
        for long in [false, true] {
            w.change(|p| p.long = long);
            w.frame(2);
            assert!(rows(&w) == was, "what is seen first has gone from its place, {from} below the top: {long}");
        }
        // what scrolls by itself in the page, and begins above what is seen, takes nothing along (it ends 1119 below the top)
        if from == 1080 {
            // a wheel that rests begins with what is under it
            w.frame(3000);
            w.wheel(200, 20, (0, 40 << 8), false);
            w.frame(3001);
            let now = rows(&w);
            assert!(now[..39] != was[..39] && now[39..] == was[39..], "what scrolls in the page has moved it");
        }
    }
}
struct Book { away: bool, short: bool }
impl App for Book {
    type Msg = ();
    fn look() -> &'static Look { look() }
    fn screen(u: &mut Build<Book, (), ()>) {
        u.when(|s, _| !s.away, |u| { u.scroll(|u| for _ in 0..60 { u.when(|s, _| !s.short, |u| { u.text(|_, _, t| { t.str("One thing after another, and each of them takes as many lines as it needs."); }).lines(20); }); u.text(|_, _, t| { t.str("And another."); }); }); }).full();
    }
    fn update(&mut self, (): ()) {}
}
/// A page goes on under a finger, or a wheel, where it is seen: through a word that lies on it, and not through what has a ground of its own or
/// answers a tap, however deep in that the finger is.
#[test]
fn a_page_moves_only_where_it_is_seen() {
    struct Over;
    impl App for Over {
        type Msg = ();
        fn look() -> &'static Look { look() }
        fn screen(u: &mut Build<Self, (), ()>) {
            u.scroll(|u| for _ in 0..30 { u.space().high(40).bg(Role::Card); u.space().high(9); }).full();
            u.col(|u| {
                u.boxed(100, 50);
                u.boxed(100, 50).bg(Role::Gold);
                u.boxed(100, 50).tap(());
                u.col(|u| { u.boxed(100, 25); u.text(|_, _, t| { t.str("a word"); }).high(25); }).bg(Role::Gold);
                u.col(|u| { u.boxed(100, 25); u.text(|_, _, t| { t.str("a word"); }).high(25); });
            }).high(300);
        }
        fn update(&mut self, _: ()) {}
    }
    for (y, moves) in [(20, true), (70, false), (120, false), (160, false), (190, false), (210, true), (240, true), (280, true)] { for by_wheel in [false, true] {
        let mut w = Window::new(Over);
        w.resize(Env { w: 100, h: 400, still: true, ..Env::EMPTY });
        // beside what lies over it
        let below = |w: &mut Window<Over>, t| w.frame(t).screen.part(Rect::new(0, 300, 100, 100));
        let was = below(&mut w, 0);
        if by_wheel { w.wheel(50, y, (0, 20 << 8), false); } else {
            w.touch(Touch::Down, 0, 50, y, 0);
            for i in 1..5 { w.touch(Touch::Move, 0, 50, y - i * 9, i as u32 * 8); }
            w.touch(Touch::Up, 0, 50, y - 36, 400);
        }
        assert_eq!(below(&mut w, 416) != was, moves, "at {y}, by a wheel: {by_wheel}");
    } }
}
/// A window that becomes another size and is the old one again before anything was painted has lost its points, and is painted whole.
#[test]
fn a_new_size_is_painted_whole() {
    for (w, h) in [(300, 400), (200, 401), (199, 400), (200, 400)] {
        let mut win = Window::new(page());
        win.resize(Env { w: 200, h: 400, still: true, ..Env::EMPTY });
        win.frame(0);
        let was = Live::picture(&win).part(Rect::new(0, 0, 200, 400));
        let (e, all) = (win.env(), Rect::new(0, 0, 200, 400));
        win.resize(Env { w, h, ..e });
        win.resize(e);
        let p = win.frame(16);
        assert!((w, h) == (e.w, e.h) || p.changed == all, "{w} x {h}: only {:?} is told to be new", p.changed);
        assert!(p.screen.part(all) == was, "{w} x {h}, and back: something is lost");
        assert!(win.frame(32).changed.is_empty());
    }
}
/// The page is turned to its side, laid small into a corner or over the whole screen: back again it stands where the person left it.
#[test]
fn and_a_page_comes_back_to_where_it_stood() {
    let mut w = Window::new(Book { away: false, short: false });
    let size = |w: &mut Window<Book>, [x, y]: [i32; 2]| { w.resize(Env { w: x, h: y, still: true, ..Env::EMPTY }); w.frame(0); };
    size(&mut w, [300, 500]);
    for i in 0..20 {
        // each time from another place: the edge goes through the middle of a text, and between two of them
        w.wheel(200, 100, (0, if i == 0 { 1500 << 8 } else { 17 << 8 }), false);
        w.frame(0);
        let was = Live::picture(&w).part(Rect::new(0, 0, 300, 500));
        size(&mut w, [[700, 300], [140, 90], [1200, 500]][i % 3]);
        // small, it shows something else in its place
        if i % 2 == 0 { w.change(|b| b.away = true); w.frame(0); size(&mut w, [200, 100]); size(&mut w, [300, 500]); w.change(|b| b.away = false); }
        size(&mut w, [300, 500]);
        assert!(Live::picture(&w).part(Rect::new(0, 0, 300, 500)) == was, "the page has not come back to where it stood: {i}");
    }
    // what it held on to went while nobody saw it: it stands somewhere, and stays there
    w.change(|b| b.away = true);
    w.frame(0);
    w.change(|b| (b.away, b.short) = (false, true));
    w.frame(0);
    let was = Live::picture(&w).part(Rect::new(0, 0, 300, 500));
    w.frame(1);
    assert!(Live::picture(&w).part(Rect::new(0, 0, 300, 500)) == was && was.iter().any(|p| *p != was[0]), "the page goes on by itself");
}
#[test]
fn it_lasts() { all(4, |seed| lasts(page, seed)); }
#[test]
fn the_laws_hold() {
    let seen = all(seeds(), |seed| hold(page, |s, r| match r.below(7) { 6 => s.framed = !s.framed, 5 => s.bar = !s.bar, 0 => s.striped = !s.striped, 1 => s.long = !s.long, 2 => s.tall = !s.tall, _ => s.on += 1 }, seed, 200)).into_iter().fold((0, 0), |a, s| (a.0 + s.painted, a.1 + s.moving));
    assert!(seen.0 > 1999 && seen.1 > 999, "a law had no case: {seen:?}");
}
