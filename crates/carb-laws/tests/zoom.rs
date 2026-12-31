//! A place to look at closely that stands somewhere in the window, and not in its corner: to the side it does all that it does up and down.
use carb::{App, Build, Canvas, Env, Inside, Len, Live, Look, Rect, Role, Touch, Window};
use carb_laws::{Lines as _, Rng, all, look::look};

/// What is seen closely is `W` by `H`, the place for it 300 by 300 in the middle of a window of 360 by 360.
struct Map<const W: i16, const H: i16>;
/// A cell for each 30 units, and what is in it says where it is; the four corners are red.
fn cells(_: i32, r: Rect, c: &mut Canvas) {
    let (w, h) = (r.w / 30, r.h / 30);
    for x in 0..w { for y in 0..h {
        let corner = (x == 0 || x == w - 1) && (y == 0 || y == h - 1);
        c.fill(Rect::new(r.x + x * 30, r.y + y * 30, 30, 30), if corner { Role::Red } else { [Role::Card, Role::Well, Role::Gold, Role::Accent, Role::Green][((x * y + x + y) % 5) as usize] })
    } }
    // a bar that has not begun, across and along: nothing is there, and it stays so however closely one looks
    c.fill(Rect::new(r.x + 45, r.y, 0, r.h), Role::Blue);
    c.fill(Rect::new(r.x, r.y + 45, r.w, 0), Role::Blue);
}
impl<const W: i16, const H: i16> App for Map<W, H> {
    type Msg = ();
    fn look() -> &'static Look { look() }
    fn screen(u: &mut Build<Self, (), ()>) { u.col(|u| { u.zoom(6, inside::<W, H>).size(Len::Dp(300), Len::Dp(300)); }).pad(30, 30, 30, 30); }
    fn update(&mut self, (): ()) {}
}
fn inside<const W: i16, const H: i16>(u: &mut Build<Map<W, H>, Inside, ()>) {
    u.col(|u| {
        u.draw(W, H, |_, _| 0, cells);
    }).size(Len::Dp(W), Len::Dp(H));
}
const N: i32 = 360;
struct Eye<A: App> { w: Window<A>, now: u32, /** all is turned over: to the side is down */ over: bool }
impl<A: App> Eye<A> {
    fn new(a: A, over: bool) -> Self { let mut e = Eye { w: Window::new(a), now: 0, over }; e.w.resize(Env { w: N, h: N, ..Env::EMPTY }); e.w.frame(0); e }
    fn at(&self, (x, y): (i32, i32)) -> (i32, i32) { if self.over { (y, x) } else { (x, y) } }
    fn finger(&mut self, t: Touch, id: i32, p: (i32, i32)) { let (x, y) = self.at(p); self.w.touch(t, id, x, y, self.now) }
    fn wheel(&mut self, p: (i32, i32), by: (i32, i32), zooms: bool) -> bool { let ((x, y), by) = (self.at(p), if zooms { by } else { self.at(by) }); self.w.wheel(x, y, by, zooms) }
    fn wait(&mut self, ms: u32) { for _ in 0..ms / 16 { self.now += 16; self.w.frame(self.now); } }
    fn rest(&mut self) { for _ in 0..500 { self.now += 16; if !self.w.frame(self.now).again { return } } panic!("it never rests") }
    /// What is seen, turned back if it was turned over; painted anew in bands across and in bands along it is the same.
    fn sees(&mut self) -> Vec<u32> {
        let is: Vec<u32> = (0..N).flat_map(|y| Live::picture(&self.w).line(y).to_vec()).collect();
        for i in (0..N).step_by(7) {
            let wide = 7.min(N - i);
            for r in [Rect::new(0, i, N, wide), Rect::new(i, 0, wide, N)] {
                let mut px = vec![0; (r.w * r.h) as usize];
                self.w.repaint(&mut px, r);
                for y in 0..r.h { for x in 0..r.w { assert!(px[(y * r.w + x) as usize] == is[((r.y + y) * N + r.x + x) as usize], "a part of it is not what all of it is: {} {}", r.x + x, r.y + y) } }
            }
        }
        if self.over { (0..N * N).map(|i| is[(i % N * N + i / N) as usize]).collect() } else { is }
    }
}
fn role(r: Role) -> u32 { let [r, g, b, _] = (look().light)(r); u32::from_le_bytes([r, g, b, 255]) }
fn count(p: &[u32], r: Role) -> usize { p.iter().filter(|p| **p == role(r)).count() }

/// Fingers, a wheel and throws at random, and the same with everything turned over.
fn both<const W: i16, const H: i16>(seed: u64) -> usize {
    let (mut a, mut b, mut r, mut moved) = (Eye::new(Map::<W, H>, false), Eye::new(Map::<H, W>, true), Rng::new(seed), 0);
    let mut was = a.sees();
    assert!(was == b.sees(), "seed {seed}: at rest");
    for step in 0..12 {
        let mut p = || (r.below(300) as i32 + 30, r.below(300) as i32 + 30);
        let (one, two, three, four) = (p(), p(), p(), p());
        let what = r.below(5);
        let left = (r.below(60_000) as i32 - 30_000, r.below(60_000) as i32 - 30_000);
        for e in [&mut a as &mut dyn FnMutEye, &mut b] { e.does(what, [one, two, three, four], left) }
        let (x, y) = (a.sees(), b.sees());
        assert!(x == y, "seed {seed}, step {step}, {what}: to the side it is another thing than down");
        assert!(count(&x, Role::Blue) == 0, "seed {seed}, step {step}: what has no size is seen");
        // round it is the page, and in it no more of that than there must be
        moved += usize::from(x != was);
        was = x;
    }
    moved
}
trait FnMutEye { fn does(&mut self, what: u64, p: [(i32, i32); 4], by: (i32, i32)); }
impl<A: App> FnMutEye for Eye<A> {
    fn does(&mut self, what: u64, [one, two, three, four]: [(i32, i32); 4], by: (i32, i32)) {
        match what {
            0 => { self.finger(Touch::Down, 0, one); self.finger(Touch::Down, 1, two); self.wait(20); self.finger(Touch::Move, 0, three); self.finger(Touch::Move, 1, four); self.finger(Touch::Up, 0, three); self.finger(Touch::Up, 1, four); self.rest() }
            1 => { self.wheel(one, by, false); self.rest() }
            2 => { self.wheel(one, (0, by.1), true); self.rest() }
            // a throw, and it is seen while it runs
            3 => { self.finger(Touch::Down, 0, one); for i in 1..5 { self.wait(16); self.finger(Touch::Move, 0, (one.0 + (two.0 - one.0) * i / 8, one.1 + (two.1 - one.1) * i / 8)) } self.finger(Touch::Up, 0, ((one.0 + two.0) / 2, (one.1 + two.1) / 2)); self.wait(16 * (by.0 & 31) as u32) }
            _ => { for _ in 0..2 { self.finger(Touch::Down, 0, one); self.finger(Touch::Up, 0, one); self.wait(48) } self.wait(100) }
        }
    }
}
#[test]
fn to_the_side_it_is_as_up_and_down() {
    let moved: usize = all(24, |seed| match seed % 3 { 0 => both::<600, 600>(seed), 1 => both::<900, 420>(seed), _ => both::<390, 1200>(seed) }).into_iter().sum();
    assert!(moved > 100, "{moved}: hardly anything moved");
}
/// Made as small as it goes, all of it is seen: its four corners, and nothing of it is cut.
#[test]
fn all_of_it_can_be_seen() {
    fn corners<const W: i16, const H: i16>() {
        let mut e = Eye::new(Map::<W, H>, false);
        for _ in 0..30 { e.wheel((100, 200), (0, 30_000), true); }
        e.rest();
        let p = e.sees();
        // as large as the place in one direction, and in the middle of it in the other
        let long = W.max(H) as i32;
        let (w, h) = (W as i32 * 300 / long, H as i32 * 300 / long);
        let at = |x: i32, y: i32| p[(y * N + x) as usize];
        for (x, y) in [(181 - w / 2, 181 - h / 2), (178 + w / 2, 181 - h / 2), (181 - w / 2, 178 + h / 2), (178 + w / 2, 178 + h / 2)] { assert!(at(x, y) == role(Role::Red), "{W} by {H}: no corner at {x} {y}") }
        for (x, y) in [(178 - w / 2, 180), (181 + w / 2, 180), (180, 178 - h / 2), (180, 181 + h / 2)] { assert!(at(x, y) == role(Role::Page), "{W} by {H}: something at {x} {y}") }
    }
    corners::<600, 600>(); corners::<900, 420>(); corners::<420, 900>(); corners::<390, 1200>(); corners::<1200, 390>();
}
/// One turn of a wheel, however wild, is one step; and many small ones come to the same as one.
#[test]
fn a_wheel_goes_by_steps() {
    let turned = |by: &[i32]| { let mut e = Eye::new(Map::<600, 600>, false); for b in by { e.wheel((123, 234), (0, *b), true); } e.rest(); e.sees() };
    let still = turned(&[]);
    for way in [1, -1] {
        let step = turned(&[way * (25 << 8)]);
        assert!(step != still && turned(&[way * (100 << 8)]) == step && turned(&[way * 50_000_000]) == step, "{way}: too far at once");
        assert!(turned(&[way * (12 << 8)]) != step);
    }
}
/// The window becomes another while one looks closely at the end of the plan: no emptiness comes beside what there is more of.
#[test]
fn a_new_size_leaves_no_emptiness() {
    let mut e = Eye::new(Wide, false);
    for _ in 0..4 { e.wheel((300, 300), (0, -30_000), true); }
    for _ in 0..9 { e.wheel((300, 300), (90_000, 90_000), false); }
    e.rest();
    for (w, h) in [(360, 360), (700, 500), (300, 900), (1100, 1100), (200, 200)] {
        e.w.resize(Env { w, h, ..Env::EMPTY });
        e.rest();
        let page = (0..h).flat_map(|y| Live::picture(&e.w).line(y).to_vec()).filter(|p| *p == role(Role::Page)).count();
        assert_eq!(page, 0, "{w} by {h}: the page is seen beside the plan");
    }
}
/// All of the window is the place.
struct Wide;
impl App for Wide {
    type Msg = ();
    fn look() -> &'static Look { look() }
    fn screen(u: &mut Build<Self, (), ()>) { u.zoom(6, |u| { u.draw(1200, 1200, |_, _| 0, cells); }); }
    fn update(&mut self, (): ()) {}
}
/// A thing to press in it: the second finger makes a pinch of what might have been a tap. Its light goes out at once, and nothing is pressed,
/// whichever of them goes first.
#[test]
fn the_second_finger_ends_what_the_first_began() {
    #[derive(Default)]
    struct Plan(u32);
    impl App for Plan {
        type Msg = ();
        fn look() -> &'static Look { look() }
        fn screen(u: &mut Build<Self, (), ()>) { u.col(|u| { u.zoom(6, |u| { u.draw(300, 300, |_, _| 0, cells).tap(()).hold(()); }).size(Len::Dp(300), Len::Dp(300)); }).pad(30, 30, 30, 30); }
        fn update(&mut self, (): ()) { self.0 += 1 }
    }
    let mut e = Eye::new(Plan::default(), false);
    let plain = e.sees();
    e.finger(Touch::Down, 0, (100, 100));
    e.wait(32);
    assert!(e.w.lights() && e.sees() != plain, "what is pressed is not lit");
    e.finger(Touch::Up, 0, (100, 100));
    e.rest();
    assert!(e.w.app().0 == 1);
    for first in [0, 1] { for end in [Touch::Up, Touch::Cancel] {
        e.now += 1000;
        e.finger(Touch::Down, 0, (100, 100));
        e.wait(32);
        e.finger(Touch::Down, 1, (200, 200));
        assert!(!e.w.lights(), "two fingers are there, and what the first one pressed is lit");
        e.wait(16);
        assert!(e.sees() == plain, "it is not seen as before");
        // longer than it takes to rest on a thing
        e.wait(1200);
        // one that the system takes away is told of with any place
        for id in [first, 1 - first] { e.finger(end, id, if end == Touch::Up { [(100, 100), (200, 200)][id as usize] } else { (0, 340) }); }
        e.rest();
        assert!(e.w.app().0 == 1, "it was pressed, and two fingers were there");
        assert!(e.sees() == plain, "nobody has moved a finger, and it is seen otherwise");
    } }
}
