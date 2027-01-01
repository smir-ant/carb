//! Where in a picture a QR lies, and what is in it: by its three large eyes, whatever way it is turned, tilted, bent or mirrored.
use crate::{Code, Kind, first, grey::{At, Edge, Grey, Lines, Own, less, long, plus, root}, plan::{self, Is}, sheet::{Sheet, around}};
use alloc::{string::String, vec::Vec};
use carb::Grow;
use carb_kernels::grey::{self as k, View};
use core::f32::consts::FRAC_1_SQRT_2;

/// One of the large eyes: its middle, how wide one of its squares is there, how much it looks like one, and whether it is a light
/// one on dark.
#[derive(Clone, Copy)] struct Eye { at: At, one: f32, like: f32, light: bool }
/// The middle and the width of a square, if these six edges are those of an eye: one, one, three, one, one.
fn is_eye(e: &[Edge]) -> Option<(f32, f32, bool)> {
    let [a, b, c, d, e, f] = e else { return None };
    let one = (f.at - a.at) / 7.0;
    // what is blurred makes the middle narrower
    let near = |a: &Edge, b: &Edge, k: f32, less: f32| { let v = b.at - a.at; v > one * less && v < one * (k + 0.6 + k / 10.0) };
    (one > 1.0 && near(a, b, 1.0, 0.4) && near(b, c, 1.0, 0.4) && near(c, d, 3.0, 1.6) && near(d, e, 1.0, 0.4) && near(e, f, 1.0, 0.4)).then_some(((a.at + f.at) / 2.0, one, a.light))
}
/// The same along a line through its middle: how far off the middle is, and how wide a square is that way.
fn through(g: &Grey, l: &mut Lines, eye: &Eye, way: At, sharp: bool) -> Option<(f32, f32)> {
    // an eye of any size is so many places
    let step = (eye.one / 6.0).max(1.0);
    let n = (eye.one * 9.0 / step) as i32;
    let all = l.along(g, plus(eye.at, way, -step * n as f32), way.map(|v| v * step), n as usize * 2 + 1, if sharp { (eye.one / step + 0.5) as usize } else { 0 });
    all.windows(6).filter_map(is_eye).filter(|(_, _, light)| *light == eye.light).map(|(at, one, _)| ((at - 0.5 - n as f32) * step, one * step))
        .filter(|(off, one)| off.abs() < eye.one * 1.5 && *one < eye.one * 2.5 && *one > eye.one * 0.4).min_by(|a, b| a.0.abs().total_cmp(&b.0.abs()))
}
/// How wide a square of it is that way.
fn wide(g: &Grey, l: &mut Lines, e: &Eye, way: At) -> f32 { through(g, l, e, way, false).or_else(|| through(g, l, e, way, true)).map_or(e.one, |t| t.1) }
/// The side of a square of an eye turned by 0, 18, 36, 54 and 72 degrees that is one wide in a row: a row cuts a turned one aslant.
const TURNS: [At; 5] = [[1.0, 0.0], [0.905, 0.294], [0.655, 0.476], [0.476, 0.655], [0.294, 0.905]];
/// Looks at it as it is and made sharp, for what is blurred; and then at one half as large, for what is larger, noisy or blurred
/// more. An eye that is lost in one of them is there in another.
fn sizes(g: &Grey, l: &mut Lines, by: f32, turn: Option<u32>, all: &mut Vec<Eye>) {
    let small = Own::half(g);
    let small = small.grey().filter(|s| s.w.min(s.h) > 100);
    if turn.is_none_or(|t| t.is_multiple_of(2) == (by == 1.0)) {
        // only the rows close to the middle of an eye that is turned go through it as they should. The whole of a large picture takes long,
        // so of the camera's each shows others of them
        let rows = if let Some(t) = turn && g.w * g.h > 400_000 { ((t / 2 % 4) as i32, 4) } else { (0, 2) };
        for sharp in [0, 3] { eyes(g, l, sharp, by, if small.is_some() { MOST } else { f32::MAX }, rows, all) }
    }
    if let Some(s) = small { sizes(&s, l, by * 2.0, turn, all) }
}
/// Squares of more points are seen in a picture half as large too, and there they cost a quarter.
const MOST: f32 = 7.0;
/// Every eye that is seen; `sharp`: when it is made sharp before; `by`: how many points of the whole picture one of `g` is.
fn eyes(g: &Grey, l: &mut Lines, sharp: usize, by: f32, most: f32, (from, step): (i32, usize), all: &mut Vec<Eye>) {
    let mut line: Vec<(f32, f32, bool)> = Vec::new();
    for y in (from..g.h).step_by(step) {
        line.clear();
        carb::fill(&mut line, l.of(g.row(y), sharp).windows(6).filter_map(is_eye));
        for (x, one, light) in line.iter().copied() {
            let mut new = Eye { at: [x, y as f32 + 0.5], one, like: 0.0, light };
            if one > most || all.iter().any(|e| e.light == light && (e.at[0] - x * by).abs() < e.one * 1.5 && (e.at[1] - new.at[1] * by).abs() < e.one * 3.0) { continue }
            // in most places it is noise that looks so, and the next row knows nothing of it
            let part = |y: i32| g.row(y).get((x - one * 3.5) as usize..(x + one * 3.5) as usize).unwrap_or(&[]);
            if !k::alike(part(y), part(if y + 1 < g.h { y + 1 } else { y - 1 })) { continue }
            let Some((dy, high)) = through(g, l, &new, [0.0, 1.0], sharp > 0) else { continue };
            new.at[1] += dy;
            let Some((dx, wide)) = through(g, l, &new, [1.0, 0.0], sharp > 0) else { continue };
            new.at[0] += dx;
            new.one = (high + wide) / 2.0;
            if through(g, l, &new, [FRAC_1_SQRT_2, FRAC_1_SQRT_2], sharp > 0).is_none() && through(g, l, &new, [FRAC_1_SQRT_2, -FRAC_1_SQRT_2], sharp > 0).is_none() { continue }
            // it may be turned in any way
            let turned = TURNS.map(|[c, s]| (eye_at(g, new.at, [c * wide, s * high], [-s * wide, c * high], light), long([c, s])));
            let (like, k) = turned.into_iter().max_by(|a, b| a.0.total_cmp(&b.0)).unwrap_or((0.0, 1.0));
            (new.like, new.one) = (like, new.one * k);
            if all.len() > 200 { first(all, |e| e.like); }
            if new.like > 0.35 { all.add(Eye { at: new.at.map(|v| v * by), one: new.one * by, ..new }); }
        }
    }
}

/// All codes that lie in it.
pub fn codes(g: &Grey, turn: Option<u32>, found: &mut Vec<Code>) {
    let (mut all, mut l) = (Vec::new(), Lines::default());
    sizes(g, &mut l, 1.0, turn, &mut all);
    let mut eyes = Vec::new();
    while eyes.len() < 20 && let Some(e) = first(&mut all, |e| -e.like) { eyes.add(e); }
    let mut tries: Vec<(f32, [Eye; 3])> = Vec::new();
    for a in &eyes { for (i, b) in eyes.iter().enumerate() { for c in eyes.iter().skip(i + 1) { if let Some(t) = three([*a, *b, *c]) { tries.add(t); } } } }
    // of those that lie well, those whose eyes are most like eyes
    let mut best: Vec<(f32, [Eye; 3])> = Vec::new();
    while best.len() < 40 && let Some((_, t)) = first(&mut tries, |t| t.0) { if let Some(t) = like(g, &mut l, t) { best.add(t); } }
    let many = found.len();
    reads(g, best, found);
    if found.len() > many { return }
    // where two are, the third may be too blurred to be one by itself: but it is known where it must be
    let mut best: Vec<(f32, [Eye; 3])> = Vec::new();
    for (a, b) in [(0, 1), (0, 2), (1, 2)] {
        let (Some(a), Some(b)) = (eyes.get(a), eyes.get(b)) else { break };
        // what only looks a little like an eye is one by chance
        if a.like.min(b.like) < 0.5 || a.light != b.light || a.one > b.one * 1.6 || b.one > a.one * 1.6 { continue }
        let d = less(b.at, a.at);
        let side = [-d[1], d[0]];
        // the two are at one side, and a tilted sheet is narrower across it; or they lie over against each other
        let mut add = |t: Option<[Eye; 3]>| if let Some(t) = t.and_then(three) { best.add((t.1.iter().map(|e| e.like).sum(), t.1)); };
        for k in [1.0, 0.75, 0.55, -1.0, -0.75, -0.55] { for (a, b) in [(a, b), (b, a)] { add(third(g, [a, b], plus(a.at, side, k), d, k).map(|c| [*a, *b, c])) } }
        for k in [0.5, -0.5] { add(third(g, [a, b], plus(plus(a.at, d, 0.5), side, k), plus(d, side, 1.0), 1.0).map(|c| [c, *a, *b])) }
    }
    reads(g, best, found);
}
/// Two eyes with what looks most like a third near a place; `way`: along which its sides are, `narrow`: how much narrower it is
/// across that.
fn third(g: &Grey, [a, b]: [&Eye; 2], near: At, way: At, narrow: f32) -> Option<Eye> {
    let k = a.one / long(way).max(1.0);
    let (p, q) = (way.map(|v| v * k), [-way[1] * k * narrow, way[0] * k * narrow]);
    let reach = (long(less(b.at, a.at)) * 0.15 / a.one) as i32 + 1;
    let mut best = Eye { at: near, like: 0.0, ..*a };
    for i in -reach..=reach { for j in -reach..=reach {
        let at = plus(plus(near, p, i as f32), q, j as f32);
        let like = eye_at(g, at, p, q, a.light);
        if like > best.like { (best.like, best.at) = (like, at) }
    } }
    (best.like > 0.4).then_some(best)
}
/// How badly three eyes lie to be those of one code, `a` being its corner; and then the second is to the right of it when the last
/// is below.
fn three([a, b, c]: [Eye; 3]) -> Option<(f32, [Eye; 3])> {
    let (least, largest) = (a.one.min(b.one).min(c.one), a.one.max(b.one).max(c.one));
    if a.like + b.like + c.like < 1.4 || largest > least * 2.2 || a.light != b.light || a.light != c.light { return None }
    // the corner lies over against the longest side, if it is not tilted much
    let far = |p: &Eye, q: &Eye| long(less(p.at, q.at));
    let (l, p, q) = (far(&b, &c), far(&a, &b), far(&a, &c));
    let (s, m) = (p.min(q), p.max(q));
    if s < least * 8.0 || s > largest * 200.0 || m > s * 2.5 || l * l > (s * s + m * m) * 1.8 || l * l < (s * s + m * m) * 0.45 { return None }
    let off = |v: f32| if v > 1.0 { v - 1.0 } else { 1.0 - v };
    let ([bx, by], [cx, cy]) = (less(b.at, a.at), less(c.at, a.at));
    let (b, c) = if bx * cy - by * cx > 0.0 { (b, c) } else { (c, b) };
    Some((off(l * l / (s * s + m * m)) + off(m / s) + off(largest / least) - (a.like + b.like + c.like) * 2.0, [a, b, c]))
}
/// Reads what lies between eyes, the best first.
fn reads(g: &Grey, mut best: Vec<(f32, [Eye; 3])>, found: &mut Vec<Code>) {
    let mut used: Vec<At> = Vec::new();
    for _ in 0..8 {
        let Some((_, t)) = first(&mut best, |t| -t.0) else { break };
        if t.iter().any(|e| used.iter().any(|u| long(less(*u, e.at)) < e.one * 3.0)) { continue }
        let Some((lies, text)) = code(g, t) else { continue };
        for e in t { used.add(e.at); }
        found.add(Code { kind: Kind::Qr, text, at: lies.corners() });
    }
}
/// What lies between three eyes, and what it says.
fn code(g: &Grey, t: [Eye; 3]) -> Option<(Lies, String)> {
    let mut all = lies(g, t);
    for _ in 0..3 {
        let Some((_, mut l)) = first(&mut all, |l| -l.0).filter(|l| l.0 > 0.3) else { break };
        // as it lies on a table, and if that does not do, as it lies on a bottle
        for bends in [false, true] {
            l.settles(g, bends);
            if l.sure(g) < 0.5 { break }
            if let Some(text) = Sheet::new(l.v, l.look(g, &[0.3, 0.5, 0.7])).says() { return Some((l, text)) }
        }
    }
    None
}
/// How much the three look like eyes, 1 being the most, and where they do so most.
fn like(g: &Grey, l: &mut Lines, t: [Eye; 3]) -> Option<(f32, [Eye; 3])> {
    let way = |to: &Eye| { let d = less(to.at, t[0].at); let l = long(d).max(1.0); d.map(|v| v / l) };
    let ways = [way(&t[1]), way(&t[2])];
    let mut least = 1.0f32;
    let mut one = |e: Eye| {
        let [p, q] = ways.map(|d| { let one = wide(g, l, &e, d); d.map(|v| v * one) });
        let (mut best, mut to) = ((eye_at(g, e.at, p, q, e.light), e.at), e.at);
        for step in [0.5, 0.25] {
            for i in -2..=2 { for j in -2..=2 {
                let at = plus(plus(to, p, i as f32 * step), q, j as f32 * step);
                let fit = eye_at(g, at, p, q, e.light);
                if fit > best.0 { best = (fit, at) }
            } }
            to = best.1;
            // half a square off its place, an eye still looks like one
            if best.0 < 0.25 { return None }
        }
        least = least.min(best.0);
        (least > 0.4).then_some(Eye { at: best.1, ..e })
    };
    let new = [one(t[0])?, one(t[1])?, one(t[2])?];
    Some((least, new))
}
/// How much like an eye it looks there, `p` and `q` being the sides of one of its squares.
fn eye_at(g: &Grey, at: At, p: At, q: At, light: bool) -> f32 {
    let [a, all] = g.eye(at, p, q);
    // one that is nothing else has the most, root(33 * 48) / 81
    (if light { -a } else { a }) * 0.4914 / root(all.max(81.0) / 81.0)
}

/// Takes the four corners of a square, one after another, to these four.
fn square([[x0, y0], [x1, y1], [x2, y2], [x3, y3]]: [At; 4]) -> View {
    let ([ax, ay], [bx, by], [sx, sy]) = ([x1 - x2, y1 - y2], [x3 - x2, y3 - y2], [x0 - x1 + x2 - x3, y0 - y1 + y2 - y3]);
    let det = ax * by - bx * ay;
    let det = if det.abs() < 1e-6 { 1e-6 } else { det };
    let (g, h) = ((sx * by - bx * sy) / det, (ax * sy - sx * ay) / det);
    [x1 - x0 + g * x1, x3 - x0 + h * x3, x0, y1 - y0 + g * y1, y3 - y0 + h * y3, y0, g, h, 1.0]
}
/// What lies where, in the picture: the four points that lie three and a half squares from the edges, and how much it is bent
/// between them.
#[derive(Clone, Copy)] struct Lies { v: i32, light: bool, put: [f32; 14] }
/// Squares to look at, from the first of those four points: where they are, what is there (1 is dark, -1 light, 0 is not known) and
/// how dark it is around them; and how dark they are.
struct Seen { at: Vec<At>, is: Vec<[f32; 2]>, dark: Vec<f32> }
impl Seen {
    /// `is`: how dark each must be, what is there. How far they are from what is around them, all of them together.
    fn sum(&self, f: impl Fn(f32, f32) -> f32) -> f32 { self.dark.iter().zip(&self.is).map(|(v, [is, mid])| f(v - mid, *is)).sum() }
}
impl Lies {
    fn view(&self) -> (f32, View, [f32; 6]) { let [a, b, c, d, e, f, g, h, bend @ ..] = self.put; (1.0 / (plan::across(self.v) - 7) as f32, square([[a, b], [c, d], [e, f], [g, h]]), bend) }
    /// Where in the picture this is of it, in squares from its corner.
    fn to(&self, [x, y]: At) -> At { let (far, view, bend) = self.view(); k::laid([x - 3.5, y - 3.5], far, &view, &bend) }
    /// How dark it is there; the darker the more.
    fn dark(&self, g: &Grey, to: &mut [f32], at: &[At]) {
        let (far, view, bend) = self.view();
        g.sheet(to, at, far, &view, &bend);
        if !self.light { for v in to { *v = -*v } }
    }
    /// The same for each of its squares, by so many points of it.
    fn look(&self, g: &Grey, points: &[f32]) -> Vec<f32> {
        let n = plan::across(self.v);
        let (mut all, mut one, mut at): (Vec<f32>, Vec<f32>, Vec<At>) = (Vec::new(), Vec::new(), Vec::new());
        for v in [&mut all, &mut one] { carb::fill(v, (0..n * n).map(|_| 0.0)) }
        for dy in points { for dx in points {
            at.clear();
            carb::fill(&mut at, (0..n * n).map(|i| { let (x, y) = super::place(i, n); [x as f32 + dx - 3.5, y as f32 + dy - 3.5] }));
            self.dark(g, &mut one, &at);
            for (a, v) in all.iter_mut().zip(&one) { *a += v / (points.len() * points.len()) as f32 }
        } }
        all
    }
    /// The squares by which it is judged: those that are the same in every code, and some of the others.
    fn squares(&self, g: &Grey, all: bool) -> Seen {
        let n = plan::across(self.v);
        let every = (n * n / 900).max(1);
        let mut to = Seen { at: Vec::new(), is: Vec::new(), dark: Vec::new() };
        for (i, mid) in (0..n * n).zip(around(&self.look(g, &[0.5]), n)) {
            let (x, y) = super::place(i, n);
            let is = match plan::is(self.v, x, y) { Is::Fixed(d) => if d { 1.0 } else { -1.0 }, _ => if all && i.checked_rem(every) == Some(0) { 0.0 } else { continue } };
            to.at.add([x as f32 - 3.0, y as f32 - 3.0]);
            to.is.add([is, mid]);
            to.dark.add(0.0);
        }
        to
    }
    /// How well it lies: what is known must be so, and of what is not known the most is seen from the middle of its squares.
    fn fits(&self, g: &Grey, s: &mut Seen) -> f32 { self.dark(g, &mut s.dark, &s.at); s.sum(|v, is| if is == 0.0 { v.abs() } else { v * is * 2.0 }) }
    /// How much of what is known is there: 1 is all of it.
    fn sure(&self, g: &Grey) -> f32 {
        let mut s = self.squares(g, false);
        self.dark(g, &mut s.dark, &s.at);
        s.sum(|v, is| v * is) / (s.sum(|v, _| v.abs()) + 1e-3)
    }
    /// Moves each of the four until it lies no better; `bends`: and bends it.
    fn settles(&mut self, g: &Grey, bends: bool) {
        let mut squares = self.squares(g, true);
        let [a, b, c, d, _, _, e, f, ..] = self.put;
        let one = long(less([a, b], [c, d])).max(long(less([a, b], [e, f]))) / (plan::across(self.v) - 7) as f32;
        let mut best = self.fits(g, &mut squares);
        let (mut step, many, small) = (one * 0.6, if bends { 14 } else { 8 }, 0.5 / plan::across(self.v) as f32);
        for _ in 0..6 {
            for i in 0..many { for way in [1.0, -1.0] {
                let mut new = *self;
                if let Some(p) = new.put.get_mut(i) { *p += way * if i < 8 { step } else { step / one * small * 4.0 } }
                let fit = new.fits(g, &mut squares);
                if fit > best { (best, *self) = (fit, new) }
            } }
            step *= 0.6;
        }
    }
    /// The small eye nearest to the corner that has no large one tells how much the code is tilted.
    fn tilted(&mut self, g: &Grey) {
        if self.v < 2 { return }
        let n = plan::across(self.v) as f32;
        let reach = 8 + self.v;
        let mut best = (0.0, [0.0; 2]);
        // each point is a square of many such eyes
        let (from, w) = (n - 12.0 - reach as f32 / 2.0, reach * 2 + 9);
        let at = carb::gather((0..w * w).map(|i| { let (x, y) = super::place(i, w); [x, y].map(|v| from + v as f32 / 2.0) }));
        let mut seen = carb::gather(at.iter().map(|_| 0.0));
        self.dark(g, &mut seen, &at);
        for (i, j) in (-reach..=reach).flat_map(|i| (-reach..=reach).map(move |j| (i, j))) {
            let at = [n - 6.5 + i as f32 / 2.0, n - 6.5 + j as f32 / 2.0];
            let [x, y] = [i, j].map(|v| (v + reach) as usize);
            let all: [f32; 25] = core::array::from_fn(|k| seen.get((y + k / 5 * 2) * w as usize + x + k % 5 * 2).copied().unwrap_or(0.0));
            let mid = all.iter().sum::<f32>() / 25.0;
            // 17 of its squares are dark, and 8 light
            let (a, b) = all.iter().enumerate().fold((0.0, 1e-3), |(a, b), (i, v)| { let dark = (i % 5).abs_diff(2).max((i / 5).abs_diff(2)) != 1; let v = v - mid; (a + if dark { v * 8.0 } else { v * -17.0 }, b + v * v) });
            let fit = a * a.abs() / b / 3400.0 - (i.abs() + j.abs()) as f32 * 0.004;
            if fit > best.0 { best = (fit, at) }
        }
        if best.0 < 0.4 { return }
        // the first three stay, and the fourth goes where it takes the small eye with it
        let (e, m, seen) = (n - 3.5, n - 6.5, self.to(best.1));
        let [a, b, c, d, _, _, p, q, ..] = self.put;
        let new = after(&square([[a, b], [c, d], seen, [p, q]]), &back(&square([[3.5, 3.5], [e, 3.5], [m, m], [3.5, e]])));
        let to = k::view(&new, [e, e]);
        if let [.., x, y, _, _, _, _, _, _, _, _] = &mut self.put && long(less(to, seen)) < long(less([a, b], [c, d])) { [*x, *y] = to }
    }
    fn corners(&self) -> [[i32; 2]; 4] { let n = plan::across(self.v) as f32; [[0.0, 0.0], [n, 0.0], [n, n], [0.0, n]].map(|p| self.to(p).map(|v| v as i32)) }
}
/// First `b`, then `a`; and the way back.
fn after(a: &View, b: &View) -> View { core::array::from_fn(|i| (0..3).map(|k| a.get(i / 3 * 3 + k).unwrap_or(&0.0) * b.get(k * 3 + i % 3).unwrap_or(&0.0)).sum()) }
fn back([a, b, c, d, e, f, g, h, i]: &View) -> View { [e * i - f * h, c * h - b * i, b * f - c * e, f * g - d * i, a * i - c * g, c * d - a * f, d * h - e * g, b * g - a * h, a * e - b * d] }
/// In what ways it may lie, and how sure each is.
fn lies(g: &Grey, [a, b, c]: [Eye; 3]) -> Vec<(f32, Lies)> {
    // how many squares lie between two eyes; and how much farther away the second is. A square seen from as far away again is half as
    // wide, and half as wide once more along the way that leads there
    let line = &mut Lines::default();
    let mut way = |b: Eye| {
        let d = less(b.at, a.at);
        let l = long(d).max(1.0);
        let d = d.map(|v| v / l);
        let (here, there) = (wide(g, line, &a, d), wide(g, line, &b, d));
        (l / root(here * there), root(here / there))
    };
    let ((right, far_b), (down, far_c)) = (way(b), way(c));
    let v = ((right + down) / 2.0 - 10.0) / 4.0 + 0.5;
    // so it follows where the fourth corner is
    let k = 1.0 / (far_b + far_c - 1.0).max(0.2);
    let [dx, dy] = [0, 1].map(|i| { let at = |e: Eye| e.at.get(i).copied().unwrap_or(0.0); (at(b) * far_b + at(c) * far_c - at(a)) * k });
    let put = [a.at[0], a.at[1], b.at[0], b.at[1], dx, dy, c.at[0], c.at[1], 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
    // a tilted one may be of another version than it seems
    let mut all: Vec<(f32, Lies)> = Vec::new();
    for v in [0, 1, -1, 2, -2].map(|by| v as i32 + by).into_iter().filter(|v| (1..=40).contains(v)) {
        let l = Lies { v, light: a.light, put };
        let mut t = l;
        t.tilted(g);
        let (p, q) = (l.sure(g), t.sure(g));
        all.add(if q > p { (q, t) } else { (p, l) });
        // there is no doubt
        if p.max(q) > 0.9 { break }
    }
    all
}
