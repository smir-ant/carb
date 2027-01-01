//! What comes, goes, follows a value and turns, from outside.
use carb_laws::Lines as _;
use carb::{App, Build, Canvas, Edge, Env, Len::*, Live, Look, Rect, Role, Touch, Window};
use carb_laws::{all, hold, lasts, look::look, same_at_any_rate, seeds};

#[derive(Default)]
struct Stage { from: usize, on: bool, more: bool, value: i32, busy: bool }
#[derive(Clone, Copy, PartialEq)]
enum Msg { On, More, Value, Busy }
const EDGES: [Edge; 4] = [Edge::Left, Edge::Top, Edge::Right, Edge::Bottom];
impl App for Stage {
    type Msg = Msg;
    fn look() -> &'static Look { look() }
    fn screen(u: &mut Build<Self, (), Msg>) {
        u.scroll(|u| { u.col(|u| {
            u.row(|u| {
                u.flow(50, 50, |s, _| s.value, |v, r, c| c.fill(Rect::new(r.x, r.y, r.w * v / 1000, r.h), Role::Red));
                u.turn(50, 50, 1000, |t, r, c| c.fill(Rect::new(r.x, r.y, r.w * (1 + t) / 1024, r.h), Role::Blue)).tap(Msg::Busy);
                u.when(|s, _| s.busy, |u| { u.flow(50, 50, |s, _| s.value, |v, r, c| c.fill(Rect::new(r.x, r.y, r.w * v / 1000, r.h), Role::Mark)); });
            }).high(50).tap(Msg::Value);
            u.text(|_, _, t| { t.str("more"); }).wide(Fill).high(48).tap(Msg::More);
            u.unfold(|s, _| s.more, |u| { u.text(|_, _, t| { t.str("one\ntwo\nthree"); }).wide(Fill).lines(3).high(100).bg(Role::Green); }).wide(Fill);
            u.text(|_, _, t| { t.str("under"); }).wide(Fill).high(48).bg(Role::Gold).tap(Msg::On);
            u.space().wide(Fill).high(900);
        }).gap(12); });
        let on: [fn(&Stage, ()) -> bool; 4] = [|s, _| s.on && s.from == 0, |s, _| s.on && s.from == 1, |s, _| s.on && s.from == 2, |s, _| s.on && s.from == 3];
        for (e, on) in EDGES.into_iter().zip(on) {
            u.slide(e, on, |u| { u.space().full().bg(Role::Accent).tap(Msg::On); });
        }
    }
    fn update(&mut self, m: Msg) { match m { Msg::On => self.on = !self.on, Msg::More => self.more = !self.more, Msg::Value => self.value = 1000 - self.value, Msg::Busy => self.busy = !self.busy } }
}
const W: i32 = 360;
const H: i32 = 640;
fn window(s: Stage, still: bool) -> Window<Stage> {
    let mut w = Window::new(s);
    w.resize(Env { w: W, h: H, still, ..Env::EMPTY });
    w.frame(0);
    w
}
fn role(r: Role) -> u32 { let [r, g, b, _] = (look().light)(r); u32::from_le_bytes([r, g, b, 255]) }
/// How many rows, or columns, of the window have this colour in their middle.
fn wide(w: &Window<Stage>, r: Role, y: i32) -> i32 { Live::picture(w).line(y).iter().filter(|p| **p == role(r)).count() as i32 }
fn high(w: &Window<Stage>, r: Role) -> i32 { (0..H).filter(|y| Live::picture(w).line(*y)[(W / 2) as usize] == role(r)).count() as i32 }
fn top(w: &Window<Stage>, r: Role) -> Option<i32> { (0..H).find(|y| Live::picture(w).line(*y)[(W / 2) as usize] == role(r)) }

/// Of what opens only the lower edge is seen, and there the finger is: it opens downwards, and stays under the finger.
#[test]
fn what_is_tapped_at_its_lower_edge_stays_there() {
    let mut w = window(Stage::default(), true);
    // it stands from 62 to 110
    w.wheel(100, 300, (0, 90 << 8), false);
    w.frame(1);
    for open in [true, false] {
        w.touch(Touch::Down, 0, 300, 10, 2);
        w.touch(Touch::Up, 0, 300, 10, 3);
        w.frame(4);
        w.frame(500);
        assert_eq!((top(&w, Role::Green), top(&w, Role::Gold)), if open { (Some(32), Some(144)) } else { (None, Some(32)) }, "it has gone from under the finger");
    }
}
#[test]
fn it_comes_from_its_side_and_goes_back_there() {
    for from in 0..4 {
        let mut w = window(Stage { from, ..Stage::default() }, false);
        let seen = |w: &Window<Stage>| (if from % 2 == 0 { wide(w, Role::Accent, H - 1) } else { high(w, Role::Accent) }, {
            let p = Live::picture(w);
            [p.line(H - 1)[0], p.line(0)[(W - 1) as usize], p.line(H - 1)[(W - 1) as usize]].map(|p| p == role(Role::Accent))
        });
        let all = if from % 2 == 0 { W } else { H };
        for on in [true, false] {
            let begin = if on { 1000 } else { 2000 };
            w.change(|s| s.on = on);
            let (mut last, mut steps) = (if on { 0 } else { all }, 0);
            for t in (begin..begin + 400).step_by(10) {
                let again = w.frame(t).again;
                let (n, corners) = seen(&w);
                assert!(if on { n >= last } else { n <= last }, "{from}: there were {last} of it and are {n}");
                if n > 0 && n < all { steps += 1; assert_eq!(corners, [[true, false, false], [false, true, false], [false, true, true], [true, false, true]][from], "it comes from another side: {:?}", EDGES[from]) }
                if !again { assert_eq!(n, if on { all } else { 0 }) }
                last = n;
            }
            assert!(steps > 8 && last == if on { all } else { 0 }, "{steps} {last}");
        }
    }
}
/// Nothing jumps, not even by the gap beside what opens, and when it is open it is as if it had always been.
#[test]
fn what_opens_pushes_the_rest_gently() {
    let mut w = window(Stage::default(), false);
    let shut = top(&w, Role::Gold).expect("it is there");
    let mut last = shut;
    w.change(|s| s.more = true);
    for t in 1000..1300 { w.frame(t); let at = top(&w, Role::Gold).expect("it is there"); assert!((0..6).contains(&(at - last)), "it goes from {last} to {at} at once"); last = at }
    assert_eq!((last, high(&w, Role::Green) > 60), (shut + 112, true), "the whole of it, and its gap");
    let below = |w: &Window<Stage>| (60..H).flat_map(|y| Live::picture(w).line(y)).collect::<Vec<_>>();
    assert!(below(&w) == below(&window(Stage { more: true, ..Stage::default() }, false)));
    w.change(|s| s.more = false);
    for t in 2000..2300 { w.frame(t); let at = top(&w, Role::Gold).expect("it is there"); assert!((0..8).contains(&(last - at)), "it goes from {last} to {at} at once"); last = at }
    assert_eq!(last, shut);
    // whoever wants no motion has none
    let mut w = window(Stage::default(), true);
    w.change(|s| s.more = true);
    assert!(!w.frame(16).again);
    assert_eq!(top(&w, Role::Gold), Some(shut + 112));
}
#[test]
fn a_number_goes_to_where_it_is_put() {
    let mut w = window(Stage { value: 1000, ..Stage::default() }, false);
    assert_eq!(wide(&w, Role::Red, 20), 50, "at first it is there");
    w.change(|s| s.busy = true);
    w.frame(500);
    assert_eq!(wide(&w, Role::Mark, 20), 50, "at first it is there, whenever that is");
    for (value, begin) in [(0, 1000), (1000, 1100), (400, 3000)] {
        w.frame(begin);
        w.change(|s| s.value = value);
        let from = wide(&w, Role::Red, 20);
        w.frame(begin);
        assert_eq!(wide(&w, Role::Red, 20), from, "it begins where it is");
        w.frame(begin + 60);
        let mid = wide(&w, Role::Red, 20);
        assert!((mid - from) * (value / 20 - from) > 0 && mid != value / 20, "{from}, then {mid}, to {}", value / 20);
        if begin != 1000 { w.frame(begin + 500); assert_eq!(wide(&w, Role::Red, 20), value / 20) }
    }
}
/// Whoever does not see it does not pay for it.
#[test]
fn what_turns_does_so_while_it_is_seen() {
    let mut w = window(Stage::default(), false);
    for t in [0, 250, 500, 999, 1250] { assert!(w.frame(t).again); assert_eq!(wide(&w, Role::Blue, 20), 50 * (1 + (t % 1000) as i32 * 1024 / 1000) / 1024, "at {t} ms") }
    w.wheel(100, 300, (0, 400 * 256), false);
    let mut t = 2000;
    while w.frame(t).again { t += 16; assert!(t < 4000, "it turns where nobody sees it") }
    w.wheel(100, 300, (0, -400 * 256), false);
    while { t += 16; w.frame(t); wide(&w, Role::Gold, 125) == 0 } { assert!(t < 9000) }
    assert!(w.frame(t + 16).again, "it does not begin again");
    assert!(!window(Stage::default(), true).frame(16).again, "and not for whoever wants no motion");
}
#[test]
fn it_lasts() { all(4, |seed| lasts(Stage::default, seed)); }
#[test]
fn the_laws_hold() {
    let seen = all(seeds(), |seed| hold(Stage::default, |s, r| { let v = r.below(1001) as i32; match r.below(4) { 0 => s.from = v as usize % 4, 1 => s.on = !s.on, 2 => s.more = !s.more, _ => s.value = v } }, seed, 400)).into_iter().fold((0, 0), |n, s| (n.0 + s.moving, n.1 + s.painted));
    assert!(seen.0 > 9999 && seen.1 > 9999, "a law had no case: {seen:?}");
    all(48, |seed| same_at_any_rate(Stage::default, seed));
}
/// A window that was away for so long, a month or two, that half or all of what the clock can count has gone by.
#[test]
fn weeks_out_of_sight_are_no_time() {
    for away in [1 << 20, (1 << 31) - 1, (1 << 31) + 1, 3 << 30, u32::MAX - 5_000, u32::MAX, 5_000] {
        let mut w = window(Stage::default(), false);
        let mut t = 7u32;
        w.frame(t);
        t = t.wrapping_add(away);
        w.change(|s| s.on = true);
        let from = t;
        while w.frame(t).again && !w.only_turns() { t = t.wrapping_add(16); assert!(t.wrapping_sub(from) < 2_000, "after {away} ms out of sight it does not arrive") }
    }
}
/// A finger that comes down while something slides in gets what it sees.
#[test]
fn what_leaves_hears_nothing() {
    let mut w = window(Stage { on: true, ..Stage::default() }, false);
    w.touch(Touch::Down, 0, 180, 600, 100); w.touch(Touch::Up, 0, 180, 600, 120);
    w.frame(120);
    assert!(!w.app().on);
    w.frame(150);
    w.touch(Touch::Down, 0, 10, 240, 160); w.touch(Touch::Up, 0, 10, 240, 170);
    assert!(!w.app().on, "it is on its way out, and it is told of a tap");
}
/// A page with something that comes and goes: a button, and a place of its own that scrolls, or in its stead (`flat`) a plain one.
#[derive(Default)]
struct Shut { open: bool, flat: bool, inner: u32, held: u32, under: u32 }
#[derive(Clone, Copy, PartialEq)]
enum Of { Inner, Held, Under }
fn stripes(_: i32, r: Rect, c: &mut Canvas) { for i in 0..r.h / 10 { c.fill(Rect::new(r.x, r.y + i * 10, r.w, 10), if i * i % 7 < 3 { Role::Gold } else { Role::Card }) } }
impl App for Shut {
    type Msg = Of;
    fn look() -> &'static Look { look() }
    fn screen(u: &mut Build<Self, (), Of>) {
        u.scroll(|u| { u.draw(0, 0, |_, _| 0, stripes).wide(Fill).high(1500).tap_plain(Of::Under); });
        u.unfold(|s, _| s.open, |u| { u.col(|u| {
            u.space().wide(Fill).high(100).tap(Of::Inner).hold(Of::Held);
            u.when(|s, _| !s.flat, |u| { u.scroll(|u| { u.draw(0, 0, |_, _| 0, stripes).wide(Fill).high(900); }).high(200); });
            u.when(|s, _| s.flat, |u| { u.draw(0, 0, |_, _| 0, stripes).wide(Fill).high(200); });
        }); }).wide(Fill);
    }
    fn update(&mut self, m: Of) { match m { Of::Inner => self.inner += 1, Of::Held => self.held += 1, Of::Under => self.under += 1 } }
}
/// What is on its way out is not there for a finger any more, whether that came before it began to leave or after: it sends nothing, it
/// does not move, it does not light up, and what lies under it, or holds it, has the finger.
#[test]
fn a_finger_goes_through_what_leaves() {
    let desk = |flat| { let mut w = Window::new(Shut { open: true, flat, ..Shut::default() }); w.resize(Env { w: W, h: H, ..Env::EMPTY }); w.frame(0); w.frame(1000); w };
    // it was there: that much is sure
    let mut w = desk(false);
    for (t, at) in [(Touch::Down, 1000), (Touch::Up, 1010)] { w.touch(t, 0, 50, 50, at) }
    assert_eq!((w.app().inner, w.app().under), (1, 0));
    // the finger comes when it leaves already
    let mut w = desk(false);
    w.change(|s| s.open = false);
    w.frame(1000); w.frame(1032);
    w.touch(Touch::Down, 0, 50, 20, 1032);
    assert!(!w.lights(), "it lights up while it leaves");
    w.touch(Touch::Up, 0, 50, 20, 1040);
    assert_eq!((w.app().inner, w.app().under), (0, 1), "the tap belongs to what is under it");
    // and it was down before that
    for up in [1040, 2000] {
        let mut w = desk(false);
        w.touch(Touch::Down, 0, 50, 20, 1000);
        w.change(|s| s.open = false);
        w.frame(1000); w.frame(1032);
        for t in (1040..up).step_by(16) { w.frame(t); }
        w.touch(Touch::Up, 0, 50, 20, up);
        assert_eq!((w.app().inner, w.app().held, w.app().under, w.knocks()), (0, 0, 0, false), "the finger meant what has left, up at {up}");
    }
    // a movement over it moves the page, exactly as if there were nothing in it that moves
    let see = |flat, before: bool, goes: i32| {
        let mut w = desk(flat);
        let mut all = Vec::new();
        if before { w.touch(Touch::Down, 0, 50, 180, 1000) }
        w.change(|s| s.open = false);
        w.frame(1000); w.frame(1032);
        if !before { w.touch(Touch::Down, 0, 50, 180, 1032) }
        for i in 1..12 { w.touch(Touch::Move, 0, 50, 180 - i * goes, 1032 + i as u32 * 16); w.frame(1032 + i as u32 * 16); all.extend((0..H).step_by(7).map(|y| Live::picture(&w).line(y)[5])); }
        w.touch(Touch::Up, 0, 50, 180 - 11 * goes, 1220);
        w.frame(1221); w.frame(4000);
        // where the page stands: a tap there is still one of the lower thing, and the picture says the rest
        (all, w.app().under)
    };
    assert!(see(false, false, 15) == see(true, false, 15), "what leaves holds the page");
    let all = see(false, false, 15).0;
    assert!(all[..92] != all[all.len() - 92..], "the page stood still");
    // and what has the finger already stands still in it from then on
    assert!(see(false, true, 15).0 == see(false, true, 0).0, "it moves while it leaves");
}
/// A touch may be stamped later than the refresh that shows it, by a second at most: the clock does not go back for that, and it all looks
/// as if that refresh had been as late. Where the count of milliseconds begins anew nothing is different.
#[test]
fn a_touch_may_be_later_than_its_frame() {
    let see = |from: u32, early: u32| {
        let mut w = Window::new(Stage::default());
        w.resize(Env { w: W, h: H, ..Env::EMPTY });
        let mut all = Vec::new();
        let mut see = |w: &mut Window<Stage>, t: u32| { w.frame(from.wrapping_add(t)); all.push((60..H).step_by(9).flat_map(|y| Live::picture(w).line(y).iter().step_by(9).copied().collect::<Vec<_>>()).collect::<Vec<_>>()) };
        see(&mut w, 0);
        // the light of a press goes out, what opens opens, a page that was thrown runs. What turns, above that, goes by the clock itself
        for (t, how, y) in [(100, Touch::Down, 80), (200, Touch::Up, 80), (1100, Touch::Down, 500), (1110, Touch::Move, 400), (1120, Touch::Move, 300), (1130, Touch::Up, 200)] {
            w.touch(how, 0, 100, y, from.wrapping_add(t));
            for later in [0, 10, 40, 90] { if t < 1100 || t > 1129 { see(&mut w, (t + later).wrapping_sub(if later == 0 { early } else { 0 })) } }
        }
        all
    };
    let right = see(5000, 0);
    let moves = right.windows(2).filter(|p| p[0] != p[1]).count();
    assert!(moves > 4, "{moves}: nothing moves");
    for early in [1, 9, 100, 1000] { assert!(see(5000, early) == right, "{early} ms before the touch it shows") }
    for from in [0, u32::MAX - 500, u32::MAX - 1000, u32::MAX - 150, u32::MAX - 1125] { assert!(see(from, 0) == right && see(from, 9) == right, "the count begins at {from}") }
}
/// The light of a press is there at once, stays as long as the finger does, and goes out by and by; a finger that goes away takes it along.
#[test]
fn a_light_goes_out_by_and_by() {
    for goes in [false, true] {
        let mut w = window(Stage::default(), false);
        w.frame(1000);
        // beside the letters
        let seen = |w: &Window<Stage>| Live::picture(w).line(80)[350].to_le_bytes();
        let still = seen(&w);
        let far_from = |is: [u8; 4]| (0..4).map(|i| is[i].abs_diff(still[i]) as i32).sum::<i32>();
        w.touch(Touch::Down, 0, 300, 80, 1000);
        let mut far = Vec::new();
        for t in [1000, 1100, 1300] { w.frame(t); far.push(far_from(seen(&w))) }
        assert!(far[0] > 9 && far[1] == far[0] && far[2] == far[0] && w.lights(), "{far:?}");
        if goes { w.touch(Touch::Move, 0, 300, 95, 1300) } else { w.touch(Touch::Up, 0, 300, 80, 1300) }
        let mut out: Vec<i32> = (0..60).map(|i| { w.frame(1300 + i * 8); far_from(seen(&w)) }).collect();
        assert!(out.is_sorted_by(|a, b| a >= b) && out.last() == Some(&0) && !w.lights(), "{goes}: {out:?}");
        out.dedup();
        assert!(out.len() > 5, "{goes}: it is out at once: {out:?}");
    }
}
/// One box that comes gently looks as it would in a group of its own, whatever a finger does meanwhile: that there is nothing else in it
/// changes how it is painted, and not what is seen.
#[test]
fn a_box_alone_comes_as_in_a_group() {
    struct Alone { there: bool, group: bool }
    impl App for Alone {
        type Msg = ();
        fn look() -> &'static Look { look() }
        fn screen(u: &mut Build<Self, (), ()>) {
            fn one(u: &mut Build<Alone, (), ()>) { u.space().wide(Fill).high(90).bg(Role::Gold).radius(12).tap(()); }
            u.fade(|s, _| s.there && !s.group, one);
            u.fade(|s, _| s.there && s.group, |u| { u.col(one).wide(Fill); });
        }
        fn update(&mut self, (): ()) {}
    }
    let see = |group| {
        let mut w = Window::new(Alone { there: false, group });
        w.resize(Env { w: 120, h: 100, ..Env::EMPTY });
        w.frame(1000);
        w.change(|s| s.there = true);
        let mut all = Vec::new();
        for i in 0..40 {
            match i { 3 => w.touch(Touch::Down, 0, 60, 40, 1048), 8 => w.touch(Touch::Up, 0, 60, 40, 1128), 20 => w.change(|s| s.there = false), 22 => w.touch(Touch::Down, 0, 60, 40, 1352), _ => {} }
            w.frame(1000 + i * 16);
            all.push((0..100).flat_map(|y| w.picture().line(y).iter().flat_map(|p| p.to_le_bytes()).collect::<Vec<_>>()).collect::<Vec<_>>());
        }
        all
    };
    let (one, two) = (see(false), see(true));
    assert!(one.windows(2).filter(|w| w[0] != w[1]).count() > 9, "nothing moves");
    for (i, (a, b)) in one.iter().zip(&two).enumerate() { let far = a.iter().zip(b).map(|(a, b)| a.abs_diff(*b)).max(); assert!(far < Some(4), "frame {i}: {far:?} apart") }
}
