//! What lies below a thing, seen through it as through frosted glass. It is painted once more, made small, smoothed and
//! kept; only when something down there changes is it made again.
use crate::{Canvas, Drawing, Env, Rect, Role, grow::{rows, rows_mut}, layout::{Cx, Nodes, show}, mix, motion::ONE, seen::{Row, follow, next, two}, text::Ink, ui::BAND};
use alloc::vec::Vec;

/// `at`: the part of the window it knows, `cell` pixels to a point of `small`.
pub(crate) struct Frost {
    dp: i16, at: Rect, cell: i32, small: Drawing,
    /// What the pixels of each row of `at` come to, cell by cell: a page that goes on takes them along. And the numbers these
    /// rows have now.
    sums: Vec<Row<Vec<[u16; 4]>>>, now: Vec<u64>,
}
/// So often each point becomes one half itself and a quarter each of its neighbours: that spreads it over two points.
const TIMES: usize = 8;
impl Frost {
    pub fn new(dp: i16) -> Frost { Frost { dp, at: Rect::ZERO, cell: 1, small: Drawing::read(1, Vec::new()), sums: Vec::new(), now: Vec::new() } }
    /// `over`: all that it covers, or will on its way; `rows`: the numbers of what is below it in the window. All of that in one.
    pub fn lies(&mut self, e: &Env, over: Rect, rows: &[u64]) -> u64 {
        let cell = (e.d(self.dp) / 2).max(1).min(256);
        // what is further away is not seen in it
        let at = if over.is_empty() { over } else { over.inset(-5 * cell).meet(e.window()) };
        if (at.x, at.w, at.h, cell) != (self.at.x, self.at.w, self.at.h, self.cell) { self.sums = crate::gather((0..at.h).map(|_| (0, Vec::new()))) }
        (self.at, self.cell) = (at, cell);
        self.now = crate::gather(rows.iter().skip(at.y as usize).take(at.h as usize).copied());
        self.now.iter().fold(mix(mix(cell as u64, two(at.x, at.w)), two(at.y, at.h)), |h, n| mix(h, *n))
    }
    pub fn is_stale(&self) -> bool { next(&self.sums, &self.now, 0).is_some() }
    pub fn lose(&mut self) { for s in &mut self.sums { s.0 = 0 } }
    pub fn make(&mut self, ns: Nodes, cx: &mut Cx, ink: &mut Ink) {
        let (at, cell) = (self.at, self.cell);
        let up = |v: i32| (v + cell - 1).checked_div(cell).unwrap_or(1);
        let (w, h) = (up(at.w), up(at.h));
        follow(&mut self.sums, &self.now);
        let mut band = carb_kernels::points((at.w * at.h.min(BAND)).max(0) as usize);
        let mut y = 0;
        while let Some((a, b)) = next(&self.sums, &self.now, y) {
            show(ns, cx, &mut Canvas::new(&mut band, Rect { y: at.y + a as i32, h: (b - a) as i32, ..at }, cx.v.look, cx.v.e.dark, ink));
            for (((n, sums), now), row) in self.sums.iter_mut().zip(&self.now).skip(a).zip(rows(&band, at.w as usize)).take(b - a) {
                if sums.len() != w as usize { *sums = crate::gather((0..w).map(|_| [0; 4])) }
                carb_kernels::sum(sums, row, cell as usize);
                *n = *now
            }
            y = b
        }
        let mut small = carb_kernels::fours((w * h).max(0) as usize);
        for (i, to) in (0..).zip(rows_mut(&mut small, w as usize)) {
            let high = cell.min(at.h - i * cell);
            for (_, s) in self.sums.iter().skip((i * cell) as usize).take(high as usize) { carb_kernels::sums(to, s) }
            // the means, with eight bits more than a pixel has
            for (i, t) in (0..).zip(to) { let part = (1u64 << 40).checked_div((cell.min(at.w - i * cell) * high) as u64).unwrap_or(0); for t in t { *t = (*t as u64 * part >> 32) as u32 } }
        }
        let (w1, h1) = (w as usize, h as usize);
        for _ in 0..TIMES { for y in 0..h1 { carb_kernels::smooth(&mut small, y * w1, 1, w1) } for x in 0..w1 { carb_kernels::smooth(&mut small, x, w1, h1) } }
        self.small = Drawing::ready(w, crate::gather(small.iter().map(|t| t.iter().rev().fold(0, |v, t| v << 8 | (t + 128 >> 8).min(255)))));
    }
    /// `over`: the colour of the glass itself.
    pub fn show(&self, r: Rect, radius: i32, over: Option<Role>, c: &mut Canvas) {
        // coloured while it is small: a thousandth of the points
        let mut px = carb_kernels::copied(self.small.px());
        if let Some(o) = over { let veil = core::mem::take(&mut c.veil); carb_kernels::tint(&mut px, c.colour(o, ONE)); c.veil = veil }
        c.part_of(&Drawing::ready(self.small.w(), px), Rect { w: self.small.w() * self.cell, h: self.small.h() * self.cell, ..self.at }, (1, self.cell), r, radius)
    }
}
