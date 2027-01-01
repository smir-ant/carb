//! What stands still asks for nothing: no frame is made for a thing that has come to its end.
use carb::{App, Build, Env, Len, Live, Look, Role, Touch, Window};
use carb_laws::{Lines as _, Rng, all, look::look, seeds};

/// Two lists beside each other, the second a short one, and what turns.
#[derive(Default)]
struct Two { page: bool, turns: bool, much: bool, rows: u32 }
impl App for Two {
    type Msg = ();
    fn look() -> &'static Look { look() }
    fn screen(u: &mut Build<Self, (), ()>) {
        fn row<K: Copy>(u: &mut Build<Two, K, ()>) { u.draw(0, 40, |_, _| 0u32, |_, r, c| c.fill(r.inset(4), Role::Accent)).wide(carb::Len::Fill); }
        u.row(|u| {
            u.when(|s, _| !s.page, |u| { u.list(|s, _| if s.much { 3000 } else { 30 }, |_, _, i| i, row).full(); }).size(carb::Len::Dp(100), carb::Len::Fill);
            u.when(|s, _| s.page, |u| { u.scroll(|u| for _ in 0..30 { row(u) }).full(); }).size(carb::Len::Dp(100), carb::Len::Fill);
            u.list(|s, _| 20 - s.rows, |_, _, i| i, row).size(carb::Len::Dp(100), carb::Len::Fill);
            u.when(|s, _| s.turns, |u| { u.turn(20, 20, 1000, |t, r, c| c.fill(r.inset(t / 200), Role::Gold)); });
        }).full();
    }
    fn update(&mut self, _: ()) {}
}
fn window(s: Two) -> Window<Two> {
    let mut w = Window::new(s);
    w.resize(Env { w: 240, h: 400, ..Env::EMPTY });
    w.frame(0);
    w
}
/// A finger throws what lies at `x`, up or down; the time when it has let go.
fn throw(w: &mut Window<Two>, x: i32, up: bool, mut t: u32) -> u32 {
    let to = |i: i32| if up { 380 - i * 40 } else { 20 + i * 40 };
    w.touch(Touch::Down, 0, x, to(0), t);
    for i in 1..8 { t += 8; w.touch(Touch::Move, 0, x, to(i), t); w.frame(t); }
    w.touch(Touch::Up, 0, x, to(7), t);
    t
}
fn seen(w: &Window<Two>, x: std::ops::Range<usize>) -> Vec<u32> { let p = Live::picture(w); (0..400).flat_map(|y| p.line(y)[x.clone()].to_vec()).collect() }

#[test]
fn what_is_thrown_to_its_end_stands_there() {
    for page in [false, true] {
        let mut w = window(Two { page, ..Two::default() });
        let mut t = 0;
        for up in [true, false, true] {
            // the second throw is far more than what is left of the way
            for _ in 0..2 { t = throw(&mut w, 50, up, t + 1000); }
            let (mut was, mut stood) = (seen(&w, 0..100), 0);
            while { t += 16; w.frame(t).again } {
                let is = seen(&w, 0..100);
                stood = if is == was { stood + 1 } else { 0 };
                was = is;
                assert!(stood < 3, "a page: {page}, up: {up}: it stands, and frames are made for it")
            }
        }
    }
}
#[test]
fn an_end_is_that_of_one_only() {
    let mut w = window(Two { much: true, ..Two::default() });
    // the other stands at its end, and was pulled there
    let mut t = 0;
    for _ in 0..3 { t = throw(&mut w, 150, true, t + 1000); while { t += 16; w.frame(t).again } {} }
    let end = seen(&w, 100..200);
    t = throw(&mut w, 50, true, t + 1000);
    let from = t;
    // and while the first runs, it becomes shorter
    while { t += 16; w.frame(t).again } { if (t - from) % 160 == 0 { w.change(|s| s.rows = (s.rows + 1).min(5)) } }
    assert!(t - from > 700, "it was thrown, and ran for {} ms only", t - from);
    assert!(seen(&w, 100..200) == end);
}
#[test]
fn what_no_longer_turns_asks_for_nothing() {
    let mut w = window(Two { turns: true, ..Two::default() });
    for t in [16, 32, 700] { assert!(w.frame(t).again && w.only_turns()) }
    w.resize(Env { still: true, ..w.env() });
    w.frame(716);
    assert!(!w.frame(732).again, "who wants no motion has none");
    w.resize(Env { still: false, ..w.env() });
    assert!(w.frame(748).again, "and it goes on");
    w.change(|s| s.turns = false);
    w.frame(764);
    let mut t = 764;
    while { t += 16; w.frame(t).again } { assert!(t < 1100, "it is away and still asks for frames") }
}
/// A finger that lays a list where it wants it does not throw it, on a coarse screen and on a fine one: only from fifty units a second
/// on it is meant as a throw. And the harder the throw the further it goes.
#[test]
fn a_slow_hand_does_not_throw() {
    for dp in [256u16, 512, 768] {
        let big = |v: i32| v * dp as i32 / 256;
        let mut last = 0;
        for speed in [10, 30, 40, 60, 90, 400, 2000, 6000] {
            let mut w = Window::new(Two { much: true, ..Two::default() });
            w.resize(Env { w: big(240), h: big(400), dp, ..Env::EMPTY });
            w.frame(0);
            let px = |t: i32| big(380) - big(speed * t) / 1000;
            let x = big(50);
            w.touch(Touch::Down, 0, x, px(0), 0);
            // far enough to be meant as a pull, and never out of the window
            let long = (300_000 / speed).min(600) / 10 * 10;
            for t in (10..=long).step_by(10) { w.touch(Touch::Move, 0, x, px(t), t as u32); if t % 20 == 0 { w.frame(t as u32); } }
            w.touch(Touch::Up, 0, x, px(long), long as u32);
            w.frame(long as u32);
            let all = |w: &Window<Two>| (0..big(400)).flat_map(|y| Live::picture(w).line(y)[..x as usize].to_vec()).collect::<Vec<_>>();
            let (was, mut t) = (all(&w), long as u32);
            while { t += 16; w.frame(t).again } {}
            let goes = all(&w) != was;
            assert_eq!(goes, speed > 50, "{speed} units a second at a scale of {dp}");
            let far = t - long as u32;
            assert!(!goes || far > last, "{speed} units a second at a scale of {dp}: it runs for {far} ms, and the slower one for {last}");
            if goes { last = far }
        }
    }
}

/// Texts one under the other, some of them in groups: so many lines has each.
struct Tower([u8; 12]);
fn text<const N: usize>(u: &mut Build<Tower, (), ()>) {
    u.text(|s, _, t| for i in 0..s.0[N] { if i > 0 { t.str("\n"); } t.num(N as u32); }).font(14, 20).lines(9).wide(Len::Fill).bg([Role::Card, Role::Accent, Role::Page][N % 3]);
}
impl App for Tower {
    type Msg = ();
    fn look() -> &'static Look { look() }
    fn screen(u: &mut Build<Self, (), ()>) {
        u.scroll(|u| { u.col(|u| {
            u.col(|u| { text::<0>(u); text::<1>(u); text::<2>(u); });
            text::<3>(u);
            u.col(|u| { text::<4>(u); u.col(|u| { text::<5>(u); text::<6>(u); }); text::<7>(u); text::<8>(u); });
            text::<9>(u); text::<10>(u); text::<11>(u);
        }); }).high(100);
    }
    fn update(&mut self, (): ()) {}
}
/// Whatever is above the edge becomes higher or lower, and be it a part of a group that is seen: the person sees what was there before.
#[test]
fn what_is_above_the_edge_moves_nothing() {
    let see = |w: &Window<Tower>| { let p = Live::picture(w); (0..100).map(|y| p.line(y).to_vec()).collect::<Vec<_>>() };
    all(seeds() * 4, |seed| {
        let mut r = Rng::new(seed);
        let lines: [u8; 12] = std::array::from_fn(|_| 1 + r.below(6) as u8);
        let ends: Vec<i32> = lines.iter().scan(0, |y, n| { *y += *n as i32 * 20; Some(*y) }).collect();
        let mut w = Window::new(Tower(lines));
        w.resize(Env { w: 200, h: 300, still: true, ..Env::EMPTY });
        w.frame(0);
        // where one of them ends, or anywhere
        let k = 1 + r.below(8) as usize;
        let to = (ends[k] - if r.below(2) == 0 { 0 } else { r.below(20) as i32 }).min(ends[11] - 100);
        w.wheel(100, 50, (0, to << 8), false);
        w.frame(16);
        let was = see(&w);
        for i in 0..4 {
            let above = ends.iter().take_while(|e| **e <= to).count();
            if above == 0 { break }
            let n = if i == 0 { above - 1 } else { r.below(above as u64) as usize };
            w.change(|s| s.0[n] = 1 + r.below(8) as u8);
            w.frame(32 + i);
            assert!(see(&w) == was, "{lines:?}, seen from {to}: {n} is another one now, and what is seen has moved");
        }
    });
}
