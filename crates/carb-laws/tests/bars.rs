//! What scrolls and the bars of a system.
use carb_laws::Lines as _;
use carb::{App, Build, Edge, Env, Live, Look, Made, Rect, Role, Touch, Window};
use std::cell::Cell;
use carb_laws::{all, hold, look::look, seeds};

/// Rows of 40: in a list, in a page that scrolls, in a place that fingers make larger.
#[derive(Default)]
struct Rows<const WHAT: u8>;
fn row<K: Copy, const W: u8>(u: &mut Build<Rows<W>, K, ()>) { u.draw(0, 40, |_, _| 0u32, |_, r, c| c.fill(r.inset(4), Role::Accent)).wide(carb::Len::Fill); }
impl<const W: u8> App for Rows<W> {
    type Msg = ();
    fn look() -> &'static Look { look() }
    fn screen(u: &mut Build<Self, (), ()>) {
        match W { 0 => return { u.list(|_, _| 30, |_, _, i| i, row); }, 1 => u.scroll(|u| for _ in 0..30 { row(u) }), _ => u.zoom(4, |u| { u.col(|u| for _ in 0..30 { row(u) }); }) }.full();
    }
    fn update(&mut self, _: ()) {}
}
fn seen<const W: u8>() {
    const SAFE: [i32; 4] = [24, 0, 33, 0];
    let mut w = Window::new(Rows::<W>);
    w.resize(Env { w: 200, h: 400, still: true, safe: SAFE, ..Env::EMPTY });
    // the rows of pixels in which something is seen
    let marks = |w: &mut Window<Rows<W>>| { let p = w.frame(0).screen; let page = p.line(399)[0]; (0..400).filter(|y| p.line(*y)[100] != page).collect::<Vec<i32>>() };
    use carb::Live;
    let first = marks(&mut w);
    assert!(first[0] == SAFE[0] + 4 && first.iter().any(|y| *y > 400 - SAFE[2]), "it begins below the upper bar and goes on under the lower one: {first:?}");
    for _ in 0..9 { w.wheel(100, 100, (0, 300 << 8), false); }
    let last = marks(&mut w);
    assert!(last.last() == Some(&(400 - SAFE[2] - 5)) && last[0] == SAFE[0], "its end stands above the lower bar, and nothing goes under the upper one: {last:?}");
    // a finger under the bar holds it as well
    w.touch(Touch::Down, 0, 100, 390, 0);
    for y in [370, 350, 330, 390] { w.touch(Touch::Move, 0, 100, y + 5, 0); }
    assert!(marks(&mut w) != last);
    // and never under buttons
    w.resize(Env { solid: true, ..w.env() });
    for _ in 0..40 {
        assert!(marks(&mut w).last() < Some(&(400 - SAFE[2])), "it goes on under the buttons of the system");
        w.wheel(100, 100, (0, -7 << 8), false);
    }
}
/// A window of a few pixels, or a system in the middle of a turn: its bars together are as large as the window, or larger. Something is
/// seen all the same.
#[test]
fn bars_never_take_it_all() {
    use carb::Live;
    let mut w = Window::new(Rows::<0>);
    for (safe, stays) in [([200, 0, 199, 0], true), ([200, 0, 200, 0], false), ([0, 100, 0, 100], false), ([0, 199, 0, 0], true), ([300, 0, 0, 0], true), ([300, 0, 300, 0], false), ([401, 0, 0, 0], false), ([0, 0, 0, 200], false), ([i32::MAX, 0, 1, 0], false), ([-5, -7, -9, -11], false), ([i32::MIN; 4], false)] {
        w.resize(Env { w: 200, h: 400, still: true, safe, ..Env::EMPTY });
        assert_eq!(w.env().safe, if stays { safe } else { [0; 4] }, "the system says {safe:?}");
        w.frame(0);
    }
}
#[test]
fn a_list_goes_on_under_the_lower_bar() { seen::<0>() }
#[test]
fn a_page_goes_on_under_the_lower_bar() { seen::<1>() }
#[test]
fn what_is_made_larger_goes_on_under_the_lower_bar() { seen::<2>() }

/// Stripes of 40 with 4 between them.
#[derive(Default)]
struct Stripes;
impl App for Stripes {
    type Msg = ();
    fn look() -> &'static Look { look() }
    fn screen(u: &mut Build<Self, (), ()>) { u.scroll(|u| { u.col(|u| for _ in 0..30 { u.row(|_| {}).high(40).bg(Role::Accent); }).gap(4); }); }
    fn update(&mut self, _: ()) {}
}
#[test]
fn what_passes_the_edge_does_not_grow() {
    use carb::Live;
    let mut w = Window::new(Stripes);
    w.resize(Env { w: 200, h: 400, still: true, safe: [24, 0, 33, 0], ..Env::EMPTY });
    for by in 0..99 {
        let p = w.frame(0).screen;
        let page = p.line(5)[100];
        let long = (0..400).map(|y| p.line(y)[100] != page).fold((0, 0), |(most, now), is| { let now = if is { now + 1 } else { 0 }; (now.max(most), now) }).0;
        assert!(long == 40, "moved by {by}, a stripe of 40 is {long} high");
        w.wheel(100, 100, (0, 1 << 8), false);
    }
}

/// Each thing with a part of its own at the lower edge of the screen, with air around it or without, and all in it changes.
#[derive(Default)]
struct Lower<const WHAT: u8>(u32);
fn mark<K: Copy, const W: u8>(u: &mut Build<Lower<W>, K, ()>) { u.draw(0, 40, |a, _| a.0, |n, r, c| c.fill(r.inset(n as i32 % 5), if n % 2 == 0 { Role::Accent } else { Role::Gold })).wide(carb::Len::Fill); }
impl<const W: u8> App for Lower<W> {
    type Msg = ();
    fn look() -> &'static Look { look() }
    fn screen(u: &mut Build<Self, (), ()>) {
        u.text(|_, _, t| { t.str("above it"); });
        fn air<const W: u8, T>(it: Made<Lower<W>, (), (), T>) { if W % 2 == 0 { it.full() } else { it.full().pad(9, 12, 15, 18) }; }
        match W / 2 { 0 => air(u.list(|_, _| 30, |_, _, i| i, mark)), 1 => air(u.scroll(|u| for _ in 0..30 { mark(u) })), _ => air(u.zoom(4, |u| { u.col(|u| for _ in 0..30 { mark(u) }).wide(carb::Len::Dp(500)); })) }
    }
    fn update(&mut self, _: ()) {}
}
#[test]
fn what_changes_at_the_lower_edge_is_painted() {
    fn play<const W: u8>() { all(seeds() / 4, |seed| hold(Lower::<W>::default, |a, r| a.0 = r.below(9) as u32, seed, 200)); }
    (play::<0>(), play::<1>(), play::<2>(), play::<3>(), play::<4>(), play::<5>());
}

/// Rows of 40, each as wide as its number says, and where the app wants the list to be.
struct Goes { rows: u32, to: (u32, u32) }
impl App for Goes {
    type Msg = ();
    fn look() -> &'static Look { look() }
    fn screen(u: &mut Build<Self, (), ()>) {
        u.list(|p, _| p.rows, |_, _, i| i, |u| { u.draw(0, 40, |_, i| i, |i, r, c| c.fill(Rect { w: 10 + i as i32, ..r }, Role::Accent)).wide(carb::Len::Fill); }).goes(|p, _| p.to);
    }
    fn update(&mut self, _: ()) {}
}
#[test]
fn a_list_goes_where_the_app_says() {
    use carb::Live;
    let first = |w: &mut Window<Goes>| { let p = w.frame(0).screen; let r = p.line(0); r.iter().take_while(|p| **p == r[0]).count() as u32 - 10 };
    let mut w = Window::new(Goes { rows: 100, to: (0, 50) });
    w.resize(Env { w: 200, h: 400, still: true, ..Env::EMPTY });
    assert_eq!(first(&mut w), 0, "nobody has asked for anything");
    let ask = |w: &mut Window<Goes>, to| { w.change(|p| p.to = to); first(w) };
    assert_eq!(ask(&mut w, (1, 50)), 50);
    // from there it is the person's
    w.wheel(100, 100, (0, 80 << 8), false);
    let went = first(&mut w);
    assert!(went != 50, "it does not let go");
    assert_eq!(ask(&mut w, (1, 20)), went, "that was not another wish");
    assert_eq!([ask(&mut w, (2, 50)), ask(&mut w, (3, 7)), ask(&mut w, (4, 98)), ask(&mut w, (5, 1000)), ask(&mut w, (6, 0))], [50, 7, 90, 90, 0]);
    w.change(|p| (p.rows, p.to) = (0, (7, 3)));
    w.frame(0);
}

/// A page that comes from any side, or leaves, is as large as the window all the way: its ground goes on under the bars of the system, and where
/// it has not come yet there is what lies below it.
#[test]
fn a_page_on_its_way_is_a_whole_page() {
    thread_local! { static AT: Cell<Rect> = const { Cell::new(Rect::ZERO) } }
    #[derive(Clone, Copy)]
    struct Way(Option<Edge>, bool, bool, bool);
    impl App for Way {
        type Msg = ();
        fn look() -> &'static Look { look() }
        fn screen(u: &mut Build<Self, (), ()>) {
            fn page(u: &mut Build<Way, (), ()>) { u.col(|u| { u.draw(0, 0, |_, _| 0u32, |_, r, _| AT.set(r)).full(); }).full().bg(Role::Card); }
            u.stack(|u| {
                u.space().full().bg(Role::Gold);
                u.slide(Edge::Left, |s, _| s.0 == Some(Edge::Left) && s.1, page).full();
                u.slide(Edge::Top, |s, _| s.0 == Some(Edge::Top) && s.1, page).full();
                u.slide(Edge::Right, |s, _| s.0 == Some(Edge::Right) && s.1, page).full();
                u.slide(Edge::Bottom, |s, _| s.0 == Some(Edge::Bottom) && s.1, page).full();
                // one that comes in one that comes: from both sides at once
                u.slide(Edge::Right, |s, _| s.2 && s.1, |u| { u.slide(Edge::Bottom, |s, _| s.1, page).full(); }).full();
                u.slide(Edge::Top, |s, _| s.3 && s.1, |u| { u.slide(Edge::Left, |s, _| s.1, page).full(); }).full();
            }).full();
        }
        fn update(&mut self, _: ()) {}
    }
    let (w, h, [top, right, bottom, left]) = (200, 300, [24, 9, 40, 14]);
    let [card, gold] = [Role::Card, Role::Gold].map(|r| u32::from_le_bytes((look().light)(r)));
    let ways = [Edge::Left, Edge::Top, Edge::Right, Edge::Bottom].map(|e| Way(Some(e), false, false, false));
    for (edge, way) in ways.into_iter().chain([Way(None, false, true, false), Way(None, false, false, true)]).enumerate() {
        let mut win = Window::new(way);
        win.resize(Env { w, h, safe: [top, right, bottom, left], ..Env::EMPTY });
        win.frame(0);
        let (mut t, mut seen) = (0, 0);
        for on in [true, false] {
            win.change(|s| s.1 = on);
            while { t += 16; AT.set(Rect::ZERO); win.frame(t).again } {
                let at = AT.get();
                if at.is_empty() { continue }
                seen += 1;
                let (page, p) = (Rect::new(at.x - left, at.y - top, w, h), Live::picture(&win));
                for y in 0..h { for (x, is) in (0..).zip(p.line(y)) {
                    assert_eq!(is, if page.holds(x, y) { card } else { gold }, "way {edge}, on: {on}, the page is at {} {}, and at {x} {y} there is not what is to be", page.x, page.y)
                } }
            }
        }
        assert!(seen > 7, "way {edge}: it was seen {seen} times")
    }
}
