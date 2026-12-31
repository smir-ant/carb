//! What people choose and set with, from outside: each thing sends what it says, shows what the app keeps, and nothing else.
use carb::{App, Build, Env, Len::*, Live, Look, Rect, Role, Touch, Window};
use carb_form as form;
use carb_laws::{Lines as _, all, hold, lasts, look::look, same_at_any_rate, seeds};

/// One of each.
struct Page { bits: u8, one: u8, open: Option<bool>, size: i32, said: Vec<Msg> }
#[derive(Clone, Copy, PartialEq, Debug)]
enum Msg { Bit(u8), One(u8), Open(bool), Size(i32), Less, More, Press }
use Msg::*;
type Ui = Build<Page, (), Msg>;
const NAMES: &[(u8, form::Says<Page>)] = &[(0, |_, _, t| { t.str("one"); }), (1, |_, _, t| { t.str("two and more"); }), (2, |_, _, t| { t.str("three"); })];
const HAS: fn(&Page, u8) -> bool = |p, n| p.bits >> n & 1 != 0;
const IS: fn(&Page, u8) -> bool = |p, n| p.one == n;
/// The places of the things, each in a line of its own, a hundred high.
const LINES: [fn(&mut Ui); 10] = [
    |u| form::checks(u, HAS, Bit, &NAMES[..2]),
    |u| form::radios(u, IS, One, &NAMES[..2]),
    |u| form::segments(u, IS, One, NAMES),
    |u| form::chips(u, HAS, Bit, NAMES),
    |u| form::switch(u, NAMES[0].1, |p| HAS(p, 0), Bit(0)),
    |u| form::slider(u, (10, 60), |p| p.size, Size),
    |u| form::steps(u, |p, _, t| { t.num(p.size as u32); }, Less, More),
    |u| { u.row(|u| { form::button(u, NAMES[0].1, Press); form::main(u, NAMES[1].1, Press); }).gap(8); },
    |u| form::select(u, |p, _| p.open == Some(false), Open(false), IS, One, NAMES),
    |u| form::select_many(u, |p, _| p.open == Some(true), Open(true), HAS, Bit, |_, _, t| { t.str("nothing"); }, NAMES),
];
impl App for Page {
    type Msg = Msg;
    fn look() -> &'static Look { look() }
    fn screen(u: &mut Ui) { u.scroll(|u| { u.col(|u| { for (i, line) in LINES.iter().enumerate() { let l = u.col(*line); if i < 8 { l.min_h(100); } } u.boxed(10, 900); }).pad(0, 20, 0, 20); }); }
    fn update(&mut self, m: Msg) {
        match m {
            Bit(n) => self.bits ^= 1 << n,
            One(n) => (self.one, self.open) = (n, None),
            Open(many) => self.open = if self.open == Some(many) { None } else { Some(many) },
            Size(n) => self.size = n,
            Less => self.size = (self.size - 1).max(10),
            More => self.size = (self.size + 1).min(60),
            Press => {}
        }
        self.said.push(m)
    }
}
fn page() -> Page { Page { bits: 2, one: 1, open: None, size: 30, said: Vec::new() } }
const W: i32 = 360;
struct Desk { w: Window<Page>, now: u32 }
impl Desk {
    fn new(p: Page, dp: u16) -> Desk {
        let mut d = Desk { w: Window::new(p), now: 0 };
        d.w.resize(Env { w: W * dp as i32 / 256, h: 1400 * dp as i32 / 256, dp, sp: dp, ..Env::EMPTY });
        d.rest();
        d
    }
    fn rest(&mut self) { for _ in 0..999 { if !self.w.frame(self.now).again { return } self.now += 16 } panic!("it never rests") }
    fn finger(&mut self, t: Touch, (x, y): (i32, i32)) { let k = self.w.env().dp as i32; self.w.touch(t, 0, x * k / 256, y * k / 256, self.now); self.now += 20; self.w.frame(self.now); }
    /// A finger goes along these places; what came of it.
    fn way(&mut self, way: &[(i32, i32)]) -> Vec<Msg> {
        self.now += 1000;
        self.finger(Touch::Down, way[0]);
        for p in &way[1..] { self.finger(Touch::Move, *p) }
        self.finger(Touch::Up, way[way.len() - 1]);
        self.rest();
        self.w.change(|p| std::mem::take(&mut p.said))
    }
    fn tap(&mut self, x: i32, y: i32) -> Vec<Msg> { self.way(&[(x, y)]) }
    fn at(&self, (x, y): (i32, i32)) -> u32 { let k = self.w.env().dp as i32; Live::picture(&self.w).line(y * k / 256)[(x * k / 256) as usize] }
}
fn role(r: Role) -> u32 { let [r, g, b, _] = (look().light)(r); u32::from_le_bytes([r, g, b, 255]) }

#[test]
fn a_tap_sends_what_the_words_say_and_the_shape_shows_what_the_app_keeps() {
    let (on, page_, well, card) = (role(Role::Accent), role(Role::Page), role(Role::Well), role(Role::Card));
    for dp in [256, 341, 512] {
        let mut d = Desk::new(page(), dp);
        // the words answer as well as the shape beside them; and the middle of a shape is filled, or there is nothing
        let (first, second) = ((31, 22), (31, 66));
        assert_eq!((d.at(first), d.at(second)), (page_, on));
        assert_eq!((d.tap(200, 22), d.at(first)), (vec![Bit(0)], on));
        assert_eq!((d.tap(25, 22), d.at(first)), (vec![Bit(0)], page_));
        // of circles one is on: its edge has grown, and its middle stays as it was
        let edge = |d: &Desk| [122, 166].map(|y| d.at((25, y)) == on);
        assert_eq!((edge(&d), d.at((31, 166))), ([false, true], page_));
        assert_eq!((d.tap(200, 122), edge(&d)), (vec![One(0)], [true, false]));
        // side by side, alike in width: only the ground of the one that is chosen is filled
        let part = |d: &Desk| [28, 136, 240].map(|x| d.at((x, 220)));
        assert_eq!((d.tap(300, 220), part(&d)), (vec![One(2)], [well, well, on]));
        assert_eq!((d.tap(40, 220), part(&d)), (vec![One(0)], [on, well, well]));
        assert_eq!((d.tap(38, 318), d.at((28, 318))), (vec![Bit(0)], on));
        // as wide as its words, and beside them is the page
        assert_eq!([75, 312].map(|x| d.at((x, 306))), [page_; 2]);
        // a knob goes to the side of what is filled
        let knob = |d: &Desk| [309, 327].map(|x| d.at((x, 422)));
        assert_eq!(knob(&d), [on, card]);
        assert_eq!((d.tap(60, 422), knob(&d)[0]), (vec![Bit(0)], card));
        assert_eq!((d.tap(40, 622), d.tap(136, 622), d.tap(40, 722)), (vec![Less], vec![More], vec![Press]));
    }
}
/// The least and the most are at the ends, everything between is reached, and the knob is where the finger is.
#[test]
fn a_finger_sets_what_is_under_it() {
    for dp in [256, 300, 512, 717] {
        let mut d = Desk::new(page(), dp);
        assert_eq!((d.tap(22, 522), d.tap(338, 522), d.tap(180, 522)), (vec![Size(10)], vec![Size(60)], vec![Size(35)]));
        // the finger may leave the line, and it goes on past its end
        assert_eq!(d.way(&[(180, 522), (200, 524), (260, 700), (359, 40)]).last(), Some(&Size(60)));
        assert_eq!(d.way(&[(180, 522), (150, 520), (0, 520)]).last(), Some(&Size(10)));
        let all = d.way(&(20..=340).map(|x| (x, 522)).collect::<Vec<_>>());
        assert_eq!(all, (all.len() as i32 - 1..).take(0).chain(match all[0] { Size(n) => n, _ => panic!() }..=60).map(Size).collect::<Vec<_>>());
        for x in (31..=329).step_by(7) { d.tap(x, 522); assert_eq!(d.at((x, 522)), role(Role::Accent), "the knob is not at {x}"); assert_ne!(d.at((x, 514)), role(Role::Page), "the knob is not at {x}") }
    }
}
/// Up and down the finger means the page, whatever it came down on; and what was taken away sends nothing more.
#[test]
fn the_page_goes_on_under_a_line() {
    let mut d = Desk::new(page(), 256);
    d.w.resize(Env { w: W, h: 700, ..Env::EMPTY });
    d.rest();
    let before = d.at((31, 66));
    assert_eq!(d.way(&[(100, 522), (104, 480), (240, 440), (240, 440), (240, 440)]), []);
    assert_ne!(d.at((31, 66)), before, "the page has not moved");
    let mut d = Desk::new(page(), 256);
    d.finger(Touch::Down, (100, 522));
    d.finger(Touch::Move, (140, 522));
    d.finger(Touch::Cancel, (140, 522));
    d.finger(Touch::Move, (300, 522));
    d.rest();
    assert_eq!(d.w.change(|p| p.said.len()), 1);
}
/// A mouse has no page to move: it takes the line whichever way it goes, and the other button of it does nothing.
#[test]
fn a_mouse_takes_the_line_at_once() {
    let mut d = Desk::new(page(), 256);
    for (t, p) in [(Touch::Press(false), (100, 522)), (Touch::Move, (101, 560)), (Touch::Move, (338, 560)), (Touch::Up, (338, 560))] { d.finger(t, p) }
    assert_eq!(d.w.change(|p| std::mem::take(&mut p.said)).last(), Some(&Size(60)));
    d.finger(Touch::Menu, (100, 522));
    assert_eq!(d.w.change(|p| p.said.len()), 0);
}
/// The same picture as of a field with these words in it.
#[test]
fn a_list_says_what_is_chosen() {
    struct Plain(&'static str);
    impl App for Plain {
        type Msg = Msg;
        fn look() -> &'static Look { look() }
        fn screen(u: &mut Build<Plain, (), Msg>) { u.col(|u| { form::opens(u, |_, _| false, Press, |u| { u.text(|p, _, t| { t.str(p.0); }).font(16, 22).wide(Fill); }, |_| {}); }).pad(0, 20, 0, 20); }
        fn update(&mut self, _: Msg) {}
    }
    let field = |s: &'static str| { let mut w = Window::new(Plain(s)); w.resize(Env { w: W, h: 44, ..Env::EMPTY }); w.frame(0); (0..44).flat_map(|y| Live::picture(&w).line(y)).collect::<Vec<_>>() };
    let mut d = Desk::new(page(), 256);
    let line = |d: &Desk, y: i32| (y..y + 44).flat_map(|y| Live::picture(&d.w).line(y)).collect::<Vec<_>>();
    let is = |d: &Desk, y, s| assert!(line(d, y) == field(s), "the field does not say `{s}`");
    is(&d, 800, "two and more");
    is(&d, 844, "two and more");
    // the list opens under it, a tap in it chooses, and it is the app that closes it
    assert_eq!(d.tap(100, 822), [Open(false)]);
    assert_eq!(d.at((300, 922)), role(Role::Mark));
    assert_eq!(d.tap(100, 964), [One(2)]);
    is(&d, 800, "three");
    // of a list of many it does not, and the field says what is so far
    for (bits, says) in [(vec![0], "one, two and more"), (vec![0, 1], "nothing"), (vec![2, 1, 0], "one, two and more, three")] {
        assert_eq!(d.tap(100, 866), [Open(true)]);
        for b in bits { assert_eq!(d.tap(100, 920 + 44 * b as i32), [Bit(b)]) }
        assert_eq!(d.tap(100, 866), [Open(true)]);
        is(&d, 844, says);
    }
}
/// A shape that a row of a list has: it is asked for its value, and is the same one.
#[test]
fn on_and_off_are_never_alike() {
    for shape in [form::square, form::circle, form::knob] {
        let look = |v: i32| { let d = carb::Drawing::new(look(), false, 44, 26, |r, c| { c.fill(r, Role::Page); shape(v, Rect { w: 26, ..r }, c) }); d.px().to_vec() };
        let [off, half, on] = [0, 512, 1024].map(look);
        assert!(off != half && half != on && on != off, "nothing moves");
    }
}
#[test]
fn every_word_has_its_place() {
    all(200, |k| for open in [None, Some(false), Some(true)] { for more in [0, 77, 256] {
        let dp = 128 + k as u16 * 4;
        let mut w = Window::new(Page { open, bits: 7, ..page() });
        w.resize(Env { w: 340 * dp as i32 / 256 + 1, h: 640 * dp as i32 / 256, dp, sp: dp + (dp as u32 * more / 256) as u16, still: true, ..Env::EMPTY });
        w.frame(0);
        assert!(w.squeezed().is_empty(), "at {dp} and {more}: {:?}", w.squeezed());
    } });
}
#[test]
fn it_lasts() { all(4, |seed| lasts(page, seed)); }
#[test]
fn the_laws_hold() {
    let seen = all(seeds(), |seed| hold(page, |p, r| match r.below(4) { 0 => p.bits = r.below(8) as u8, 1 => p.one = r.below(4) as u8, 2 => p.open = [None, Some(true), Some(false)][r.below(3) as usize], _ => p.size = r.below(99) as i32 }, seed, 300)).into_iter().reduce(|a, b| a + b).unwrap_or_default();
    assert!(seen.painted > 1000 && seen.presses > 100 && seen.moving > 1000, "a law had no case: {seen:?}");
}
#[test]
fn the_end_does_not_depend_on_the_refresh_rate() { all(16, |seed| same_at_any_rate(page, seed)); }

/// Of a button that is wider than its words, both sides are alike.
#[test]
fn words_stand_in_the_middle_of_a_button() {
    struct Wide;
    impl App for Wide {
        type Msg = ();
        fn look() -> &'static Look { look() }
        fn screen(u: &mut Build<Self, (), ()>) { form::button(u, |_, _, t| { t.str("HOH"); }, ()).size(Fill, Fill); }
        fn update(&mut self, _: ()) {}
    }
    let mut w = Window::new(Wide);
    w.resize(Env { w: 300, h: 200, still: true, ..Env::EMPTY });
    w.frame(0);
    let mut px = vec![0; 300 * 200];
    w.repaint(&mut px, Rect::new(0, 0, 300, 200));
    let ink = |x: usize, y: usize| px[y * 300 + x] != px[100 * 300 + 40];
    let (across, down): (Vec<usize>, Vec<usize>) = ((30..270).filter(|x| (60..140).any(|y| ink(*x, y))).collect(), (30..170).filter(|y| (60..240).any(|x| ink(x, *y))).collect());
    let off = |v: &[usize], all: usize| v[0].abs_diff(all - 1 - v[v.len() - 1]);
    assert!(across.len() > 20 && off(&across, 300) <= 2 && off(&down, 200) <= 10, "{across:?} {down:?}");
}
