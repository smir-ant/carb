//! A window over the page (`sheet`), from outside: what is behind it is dark and answers nothing, whatever comes to it.
use carb_laws::Lines as _;
use carb::{Act, Acts, Align, App, Build, Env, Hold, Key, Live, Look, Rect, Role, Touch, Window};
use carb_laws::{all, hold, lasts, look::{look, word}, same_at_any_rate, seeds};

/// Behind everything a page to scroll, to tap and to write on; over it a window, and over that another one.
#[derive(Default)]
struct Page { open: bool, sure: bool, line: String, name: String, said: Vec<Msg> }
#[derive(Clone, Copy, PartialEq, Debug)]
enum Msg { Open, Close, Ask, No, Row(u8), In }
impl Acts for Page { fn word(&self, a: Act) -> &'static str { word(a) } }
impl App for Page {
    type Msg = Msg;
    fn look() -> &'static Look { look() }
    fn screen(u: &mut Build<Self, (), Msg>) {
        u.scroll(|u| {
            u.write(|p, _, t| { t.str(&p.line); }, |p, t| p.line = t).pad(12, 16, 12, 16).bg(Role::Well);
            row::<0>(u); row::<1>(u); row::<2>(u); row::<3>(u); row::<4>(u); row::<5>(u); row::<6>(u); row::<7>(u); row::<8>(u); row::<9>(u);
        });
        u.sheet(|p, _| p.open, Msg::Close, |u| {
            u.text(|_, _, t| { t.str("a window"); }).pad(20, 20, 20, 20);
            u.write(|p, _, t| { t.str(&p.name); }, |p, t| p.name = t).pad(12, 16, 12, 16).bg(Role::Well);
            u.text(|_, _, t| { t.str("in it"); }).pad(12, 16, 12, 16).tap(Msg::In);
        }).bg(Role::Card).radius(20);
        u.sheet(|p, _| p.sure, Msg::No, |u| { u.text(|_, _, t| { t.str("sure"); }).pad(30, 60, 30, 60); }).bg(Role::Card).align(Align::Center);
    }
    fn update(&mut self, m: Msg) {
        match m { Msg::Open => self.open = true, Msg::Close => self.open = false, Msg::Ask => self.sure = true, Msg::No => self.sure = false, _ => {} }
        self.said.push(m)
    }
}
fn row<const N: u8>(u: &mut Build<Page, (), Msg>) { u.text(|_, _, t| { t.str("row"); }).pad(20, 16, 20, 16).tap(Msg::Row(N)); }

type P = (i32, i32);
const NO: Hold = Hold { shift: false, ctrl: false };
struct Desk { w: Window<Page>, now: u32 }
impl Desk {
    fn new(dark: bool) -> Desk { let mut d = Desk { w: Window::new(Page::default()), now: 0 }; d.w.resize(Env { w: 360, h: 640, dark, ..Env::EMPTY }); d.rest(); d }
    fn rest(&mut self) { for _ in 0..999 { if !self.w.frame(self.now).again { return } self.now += 16 } panic!("it never rests") }
    fn finger(&mut self, t: Touch, p: P) { self.w.touch(t, 0, p.0, p.1, self.now); self.now += 16; self.w.frame(self.now); }
    /// What came of it.
    fn said(&mut self) -> Vec<Msg> { self.rest(); self.w.change(|p| std::mem::take(&mut p.said)) }
    fn tap(&mut self, p: P) -> Vec<Msg> { self.said(); self.now += 1000; self.finger(Touch::Down, p); self.finger(Touch::Up, p); self.said() }
    fn say(&mut self, m: Msg) { self.w.change(|p| p.update(m)); self.said(); }
    fn picture(&mut self) -> Vec<[u8; 4]> { self.rest(); let e = self.w.env(); let mut px = vec![0u32; (e.w * e.h) as usize]; self.w.repaint(&mut px, Rect::new(0, 0, e.w, e.h)); px.iter().map(|p| p.to_le_bytes()).collect() }
}
/// Every eighth point, away from the edges.
fn points() -> impl Iterator<Item = P> { (4..640).step_by(16).flat_map(|y| (4..360).step_by(16).map(move |x| (x, y))) }

#[test]
fn the_page_behind_it_is_dark() {
    for dark in [false, true] {
        let mut d = Desk::new(dark);
        let page = d.picture();
        d.say(Msg::Open);
        let (over, [r, g, b, a]) = (d.picture(), if dark { (look().dark)(Role::Scrim) } else { (look().light)(Role::Scrim) });
        // each point is the page under the veil, or the window: and that is one piece, not at the edges
        let under = |i: usize| page[i].iter().zip([r, g, b]).zip(over[i]).all(|((p, s), o)| ((*p as i32 * (255 - a as i32) + s as i32 * a as i32) / 255 - o as i32).abs() < 4);
        let own: Vec<P> = (0..over.len()).filter(|i| !under(*i)).map(|i| (i as i32 % 360, i as i32 / 360)).collect();
        let (l, t, r, b) = own.iter().fold((360, 640, 0, 0), |(l, t, r, b), (x, y)| (l.min(*x), t.min(*y), r.max(*x), b.max(*y)));
        assert!(a > 60 && l > 8 && t > 100 && r < 352 && b < 540 && own.len() as i32 * 10 > (r - l) * (b - t) * 8, "dark: {dark}, a window at {l} {t} {r} {b}, {} points of it", own.len());
        d.say(Msg::Close);
        assert!(d.picture() == page, "the window has gone, and the page is not as it was");
    }
}
/// However narrow it is said to be.
#[test]
fn a_narrow_window_stands_in_the_middle() {
    struct Narrow;
    impl App for Narrow {
        type Msg = ();
        fn look() -> &'static Look { look() }
        fn screen(u: &mut Build<Self, (), ()>) { u.sheet(|_, _| true, (), |u| { u.space().high(40); }).max_w(100).bg(Role::Card); }
        fn update(&mut self, (): ()) {}
    }
    let mut w = Window::new(Narrow);
    w.resize(Env { w: 361, h: 300, ..Env::EMPTY });
    for t in 0..99 { w.frame(t * 16); }
    let line = w.picture().line(150).to_vec();
    let own: Vec<usize> = (0..361).filter(|x| line[*x] == line[180]).collect();
    let (l, r) = (own[0], own[own.len() - 1]);
    assert!(own.len() == 100 && l.abs_diff(360 - r) < 2, "it is {} wide and stands from {l} to {r} of 361", own.len());
}
/// Over another app nothing of the page is seen, whatever holds the window: one of another colour, with a press on it.
#[test]
fn what_holds_the_window_is_not_seen_over_another_app() {
    #[derive(Default)]
    struct Held;
    impl App for Held {
        type Msg = ();
        fn look() -> &'static Look { look() }
        fn screen(u: &mut Build<Self, (), ()>) { u.stack(|u| { u.sheet(|_, _| true, (), |u| { u.space().wide(carb::Len::Dp(100)).high(100); }).bg(Role::Card); }).bg(Role::Gold).tap(()).full(); }
        fn update(&mut self, (): ()) {}
    }
    for bare in [false, true] {
        let mut w = Window::new(Held);
        w.resize(Env { w: 200, h: 300, bare, ..Env::EMPTY });
        for t in 0..99 { w.frame(t * 16); }
        let a = w.picture().line(5)[5] >> 24;
        assert!(if bare { (1..200).contains(&a) } else { a == 255 }, "over another app: {bare}, and beside the window there is {a} of 255");
    }
}
/// Over another app: there the page would be a stranger.
#[test]
fn without_a_page_there_is_only_the_window() {
    let mut d = Desk::new(false);
    let page = d.picture();
    d.say(Msg::Open);
    let whole = d.picture();
    let e = Env { bare: true, ..d.w.env() };
    d.w.resize(e);
    let own = d.picture();
    // whatever is behind it: our page there gives what a window with the page shows
    let laid = |o: [u8; 4], p: [u8; 4]| [0, 1, 2].map(|i| o[i] as i32 + (p[i] as i32 * (255 - o[3] as i32) + 127) / 255);
    assert!(own.iter().zip(&page).zip(&whole).all(|((o, p), w)| laid(*o, *p).iter().zip(w).all(|(a, b)| (a - *b as i32).abs() < 3)) && own.iter().any(|o| o[3] == 255) && own[0][3] < 200, "it is not the window over what is behind it");
    assert!(d.w.holds_back() && !d.w.gone());
    assert_eq!(d.tap((4, 4)), [Msg::Close]);
    assert!(d.w.gone() && d.picture().iter().all(|p| *p == [0; 4]), "it is closed, and something is left of it");
    // on its way already, it hides nothing that would answer
    for p in points() { assert_eq!(d.tap(p), [], "{p:?}: the page is not seen, and answers"); }
    d.w.wheel(180, 300, (0, 120 << 8), false);
    assert!(d.w.writes().is_none() && !d.w.holds_back() && !d.w.key(Key::Char('a'), NO));
    d.w.change(|p| p.update(Msg::Open));
    d.now += 16;
    d.w.frame(d.now);
    d.w.change(|p| p.update(Msg::Close));
    d.now += 16;
    assert!(d.w.frame(d.now).again && !d.w.gone(), "it goes before it has gone out");
    while !d.w.gone() { assert!(d.w.frame(d.now).again || d.w.gone(), "it has come to rest, and is there"); d.now += 16 }
    let clear = |d: &Desk| (0..640).all(|y| d.w.picture().line(y).iter().all(|p| *p == 0));
    assert!(clear(&d), "it goes, and something of it is still seen");
    d.rest();
    // somebody was writing on the page when it came
    let mut on = Desk::new(false);
    on.tap((180, 20));
    assert!(on.w.writes().is_some());
    on.w.resize(e);
    on.rest();
    assert!(on.w.writes().is_none() && !on.w.key(Key::Char('a'), NO) && on.w.app().line.is_empty(), "the page is not seen, and is written on");
    // the app was not there, and is started for this: it comes as it would to a page
    let mut new = Desk { w: Window::new(open()), now: 0 };
    new.w.resize(e);
    let dark = |d: &mut Desk| { let p = d.w.frame(d.now); (p.screen.line(0)[0] >> 24, p.again) };
    let (first, more) = dark(&mut new);
    new.rest();
    assert!(more && first < 20 && dark(&mut new).0 > 60, "it is there at once: {first}");
    d.w.resize(Env { bare: false, ..e });
    assert!(!d.w.gone() && d.picture() == page, "the page comes back otherwise than it was");
}
#[test]
fn nothing_behind_it_answers() {
    let mut d = Desk::new(false);
    d.say(Msg::Open);
    let (mut beside, mut own) = (0, 0);
    for p in points() {
        match d.tap(p)[..] { [Msg::Close] => { beside += 1; d.say(Msg::Open) } [] => own += 1, [Msg::In] => {} ref m => panic!("{p:?}: {m:?}") }
        // the window is as it was, and so is the page behind it
        assert!(d.w.app().open && d.w.app().line.is_empty());
    }
    assert!(beside > 300 && own > 30, "{beside} beside it, {own} on it where nothing answers");
}
#[test]
fn nothing_behind_it_moves() {
    let mut d = Desk::new(false);
    let page = d.picture();
    d.say(Msg::Open);
    for x in [6, 180] { for y in [20, 600] {
        d.w.wheel(x, y, (0, 120 << 8), false);
        d.rest();
        d.finger(Touch::Down, (x, 600));
        for i in 0..20 { d.finger(Touch::Move, (x, 600 - i * 20)) }
        d.finger(Touch::Up, (x, 220));
        d.say(Msg::Open);
        // and the mouse lights nothing there
        let still = d.picture();
        d.w.mouse(Some((x, y)));
        assert!(d.picture() == still, "the mouse at {x} {y} lights something behind the window");
        assert_eq!(d.w.over(), 0, "the page behind the window is no button");
        d.w.mouse(None);
    } }
    d.say(Msg::Close);
    assert!(d.picture() == page, "the page behind the window has moved");
}
#[test]
fn back_closes_the_uppermost() {
    let mut d = Desk::new(false);
    assert!(!d.w.holds_back() && !d.w.key(Key::Back, NO), "nothing is open");
    d.say(Msg::Open);
    d.say(Msg::Ask);
    // no other key does that
    for k in [Key::Char('a'), Key::Erase, Key::Delete, Key::Enter, Key::Left, Key::Right, Key::Up, Key::Down, Key::Home, Key::End, Key::PageUp, Key::PageDown] { d.w.key(k, NO); assert_eq!(d.said(), [], "{k:?}") }
    for m in [Msg::No, Msg::Close] { assert!(d.w.holds_back() && d.w.key(Key::Back, NO)); assert_eq!(d.said(), [m]) }
    assert!(!d.w.holds_back());
    // the lower one answers nothing while the upper one is there
    d.say(Msg::Open);
    d.say(Msg::Ask);
    for p in points() { match d.tap(p)[..] { [Msg::No] => d.say(Msg::Ask), [] => {} ref m => panic!("{p:?}: {m:?}") } }
}
#[test]
fn nobody_writes_behind_it() {
    let mut d = Desk::new(false);
    d.tap((40, 20));
    assert!(d.w.writes().is_some());
    d.w.key(Key::Char('a'), NO);
    d.say(Msg::Open);
    assert!(d.w.writes().is_none(), "the page behind the window still has the keyboard");
    d.w.key(Key::Char('b'), NO);
    d.said();
    assert_eq!(d.w.app().line, "a");
    // in the window itself one writes
    for p in points() {
        d.tap(p);
        if !d.w.app().open { d.say(Msg::Open) }
        if d.w.writes().is_some() { break }
    }
    d.w.key(Key::Char('c'), NO);
    assert_eq!((d.w.app().line.as_str(), d.w.app().name.as_str()), ("a", "c"));
}
fn open() -> Page { Page { open: true, ..Page::default() } }
#[test]
fn it_lasts() { all(4, |seed| lasts(open, seed)); }
#[test]
fn the_laws_hold() { for make in [Page::default, open] { all(seeds(), |seed| { hold(make, |p, _| p.update(Msg::Ask), seed, 150); }); } }
#[test]
fn the_end_does_not_depend_on_the_refresh_rate() { all(8, |seed| same_at_any_rate(open, seed)); }
