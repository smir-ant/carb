//! A screen for paper: laid out as wide as a page and as high as what is in it, and then told piece by piece, so that letters
//! stay letters. Where a page ends nothing is cut in two that fits on one.
use crate::{App, Art, Build, Drawing, Env, Face, Rect, Ui, touch::Want, tree::Shape};

/// Who hears what is drawn. `clip`: only what is in it is seen. A colour is red, green, blue and how much of it there is, one
/// byte each, the first one lowest.
pub trait Paper {
    /// A box with round corners; `ring > 0`: only its border of that width.
    fn shape(&mut self, clip: Rect, r: Rect, radius: i32, ring: i32, color: u32);
    /// A line of text in `r`, whose letters stand on `base`. `px`: how large they are.
    fn text(&mut self, clip: Rect, face: &'static Face, px: i32, r: Rect, base: i32, t: &str, color: u32);
    /// A sign, all of it in this colour, which fills `r`.
    fn icon(&mut self, clip: Rect, a: &'static Art, r: Rect, color: u32);
    /// All of a picture is in `at`, and `r` with its round corners is what is seen of it.
    fn picture(&mut self, clip: Rect, p: &Drawing, at: Rect, r: Rect, radius: i32);
    /// Something that belongs together.
    fn whole(&mut self, _: Rect) {}
}
/// Finds the end of a page: `at` goes up until nothing goes across it.
struct End { at: i32, /** what is higher may be cut between its lines */ most: i32, /** where the first thing begins */ first: i32 }
impl End {
    fn one(&mut self, clip: Rect, r: Rect) { self.holds(clip, r); self.keeps(r) }
    fn holds(&mut self, clip: Rect, r: Rect) { let r = r.meet(clip); if !r.is_empty() { self.first = self.first.min(r.y) } }
    fn keeps(&mut self, r: Rect) { if r.y < self.at && self.at < r.bottom() { self.at = r.y } }
}
impl Paper for End {
    // white is seen on white by where it begins: the ground of the screen is no thing on every page
    fn shape(&mut self, clip: Rect, r: Rect, _: i32, _: i32, color: u32) { if color >> 24 > 0 && (color != !0 || r.y >= clip.y) { self.holds(clip, r) } }
    fn text(&mut self, clip: Rect, _: &'static Face, _: i32, r: Rect, _: i32, _: &str, _: u32) { self.one(clip, r) }
    fn icon(&mut self, clip: Rect, _: &'static Art, r: Rect, _: u32) { self.one(clip, r) }
    fn picture(&mut self, clip: Rect, _: &Drawing, _: Rect, r: Rect, _: i32) { self.one(clip, r) }
    fn whole(&mut self, r: Rect) { if r.h <= self.most { self.keeps(r) } }
}

/// A screen of the app on paper: one page after another, each of them a part of it.
pub struct Sheet<A: App> { ui: Ui<A, A::Msg>, size: [i32; 2], /** all of it */ high: i32, /** where the next page begins */ at: i32 }
/// Nothing is laid out higher: some 900 pages.
const MOST: i32 = 1 << 23;
impl<A: App> Sheet<A> {
    /// `size`: of a page without its edges, in points. `dp`: 1/256 point for a unit of the layout.
    pub fn new(app: &A, screen: fn(&mut Build<A, (), A::Msg>), size: [i32; 2], dp: u16) -> Self {
        let [w, h] = size.map(|v| v.max(1));
        let e = Env { w, h: MOST, dp, sp: dp, still: true, ..Env::EMPTY };
        let mut ui = Ui::new(screen);
        ui.keep.seen.paper = true;
        ui.update(app, e);
        // so high that nothing in it scrolls, and no higher; what is short stands on a page as on a screen
        let all = (0..ui.nodes.len()).find_map(|i| {
            // one that has taken all the height there is
            let (n, s) = ui.nodes.get(i).filter(|(n, s)| s.rect.h > s.h && matches!(n.shape, Shape::Scroll(..) | Shape::Part(_)))?;
            let (id, end) = (n.id, s.rect.bottom() - e.d(n.pad[2]));
            let Want::All(_, to) = ui.pull(Some(id), Want::All(0, 0)) else { return None };
            Some(MOST - (end - to).max(0))
        });
        let high = all.or_else(|| Some(ui.nodes.first()?.1.h)).unwrap_or(h).max(h);
        ui.update(app, Env { h: high, ..e });
        Sheet { ui, size: [w, h], high, at: 0 }
    }
    /// The part that the next page shows, not higher than a page; `None`: there is no more.
    pub fn next(&mut self, app: &A) -> Option<Rect> {
        let [w, h] = self.size;
        // what is free between two things is not left at the top of a page
        while self.at < self.high {
            let mut e = End { at: 0, most: 0, first: i32::MAX };
            self.tell(app, Rect::new(0, self.at, w, h), &mut e);
            if e.first < i32::MAX { self.at = self.at.max(e.first); break }
            self.at += h
        }
        let (from, last) = (self.at, self.at + h);
        if from >= self.high { return None }
        self.at = if last >= self.high { self.high } else {
            let mut cut = |most: i32| {
                let mut e = End { at: last, most, first: 0 };
                loop {
                    let was = e.at;
                    self.tell(app, Rect::new(0, was - 1, w, 2), &mut e);
                    if e.at == was || e.at <= from { return e.at }
                }
            };
            // not for the price of half a page; and a picture higher than a page is cut
            let to = cut(h / 2);
            let to = if to > from + h / 2 { to } else { cut(0) };
            if to > from { to } else { last }
        };
        Some(Rect::new(0, from, w, self.at - from))
    }
    /// Tells all that is in this part, from below to above.
    pub fn tell(&mut self, app: &A, part: Rect, to: &mut dyn Paper) { self.ui.describe(app, part, to) }
}
