//! A picture as readers of codes want it: how light each point is, and where along a line that changes. Nothing is called dark
//! or light: what is pale, in shade or blurred has its edges too.
use alloc::vec::Vec;
use carb::{Drawing, Grow};
use carb_kernels::grey as k;
pub use k::{At, Grey, plus, root};

pub fn less([a, b]: At, [x, y]: At) -> At { [a - x, b - y] }
pub fn long([x, y]: At) -> f32 { root(x * x + y * y) }

/// One that is ours.
pub struct Own { w: usize, px: Vec<u8> }
impl Own {
    pub fn new(d: &Drawing) -> Own {
        let mut px = carb::bytes(d.px().len());
        k::grey(&mut px, d.px());
        Own { w: d.w() as usize, px }
    }
    /// Half as wide and high.
    pub fn half(g: &Grey) -> Own {
        let w = g.w as usize / 2;
        let mut px = carb::bytes(w * (g.h as usize / 2));
        for (y, to) in (0..).step_by(2).zip(px.chunks_mut(w.max(1))) { k::half(to, g.row(y), g.row(y + 1)) }
        Own { w, px }
    }
    /// `None`: nothing is in it.
    pub fn grey(&self) -> Option<Grey<'_>> { Grey::new(&self.px, self.w, [self.w, self.px.len().checked_div(self.w)?]) }
}
/// An edge lies where half of the way from the lightest to the darkest beside it is done: so it lies in the same place however
/// blurred it is. `light`: what comes after it is lighter.
#[derive(Clone, Copy)] pub struct Edge { pub at: f32, pub light: bool }
fn room(v: &mut Vec<u8>, n: usize) { if v.len() != n { v.clear(); carb::fill(v, core::iter::repeat_n(0, n)); } }
/// Where along a line it changes; and what is needed for that, once for all lines.
#[derive(Default)] pub struct Lines { line: Vec<u8>, sharp: Vec<u8>, parts: Vec<u8>, all: Vec<Edge> }
impl Lines {
    /// `sharp`: what is blurred over so many points is made sharp before.
    pub fn of(&mut self, line: &[u8], sharp: usize) -> &[Edge] {
        self.all.clear();
        let line = if sharp == 0 { line } else { room(&mut self.sharp, line.len()); k::sharp(&mut self.sharp, line, sharp); &self.sharp };
        room(&mut self.parts, line.len().div_ceil(16) * 3);
        k::parts(&mut self.parts, line);
        let grey = |i: usize| line.get(i).copied().unwrap_or(255) as f32;
        k::edges(line, &self.parts, &mut |a, b| {
            let (p, q) = (grey(a), grey(b));
            let (half, down) = ((p + q) / 2.0, p > q);
            let half_way = (a..b).find(|i| if down { grey(i + 1) <= half } else { grey(i + 1) >= half });
            let at = half_way.map_or(b as f32, |i| { let (p, q) = (grey(i), grey(i + 1)); if p == q { i as f32 } else { i as f32 + (p - half) / (p - q) } });
            self.all.add(Edge { at: at + 0.5, light: !down });
        });
        &self.all
    }
    /// The same of a line that lies in the picture in another way.
    pub fn along(&mut self, g: &Grey, from: At, step: At, n: usize, sharp: usize) -> &[Edge] {
        let mut line = core::mem::take(&mut self.line);
        room(&mut line, n);
        g.line(&mut line, from, step);
        self.of(&line, sharp);
        self.line = line;
        &self.all
    }
}
