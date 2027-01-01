//! A place to write in: its letters, the cursor, the grips a finger takes it by, and the menu over it. All of it is drawn
//! here, so it is the same on every system, and nothing asks a system for a widget. The core knows a field by `Write` alone and
//! tells it what happens: an app that has none does not carry any of this.
use crate::{Canvas, Clip, Env, Grow, Hold, Key, Rect, Role, edit::{Act, Do, Edit, Go, does, next, para, word}, layout::{Cx, Keep, View}, mix, mix_str, motion::ONE, own, over::{Board, Listed}, text::Out, touch::Want, tree::Words};
use alloc::string::String;

/// What a field hears of the person and of the system. A point comes with what a finger, or the mouse, does there.
pub(crate) enum Heard<'a> {
    /** what the app has in it now, and no more */ Nothing,
    /** it came: is it on the menu? */ Down(i32, i32), /** it was still, and moves: is it on a grip? */ Pulls(i32, i32), /** is it on one, and lets go of it? */ Grip(i32, i32, bool),
    /** it is the field's own, and moves, is gone, was taken away */ Moves(i32, i32), Ends, Cancel,
    /** so many taps one after another */ Tap(u32, i32, i32), Rests(i32, i32), /** a button of the mouse, `true`: up to there from where the cursor is */ Press(u32, bool, i32, i32), /** the other one */ Button(i32, i32),
    /** `true`: the app takes it */ Key(Key, Hold, bool), Act(Act), Put(&'a str), Told(&'a str, [usize; 4]),
    /** did the text change? */ New, /** this is what the app made of it */ Amend,
    /** something else is over the screen */ Away, /** the screen was laid out: here come the words of its menu, if that is there, as the app calls them */ Laid(&'a mut Listed, &'a dyn Fn(Act) -> &'static str), /** with those of the app; and where the mouse is */ Own(&'a mut Listed, Option<(i32, i32)>),
}
#[derive(Clone, Copy)]
pub(crate) enum Said { Nothing, /** it is the field's */ Mine, Act(Act), /** a word of the app in the menu, by its number, with this selected */ Word(usize, (usize, usize)), /** the text is another one */ New, /** the menu is there, and this is selected */ Picked((usize, usize)) }
pub(crate) trait Write {
    /// How large it is, so wide, and all it shows in one number.
    fn measure(&mut self, cx: &mut Cx, id: u32, x: &Words, w: i32, comes: bool) -> (i32, i32, u64);
    /// `r`: the box of the letters, without the padding; `vis`: what is seen of the field. What is seen but the text itself, in
    /// one number.
    fn place(&mut self, cx: &mut Cx, id: u32, r: Rect, vis: Rect) -> u64;
    fn show(&self, r: Rect, ink: Role, c: &mut Canvas);
    /// Moves its lines and leaves what there is no room for.
    fn wants(&mut self, w: &mut Want);
    fn hears(&mut self, cx: &mut Cx, id: u32, h: Heard) -> Said;
    /// The text, as `Writes` has it, and the place of the cursor.
    fn writes(&self) -> (&str, [usize; 4], Rect);
    /// What lies over the screen, as the last frame had it: the grips, and the menu, if it is there.
    fn over(&self) -> ([Rect; 2], Option<&Board>);
    fn show_over(&mut self, v: &View, keep: &mut Keep, c: &mut Canvas);
}

/// How far to scroll so that what is at `y`, so high, is seen in a room of `h`.
pub(crate) const fn see(scroll: i32, y: i32, high: i32, h: i32) -> i32 { if y < scroll || high > h { y } else if y + high > scroll + h { y + high - h } else { scroll } }
/// What follows a finger or a mouse through a text.
#[derive(Clone, Copy)]
enum Lead { /** the cursor alone */ Cursor, /** the cursor, and this end of the selection stays */ From(usize), /** whole words or paragraphs, this one always among them */ Whole(fn(&str, usize) -> (usize, usize), (usize, usize)) }
/// What carb itself offers for a text, in this order; the words of the app come after them.
const ACTS: [Act; 4] = [Act::Cut, Act::Copy, Act::Paste, Act::All];

/// A field. The app has its text; what else there is of it lives only while it is written in.
#[derive(Default)]
pub(crate) struct Pad {
    edit: Edit, /** what stands in it while it is empty */ hint: Edit,
    /// A line; all of them, below zero while the field leaves; the box of the letters, without the padding; what is seen of the
    /// field; how far it is scrolled, and how far it can be.
    high: i32, tall: i32, r: Rect, vis: Rect, scroll: i32, more: i32,
    /// It is written in.
    on: bool,
    /// Where `Up` and `Down` try to stay.
    goal: Option<i32>,
    /// The cursor went somewhere: the next frame brings it into sight.
    follow: bool,
    /// A finger put it there and gets something to hold it by; a mouse and the keys need nothing. The two of them, the cursor's
    /// own one being the second: what is not there has no size.
    grips: bool, at: [Rect; 2],
    menu: bool, /** it was there when the finger came */ had: bool, board: Board,
    /// What leads as soon as the finger moves, and how far above it the letters are; what leads now, and whether a finger does:
    /// that one never makes a selection empty.
    held: Option<(i32, Lead)>, leads: Option<(i32, Lead, bool)>,
}
impl Pad {
    /// Somebody begins to write in it, or is through with it.
    fn turn(&mut self, on: bool) {
        if self.on == on { return }
        self.edit.begin();
        (self.on, self.follow, self.grips, self.menu, self.goal, self.held, self.leads) = (on, on, false, false, None, None, None)
    }
    /// Where the cursor stands at `at`: of no width, as high as its line. A space that hangs over the edge does not take it
    /// along.
    fn cursor(&self, at: usize) -> Rect {
        let l = self.edit.line_of(at);
        Rect::new(self.r.x + ((self.edit.wide(l.a, at.min(l.b)) + 32) >> 6).min(self.r.w), self.r.y + l.n as i32 * self.high - self.scroll, 0, self.high)
    }
    /// The place of the cursor nearest to a point.
    fn find(&self, x: i32, y: i32) -> usize {
        let (t, l, want) = (self.edit.text(), self.edit.line(self.row(y).min(self.edit.rows().saturating_sub(1))), (x - self.r.x) * 64);
        let (mut i, mut w, end) = (l.a, 0, l.end(t));
        while i < end {
            let j = next(t, i).min(end);
            let step = self.edit.wide(i, j);
            if w + step / 2 > want { break }
            (i, w) = (j, w + step);
        }
        i
    }
    /// The number of the line at this height.
    fn row(&self, y: i32) -> usize { (y - self.r.y + self.scroll).max(0).checked_div(self.high).unwrap_or(0) as usize }
    fn pick(&mut self, (a, b): (usize, usize)) { self.edit.pick(a, b); (self.goal, self.follow) = (None, true) }
    fn lead(&mut self, x: i32, y: i32) {
        let Some((up, by, finger)) = self.leads else { return };
        let i = self.find(x, y - up);
        self.pick(match by {
            Lead::Cursor => (i, i),
            Lead::From(a) => if finger && i == a { return } else { (a, i) },
            Lead::Whole(whole, (a, b)) => { let (c, d) = whole(self.edit.text(), i); if c < a { (b, c) } else { (a, d.max(b)) } }
        })
    }
    /// What so many taps at this point take: the place of the cursor, a word, a paragraph. Returns how a finger goes on.
    fn takes(&mut self, n: u32, x: i32, y: i32) -> Lead {
        let i = self.find(x, y);
        let whole = match n % 3 { 2 => word, 0 => para, _ => { self.pick((i, i)); return Lead::From(i) } };
        let one = whole(self.edit.text(), i);
        self.pick(one);
        Lead::Whole(whole, one)
    }
    /// Whoever writes, or whatever has changed the text: nothing of the finger is left.
    fn wrote(&mut self) { (self.goal, self.follow, self.grips, self.menu) = (None, true, false, false) }
    /// Where a key leads, by the lines as they are on the screen; `more`: it selects.
    fn go(&mut self, g: Go, more: bool) -> Option<i32> {
        let (e, (a, b)) = (&self.edit, self.edit.picked());
        let mut goal = None;
        let line = e.line_of(e.at());
        let to = match g {
            // what is selected is left at the side the key points to
            Go::Back if a < b && !more => a,
            Go::On if a < b && !more => b,
            Go::Home => line.a,
            Go::End => line.end(e.text()),
            Go::Lines(n) | Go::Pages(n) => {
                let n = if matches!(g, Go::Pages(_)) { n * (self.r.h.checked_div(self.high).unwrap_or(1) - 1).max(1) } else { n };
                let x = self.goal.unwrap_or(self.cursor(e.at()).x);
                goal = Some(x);
                let row = line.n as i32 + n;
                if row < 0 { 0 } else if row >= e.rows() as i32 { e.text().len() } else { self.find(x, self.r.y - self.scroll + row * self.high) }
            }
            _ => e.to(g),
        };
        self.edit.pick(if more { self.edit.from() } else { to }, to);
        goal
    }
    fn act(&mut self, keep: &mut Keep, a: Act) {
        match a {
            Act::Cut | Act::Copy => {
                if self.edit.words().is_empty() { return }
                keep.clip = Some(Clip::Take(own(self.edit.words())));
                if a == Act::Cut { self.edit.erase(0) } else { self.menu = false }
            }
            Act::Paste => (keep.clip, self.menu) = (Some(Clip::Give), false),
            // what is on the screen stays there
            Act::All => { self.pick((0, self.edit.text().len())); (self.follow, self.menu) = (false, self.grips) }
            Act::Undo | Act::Redo => self.edit.step(a == Act::Undo),
        }
    }

    // ---- what lies over the screen ------------------------------------------------------------------------------------------
    fn grip(&self, e: &Env) -> [Rect; 2] {
        let ((a, b), d) = (self.edit.picked(), e.d(22));
        let at = |i: usize, x: i32| {
            let c = self.cursor(i);
            // only where its line is seen
            if !self.grips || self.edit.text().is_empty() || c.bottom() <= self.vis.y || c.bottom() > self.vis.bottom() { Rect::ZERO } else { Rect::new(c.x - x, c.bottom(), d, d) }
        };
        if a == b { [Rect::ZERO, at(b, d / 2)] } else { [at(a, d), at(b, 0)] }
    }
    /// What a finger at this point leads once it moves, and how far above it the letters are.
    fn holds(&self, e: &Env, x: i32, y: i32) -> Option<(i32, Lead)> {
        let ((a, b), more, [l, r]) = (self.edit.picked(), e.d(13), self.at);
        let near = |g: Rect| !g.is_empty() && g.inset(-more).holds(x, y);
        let up = |g: Rect| y - g.y + self.high / 2;
        // both are near: the one whose middle is nearer
        let far = |g: Rect| (g.x + g.w / 2 - x).abs();
        if near(l) && !(near(r) && far(r) < far(l)) { Some((up(l), Lead::From(b))) } else if near(r) { Some((up(r), if a < b { Lead::From(a) } else { Lead::Cursor })) } else { None }
    }
    fn offers(&self, a: Act) -> bool {
        let ((from, to), all) = (self.edit.picked(), self.edit.text().len());
        match a { Act::Cut | Act::Copy => from < to, Act::Paste => true, Act::All => to - from < all, Act::Undo | Act::Redo => false }
    }
}
impl Write for Pad {
    fn measure(&mut self, cx: &mut Cx, id: u32, x: &Words, w: i32, comes: bool) -> (i32, i32, u64) {
        let (font, mut t) = ((Some(x.face(cx.v.look)), cx.v.e.s(x.size)), String::new());
        self.high = cx.v.e.s(x.line);
        cx.says.text(id, false, &mut Out(&mut t));
        if x.ready && (comes || self.tall < 0) && !cx.leaves { cx.keep.focus = Some(id); self.turn(false) }
        // the app has the last word about what is in it; whoever begins stands at the end of that
        self.edit.be(&t);
        self.turn(cx.keep.focus == Some(id));
        self.edit.fit(font, w);
        let mut look = mix_str(1, &t);
        let n = if t.is_empty() {
            cx.says.text(id, true, &mut Out(&mut t));
            look = mix_str(look, &t);
            self.hint.be(&t);
            self.hint.fit(font, w);
            self.hint.rows()
        } else { self.edit.rows() } as i32;
        self.tall = if cx.leaves { -n * self.high } else { n * self.high };
        (w, n.min(x.most as i32) * self.high, look)
    }
    fn place(&mut self, cx: &mut Cx, id: u32, r: Rect, vis: Rect) -> u64 {
        // not while it was measured: a field that came later may have taken the pen
        if cx.keep.focus != Some(id) { self.turn(false) }
        for e in [&mut self.edit, &mut self.hint] { e.fit(e.font, r.w) }
        (self.r, self.vis, self.more) = (r, vis, (self.tall.abs() - r.h).max(0));
        if self.follow { cx.keep.strays = false }
        let follow = self.follow || self.on && cx.keep.room;
        let to = if follow { see(self.scroll, self.cursor(self.edit.at()).y - r.y + self.scroll, self.high, r.h) } else { self.scroll };
        self.scroll = to.min(self.more).max(0);
        if follow { cx.keep.sight = Some(self.cursor(self.edit.at())) }
        let (a, b) = self.edit.comp();
        [self.edit.from(), self.edit.at(), a, b, self.on as usize | (self.grips as usize) << 1].iter().fold(self.scroll as u64, |h, v| mix(h, *v as u64))
    }
    fn show(&self, r: Rect, ink: Role, c: &mut Canvas) {
        let ((px, high), (a, b), (ca, cb)) = ((self.edit.font.1, self.high), self.edit.picked(), self.edit.comp());
        let (e, ink) = if self.edit.text().is_empty() { (&self.hint, Role::Dim) } else { (&self.edit, ink) };
        let Some(face) = e.font.0 else { return };
        c.within(Rect { x: r.x, w: r.w, ..self.r }, |c| {
            for n in self.row(c.clip().y)..e.rows() {
                let (l, y) = (e.line(n), self.r.y + n as i32 * high - self.scroll);
                if y >= c.clip().bottom() { break }
                let x = |i: usize| self.r.x + ((e.wide(l.a, i.max(l.a).min(l.b)) + 32) >> 6);
                if a < b && a < l.next.max(l.b) && b > l.a {
                    // a line break that is selected shows as a little more
                    let more = if b > l.b { px / 3 } else { 0 };
                    c.shape(Rect::new(x(a), y, x(b) - x(a) + more, high), 0, 0, Role::Accent, ONE * 3 / 10);
                }
                c.line(face, px, self.r.x * 64, y, high, e.text().get(l.a..l.b).unwrap_or(""), ink);
                if ca < cb { c.fill(Rect::new(x(ca), y + high * 7 / 8, x(cb) - x(ca), (px / 14).max(1)), ink) }
            }
            if self.on && a == b {
                // down to its grip, if it has one
                let (at, w, top) = (self.cursor(a), (px / 8).max(2), high / 10);
                c.fill(Rect::new(at.x - w / 2, at.y + top, w, high - top - if self.grips { 0 } else { top }), Role::Accent)
            }
        })
    }
    fn wants(&mut self, w: &mut Want) {
        if let Want::By(_, by) = w {
            let to = self.scroll.saturating_add(*by).min(self.more).max(0);
            *by -= to - self.scroll;
            self.scroll = to
        }
    }
    fn hears(&mut self, cx: &mut Cx, id: u32, h: Heard) -> Said {
        let (v, mut t) = (cx.v, String::new());
        cx.says.text(id, false, &mut Out(&mut t));
        self.turn(true);
        match h {
            // what was just written the app does not have yet
            Heard::New => {
                if !self.edit.changed() { return Said::Nothing }
                self.wrote();
                return Said::New
            }
            Heard::Amend => { self.edit.amend(&t); return Said::Nothing }
            _ => self.edit.be(&t)
        }
        let (a, b) = self.edit.picked();
        match h {
            Heard::Nothing | Heard::New | Heard::Amend => return Said::Nothing,
            Heard::Down(x, y) => {
                (self.had, self.held, self.leads) = (self.menu, self.holds(&v.e, x, y), None);
                self.menu &= self.board.press(x, y);
                if !self.menu { return Said::Nothing }
            }
            Heard::Pulls(x, y) => {
                let Some((up, by)) = self.held.take() else { return Said::Nothing };
                self.leads = Some((up, by, true));
                self.lead(x, y)
            }
            Heard::Grip(x, y, gone) => {
                if !self.at.iter().any(|r| r.holds(x, y)) { return Said::Nothing }
                if gone { self.menu = !self.had }
            }
            Heard::Moves(x, y) => { self.board.moves((x, y), v.e.d(8)); self.lead(x, y) }
            Heard::Ends => {
                if let Some((i, _)) = self.board.down.take() {
                    let Some(a) = ACTS.get(i) else { self.menu = false; return Said::Word(i - ACTS.len(), (a, b)) };
                    return if self.offers(*a) { Said::Act(*a) } else { Said::Nothing }
                }
                if let Some((_, by, true)) = self.leads.take() { self.menu = a < b || matches!(by, Lead::Whole(..)) }
            }
            Heard::Cancel => (self.board.down, self.leads) = (None, None),
            Heard::Tap(n, x, y) => {
                self.takes(n, x, y);
                // where the cursor stands already a tap asks for the menu
                self.menu = n != 1 || self.grips && !self.had && (a, b) == self.edit.picked();
                self.grips = true
            }
            Heard::Rests(x, y) => { self.leads = Some((0, self.takes(2, x, y), true)); self.grips = true }
            Heard::Press(n, more, x, y) => {
                self.grips = false;
                self.leads = Some((0, if more { Lead::From(self.edit.from()) } else { self.takes(n, x, y) }, false));
                if more { self.lead(x, y) }
            }
            Heard::Button(x, y) => {
                let i = self.find(x, y);
                if a == b || i < a || i > b { self.pick((i, i)) }
                (self.grips, self.menu) = (false, true)
            }
            Heard::Key(k, h, sends) => {
                let Some(does) = does(k, h) else { return Said::Nothing };
                // whatever comes of it, who writes sees where
                self.follow = true;
                if sends { return Said::Mine }
                let goal = match does {
                    Do::Act(a) => return Said::Act(a),
                    Do::Go(g) => self.go(g, h.shift),
                    Do::Put(c) => { self.edit.put(c.encode_utf8(&mut [0; 4])); None }
                    Do::Erase(g) => { self.edit.erase(self.edit.to(g)); None }
                };
                self.wrote();
                self.goal = goal
            }
            Heard::Act(a) => self.act(cx.keep, a),
            Heard::Put(t) => { self.edit.put(t); self.wrote() }
            Heard::Told(t, at) => {
                let was = (self.edit.from(), self.edit.at());
                self.edit.told(t, at);
                // a system repeats what it has heard from us, and ends what it composed when a finger takes a word
                if (self.edit.from(), self.edit.at()) != was { self.wrote() }
            }
            Heard::Away => self.menu = false,
            Heard::Laid(words, word) => {
                self.follow = false;
                if !self.menu { return Said::Nothing }
                for a in ACTS { words.add((own(if self.offers(a) { word(a) } else { "" }), true)) }
                return Said::Picked((a, b))
            }
            Heard::Own(words, mouse) => {
                self.at = self.grip(&v.e);
                for g in self.at { cx.keep.seen.add(g, g.meet(v.e.window()), (a < b) as u64, false) }
                // above what it speaks of, or below if there is no room
                let (first, last, gap) = (self.cursor(a), self.cursor(b), v.e.d(8));
                let mid = if first.y == last.y { (first.x + last.x) / 2 } else { self.r.x + self.r.w / 2 };
                let (top, bottom) = (first.y.max(self.vis.y) - gap, last.bottom().min(self.vis.bottom()) + gap + if self.grips { v.e.d(22) } else { 0 });
                self.board.lay(&v, cx.keep, core::mem::take(words), true, |w, h| (mid - w / 2, if top - h >= v.e.safe_area().y { top - h } else { bottom }));
                self.board.lights(cx.keep, mouse)
            }
        }
        Said::Mine
    }
    fn writes(&self) -> (&str, [usize; 4], Rect) { (self.edit.text(), self.edit.tells(), self.cursor(self.edit.at())) }
    fn over(&self) -> ([Rect; 2], Option<&Board>) { (self.at, Some(&self.board).filter(|_| self.menu)) }
    fn show_over(&mut self, v: &View, keep: &mut Keep, c: &mut Canvas) {
        let (picks, r) = (self.edit.from() != self.edit.at(), v.e.d(11));
        for (i, g) in self.at.into_iter().enumerate() {
            if g.is_empty() { continue }
            c.round(g, r, 0, Role::Accent);
            // a drop: the corner it hangs by is square; the cursor's own goes on into the cursor
            let w = (self.edit.font.1 / 8).max(2);
            c.fill(if picks { Rect::new(if i == 0 { g.right() - r } else { g.x }, g.y, r, r) } else { Rect::new(g.x + g.w / 2 - w / 2, g.y, w, r) }, Role::Accent)
        }
        self.board.show(v, keep, c)
    }
}
