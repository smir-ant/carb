//! What a page hides is not there: nobody asks it, nothing in it moves, and it is back the moment the page begins to leave.
use carb::{App, Build, Edge, Env, Hold, Key, Len, Live, Look, Role, Touch, Window};
use carb_laws::{Lines as _, look::look};
use std::cell::Cell;

#[derive(Default)]
struct Two { page: bool, /** these are no pages, and hide as much as they do */ over: bool, frost: bool, glass: bool, half: bool, theme: bool, /** how often what lies below was asked */ asked: Cell<u32> }
#[derive(Clone, Copy, PartialEq)]
enum Msg { Close, Below }
impl App for Two {
    type Msg = Msg;
    fn look() -> &'static Look { look() }
    fn screen(u: &mut Build<Self, (), Msg>) {
        u.stack(|u| {
            u.scroll(|u| { u.col(|u| {
                u.text(|s, _, t| { s.asked.set(s.asked.get() + 1); t.str("below"); }).wide(Len::Fill).tap(Msg::Below);
                u.turn(40, 40, 1000, |v, r, c| c.round(r, r.w * v / 1024, 0, Role::Accent));
                u.space().high(2000);
            }); });
            u.page(|s, _| s.page, Msg::Close, |u| { u.text(|_, _, t| { t.str("page"); }); });
            u.slide(Edge::Right, |s, _| s.over, |u| {
                u.stack(|u| { u.when(|s, _| s.half, |u| { u.text(|_, _, t| { t.str("half"); }); }); }).full().bg_by(|s, _| if s.glass { Role::Glass } else { Role::Card });
            });
            u.slide(Edge::Right, |s, _| s.frost, |u| { u.space().full().bg(Role::Glass).blur(10); });
        }).full();
    }
    fn update(&mut self, m: Msg) { match m { Msg::Close => self.page = false, Msg::Below => self.theme = true } }
    fn dark(&mut self, _: bool) -> bool { self.theme }
}
fn window() -> Window<Two> {
    let mut w = Window::new(Two::default());
    w.resize(Env { w: 360, h: 640, ..Env::EMPTY });
    w.frame(0);
    w
}
/// So often it was asked in the frame at `t`, and whether another frame is due.
fn frame(w: &mut Window<Two>, t: u32) -> (u32, bool) { w.app().asked.set(0); let again = w.frame(t).again; (w.app().asked.get(), again) }

#[test]
fn what_a_page_hides_sleeps() {
    let mut w = window();
    assert_eq!(frame(&mut w, 16), (1, true), "it turns while it is seen");
    w.change(|s| s.over = true);
    let mut t = 100;
    while frame(&mut w, t).1 { t += 10; assert!(t < 1000, "below a page something still asks for frames") }
    assert!(t > 150, "it came at once");
    assert_eq!(frame(&mut w, t + 10), (0, false), "below a page somebody was asked");
    // a change of the page itself does not wake what is below it, and glass does: it is seen through that
    w.change(|s| s.half = true);
    assert_eq!(frame(&mut w, t + 500), (0, false));
    w.change(|s| s.glass = true);
    assert!(frame(&mut w, t + 600).0 > 0 && frame(&mut w, t + 700) == (1, true), "what glass covers was not there");
    w.change(|s| s.glass = false);
    while frame(&mut w, t + 800).1 { t += 10; assert!(t < 3000) }
    // frosted glass is seen through as well
    w.change(|s| (s.over, s.frost) = (false, true));
    for _ in 0..200 { t += 10; w.frame(t + 900); }
    assert_eq!(frame(&mut w, t + 900).0, 1, "what frost covers was not there");
    w.change(|s| (s.over, s.frost) = (true, false));
    while frame(&mut w, t + 900).1 { t += 10; assert!(t < 9000) }
    // the frame in which it moves has all that it uncovers
    w.change(|s| s.over = false);
    frame(&mut w, t + 1000);
    let there = |w: &Window<Two>| Live::picture(w).line(10).iter().take(4).copied().collect::<Vec<_>>();
    frame(&mut w, t + 1080);
    let left = there(&w);
    while frame(&mut w, t + 1100) != (1, true) || t < 5000 { t += 10; assert!(t < 9000, "it does not come back") }
    assert_eq!(left, there(&w), "behind a page that leaves there was a hole");
}
/// A page closes by the key of that name and by nothing else, and lets nothing through; without one that key is the system's.
#[test]
fn back_closes_a_page() {
    let mut w = window();
    assert!(!w.holds_back(), "there is no page, and Back is taken");
    w.change(|s| s.page = true);
    for t in (0..600).step_by(10) { w.frame(t); for d in [Touch::Down, Touch::Up] { w.touch(d, 0, 8, 8, t); } }
    assert!(w.app().page, "a finger on a page that comes has closed it");
    assert!(!w.app().theme, "a page comes, and what lies below it still answers");
    for (x, y) in [(8, 8), (200, 300), (350, 630)] { for t in [Touch::Down, Touch::Up] { w.touch(t, 0, x, y, 600); } }
    assert!(w.app().page && !w.app().theme, "a finger on a page has done what it does below it, or has closed it");
    assert!(w.holds_back(), "Back leaves the app, and a page is open");
    w.key(Key::Back, Hold::default());
    assert!(!w.app().page, "Back does not close a page");
    for t in (600..1200).step_by(10) { w.frame(t); }
    assert!(!w.holds_back());
}
