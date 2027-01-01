//! Where a thing stands is what its words say. The same is told here a second time, plainly, one child after another, and any page is painted by both.
use carb::{Align, App, Build, Drawing, Env, Len::{self, *}, Live, Look, Rect, Role, Spread, Window};
use carb_laws::{Lines as _, Rng, all, look::look, seeds};
use std::cell::RefCell;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Is { Row, Col, Stack, Rest, Box, Gone }
#[derive(Clone)]
struct Thing { is: Is, w: Len, h: Len, min_h: i16, max_w: i16, pad: [i16; 4], gap: i16, align: Align, spread: Spread, radius: i16, ring: i16, colour: u32, bg: Option<Role>, kids: Vec<Thing> }
thread_local! { static PAGE: RefCell<Option<Thing>> = const { RefCell::new(None) } }

fn thing(n: &mut Rng, deep: u32, colour: &mut u32) -> Thing {
    let is = match n.below(if deep == 0 { 3 } else { 10 }) { 0 | 3 => Is::Row, 1 | 4 => Is::Col, 2 | 5 => Is::Stack, 6 => Is::Rest, 9 => Is::Gone, _ => Is::Box };
    let few = |n: &mut Rng, most: u64| if n.below(3) == 0 { n.below(most) as i16 } else { 0 };
    let pad = [few(n, 14), few(n, 14), few(n, 14), few(n, 14)];
    let (min_h, gap) = (few(n, 50), few(n, 12));
    let max_w = if n.below(5) == 0 { n.below(90) as i16 } else { i16::MAX };
    let len = |n: &mut Rng| match n.below(5) { 0 => Fill, 1 => Dp(n.below(70) as i16), _ => Fit };
    let (mut w, mut h) = if is == Is::Box { (Dp(n.below(60) as i16), Dp(n.below(60) as i16)) } else { (len(n), len(n)) };
    if deep == 0 { (w, h) = (Fill, Fill) }
    *colour += 1;
    let mine = *colour;
    let align = [Align::Start, Align::Center, Align::End][n.below(3) as usize];
    let spread = [Spread::Start, Spread::Center, Spread::End, Spread::Between, Spread::Around, Spread::Evenly][n.below(6) as usize];
    let many = if matches!(is, Is::Row | Is::Col | Is::Stack | Is::Gone) { n.below(5 - deep as u64) } else { 0 };
    let radius = if n.below(3) == 0 { 1 } else { 0 };
    Thing { is, w, h, min_h, max_w, pad, gap, align, spread, radius, ring: 0, colour: mine, bg: Some(Role::Own(mine)), kids: (0..many).map(|_| thing(n, deep + 1, colour)).collect() }
}
fn build(u: &mut Build<Page, (), ()>, t: &Thing) {
    let kids = |u: &mut Build<Page, (), ()>| for k in &t.kids { build(u, k) };
    macro_rules! said { ($made:expr) => {{
            let made = $made.size(t.w, t.h).min_h(t.min_h).max_w(t.max_w).pad(t.pad[0], t.pad[1], t.pad[2], t.pad[3]).radius(t.radius).ring(t.ring);
            if let Some(bg) = t.bg { made.bg(bg) } else { made }
        }} }
    match t.is {
        Is::Row => { said!(u.row(kids)).gap(t.gap).align(t.align).spread(t.spread); }
        Is::Col => { said!(u.col(kids)).gap(t.gap).align(t.align).spread(t.spread); }
        Is::Stack => { said!(u.stack(kids)).align(t.align); }
        Is::Rest => { said!(u.space()); }
        Is::Box => { said!(u.boxed(0, 0)); }
        Is::Gone => { said!(u.when(|_, _| false, kids)); }
    }
}
struct Page;
impl App for Page {
    type Msg = ();
    fn look() -> &'static Look { look() }
    fn screen(u: &mut Build<Self, (), ()>) { PAGE.with_borrow(|p| if let Some(t) = p { build(u, t) }) }
    fn update(&mut self, _: ()) {}
}

/// The same by hand.
struct Plain { env: Env, px: Vec<u32>, /** what is painted, in what place and how much of it is seen */ all: Vec<(Box4, Box4, Role, [i16; 2])> }
type Box4 = [i32; 4]; // left, top, right, bottom
impl Plain {
    fn d(&self, v: i16) -> i32 { (v as f64 * self.env.dp as f64 / 256.0 + 0.5).floor() as i32 }
    /// How large it is where there is room for `room` across the page.
    fn size(&self, t: &Thing, room: i32) -> (i32, i32) {
        if t.is == Is::Gone { return (0, 0) }
        let [top, right, bottom, left] = t.pad.map(|p| self.d(p));
        let room = if let Dp(w) = t.w { self.d(w).min(room) } else { room }.min(self.d(t.max_w)).max(0);
        let within = (room - left - right).max(0);
        let (w, h) = match t.is {
            Is::Stack => self.there(t).map(|k| self.size(k, within)).fold((0, 0), |a, k| (a.0.max(k.0), a.1.max(k.1))),
            Is::Col => { let all: Vec<_> = self.there(t).map(|k| self.size(k, within)).collect(); (all.iter().map(|k| k.0).max().unwrap_or(0), all.iter().map(|k| k.1).sum::<i32>() + self.d(t.gap) * (all.len() as i32 - 1).max(0)) }
            Is::Row => {
                let lines = self.lines(t, within);
                let wide = lines.iter().map(|l| { l.iter().map(|k| k.1).sum::<i32>() + self.d(t.gap) * (l.len() as i32 - 1) }).max().unwrap_or(0);
                (wide, lines.iter().map(|l| l.iter().map(|k| k.2).max().unwrap_or(0)).sum::<i32>() + self.d(t.gap) * (lines.len() as i32 - 1).max(0))
            }
            _ => (0, 0),
        };
        (if t.w == Fit { (w + left + right).min(room) } else { room }, if let Dp(h) = t.h { self.d(h) } else { (h + top + bottom).max(self.d(t.min_h)) })
    }
    fn there<'t>(&self, t: &'t Thing) -> impl Iterator<Item = &'t Thing> { t.kids.iter().filter(|k| k.is != Is::Gone) }
    /// What stands in each line of a row, how wide and how high.
    fn lines<'t>(&self, t: &'t Thing, long: i32) -> Vec<Vec<(&'t Thing, i32, i32)>> {
        let gap = self.d(t.gap);
        let mut lines: Vec<Vec<(&Thing, i32, i32)>> = Vec::new();
        let mut left = 0;
        for k in self.there(t) {
            let (g, (w, h)) = (grows(k, Is::Row), self.size(k, long));
            let w = if g { 0 } else { w };
            match lines.last_mut() {
                Some(l) if g || gap + w <= left => { l.push((k, w, h)); left -= gap + w }
                _ => { lines.push(vec![(k, w, h)]); left = long - w }
            }
        }
        for l in &mut lines {
            let mut left = (long - l.iter().map(|k| k.1).sum::<i32>() - gap * (l.len() as i32 - 1)).max(0);
            let mut open: Vec<_> = l.iter_mut().filter(|k| grows(k.0, Is::Row)).collect();
            // who may be only as wide as so much, or less, has that; the others share the rest
            while let Some(i) = open.iter().position(|k| self.d(k.0.max_w) < left / open.len() as i32) { let k = open.remove(i); k.1 = self.d(k.0.max_w); left -= k.1 }
            let n = open.len() as i32;
            for (i, k) in open.iter_mut().enumerate() { k.1 = (left / (n - i as i32)).min(self.d(k.0.max_w)); left -= k.1 }
            for k in l.iter_mut().filter(|k| grows(k.0, Is::Row)) { k.2 = self.size(k.0, k.1).1 }
        }
        lines
    }
    fn paint(&mut self, t: &Thing, [mut l, mut to, mut r, mut b]: Box4, clip: Box4) {
        if t.is == Is::Gone { return }
        let mut pad = t.pad.map(|p| self.d(p));
        // what comes to the edge of the safe area goes on to that of the window
        let e = self.env;
        if t.radius == 0 {
            if b == e.h - e.safe[2] { b = e.h; pad[2] += e.safe[2] }
            if l == e.safe[3] { l = 0; pad[3] += e.safe[3] }
            if to == e.safe[0] { to = 0; pad[0] += e.safe[0] }
            if r == e.w - e.safe[1] { r = e.w; pad[1] += e.safe[1] }
        }
        let vis = [l.max(clip[0]), to.max(clip[1]), r.min(clip[2]), b.min(clip[3])];
        if let Some(bg) = t.bg { self.all.push(([l, to, r, b], vis, bg, [t.radius, t.ring])) }
        for y in vis[1]..vis[3] { for x in vis[0]..vis[2] {
            // so small a radius takes something of the pixels in the corners only: they are not looked at
            let corner = t.radius > 0 && (x < l + 2 || x >= r - 2) && (y < to + 2 || y >= b - 2);
            if let Some(p) = self.px.get_mut((y * e.w + x) as usize) { *p = if corner { NOBODY } else { t.colour } }
        } }
        let (left, top) = (l + pad[3], to + pad[0]);
        let (w, h) = ((r - l - pad[1] - pad[3]).max(0), (b - to - pad[0] - pad[2]).max(0));
        let across = |free: i32| match t.align { Align::Start => 0, Align::Center => free / 2, Align::End => free };
        match t.is {
            Is::Stack => for k in self.there(t).collect::<Vec<_>>() {
                let (kw, kh) = self.size(k, w);
                let (kw, kh) = (kw.min(w), if k.h == Fill { h } else { kh });
                let (x, y) = (left + across(w - kw), top + across(h - kh));
                self.paint(k, [x, y, x + kw, y + kh], vis)
            },
            Is::Col => {
                let all: Vec<_> = self.there(t).map(|k| (k, self.size(k, w))).collect();
                let gap = self.d(t.gap);
                let mut free = (h - all.iter().map(|k| if grows(k.0, Is::Col) { 0 } else { k.1.1 }).sum::<i32>() - gap * (all.len() as i32 - 1).max(0)).max(0);
                let mut many = all.iter().filter(|k| grows(k.0, Is::Col)).count() as i32;
                let spare = if many > 0 { 0 } else { free };
                let mut y = top;
                for (i, (k, (kw, kh))) in all.iter().enumerate() {
                    let kh = if grows(k, Is::Col) { let v = free / many; free -= v; many -= 1; v } else { *kh };
                    let kw = (*kw).min(w);
                    let (x, at) = (left + across(w - kw), y + before(t.spread, spare, i as i32, all.len() as i32));
                    self.paint(k, [x, at, x + kw, at + kh], vis);
                    y += kh + gap
                }
            }
            Is::Row => {
                let gap = self.d(t.gap);
                let lines = self.lines(t, w);
                let (mut y, mut left_h) = (top, h);
                for (n, line) in lines.iter().enumerate() {
                    let high = line.iter().map(|k| k.2).max().unwrap_or(0);
                    let room = if n + 1 == lines.len() { left_h } else { high };
                    let spare = { (w - line.iter().map(|k| k.1).sum::<i32>() - gap * (line.len() as i32 - 1)).max(0) };
                    let mut x = left;
                    for (i, (k, kw, kh)) in line.iter().enumerate() {
                        let kh = if k.h == Fill { room } else { (*kh).min(room) };
                        let (at, y) = (x + before(t.spread, spare, i as i32, line.len() as i32), y + across(room - kh));
                        self.paint(k, [at, y, at + kw, y + kh], vis);
                        x += kw + gap
                    }
                    y += high + gap;
                    left_h = (left_h - high - gap).max(0)
                }
            }
            _ => {}
        }
    }
}
fn before(s: Spread, spare: i32, i: i32, n: i32) -> i32 {
    match s { Spread::Start => 0, Spread::Center => spare / 2, Spread::End => spare, Spread::Between => if n > 1 { spare * i / (n - 1) } else { 0 }, Spread::Around => spare * (2 * i + 1) / (2 * n), Spread::Evenly => spare * (i + 1) / (n + 1) }
}
/// Does it take what the others leave?
fn grows(t: &Thing, of: Is) -> bool { if of == Is::Col { t.h == Fill } else { t.w == Fill } }
const NOBODY: u32 = u32::MAX;

#[test]
fn a_thing_stands_where_its_words_say() {
    all(seeds() * 40, |seed| {
        let mut n = Rng::new(seed);
        let mut colour = 0;
        let page = thing(&mut n, 0, &mut colour);
        let some = |n: &mut Rng| if n.below(3) == 0 { n.below(12) as i32 } else { 0 };
        let env = Env { w: 60 + n.below(140) as i32, h: 60 + n.below(140) as i32, dp: [256, 256, 384, 336][n.below(4) as usize], safe: [some(&mut n), some(&mut n), some(&mut n), some(&mut n)], still: true, ..Env::EMPTY };
        PAGE.set(Some(page.clone()));
        let mut win = Window::new(Page);
        win.resize(env);
        win.frame(0);
        let is = Live::picture(&win);
        let mut by = Plain { env, px: vec![0; (env.w * env.h) as usize], all: Vec::new() };
        // a screen lies on the page itself
        let whole = Thing { is: Is::Stack, w: Fill, h: Fill, min_h: 0, max_w: i16::MAX, pad: [0; 4], gap: 0, align: Align::Start, spread: Spread::Start, radius: 0, ring: 0, colour: 0, bg: None, kids: vec![page.clone()] };
        by.paint(&whole, [env.safe[3], env.safe[0], env.w - env.safe[1], env.h - env.safe[2]], [0, 0, env.w, env.h]);
        let colours: Vec<u32> = (0..=colour).map(|c| { let [r, g, b, a] = (look().light)(if c == 0 { Role::Page } else { Role::Own(c) }); u32::from_le_bytes([r, g, b, a]) }).collect();
        for y in 0..env.h { for (x, p) in is.line(y).into_iter().enumerate() {
            let want = by.px[(y * env.w) as usize + x];
            assert!(want == NOBODY || colours[want as usize] == p, "seed {seed}, {} x {}, at {x} {y}: it has to be {want}, and it is {:?}\n{env:?}\n{}", env.w, env.h, colours.iter().position(|c| *c == p), told(&page, 0));
        } }
    });
}
/// What lies under another thing need not be painted, and nothing else is left out: a page of things that are seen through, round or with a
/// border only is as if all of them had been painted one after another.
#[test]
fn what_is_hidden_only_is_not_painted() {
    fn dress(n: &mut Rng, t: &mut Thing) {
        t.bg = match n.below(6) { 0 => None, 1 => Some(Role::Glass), 2 => Some(Role::Scrim), _ => t.bg };
        t.radius = if n.below(3) == 0 { n.below(30) as i16 } else { 0 };
        t.ring = if n.below(5) == 0 { 1 + n.below(3) as i16 } else { 0 };
        // the more of them are as large as what they are in, the more is hidden
        if t.is != Is::Gone && n.below(2) == 0 { (t.w, t.h, t.pad, t.max_w) = (Fill, Fill, [0; 4], i16::MAX) }
        for k in &mut t.kids { dress(n, k) }
    }
    all(seeds() * 40, |seed| {
        let mut n = Rng::new(seed);
        let mut colour = 0;
        let mut page = thing(&mut n, 0, &mut colour);
        dress(&mut n, &mut page);
        let env = Env { w: 40 + n.below(100) as i32, h: 40 + n.below(100) as i32, ..Env::EMPTY };
        PAGE.set(Some(page.clone()));
        let mut win = Window::new(Page);
        win.resize(env);
        win.frame(0);
        let is = Live::picture(&win);
        let mut by = Plain { env, px: vec![0; (env.w * env.h) as usize], all: Vec::new() };
        let whole = Thing { is: Is::Stack, w: Fill, h: Fill, min_h: 0, max_w: i16::MAX, pad: [0; 4], gap: 0, align: Align::Start, spread: Spread::Start, radius: 0, ring: 0, colour: 0, bg: None, kids: vec![page.clone()] };
        by.paint(&whole, [0, 0, env.w, env.h], [0, 0, env.w, env.h]);
        let want = Drawing::new(look(), false, env.w, env.h, |all, c| {
            c.fill(all, Role::Page);
            for ([l, t, r, b], [vl, vt, vr, vb], bg, [radius, ring]) in &by.all {
                if vr > vl && vb > vt { c.within(Rect::new(*vl, *vt, vr - vl, vb - vt), |c| c.round(Rect::new(*l, *t, r - l, b - t), *radius as i32, *ring as i32, *bg)) }
            }
        });
        for y in 0..env.h { for (x, (is, want)) in is.line(y).into_iter().zip(want.px()[(y * env.w) as usize..].iter()).enumerate() {
            assert!(is == *want, "seed {seed}, {} x {}, at {x} {y}: {:?}, and it has to be {:?}\n{}", env.w, env.h, is.to_le_bytes(), want.to_le_bytes(), told(&page, 0))
        } }
    });
}
fn told(t: &Thing, deep: usize) -> String {
    let len = |l: Len| match l { Fit => "Fit".into(), Fill => "Fill".into(), Dp(v) => format!("{v}") };
    let mut s = format!("{:deep$}{} {:?} {} x {} min_h {} max_w {} pad {:?} gap {} {} {:?} radius {} ring {} {}\n", "", t.colour, t.is, len(t.w), len(t.h), t.min_h, t.max_w, t.pad, t.gap, match t.align { Align::Start => "start", Align::Center => "center", Align::End => "end" }, t.spread, t.radius, t.ring, match t.bg { None => "bare", Some(Role::Glass) => "glass", Some(Role::Scrim) => "scrim", _ => "" });
    for k in &t.kids { s += &told(k, deep + 2) }
    s
}
