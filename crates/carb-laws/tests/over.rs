//! Menus and things that are carried, from outside: a small app and its window.
use carb::{Act, Acts, App, Build, Drawing, Env, Hold, Key, Len, Live, Look, Rect, Role, Touch, Window};
use carb_laws::Lines as _;
use carb_laws::{all, hold, lasts, look::{look, word}, seeds};
use Msg::*;

/// What was asked for, in order.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Msg { Card(u8), Sort(u8, u8, bool), Bin(u8), First(u8), Away(u8), Button, Row, Pressed, Rested, Words(usize, usize) }
struct Shelf { cards: Vec<u8>, said: Vec<Msg>, text: String, /** its menu has no line */ plain: bool }
fn shelf() -> Shelf { Shelf { cards: (0..12).collect(), said: Vec::new(), text: "one two".into(), plain: false } }
/// How high a card is, the shelf, and where what is below it begins.
const CARD: i32 = 48;
const SHELF: i32 = 4 * CARD;
const BIN: P = (60, SHELF + 24);
const BUTTON: P = (260, SHELF + 24);
const ROW: P = (60, SHELF + 72);
const FIELD: P = (22, SHELF + 106);
impl Acts for Shelf { fn word(&self, a: Act) -> &'static str { word(a) } }
impl App for Shelf {
    type Msg = Msg;
    fn look() -> &'static Look { look() }
    fn screen(u: &mut Build<Self, (), Msg>) {
        u.col(|u| {
            u.stack(|u| { u.list(|s, _| s.cards.len() as u32, |s, _, i| s.cards.get(i as usize).copied().unwrap_or(99), |u| {
                u.row(|u| { u.text(|_, c, t| { t.str("card ").num(c as u32); }).wide(Len::Fill); u.text(|_, _, t| { t.str("~"); }); }).wide(Len::Fill).high(CARD as i16).tap_with(Card).carry_with(Card)
                    .sorts(|to, m, after| if let Card(c) = m { Some(Sort(c, to, after)) } else { None })
                    .menu(|s, c, m| { if s.cards.first() != Some(&c) { m.item("first", First(c)); }
                        if !s.plain { m.line(); }
                        m.item("away", Away(c)); });
            }); }).high(SHELF as i16);
            u.row(|u| {
                u.text(|_, _, t| { t.str("bin"); }).wide(Len::Dp(180)).high(48).takes(|_, m| if let Card(c) = m && c % 2 == 0 { Some(Bin(c)) } else { None });
                u.text(|_, _, t| { t.str("button"); }).wide(Len::Fill).high(48).tap(Button);
            });
            // it has no menu: a finger that rests on it and does not go away means what it says
            u.text(|_, _, t| { t.str("row"); }).wide(Len::Fill).high(48).tap(Pressed).hold(Rested).carry(Row);
            u.write(|s, _, t| { t.str(&s.text); }, |s, t| s.text = t).wide(Len::Fill).high(48).menu(|s, _, m| { let (a, b) = m.picked(); if !s.text.is_empty() { m.item("loud", Words(a, b)); } });
        });
    }
    fn update(&mut self, m: Msg) {
        self.said.push(m);
        match m {
            Sort(a, b, after) if a != b => { self.cards.retain(|c| *c != a); let i = self.cards.iter().position(|c| *c == b).expect("it was there"); self.cards.insert(i + after as usize, a) }
            First(a) => { self.cards.retain(|c| *c != a); self.cards.insert(0, a) }
            Away(a) | Bin(a) => self.cards.retain(|c| *c != a),
            _ => {}
        }
    }
}
type P = (i32, i32);
struct Desk { w: Window<Shelf>, now: u32, rate: u32, mouse: bool }
impl Desk {
    fn new(rate: u32, mouse: bool) -> Desk {
        let mut d = Desk { w: Window::new(shelf()), now: 0, rate, mouse };
        d.w.resize(Env { w: 360, h: 640, still: true, ..Env::EMPTY });
        d.w.frame(0);
        d
    }
    fn wait(&mut self, ms: u32) { let end = self.now + ms; while self.now / self.rate < end / self.rate { self.now = (self.now / self.rate + 1) * self.rate; self.w.frame(self.now); } self.now = end }
    fn does(&mut self, t: Touch, p: P) { self.w.touch(t, 0, p.0, p.1, self.now) }
    fn tap(&mut self, p: P) { self.does(if self.mouse { Touch::Press(false) } else { Touch::Down }, p); self.wait(30); self.does(Touch::Up, p); self.wait(30) }
    /// A finger rests until it has the thing; a mouse pulls it.
    fn takes(&mut self, p: P) { self.does(if self.mouse { Touch::Press(false) } else { Touch::Down }, p); self.wait(if self.mouse { 20 } else { 600 }) }
    fn leads(&mut self, a: P, b: P) { for i in 1..=8 { self.does(Touch::Move, (a.0 + (b.0 - a.0) * i / 8, a.1 + (b.1 - a.1) * i / 8)); self.wait(9) } }
    fn carries(&mut self, a: P, b: P) { self.takes(a); self.leads(a, b); assert!(self.w.has_over(), "nothing is carried"); self.does(Touch::Up, b); self.wait(100) }
    /// The menu of what is there.
    fn asks(&mut self, p: P) { if self.mouse { self.does(Touch::Menu, p) } else { self.takes(p); self.does(Touch::Up, p) } self.wait(30) }
    fn key(&mut self, k: Key) { self.w.key(k, Hold::default()); self.wait(30) }
    fn said(&mut self) -> Vec<Msg> { self.w.change(|s| std::mem::take(&mut s.said)) }
    fn cards(&self) -> &[u8] { &self.w.app().cards }
}
fn mid(r: Rect) -> P { (r.x + r.w / 2, r.y + r.h / 2) }
/// The middle of the card at this place of the shelf, or a little above it or below.
fn card(i: i32, by: i32) -> P { (100, CARD * i + CARD / 2 + by) }
fn every(f: fn(Desk)) { for rate in [1, 16, 100] { for mouse in [false, true] { f(Desk::new(rate, mouse)) } } }

#[test]
fn a_menu_says_what_is_true_and_does_what_is_pressed() {
    every(|mut d| {
        d.asks(card(2, 0));
        let words = d.w.menu();
        assert_eq!((words.len(), d.said()), (2, vec![]), "the menu of a card");
        // a line where another kind of things begins, and none where it does not
        for plain in [false, true, false] {
            d.w.change(|s| s.plain = plain);
            d.wait(100);
            let (p, r) = (Live::picture(&d.w), d.w.menu()[1].1);
            assert_eq!(p.line(r.y)[mid(r).0 as usize] != p.line(r.y - 3)[mid(r).0 as usize], !plain, "a line before the second word: {}", !plain);
        }
        d.tap(mid(words[0].1));
        assert_eq!((d.said(), d.w.has_over()), (vec![First(2)], false), "a word is pressed");
        // now it is the first one, and that word has no sense any more
        d.asks(card(0, 0));
        assert_eq!(d.w.menu().len(), 1, "what makes no sense is not offered");
        d.tap(mid(d.w.menu()[0].1));
        assert_eq!((d.said(), d.cards()[0]), (vec![Away(2)], 0));
        // what a word means may change under the finger: then nobody has asked for it
        d.asks(card(1, 0));
        let at = mid(d.w.menu()[0].1);
        d.does(Touch::Down, at);
        d.w.change(|s| s.cards.rotate_left(1));
        d.wait(30);
        d.does(Touch::Up, at);
        assert_eq!(d.said(), vec![], "the word under the finger has become another one");
        // and what it speaks of may go away
        d.w.change(|s| s.cards.clear());
        d.wait(100);
        assert!(!d.w.has_over(), "the menu of what is not there");
    });
}
#[test]
fn beside_a_menu_a_press_only_closes_it() {
    every(|mut d| {
        d.asks(card(0, 0));
        d.tap(BUTTON);
        assert_eq!((d.said(), d.w.has_over()), (vec![], false), "beside a menu");
        // and while it is still down there, no other one means anything
        d.asks(card(0, 0));
        d.does(if d.mouse { Touch::Press(false) } else { Touch::Down }, BUTTON);
        for t in [Touch::Down, Touch::Up] { d.wait(30); d.w.touch(t, 1, BUTTON.0, BUTTON.1, d.now) }
        d.does(Touch::Up, BUTTON);
        assert_eq!((d.said(), d.w.has_over()), (vec![], false), "another finger beside the one that sent the menu away");
        d.tap(BUTTON);
        assert_eq!(d.said(), vec![Button]);
        d.asks(card(0, 0));
        assert!(d.w.holds_back());
        d.key(Key::Back);
        assert_eq!((d.said(), d.w.has_over()), (vec![], false), "a way back");
        d.asks(card(3, 0));
        for k in [Key::Down, Key::Down, Key::Down, Key::Up, Key::Enter] { d.key(k) }
        assert_eq!((d.said(), d.w.has_over()), (vec![Away(3)], false), "by the arrows, round and back");
    });
}
#[test]
fn what_is_carried_goes_where_it_is_shown() {
    every(|mut d| {
        d.carries(card(0, 0), card(2, -9));
        assert_eq!(d.said(), vec![Sort(0, 2, false)], "over the upper half");
        d.carries(card(0, 0), card(2, 9));
        assert_eq!(d.said(), vec![Sort(1, 2, true)], "over the lower half");
        assert_eq!(d.cards()[..4], [0, 2, 1, 3]);
        d.carries(card(0, 0), BIN);
        assert_eq!(d.said(), vec![Bin(0)], "a place that wants it, {} ms, {}", d.rate, d.mouse);
        for (to, what) in [(BIN, "a place that does not want it"), (BUTTON, "a place that takes nothing"), (card(1, 20), "itself")] { d.carries(card(1, 0), to); assert_eq!(d.said(), vec![], "{what}") }
        d.carries(ROW, card(1, 0));
        assert_eq!(d.said(), vec![], "a shelf is asked what it takes");
        for off in [Touch::Cancel, Touch::Menu] {
            d.takes(card(0, 0));
            d.leads(card(0, 0), BIN);
            if off == Touch::Cancel { d.does(off, BIN) } else { d.key(Key::Back) }
            assert_eq!((d.said(), d.w.has_over()), (vec![], false), "taken away");
            d.does(Touch::Up, BIN);
            assert_eq!(d.said(), vec![]);
        }
    });
}
/// There are screens of 8000 points and more.
#[test]
fn on_a_wide_screen_all_of_it_is_carried() {
    let mut d = Desk::new(16, true);
    d.w.resize(Env { w: 8000, ..d.w.env() });
    d.wait(100);
    let (at, now) = (Rect::new(0, 2 * CARD + 20, 8000, 20), d.now);
    let was = d.w.frame(now).screen.part(at);
    d.takes(card(0, 0));
    d.leads(card(0, 0), card(2, 9));
    let (now, mut last) = (d.now, 0);
    for (i, (a, b)) in d.w.frame(now).screen.part(at).iter().zip(&was).enumerate() { if a != b { last = last.max(i % 8000) } }
    assert!(d.w.has_over() && last > 7900, "it is carried, and seen up to {last}");
}
/// A finger that has taken a thing and lets it go at once meant what the thing has for a finger that rests.
#[test]
fn let_go_where_it_was_it_was_not_carried() {
    let mut d = Desk::new(16, false);
    let letters = d.w.letters().0;
    d.takes(ROW);
    assert_eq!((d.said(), d.w.has_over()), (vec![], true));
    assert!(letters > 0 && d.w.letters().0 >= letters, "the letters drawn before are forgotten when a thing is taken");
    d.does(Touch::Up, ROW);
    assert_eq!((d.said(), d.w.has_over()), (vec![Rested], false));
}
#[test]
fn near_an_edge_the_list_goes_on() {
    for mouse in [false, true] {
        // at any rate it goes as far
        let far = [4, 16, 50].map(|rate| {
            let mut d = Desk::new(rate, mouse);
            let edge = (100, SHELF - 6);
            d.takes(card(0, 0));
            d.leads(card(0, 0), edge);
            d.wait(1200);
            d.does(Touch::Up, edge);
            let Some(Sort(0, to, _)) = d.said().first().copied() else { panic!("it was put nowhere") };
            assert!(to > 5, "the list stands: {to}");
            to
        });
        assert!(far.iter().all(|f| f.abs_diff(far[0]) <= 1), "{far:?}");
    }
}
/// At the end of the list nothing goes on, and nothing asks for more pictures.
#[test]
fn at_its_end_it_rests() {
    let mut d = Desk::new(16, false);
    let edge = (100, SHELF - 6);
    d.takes(card(0, 0));
    d.leads(card(0, 0), edge);
    assert!(d.w.frame(d.now).again);
    d.wait(9000);
    assert!(d.w.has_over() && !d.w.frame(d.now).again, "the list is at its end, and it goes on for ever");
    // back at the other edge it goes on
    let edge = (100, 6);
    d.leads((100, SHELF - 6), edge);
    assert!(d.w.frame(d.now).again);
    d.wait(9000);
    assert!(!d.w.frame(d.now).again);
    d.leads(edge, card(1, 10));
    d.does(Touch::Up, card(1, 10));
    assert_eq!(d.said(), [Sort(0, 1, true)]);
}
/// Cards of one colour each, to be carried among each other and to a round place.
struct Cards(Option<(u32, u32, bool)>, /** something of 40 above them */ bool);
impl App for Cards {
    type Msg = (u32, u32, bool);
    fn look() -> &'static Look { look() }
    fn screen(u: &mut Build<Self, (), Self::Msg>) {
        u.col(|u| {
            u.when(|s, _| s.1, |u| { u.space().high(HEAD as i16); });
            u.list(|_, _| 400, |_, _, i| i, |u| { u.draw(0, CARD as i16, |_, c| c, |c, r, to| to.fill(r.inset(4), Role::Own(c))).wide(Len::Fill).radius(9).carry_with(|c| (c, c, false)).sorts(|to, m, after| Some((m.0, to, after))); }).size(Len::Fill, Len::Dp(600));
            u.draw(200, 60, |_, _| 0u32, |_, _, _| {}).radius(20).takes(|_, m| Some((m.0, 999, false)));
        });
    }
    fn update(&mut self, m: Self::Msg) { self.0 = Some(m) }
}
const HEAD: i32 = 40;
fn cards(head: bool) -> Window<Cards> {
    let mut w = Window::new(Cards(None, head));
    w.resize(Env { w: 200, h: 700 + if head { HEAD } else { 0 }, still: true, ..Env::EMPTY });
    // to its middle
    for _ in 0..20 { w.wheel(100, 300, (0, 480 << 8), false); w.frame(0); }
    w
}
/// How far down the list is, to the pixel: said by a card in its middle.
fn gone(w: &Window<Cards>) -> i32 {
    let p = Live::picture(w);
    let page = u32::from_le_bytes((look().light)(Role::Page));
    let at = |y: i32| p.line(y)[100];
    let top = (300..).find(|y| at(*y) != page && at(y - 1) == page).expect("a card") - 4;
    let c = (0..400).find(|c| u32::from_le_bytes((look().light)(Role::Own(*c))) == at(top + 5)).expect("its colour");
    c as i32 * CARD - top
}
/// The nearer to an edge, the faster: at the edge itself fourteen times the way to it in a second, where it begins two times; and who only
/// passes by moves nothing.
#[test]
fn the_nearer_to_an_edge_the_faster() {
    for (low, head) in [(false, false), (true, false), (false, true), (true, true)] { for far in [0, 7, 28, 41, 55, 56, 90] {
        let mut w = cards(head);
        let from = gone(&w);
        w.touch(Touch::Press(false), 0, 100, 300, 0);
        let y = if low { 599 - far } else { far } + if head { HEAD } else { 0 };
        for i in 1..=4 { w.touch(Touch::Move, 0, 100, 300 + (y - 300) * i / 4, i as u32 * 5); w.frame(i as u32 * 5); }
        // it has been there for a moment
        for t in 2..13 { w.frame(t * 16); }
        assert_eq!(gone(&w), from, "{far} from the edge, and it passes by only");
        for t in 13..=76 { w.frame(t * 16); }
        let is = (gone(&w) - from) * if low { 1 } else { -1 };
        let far = far + low as i32;
        let want = if far >= 56 { 0 } else { (56 - far + 9) * 100 / 8 };
        assert!((is - want).abs() <= want / 30 + 2, "{far} from the {} edge it goes {is} in a second and not {want}", if low { "lower" } else { "upper" });
    } }
}
/// The finger that carries is the only one: what others do beside it changes nothing. It ends when that one lets go, or when the system
/// takes all of them away.
#[test]
fn one_finger_carries() {
    for ends in [Some(false), Some(true), None] {
        let mut w = cards(false);
        w.touch(Touch::Down, 5, 100, 300, 0);
        for t in 1..40 { w.frame(t * 16); }
        w.touch(Touch::Move, 5, 100, 420, 640);
        w.frame(640);
        let all = |w: &Window<Cards>| (0..700).flat_map(|y| Live::picture(w).line(y).to_vec()).collect::<Vec<_>>();
        let was = all(&w);
        for id in [0, 3, 7] { for (i, t) in [Touch::Down, Touch::Move, Touch::Up, Touch::Down, Touch::Cancel].into_iter().enumerate() {
            w.touch(t, id, 40, 180 + 30 * i as i32, 650);
            w.frame(656);
            assert!(w.has_over() && w.app().0.is_none() && all(&w) == was, "{t:?} of the finger {id}")
        } }
        match ends { Some(up) => w.touch(if up { Touch::Up } else { Touch::Cancel }, 5, 100, 420, 660), None => w.touch(Touch::Cancel, -1, 0, 0, 660) };
        w.frame(672);
        assert_eq!((w.has_over(), w.app().0.is_some()), (false, ends == Some(true)));
    }
}
/// A hand is never quite still: only what goes further than eight units, whichever way, is carried.
#[test]
fn a_little_way_is_none() {
    for far in [3, 8, 9, 30] { for (x, y) in [(far, 1), (-far, 1), (far, -1), (0, far), (0, -far), (far, far), (-far, -far)] {
        let mut w = cards(false);
        // from the very edge of a card, so that it is over another one at once
        let from = CARD * 6 - (y > 0) as i32;
        w.touch(Touch::Down, 0, 100, from, 0);
        for t in 1..40 { w.frame(t * 16); }
        w.touch(Touch::Move, 0, 100 + x, from + y, 640);
        w.frame(640);
        w.touch(Touch::Up, 0, 100 + x, from + y, 650);
        assert_eq!(w.app().0.is_some(), far > 8, "{x} and {y}");
    } }
    // and a list does not run away under a finger that rests beside its edge
    for y in [10, 590] {
        let mut w = cards(false);
        let was = gone(&w);
        w.touch(Touch::Down, 0, 100, y, 0);
        for t in 1..100 { w.frame(t * 16); }
        assert!(w.has_over() && gone(&w) == was);
    }
}
/// What is carried is seen a little through, with an edge around it, and where it would go stands a line, or a border around what takes it.
#[test]
fn what_is_carried_is_seen_with_its_goal() {
    for to in [(130, 200), (60, 290), (100, 312), (90, 420), (100, 630)] {
        let mut w = cards(false);
        let (from, first) = ((100, 300), gone(&w) / CARD);
        assert_eq!(first * CARD, gone(&w));
        w.touch(Touch::Press(false), 0, from.0, from.1, 0);
        for i in 1..=4 { w.touch(Touch::Move, 0, from.0 + (to.0 - from.0) * i / 4, from.1 + (to.1 - from.1) * i / 4, i as u32 * 5); w.frame(i as u32 * 5); }
        assert!(w.has_over());
        // the card it was taken from, and the one it is over
        let (mine, over) = (from.1 / CARD, to.1 / CARD);
        let want = Drawing::new(look(), false, 200, 700, |all, c| {
            c.fill(all, Role::Page);
            c.within(Rect::new(0, 0, 200, 600), |c| for i in 0..13 { c.fill(Rect::new(0, i * CARD, 200, CARD).inset(4), Role::Own((first + i) as u32)) });
            let r = Rect::new(to.0 - from.0, to.1 - (from.1 - mine * CARD), 200, CARD);
            c.shape(r.inset(-1), 10, 1, Role::Dim, 512);
            c.shape(r.inset(4), 0, 0, Role::Own((first + mine) as u32), 1024 * 225 / 255);
            if to.1 > 600 { c.round(Rect::new(0, 600, 200, 60), 20, 2, Role::Accent) }
            else if over != mine { c.round(Rect::new(0, over * CARD + if to.1 % CARD >= CARD / 2 { CARD } else { 0 } - 1, 200, 3), 3, 0, Role::Accent) }
        });
        let is = Live::picture(&w);
        for y in 0..700 { for (x, (is, want)) in is.line(y).iter().zip(&want.px()[y as usize * 200..]).enumerate() {
            assert!(is.to_le_bytes().iter().zip(want.to_le_bytes()).all(|(a, b)| a.abs_diff(b) <= 1), "carried to {to:?}, at {x} {y}: {:?} and not {:?}", is.to_le_bytes(), want.to_le_bytes())
        } }
        w.touch(Touch::Up, 0, to.0, to.1, 30);
    }
}
#[test]
fn a_field_offers_the_words_of_the_app_as_well() {
    let mut d = Desk::new(16, false);
    d.tap(FIELD);
    d.tap(FIELD);
    let words = d.w.menu();
    assert_eq!(words.len(), 5, "cut, copy, put, all and the word of the app");
    d.tap(mid(words[4].1));
    assert_eq!((d.said(), d.w.menu().len()), (vec![Words(0, 3)], 0), "with what is selected");
}
/// What the sign of the mouse says: a hand over whatever a press is for, a line over what is written, and an arrow over the rest.
#[test]
fn the_mouse_says_what_a_press_is_for() {
    let mut d = Desk::new(16, true);
    let over = |d: &mut Desk, p: P| { d.w.mouse(Some(p)); d.wait(30); d.w.over() };
    for (p, what, is) in [(BIN, "what only takes a card", 0), (BUTTON, "a button", 2), (ROW, "a row", 2), (card(1, 0), "a card in a list", 2), (FIELD, "a field", 1), ((180, 630), "nothing", 0)] { assert_eq!(over(&mut d, p), is, "over {what}") }
    // as long as the button is down it stays what it was, wherever the mouse goes
    over(&mut d, BUTTON);
    d.does(Touch::Press(false), BUTTON);
    for p in [BUTTON, FIELD, BIN] { d.does(Touch::Move, p); assert_eq!(over(&mut d, p), 2, "a button is held") }
    d.does(Touch::Up, BIN);
    assert_eq!(over(&mut d, BIN), 0, "and let go");
    // a menu: its words, and what is behind it only closes it
    d.asks(card(1, 0));
    let word = mid(d.w.menu()[0].1);
    assert_eq!((over(&mut d, word), over(&mut d, BUTTON)), (2, 0), "over a word of a menu, and beside it");
    d.key(Key::Back);
    assert_eq!(over(&mut d, BUTTON), 2, "the menu is closed");
    d.w.mouse(None);
    d.wait(30);
    assert_eq!(d.w.over(), 0, "the mouse is away");
}
/// The other button would open a field and call the keyboard, and it would come while the card is carried.
#[test]
fn a_mouse_that_holds_has_no_other_button() {
    let mut d = Desk::new(16, true);
    d.takes(card(2, 0));
    d.does(Touch::Menu, FIELD);
    d.wait(30);
    assert!(d.w.menu().is_empty() && d.w.writes().is_none(), "one button holds a card, and the other one is heard");
    d.leads(card(2, 0), BIN);
    assert!(d.w.has_over() && !d.w.calls());
    d.does(Touch::Up, BIN);
    assert_eq!(d.said(), [Bin(2)]);
}
#[test]
fn it_lasts() { all(4, |seed| lasts(shelf, seed)); }
#[test]
fn the_laws_hold() {
    let seen = all(seeds(), |seed| hold(shelf, |s, r| { let n = s.cards.len() as u64; if r.below(3) == 0 { s.plain = !s.plain } else if n > 0 && r.below(2) == 0 { s.cards.rotate_left(r.below(n) as usize) } else { *s = shelf() } }, seed, 400)).into_iter().reduce(|a, b| a + b).unwrap_or_default();
    assert!(seen.menus > 999 && seen.carried > 999, "a law had no case: {seen:?}");
    println!("{seen:?}");
}
