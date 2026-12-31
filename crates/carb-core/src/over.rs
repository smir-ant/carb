//! What lies over the screen for as long as a person is about something: a menu, a thing that is carried.
use crate::{Canvas, Drawing, Env, Grow, Key, Len, Rect, Role, canvas::ratio, layout::{Cx, Keep, Slot, Spot, View, measure, place, show}, motion::ONE, text::Out, touch::{Touch, Want}, tree::{Ask, Does, Node, Says, Shape, Tap, Told, WORDS, Words}, ui::Ui};
use alloc::{boxed::Box, string::String, vec::Vec};

/// What happens to it. As long as it is there, every finger is its own and every key.
#[derive(Clone, Copy)]
pub(crate) enum Event { /** time goes on, and here the mouse is */ Run(Option<(i32, i32)>), /** the screen was laid out */ Laid, /** which finger, and where */ Touch(Touch, i32, (i32, i32)), Key(Key) }
pub(crate) trait Layer<S, M> {
    /// It goes back to where it was taken from (`Ui::layer`), unless that was its end.
    fn on(self: Box<Self>, ui: &mut Ui<S, M>, s: &S, e: Event) -> Option<Does<M>>;
    fn show(&mut self, v: &View, keep: &mut Keep, c: &mut Canvas);
    /// The words that can be pressed.
    fn board(&self) -> Option<&Board> { None }
}
/// How it begins: on this thing, at this point, by a finger or by a mouse. `id`: that is still down.
#[derive(Clone, Copy)]
pub(crate) struct Begin { pub at: Spot, pub x: i32, pub y: i32, pub finger: bool, pub id: Option<i32> }
/// Is it this one? The system may take all of them away at once.
fn mine(one: Option<i32>, id: i32) -> bool { one.is_some_and(|one| id < 0 || one == id) }
pub(crate) fn far((x, y): (i32, i32), at: (i32, i32), slop: i32) -> bool { (x - at.0).abs().max((y - at.1).abs()) > slop }

// ---- words to press -------------------------------------------------------------------------------------------------------
/// What a menu offers. It is asked anew for every picture, so it always says what is true.
pub struct Menu<M> { pub(crate) words: Listed, pub(crate) says: Vec<M>, line: bool, picked: (usize, usize) }
/// What stands there, and whether a line stands before it.
pub(crate) type Listed = Vec<(String, bool)>;
impl<M> Menu<M> {
    pub(crate) const fn new(picked: (usize, usize)) -> Self { Menu { words: Vec::new(), says: Vec::new(), line: false, picked } }
    /// `says` is what stands there, `m` what it sends.
    pub fn item(&mut self, says: &str, m: M) -> &mut Self {
        self.says.add(m);
        self.words.add((crate::own(says), core::mem::take(&mut self.line)));
        self
    }
    /// The next one begins another kind of things: a line stands before it.
    pub fn line(&mut self) -> &mut Self { self.line = true; self }
    /// In the menu of a field: where what is selected begins and ends, in bytes of its text.
    pub fn picked(&self) -> (usize, usize) { self.picked }
}
/// The words of a menu: nodes like all others, so the same walks lay them out, light them up and paint them. `on`: this one is
/// under the mouse, or the arrows went to it; `down`: a finger went down on this one, there.
#[derive(Default)]
pub(crate) struct Board { nodes: Vec<(Node, Slot)>, words: Listed, pub on: Option<usize>, pub down: Option<(usize, (i32, i32))> }
/// The word `i` is the node `i + 1`.
impl Says for Listed {
    fn tell(&self, id: u32, _: i32) -> Told { Told { bg: (id == 0).then_some(Role::Text), ink: Some(Role::Page), lit: Some(Role::Page), ..Told::default() } }
    fn text(&self, id: u32, _: bool, to: &mut Out) { if let Some((s, _)) = self.get(id as usize - 1) { to.str(s); } }
}
impl Board {
    fn view(v: &View, on: Option<usize>, down: Option<usize>) -> View {
        let at = |i: usize| Spot { list: 0, row: 0, node: i as u32 + 1 };
        View { press: down.map(|i| (at(i), ONE)), hover: on.map(at), ..*v }
    }
    /// Side by side as many as there is room for (`bar`: a few short ones beside a text), or one under the other; an empty one is
    /// not offered. `at`: where its corner comes, being so large, or as near as there is room.
    pub fn lay(&mut self, v: &View, keep: &mut Keep, words: Listed, bar: bool, at: impl FnOnce(i32, i32) -> (i32, i32)) {
        // a word that is another one now is not what the finger meant
        if self.words != words { (self.words, self.down) = (words, None) }
        let (e, safe, side) = (&v.e, v.e.safe_area().inset(v.e.d(8)), if bar { 12 } else { 18 });
        self.nodes.clear();
        self.nodes.add((Node { w: Len::Fit, radius: 12, bg: true, ..Node::new(0, Shape::Row) }, Slot::default()));
        for (i, _) in (1..).zip(&self.words).filter(|w| !w.1.0.is_empty()) {
            let x = Shape::Text(Words { size: if bar { 14 } else { 16 }, line: 20, ..WORDS });
            self.nodes.add((Node { w: Len::Fit, min_h: 44, pad: [12, side, 12, side], radius: 12, tap: Tap::Lights, ..Node::new(i, x) }, Slot::default()));
        }
        let all = self.nodes.len();
        let v = Board::view(v, self.on, self.down.map(|d| d.0));
        let mut cx = Cx::new(&mut self.words, &v, keep, (0, 0), false);
        if let Some((n, _)) = self.nodes.first_mut() { n.n = all }
        measure(&mut self.nodes, &mut cx, safe.w);
        let Some(((_, all), ns)) = self.nodes.split_first_mut() else { return };
        let high = ns.last().map_or(1, |n| n.1.h).max(1);
        if !bar || all.h > high {
            // each as wide as the widest, two and two or one by one; side by side as well what is higher than the window
            let n = ns.len() as i32;
            let most = ns.iter().fold(if bar { 1 } else { e.d(160) }, |w, n| w.max(n.1.w)).min(safe.w);
            let mut cols = if bar && n & 1 == 0 && 2 * most <= safe.w { 2 } else { 1 };
            let rows = |cols: i32| (n + cols - 1).checked_div(cols).unwrap_or(1);
            while cols < n && rows(cols) * high > safe.h { cols += 1 }
            let share = most.min(safe.w.checked_div(cols).unwrap_or(0));
            for (_, s) in ns { s.w = share }
            (all.w, all.h) = (share * cols, rows(cols) * high)
        }
        let (w, h) = (all.w, all.h);
        let (x, y) = at(w, h);
        place(&mut self.nodes, &mut cx, Rect::new(x.min(safe.right() - w).max(safe.x), y.min(safe.bottom() - h).max(safe.y), w, h), e.window());
        for l in self.lines(e) { keep.seen.add(l, l, 1, false) }
    }
    /// A line before a word, or over it and its neighbours if another kind of things begins; not from edge to edge.
    fn lines(&self, e: &Env) -> impl Iterator<Item = Rect> {
        let (all, air, thin) = (self.place(), e.d(12), e.d(1).max(1));
        self.nodes.iter().skip(1).filter_map(move |(n, s)| {
            let r = s.rect;
            if r.x > all.x { Some(Rect::new(r.x, r.y + air, thin, r.h - 2 * air)) }
            else if r.y > all.y && self.words.get(n.id as usize - 1)?.1 { Some(Rect::new(r.x + air, r.y, all.w - 2 * air, thin)) } else { None }
        })
    }
    pub fn place(&self) -> Rect { self.nodes.first().map_or(Rect::ZERO, |n| n.1.vis) }
    /// Each word with its number.
    pub fn at(&self) -> impl Iterator<Item = (usize, Rect)> { self.nodes.iter().filter(|n| n.0.tap != Tap::No).map(|n| (n.0.id as usize - 1, n.1.vis)) }
    /// The number of the word there.
    pub fn holds(&self, x: i32, y: i32) -> Option<usize> { self.at().find(|w| w.1.holds(x, y)).map(|w| w.0) }
    /// A finger comes; `false`: beside it.
    pub fn press(&mut self, x: i32, y: i32) -> bool { self.down = self.holds(x, y).map(|i| (i, (x, y))); self.place().holds(x, y) }
    /// Who goes away from a word did not mean it.
    pub fn moves(&mut self, at: (i32, i32), slop: i32) { if self.down.is_some_and(|d| far(at, d.1, slop)) { self.down = None } }
    /// Where the mouse is; the next frame shows it.
    pub fn lights(&mut self, keep: &mut Keep, mouse: Option<(i32, i32)>) { let on = mouse.and_then(|(x, y)| self.holds(x, y)); keep.again |= core::mem::replace(&mut self.on, on) != on }
    pub fn show(&mut self, v: &View, keep: &mut Keep, c: &mut Canvas) {
        show(&mut self.nodes, &mut Cx::new(&mut self.words, &Board::view(v, None, None), keep, (0, 0), false), c);
        for l in self.lines(&v.e) { c.shape(l, 0, 0, Role::Page, ONE / 4) }
    }
}

/// The menu of a thing.
struct Open<M> { of: Begin, e: Env, menu: Menu<M>, board: Board, mouse: Option<(i32, i32)>, /** the finger that is down */ id: Option<i32>, /** what the word under it sent when it came */ said: Option<M> }
pub(crate) fn menu<S: 'static, M: Copy + PartialEq + 'static>(ui: &mut Ui<S, M>, s: &S, of: Begin) {
    let mut o = Open { of, e: ui.env.unwrap_or(Env::EMPTY), menu: Menu::new((0, 0)), board: Board::default(), mouse: None, id: of.id, said: None };
    if o.ask(ui, s) { ui.quiet(s); ui.layer.replace(Box::new(o)); }
}
impl<M: Copy + PartialEq + 'static> Open<M> {
    /// Does this word still send what it sent when it was seen?
    fn means<S: 'static>(&mut self, ui: &mut Ui<S, M>, s: &S, i: usize, m: M) -> bool { self.ask(ui, s) && self.menu.says.get(i) == Some(&m) }
    /// What it offers now; `false`: nothing, or what it speaks of is not there.
    fn ask<S: 'static>(&mut self, ui: &mut Ui<S, M>, s: &S) -> bool {
        if !ui.there(s, self.of.at) { return false }
        let (of, e, v) = (self.of, self.e, ui.view(self.e));
        self.menu = Menu::new((0, 0));
        ui.asks(s, of.at, Ask::Menu(&mut self.menu));
        let (safe, far) = (e.safe_area(), e.d(20));
        self.board.lay(&v, &mut ui.keep, core::mem::take(&mut self.menu.words), false, |w, h| {
            // beside the mouse, on the side where there is room; over the finger, or under it
            if of.finger { (of.x - w / 2, if of.y - far - h >= safe.y { of.y - far - h } else { of.y + far }) }
            else { (if of.x + w > safe.right() { of.x - w } else { of.x }, if of.y + h > safe.bottom() { of.y - h } else { of.y }) }
        });
        !self.menu.says.is_empty()
    }
    /// `Err`: that was its end.
    fn does<S: 'static>(&mut self, ui: &mut Ui<S, M>, s: &S, e: Event) -> Result<(), Option<M>> {
        let n = self.menu.says.len();
        match e {
            // the thing it speaks of must be there, and where it was
            Event::Laid => if ui.env != Some(self.e) || !self.ask(ui, s) { return Err(None) },
            Event::Touch(Touch::Down | Touch::Press(_) | Touch::Menu, id, at) => if self.id.is_none() {
                if !self.board.press(at.0, at.1) { return Err(None) }
                self.id = Some(id);
                self.said = self.board.down.and_then(|d| self.menu.says.get(d.0).copied())
            },
            Event::Touch(t, id, at) => if mine(self.id, id) {
                self.board.moves(at, self.e.d(8));
                if t == Touch::Cancel { self.board.down = None }
                if t != Touch::Move { self.id = None; if let (Some((i, _)), Some(m)) = (self.board.down.take(), self.said) && self.means(ui, s, i, m) { return Err(Some(m)) } }
            },
            // the arrows go on from where the mouse was, until it moves
            Event::Run(at) => if self.mouse != at { self.mouse = at; self.board.on = at.and_then(|(x, y)| self.board.holds(x, y)) },
            Event::Key(Key::Back) => return Err(None),
            Event::Key(Key::Enter) => if let Some(i) = self.board.on && let Some(m) = self.menu.says.get(i).copied() && self.means(ui, s, i, m) { return Err(Some(m)) },
            Event::Key(Key::Down) => self.board.on = Some(self.board.on.map_or(0, |i| if i + 1 < n { i + 1 } else { 0 })),
            Event::Key(Key::Up) => self.board.on = Some(match self.board.on { Some(i @ 1..) => i - 1, _ => n.saturating_sub(1) }),
            Event::Key(_) => {}
        }
        Ok(())
    }
}
impl<S: 'static, M: Copy + PartialEq + 'static> Layer<S, M> for Open<M> {
    fn on(mut self: Box<Self>, ui: &mut Ui<S, M>, s: &S, e: Event) -> Option<Does<M>> {
        match self.does(ui, s, e) {
            Ok(()) => { ui.layer.replace(self); None }
            Err(Some(m)) => Some(Does::Send(m)),
            Err(None) => match e {
                // the other button beside it asks for another menu
                Event::Touch(Touch::Menu, _, (x, y)) => ui.asked(s, x, y),
                // a finger beside it only sends it away
                Event::Touch(_, id, at) => { ui.said(id, at); None }
                _ => None
            }
        }
    }
    fn show(&mut self, v: &View, keep: &mut Keep, c: &mut Canvas) { self.board.show(v, keep, c) }
    fn board(&self) -> Option<&Board> { Some(&self.board) }
}

// ---- a thing that is carried ------------------------------------------------------------------------------------------------
/// What would take it: where that is, how round, on which side of it (`None`: on it), and what that sends.
pub(crate) struct Aim<M> { pub r: Rect, pub round: i32, pub after: Option<bool>, pub sends: M }
/// `held`: where in its picture the finger is; `edge`: how wide the edge is that sets it off from what is below, and how
/// round it is.
struct Carried<M> { of: Begin, what: M, px: Drawing, edge: (i32, i32), held: (i32, i32), at: (i32, i32), moved: bool, aim: Option<Aim<M>>, /** time, and what of a pixel it has gone */ last: (u32, i32), /** what it moves has no more */ stuck: bool, /** since when it is near an edge */ near: Option<u32> }
pub(crate) fn carry<S: 'static, M: Copy + PartialEq + 'static>(ui: &mut Ui<S, M>, s: &S, of: Begin) {
    let (Some(what), Some((px, r, round)), Some(e)) = (ui.carried(s, of.at), ui.lift(s, of.at), ui.env) else { return };
    let held = (ratio(of.x - r.x, px.w(), r.w), ratio(of.y - r.y, px.h(), r.h));
    ui.quiet(s);
    ui.layer.replace(Box::new(Carried { of, what, px, edge: (e.d(1).max(1), round), held, at: (of.x, of.y), moved: false, aim: None, last: (ui.now, 0), stuck: false, near: None }));
}
/// So near to an edge it moves what is there.
const EDGE: i16 = 56;
impl<M: Copy + PartialEq + 'static> Carried<M> {
    /// With its edge.
    fn place(&self) -> Rect { Rect::new(self.at.0 - self.held.0, self.at.1 - self.held.1, self.px.w(), self.px.h()).inset(-self.edge.0) }
    /// The thing that takes it, or the line where it would go.
    fn goal(&self, e: &Env) -> Rect {
        let Some(a) = &self.aim else { return Rect::ZERO };
        let w = e.d(3).max(1);
        match a.after { None => a.r, Some(after) => Rect { y: if after { a.r.bottom() } else { a.r.y } - w / 2, h: w, ..a.r } }
    }
    /// What would take it where it is now.
    fn aims<S: 'static>(&self, ui: &mut Ui<S, M>, s: &S) -> Option<Aim<M>> { if self.moved { ui.aims(s, self.at, self.what, self.of.at) } else { None } }
    /// Near an edge what is there moves on; `false`: it does not.
    fn run<S: 'static>(&mut self, ui: &mut Ui<S, M>) -> bool {
        let ((last, part), (x, y)) = (core::mem::replace(&mut self.last, (ui.now, 0)), self.at);
        if self.stuck || !self.moved { return false }
        let near = self.near.take();
        let Some((who, r)) = ui.moves(x, y) else { return false };
        let edge = ui.env.map_or(0, |e| e.d(EDGE)).min(r.h / 3);
        // the nearer to the edge the faster, from two to fourteen times the way to it in a second
        let speed = if y < r.y + edge { (y - r.y - edge).max(-edge) - edge / 6 } else if y > r.bottom() - edge { (y - r.bottom() + edge).min(edge) + edge / 6 } else { return false };
        // who only passes by does not mean it
        self.near = near.or(Some(ui.now));
        if ui.now.wrapping_sub(near.unwrap_or(ui.now)) < 200 { return true }
        let way = part + (speed << 8) / 80 * ui.now.wrapping_sub(last).min(100) as i32;
        self.last.1 = way & 255;
        self.stuck = way >> 8 != 0 && !ui.pull(Some(who), Want::By(0, way >> 8)).done();
        !self.stuck
    }
}
impl<S: 'static, M: Copy + PartialEq + 'static> Layer<S, M> for Carried<M> {
    fn on(mut self: Box<Self>, ui: &mut Ui<S, M>, s: &S, e: Event) -> Option<Does<M>> {
        let mut does = None;
        match e {
            Event::Run(_) => if self.run(ui) { does = Some(Does::Carry) },
            Event::Laid => {
                self.stuck |= ui.keep.edge;
                self.aim = self.aims(ui, s);
                ui.lies(self.place(), 0);
                ui.lies(ui.env.map_or(Rect::ZERO, |e| self.goal(&e)), self.aim.as_ref().map_or(1, |a| a.round as u64 + 2))
            }
            Event::Touch(t, id, at) if mine(self.of.id, id) => {
                if t != Touch::Cancel { (self.moved, self.at, self.stuck) = (self.moved || far(at, (self.of.x, self.of.y), ui.env.map_or(0, |e| e.d(8))), at, false) }
                match t {
                    Touch::Move => {}
                    // let go where it was taken, it was something else that was meant
                    Touch::Up => return if self.moved { self.aims(ui, s).map(|a| Does::Send(a.sends)) } else { ui.rested(s, Begin { id: None, ..self.of }) },
                    _ => return None
                }
            }
            Event::Key(Key::Back) => return None,
            _ => {}
        }
        ui.layer.replace(self);
        does
    }
    fn show(&mut self, v: &View, _: &mut Keep, c: &mut Canvas) {
        let (r, (edge, round)) = (self.place(), self.edge);
        c.shape(r, round + edge, edge, Role::Dim, ONE / 2);
        c.lay(&self.px, r.x + edge, r.y + edge, 225);
        // it does not hide where it goes
        if let Some(a) = &self.aim {
            let r = self.goal(&v.e);
            if a.after.is_some() { c.round(r, r.h, 0, Role::Accent) } else { c.round(r, a.round, v.e.d(2).max(1), Role::Accent) }
        }
    }
}

// ---- what goes along a line -----------------------------------------------------------------------------------------------
/// The finger that took it is its own until it is gone. `said`: what it sent last; the same again nobody needs to hear.
#[cfg(any(feature = "along", feature = "trace"))]
struct Led<M> { of: Begin, said: Option<M>, /** it draws */ #[cfg(feature = "trace")] draws: bool }
#[cfg(any(feature = "along", feature = "trace"))]
#[cfg_attr(not(feature = "trace"), expect(unused_variables))]
pub(crate) fn led<S: 'static, M: Copy + PartialEq + 'static>(ui: &mut Ui<S, M>, s: &S, of: Begin, draws: bool) { ui.quiet(s); ui.layer.replace(Box::new(Led { of, said: None, #[cfg(feature = "trace")] draws })); }
#[cfg(not(any(feature = "along", feature = "trace")))]
pub(crate) fn led<S, M>(_: &mut Ui<S, M>, _: &S, _: Begin, _: bool) {}
#[cfg(any(feature = "along", feature = "trace"))]
impl<S: 'static, M: Copy + PartialEq + 'static> Layer<S, M> for Led<M> {
    #[cfg_attr(not(feature = "along"), expect(unused_mut))]
    fn on(mut self: Box<Self>, ui: &mut Ui<S, M>, s: &S, e: Event) -> Option<Does<M>> {
        let mut does = None;
        match e {
            Event::Touch(t, id, at) if mine(self.of.id, id) => {
                #[cfg(feature = "trace")] if self.draws {
                    does = ui.trace(s, self.of.at, t, at);
                    if does.is_some() && !matches!(t, Touch::Up | Touch::Cancel) { ui.layer.replace(self); }
                    return does
                }
                if t == Touch::Cancel { return None }
                #[cfg(feature = "along")] {
                let m = ui.along(s, self.of.at, at.0)?;
                if self.said.replace(m) != Some(m) { does = Some(Does::Send(m)) }
                }
                if t == Touch::Up { return does }
            }
            #[cfg(feature = "trace")] Event::Key(Key::Back) if self.draws => return ui.trace(s, self.of.at, Touch::Cancel, (self.of.x, self.of.y)),
            Event::Key(Key::Back) => return None,
            _ => {}
        }
        ui.layer.replace(self);
        does
    }
    fn show(&mut self, _: &View, _: &mut Keep, _: &mut Canvas) {}
}
