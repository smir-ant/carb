//! A finger, a pen or a mouse that draws: every point of it reaches the app, where it was and when, and nothing else comes of it.
use carb::{App, Build, Env, Hold, Key, Len, Live, Look, Role, Stage, Touch, Trace, Window};
use carb_laws::{Lines as _, look::look};

/// A sheet in a page that scrolls, with room at its sides. `gone`: the app shows it no more.
#[derive(Default)]
struct Sheet { all: Vec<Trace>, taps: u32, gone: bool }
#[derive(Clone, Copy, PartialEq)]
enum Msg { Draws(Trace), Tap }
/// The place of the sheet in the page, and the room between its edge and what is drawn on: top, right, bottom, left.
const AT: [i32; 4] = [30, 60, 200, 140];
const PAD: [i32; 4] = [7, 11, 13, 17];
impl App for Sheet {
    type Msg = Msg;
    fn look() -> &'static Look { look() }
    fn screen(u: &mut Build<Self, (), Msg>) {
        u.scroll(|u| {
            u.boxed(200, 60).tap(Msg::Tap);
            u.row(|u| { u.space().wide(Len::Dp(30)); u.when(|s, _| !s.gone, |u| { u.draw(0, 0, |s, _| s.all.len() as u32, |n, r, c| c.fill(r, if n % 2 == 0 { Role::Card } else { Role::Well })).pad(7, 11, 13, 17).size(Len::Dp(200), Len::Dp(140)).traces(|_, t| Msg::Draws(t)); }); });
            u.boxed(200, 900);
        });
    }
    fn update(&mut self, m: Msg) { match m { Msg::Draws(t) => self.all.push(t), Msg::Tap => self.taps += 1 } }
}
fn all(w: &Window<Sheet>) -> Vec<u32> { (0..w.env().h).flat_map(|y| Live::picture(w).line(y).to_vec()).collect() }

#[test]
fn every_point_is_told_and_nothing_else_comes_of_it() {
    use Stage::*;
    for dp in [256u16, 512] { for how in [Touch::Down, Touch::Press(false)] { for end in 0..4 {
        let big = |v: i32| v * dp as i32 / 256;
        let mut w = Window::new(Sheet::default());
        w.resize(Env { w: big(300), h: big(400), dp, still: true, ..Env::EMPTY });
        w.frame(0);
        let still = all(&w);
        let is = |stage, (x, y): (i32, i32), ms| Trace { stage, at: [x - big(AT[0] + PAD[3]), y - big(AT[1] + PAD[0])].map(|v| v as i16), size: [big(AT[2] - PAD[1] - PAD[3]), big(AT[3] - PAD[0] - PAD[2])].map(|v| v as i16), ms };
        let mut want = Vec::new();
        // on its edge as well as on the sheet, and then wherever it goes
        let way = [(big(33), big(62)), (big(34), big(62)), (big(90), big(100)), (big(90), big(330)), (big(299), 0), (big(40), big(120))];
        for (i, p) in way.into_iter().enumerate() {
            let t = 1000 + i as u32 * 7;
            w.touch(if i == 0 { how } else { Touch::Move }, 3, p.0, p.1, t);
            want.push(is(if i == 0 { Begins } else { Goes }, p, t));
            // somebody else's finger draws nothing here
            w.touch(if i % 2 == 0 { Touch::Down } else { Touch::Up }, 0, big(50), big(30), t);
            if i % 2 == 0 { w.frame(t); }
            assert_eq!(w.app().all, want);
        }
        let last = way[way.len() - 1];
        match end {
            0 => { w.touch(Touch::Up, 3, last.0, last.1, 1100); want.push(is(Ends, last, 1100)) }
            1 => { w.touch(Touch::Cancel, 3, last.0, last.1, 1100); want.push(is(Lost, last, 1100)) }
            // it takes back the line, and not the page
            2 => { w.touch(Touch::Move, 3, last.0, last.1, 1100); want.push(is(Goes, last, 1100)); assert!(w.key(Key::Back, Hold::default())); want.push(is(Lost, way[0], 1100)) }
            _ => { w.change(|s| s.gone = true); w.frame(1090); w.touch(Touch::Up, 3, last.0, last.1, 1100); }
        }
        assert_eq!(w.app().all, want);
        // it is over: what is still down says no more
        for (i, t) in [Touch::Move, Touch::Up].into_iter().enumerate() { w.touch(t, 3, big(60), big(110), 1110 + i as u32); w.frame(1110 + i as u32); }
        assert_eq!((w.app().all.len(), w.app().taps, w.has_over()), (want.len(), 0, false));
        // and the page stands where it stood
        w.change(|s| (s.all.clear(), s.gone = false).1);
        for t in 0..40 { w.frame(1200 + t * 16); }
        assert!(all(&w) == still, "the page has moved");
    } } }
}
/// However far away a finger is, on however large a window: it is told as a place there, and not as one on the other side.
#[test]
fn a_far_place_is_on_its_own_side() {
    let mut w = Window::new(Sheet::default());
    w.resize(Env { w: 300, h: 400, still: true, ..Env::EMPTY });
    w.frame(0);
    w.touch(Touch::Down, 0, 90, 100, 0);
    for (x, y) in [(40_000, 100), (-40_000, 100), (90, 40_000), (90, -40_000)] {
        w.touch(Touch::Move, 0, x, y, 1);
        let at = w.app().all.last().unwrap().at;
        assert_eq!(at.map(|v| (v as i32 / 10_000).signum()), [x / 10_000, y / 10_000].map(i32::signum), "{x} {y}: {at:?}");
    }
}
