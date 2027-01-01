//! Pictures that an app has, from outside.
use carb_laws::Lines as _;
use carb::{App, Art, Build, Drawing, Env, Len::*, Live, Look, Rect, Role, Window};
use carb_laws::{all, hold, lasts, look::look, seeds};
use std::{cell::Cell, thread_local};

struct Wall { photo: Option<Drawing>, menu: bool }
#[derive(Clone, Copy, PartialEq)]
enum Msg { Tap }
const RED: u32 = 0xff00_00ff;
const GREEN: u32 = 0xff00_ff00;
const BLUE: u32 = 0xffff_0000;
/// Red on the left, green in the middle, blue on the right.
fn flag(w: i32, h: i32) -> Drawing { Drawing::read(w, (0..w * h).map(|i| [RED, GREEN, BLUE][(i % w * 3 / w) as usize]).collect()) }
/// Everything there is in a picture: thin lines, and points that are only partly there.
fn wild(w: i32, h: i32) -> Drawing { Drawing::read(w, (0..w * h).map(|i| (i as u32).wrapping_mul(0x9e37_79b9) ^ if i / w % 3 == 0 { !0 } else { 0 }).collect()) }
impl App for Wall {
    type Msg = Msg;
    fn look() -> &'static Look { look() }
    fn screen(u: &mut Build<Self, (), Msg>) {
        u.scroll(|u| { u.col(|u| {
            u.picture(|s, _| s.photo.as_ref());
            u.text(|_, _, t| { t.str("under it"); }).wide(Fill).high(40).bg(Role::Card);
            u.picture(|s, _| s.photo.as_ref()).size(Dp(60), Dp(60)).radius(30).bg(Role::Gold).tap(Msg::Tap);
            u.draw(80, 40, |_, _| 0u32, |_, r, c| c.art(&WIDE, r, 9));
            u.text(|_, _, t| { t.str("the end"); }).wide(Fill).high(500);
        }); });
        u.fade(|s, _| s.menu, |u| { u.space().full().bg(Role::Scrim).tap(Msg::Tap); });
    }
    fn update(&mut self, _: Msg) { self.menu = !self.menu }
}
const W: i32 = 300;
const H: i32 = 600;
fn window(photo: Option<Drawing>) -> Window<Wall> {
    let mut w = Window::new(Wall { photo, menu: false });
    w.resize(Env { w: W, h: H, still: true, ..Env::EMPTY });
    w.frame(0);
    w
}
fn pixels(w: &mut Window<Wall>) -> Vec<u32> { let mut px = vec![0; (W * H) as usize]; w.repaint(&mut px, Rect::new(0, 0, W, H)); px }
fn at(px: &[u32], x: i32, y: i32) -> u32 { px[(y * W + x) as usize] }

#[test]
fn it_is_as_high_as_it_is_and_nothing_of_it_is_bent() {
    for (w, h) in [(30, 10), (300, 100), (1200, 400), (3000, 1000)] {
        let px = pixels(&mut window(Some(flag(w, h))));
        for y in [0, 50, 99] { assert_eq!([4, 90, 150, 210, 295].map(|x| at(&px, x, y)), [RED, RED, GREEN, BLUE, BLUE], "{w}x{h}, row {y}") }
        assert_eq!(at(&px, 299, 100), at(&px, 299, 139), "what is below it begins where it ends");
        // in a square of 60 only its middle is left, and round
        let small = |x: i32, y: i32| at(&px, x, 140 + y);
        assert_eq!([small(30, 2), small(5, 30), small(30, 30), small(54, 30), small(30, 57)], [GREEN; 5], "{w}x{h}");
        assert!((0..30).any(|x| ![GREEN, at(&px, 100, 145)].contains(&small(x, 4))), "its edge goes in steps");
        assert_eq!([small(2, 2), small(57, 2), small(2, 57), small(57, 57)], [at(&px, 100, 145); 4], "round corners hide nothing of what is below");
    }
    let px = pixels(&mut window(Some(flag(100, 300))));
    assert_eq!([10, 150, 290].map(|x| at(&px, x, 599)), [RED, GREEN, BLUE], "and one that is higher than the window");
}
#[test]
fn without_one_there_is_only_its_place() {
    let px = pixels(&mut window(None));
    assert_eq!(at(&px, 299, 0), at(&px, 299, 39), "no height of its own");
    assert_ne!(at(&px, 30, 70), at(&px, 100, 70), "the place with a size stays, in its own colour");
}
#[test]
fn another_picture_is_another_one_at_once() {
    let mut w = window(Some(flag(30, 10)));
    for _ in 0..50 {
        let before = pixels(&mut w);
        assert!(w.frame(16).changed.is_empty(), "nothing has changed and it is painted again");
        // the memory of the old one is free, and the new one may lie in the same place
        w.change(|s| { s.photo = None; s.photo = Some(if before[0] == RED { Drawing::read(30, vec![BLUE; 300]) } else { flag(30, 10) }) });
        assert!(!w.frame(32).changed.is_empty());
        assert_ne!(before[0], pixels(&mut w)[0]);
    }
}
#[test]
fn a_menu_darkens_it_like_all_the_rest() {
    for photo in [flag(30, 10), Drawing::read(30, vec![0x8000_00ff; 300])] {
        let mut w = window(Some(photo));
        let light = pixels(&mut w);
        w.change(|s| s.menu = true);
        w.frame(16);
        let [r, g, b, a] = (look().light)(Role::Scrim).map(u32::from);
        let dark = |c: u32| c.to_le_bytes().map(|v| v as u32).into_iter().zip([r, g, b, 255]).map(|(v, s)| (v * (255 - a) + s * a) as i32 / 255);
        let px = pixels(&mut w);
        for (i, (px, was)) in px.iter().zip(&light).enumerate() { assert!(dark(*was).zip(px.to_le_bytes()).all(|(a, b)| (a - b as i32).abs() <= 2), "{was:x} becomes {px:x} at {} {}", i as i32 % W, i as i32 / W) }
    }
}
const SIDE: i32 = 26;
/// A film that the system shows, between two stripes, in a list, with a menu over all of it.
struct Film { is: Drawing, menu: bool }
thread_local! { static TOLD: Cell<(u32, Rect)> = const { Cell::new((0, Rect::ZERO)) }; }
impl App for Film {
    type Msg = Msg;
    fn look() -> &'static Look { look() }
    fn screen(u: &mut Build<Self, (), Msg>) {
        u.scroll(|u| { u.col(|u| {
            u.space().wide(Fill).high(300);
            u.space().wide(Fill).high(20).bg(Role::Mark);
            u.picture(|s, _| Some(&s.is)).wide(Fill).high(150).radius(20).bg(Role::Card);
            u.space().wide(Fill).high(20).bg(Role::Mark);
            u.space().wide(Fill).high(900);
        }).pad(0, 0, 0, SIDE as i16); });
        u.fade(|s, _| s.menu, |u| { u.space().full().bg(Role::Scrim).tap(Msg::Tap); });
    }
    fn update(&mut self, _: Msg) { self.menu = !self.menu }
}
/// What the system shows itself lies under a hole of the window: wherever that goes, all of the picture goes with it, and in all
/// other places nothing is seen through.
#[test]
fn a_place_under_the_window_goes_with_its_hole() {
    let mut met = 0;
    for (w0, h0) in [(300, 200), (640, 480), (90, 160), (900, 200)] {
        let mut w = Window::new(Film { is: Drawing::under(w0, h0, |r| TOLD.set((TOLD.get().0 + 1, r))), menu: false });
        w.resize(Env { w: W, h: H, still: true, ..Env::EMPTY });
        w.frame(0);
        let mark = pixels_of(&w)[(310 * W + 150) as usize];
        let mut r = carb_laws::Rng::new(w0 as u64);
        for i in 1..90 {
            if i % 20 == 0 {
                // a dark layer comes over all of it: the hole is a hole in the page below, and not in what lies over it
                let before = (!w.app().menu).then(|| pixels_of(&w));
                w.change(|s| s.menu = !s.menu);
                w.frame(i * 16 - 8);
                if let Some(before) = before {
                    let [red, green, blue, a] = (look().light)(Role::Scrim).map(|v| v as f64 / 255.0);
                    for (i, (p, q)) in before.iter().zip(pixels_of(&w)).enumerate() {
                        let want = p.to_le_bytes().iter().zip([red, green, blue, 1.0]).map(|(p, c)| *p as f64 * (1.0 - a) + c * a * 255.0).collect::<Vec<_>>();
                        assert!(want.iter().zip(q.to_le_bytes()).all(|(w, q)| (w - q as f64).abs() < 2.5), "{w0}x{h0}, under the dark at {i}: {q:x}, and it was {p:x}");
                    }
                }
            }
            w.wheel(100, 300, (0, (r.below(160) as i32 - 70) * 256), false);
            w.frame(i * 16);
            let (times, all) = TOLD.replace((0, TOLD.get().1));
            assert!(times < 3, "there is one film, and the system hears of it {times} times");
            if w.app().menu { continue }
            let px = pixels_of(&w);
            let seen = |x: i32, y: i32| px[(y * W + x) as usize] >> 24;
            // it begins where the upper stripe ends, and ends where the lower one begins
            let ends: Vec<i32> = (0..H).filter(|y| px[(y * W + 150) as usize] == mark).collect();
            let top = ends.iter().find(|y| **y + 1 < H && seen(150, **y + 1) == 0).map(|y| y + 1).or_else(|| Some(ends.iter().find(|y| **y > 0 && seen(150, **y - 1) == 0)? - 150));
            let hole = top.map_or(Rect::ZERO, |y| Rect::new(SIDE, y, W - SIDE, 150));
            for y in 0..H { for x in 0..W {
                let deep = (x - hole.x).min(hole.right() - 1 - x).min(y - hole.y).min(hole.bottom() - 1 - y);
                let a = seen(x, y);
                assert!(if !hole.holds(x, y) { a == 255 } else { a == 0 || deep < 20 }, "{w0}x{h0}, {i}: {a} at {x} {y}, and the hole is {hole:?}");
            } }
            if hole.is_empty() { continue }
            met += 1;
            // all of it covers the hole, its middle in the middle, and nothing of it is bent
            let zoom = ((W - SIDE) as f64 / w0 as f64).max(150.0 / h0 as f64);
            assert!((all.x * 2 + all.w - W - SIDE).abs() < 2 && (all.y * 2 + all.h - hole.y * 2 - 150).abs() < 2, "{w0}x{h0}, {i}: {all:?} and {hole:?}");
            assert!((all.w as f64 - w0 as f64 * zoom).abs() < 1.5 && (all.h as f64 - h0 as f64 * zoom).abs() < 1.5 && all.meet(hole) == hole, "{all:?} of {w0}x{h0}");
            assert!(hole.y < 0 || seen(SIDE, hole.y) == 255, "its corners are round");
        }
    }
    assert!(met > 60, "seen {met} times");
    // seen from anywhere else it is a place in one colour
    let film = Drawing::under(4, 3, |_| panic!("this is no window"));
    let d = Drawing::new(look(), false, 40, 30, |r, c| c.picture(&film, r, 0));
    assert!(d.px()[0] >> 24 == 255 && d.px().iter().all(|p| *p == d.px()[0]));
}
fn pixels_of<A: App>(w: &Window<A>) -> Vec<u32> { (0..H).flat_map(|y| w.picture().line(y)).collect() }
#[test]
fn it_lasts() { all(4, |seed| lasts(|| Wall { photo: Some(wild(97, 61)), menu: false }, seed)); }
#[test]
fn the_laws_hold() {
    let seen = all(seeds(), |seed| hold(|| Wall { photo: Some(wild(97, 61)), menu: false }, |s, r| {
        let mut side = || 1 + r.below(400) as i32;
        s.photo = match (side(), side()) { (1..40, _) => None, (w, h) if (w + h) % 2 == 0 => Some(wild(w, h)), (w, h) => Some(flag(w, h)) }
    }, seed, 300)).into_iter().fold(0, |n, s| n + s.painted);
    assert!(seen > 4999, "a law had no case: {seen}");
}

/// What the compiler sees in them is one thing: one colour, as many contours, the same numbers in another order. They were taken one for the other.
static LEFT: Art = carb::art!(20, "M0 0H10V20H0Z");
static RIGHT: Art = carb::art!(20, "M10 0H20V20H10Z");
/// Twice as wide as high, of two shapes that have a colour each, and one goes past the edge.
static WIDE: Art = carb::art!("wide.svg");
/// As it is painted in its place beside others.
fn signs(w: i32, h: i32, all: &[(&'static Art, Option<Role>)]) -> Drawing {
    Drawing::new(look(), false, w * all.len() as i32, h, |r, c| for ((a, ink), x) in all.iter().zip((r.x..).step_by(w as usize)) {
        let r = Rect::new(x, r.y, w, h);
        match ink { Some(ink) => c.icon(a, r, *ink), None => c.art(a, r, 0) }
    })
}
#[test]
fn no_picture_is_taken_for_another_one() {
    for ink in [None, Some(Role::Red)] {
        let d = signs(20, 20, &[(&LEFT, ink), (&RIGHT, ink), (&LEFT, ink)]);
        let there: Vec<bool> = (0..6).map(|half| d.px()[5 * 60 + half * 10 + 5] != 0).collect();
        assert_eq!(there, [true, false, false, true, true, false]);
    }
}
/// A ring of curves alone, wound both ways: what it covers is known.
static RING: Art = carb::art!(20, "M10 0a10 10 0 0 1 0 20a10 10 0 0 1 0-20zM10 5a5 5 0 0 0 0 10a5 5 0 0 0 0-10z");
#[test]
fn what_is_round_is_round() {
    let d = signs(200, 200, &[(&RING, Some(Role::Red))]);
    for y in 0..200 { for x in 0..200 {
        let far = ((x as f64 - 99.5).powi(2) + (y as f64 - 99.5).powi(2)).sqrt();
        let there = d.px()[y * 200 + x] >> 24;
        if !(48.5..=101.5).contains(&far) { assert_eq!(there, 0, "at {x} {y}") }
        if (51.5..=98.5).contains(&far) { assert_eq!(there, 255, "at {x} {y}") }
    } }
}
#[test]
fn a_sign_has_one_colour_and_keeps_its_shape() {
    let ([r, g, b, _], n) = ((look().light)(Role::Red), 40usize);
    let red = u32::from_le_bytes([r, g, b, 255]);
    let d = signs(40, 40, &[(&WIDE, Some(Role::Red)), (&WIDE, None)]);
    let at = |x: usize, y: usize| d.px()[y * 2 * n + x];
    // it is 40 wide and 20 high in its square, and nothing of it is outside of that
    assert_eq!([at(5, 5), at(5, 15), at(20, 20), at(35, 25), at(35, 35)], [0, red, red, red, 0]);
    assert_eq!([at(45, 5), at(75, 35)], [0xff00_ff00, 0xffff_0000], "in its own colours it fills its place");
    // and in a place that is not as it is, it stands in the middle
    for (w, h) in [(60, 40), (40, 60)] {
        let d = signs(w, h, &[(&LEFT, Some(Role::Red))]);
        for y in 0..h { for x in 0..w { assert_eq!(d.px()[(y * w + x) as usize], if Rect::new((w - 40) / 2, (h - 40) / 2, 20, 40).holds(x, y) { red } else { 0 }, "in {w} x {h}, at {x} {y}") } }
    }
}

/// Whatever number the app gives it, and whatever was there before.
#[test]
fn a_colour_of_its_own_is_seen_at_once() {
    struct Hue(Role);
    impl App for Hue {
        type Msg = ();
        fn look() -> &'static Look { look() }
        fn screen(u: &mut Build<Self, (), ()>) { u.space().full().bg_by(|h, _| h.0); }
        fn update(&mut self, _: ()) {}
    }
    let mut w = Window::new(Hue(Role::Gold));
    w.resize(Env { w: 8, h: 8, still: true, ..Env::EMPTY });
    w.frame(0);
    for (n, r) in (0..32).flat_map(|n| [Role::Own(0), Role::Own(1 << n), Role::Page, Role::Own(1 << n), Role::Gold].map(|r| (n, r))) {
        w.change(|h| h.0 = r);
        assert!(!w.frame(16).changed.is_empty(), "bit {n}: another colour, and nothing is painted");
        let mut px = [0; 64];
        w.repaint(&mut px, Rect::new(0, 0, 8, 8));
        assert_eq!(px[27], u32::from_le_bytes((look().light)(r)), "bit {n}")
    }
}
