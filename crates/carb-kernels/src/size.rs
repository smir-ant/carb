//! Pictures made larger or smaller, and those of a camera. Every new point is the mean of what lies under it, taken
//! from sums that go on along a row: so one is as cheap as another, however many old ones it covers.

use super::{fours, points, v::*};
use alloc::vec::Vec;

/// So much all that lies under a new point counts together, along either side, as a power of two.
const ALL: u32 = 12;
const ONE: i64 = 1 << 32;
/// One side: a new point is what lies over as much of the old ones as it is wide, and over no less than one of them. `at`: where
/// the first begins, `step`: how far the next one is, `wide`: all in 2^-32 of an old point.
#[derive(Clone, Copy, Debug)]
pub struct Side { at: i64, step: i64, wide: i64, /** 2^60 / `wide` */ part: i64 }
impl Side {
    /// `n` new points out of the middle of `of` old ones, `num / den` old ones for each.
    pub fn new(of: i32, n: i32, num: i32, den: i32) -> Side {
        let step = ((num as i64) << 32).checked_div(den as i64).unwrap_or(0);
        let wide = step.max(ONE).min(ONE << ALL);
        let at = (((of as i64) << 32) - step * n as i64 + step - wide) >> 1;
        // where nothing becomes larger or smaller, nothing is blurred either
        Side { at: if step == ONE { at & -ONE } else { at }, step, wide, part: (1i64 << 60).checked_div(wide).unwrap_or(0) }
    }
    #[inline(always)]
    fn from(&self, i: i64) -> i64 { self.at + self.step * i }
    /// Each new point is an old one: this is the first of them.
    fn same(&self) -> Option<i64> { (self.step == ONE).then_some(self.at >> 32) }
    /// Which old points are under the new one, and how much each of them counts.
    fn of(&self, i: i32) -> impl Iterator<Item = (i64, u32)> {
        let (at, wide, part) = (self.from(i as i64), self.wide, self.part);
        let (mut p, mut end, mut said) = (at >> 32, ONE - (at & (ONE - 1)), 0);
        core::iter::from_fn(move || {
            if said >> ALL != 0 { return None }
            let now = ((end.min(wide) * part + (1 << (59 - ALL))) >> (60 - ALL)) as u32;
            let n = now - said;
            (said, end, p) = (now, end + ONE, p + 1);
            Some((p - 1, n))
        })
    }
}
/// A picture on its way to another size, a row at a time.
pub struct Scale {
    w: usize, across: Side, down: Side, /** room for one row of old points, and one more */ sums: Vec<[u32; 4]>,
    /** Two rows of old points, already as many as the new ones, and what the second has more: between them each new row is a straight line. Only for pictures made much larger. */
    long: Vec<u32>, of: i64, from: i32,
}
impl Scale {
    /// `w`: how many old points are in a row. `x`, `n`: all that will ever be asked of a new one.
    pub fn new(w: i32, across: Side, down: Side, x: i32, n: usize) -> Scale {
        let much = across.step.max(down.step) <= ONE >> 2;
        Scale { w: w.max(1) as usize, across, down, sums: fours(w.max(1) as usize + 1), long: points(if much { n.next_multiple_of(2) * 4 } else { 0 }), of: i64::MIN, from: x }
    }
    /// The new points of row `y` from `x` on. `px`: the old ones.
    pub fn row(&mut self, d: &mut [u32], px: &[u32], x: i32, y: i32) {
        if self.long.is_empty() { return scale(d, &mut self.sums, px, self.w, self.across, self.down, x, y) }
        let at = self.down.from(y as i64);
        let half = self.long.len() / 2;
        let Some((a, more)) = self.long.split_at_mut_checked(half) else { return };
        if self.of != at >> 32 {
            let rows = px.chunks_exact(self.w.max(1)).len() as i64;
            let old = |y: i64| px.get(y.min(rows - 1).max(0) as usize * self.w..).and_then(|p| p.get(..self.w)).unwrap_or(&[]);
            let from = self.across.from(self.from as i64);
            // the second of the last two is most often the first now
            if self.of + 1 == at >> 32 { sum(a, more) } else { long(a, old(at >> 32), from, self.across.step) }
            long(more, old((at >> 32) + 1), from, self.across.step);
            less(more, a);
            self.of = at >> 32;
        }
        let skip = (x - self.from).max(0) as usize * 2;
        between(d, a.get(skip..).unwrap_or(&[]), more.get(skip..).unwrap_or(&[]), part(at));
    }
}
/// Where between two old points, in 2^-15, for each of two numbers.
#[inline(always)]
fn part(at: i64) -> u32 { ((at & (ONE - 1)) >> 17) as u32 * 0x1_0001 }
kernel! {
    /// A row of old points, for as many new ones as there is room for: two words each, their four numbers in 2^-7.
    long(d: &mut [u32], old: &[u32], at: i64, step: i64) {
        let last = old.len() as i64 - 1;
        let of = |i: i64| { let p = old.get(i.min(last).max(0) as usize).copied().unwrap_or(0); [(p & 255 | (p & 0xff00) << 8) << 7, (p >> 16 & 255 | (p >> 24) << 16) << 7] };
        let mut at = at;
        for d in d.as_chunks_mut::<4>().0 {
            let two = [at, at + step];
            let [[a, b], [c, e]] = two.map(|at| of(at >> 32));
            let [[f, g], [h, i]] = two.map(|at| of((at >> 32) + 1));
            let [p, q] = two.map(part);
            let a = load(&[a, b, c, e]);
            store(d, add(a, times(sub(load(&[f, g, h, i]), a), load(&[p, p, q, q]))));
            at += step * 2;
        }
    }
}
kernel! { less(d: &mut [u32], s: &[u32]) { for (d, s) in d.as_chunks_mut::<4>().0.iter_mut().zip(s.as_chunks::<4>().0) { let v = sub(load(d), load(s)); store(d, v) } } }
kernel! { sum(d: &mut [u32], s: &[u32]) { for (d, s) in d.as_chunks_mut::<4>().0.iter_mut().zip(s.as_chunks::<4>().0) { let v = add(load(d), load(s)); store(d, v) } } }
kernel! {
    /// New points between two rows of `long` ones, `at` of the way: the first, and what the second has more.
    between(d: &mut [u32], a: &[u32], more: &[u32], at: u32) {
        let (at, half) = (splat(at), splat(64 * 0x1_0001));
        let one = |a: &[u32; 4], more: &[u32; 4]| { let v = add(add(load(a), times(load(more), at)), half); add(v, v) };
        let (d, rest) = d.as_chunks_mut::<4>();
        let (a, last) = a.as_chunks::<8>();
        let (more, last_more) = more.as_chunks::<8>();
        let mut pairs = a.iter().zip(more);
        for (d, (a, more)) in d.iter_mut().zip(&mut pairs) {
            if let ([a, b], [c, e]) = (a.as_chunks::<4>().0, more.as_chunks::<4>().0) { store(d, high(one(a, c), one(b, e))) }
        }
        if rest.is_empty() { return }
        let (a, more) = pairs.next().map_or((last, last_more), |(a, b)| (&a[..], &b[..]));
        let (a, more): ([u32; 8], [u32; 8]) = (core::array::from_fn(|i| a.get(i).copied().unwrap_or(0)), core::array::from_fn(|i| more.get(i).copied().unwrap_or(0)));
        let mut px = [0; 4];
        if let ([a, b], [c, e]) = (a.as_chunks::<4>().0, more.as_chunks::<4>().0) { store(&mut px, high(one(a, c), one(b, e))) }
        for (d, p) in rest.iter_mut().zip(px) { *d = p }
    }
}
/// The means under `n` new points from `x` on. `sums`: what is under them down there, a place for each old
/// point of a row, and one more.
#[inline(always)]
fn along(sums: &mut [[u32; 4]], from: i64, s: &Side, x: i32, n: usize, mut f: impl FnMut(usize, [u32; 4])) {
    let mut run = [0u32; 4];
    for s in sums.iter_mut() { let v = *s; *s = run; for (r, v) in run.iter_mut().zip(v) { *r = r.wrapping_add(v) } }
    let last = sums.len() as i64 - 2;
    // the sum up to a place between two old points; what is at an end goes on beyond it
    let to = |at: i64| -> [u32; 4] {
        let i = (at >> 32).min(last).max(0);
        let (Some(a), Some(b)) = (sums.get(i as usize), sums.get(i as usize + 1)) else { return [0; 4] };
        let part = ((at - (i << 32)) >> 22).max(-512).min(1536) as i32;
        core::array::from_fn(|k| a[k].wrapping_add(((b[k].wrapping_sub(a[k]) as i32).wrapping_mul(part) >> 10) as u32))
    };
    // a sum is as many times larger as there are points in it
    let more = 64 - ((s.wide - 1) >> 32).leading_zeros();
    let by = ((s.part << more) >> (28 - ALL)) as u32;
    let mut at = s.from(x as i64) - (from << 32);
    let mut old = to(at);
    for i in 0..n {
        let end = to(at + s.wide);
        f(i, core::array::from_fn(|k| (end[k].wrapping_sub(old[k]) >> more).wrapping_mul(by).wrapping_add(1 << 23) >> 24));
        at += s.step;
        old = if s.step == s.wide { end } else { to(at) };
    }
}
kernel! {
    /// The new points of row `y` from `x` on. `px`: the old ones, `w` in a row; `sums`: room for one row of them, and one more.
    scale(d: &mut [u32], sums: &mut [[u32; 4]], px: &[u32], w: usize, across: Side, down: Side, x: i32, y: i32) {
        let rows = px.len().checked_div(w).unwrap_or(0) as i64;
        if let (Some(a), Some(b)) = (across.same(), down.same()) && a + x as i64 >= 0 && a + x as i64 + d.len() as i64 <= w as i64 && (0..rows).contains(&(b + y as i64)) {
            for (d, s) in d.iter_mut().zip(px.get(((b + y as i64) * w as i64 + a + x as i64) as usize..).unwrap_or(&[])) { *d = *s }
            return
        }
        let n = d.len();
        let of = |at: i64| (at >> 32).min(w as i64 - 1).max(0);
        let (from, end) = (of(across.from(x as i64)), of(across.from(x as i64 + n as i64 - 1) + across.wide) + 1);
        let Some(sums) = sums.get_mut(..=(end - from) as usize) else { return };
        for s in sums.iter_mut() { *s = [0; 4] }
        for (p, n) in down.of(y) {
            let at = p.min(rows - 1).max(0) * w as i64;
            for (s, p) in sums.iter_mut().zip(px.get((at + from) as usize..(at + end) as usize).unwrap_or(&[])) { for (s, v) in s.iter_mut().zip(p.to_le_bytes()) { *s += v as u32 * n } }
        }
        // no colour is more than there is of it, however it is rounded
        along(sums, from, &across, x, n, |i, [r, g, b, a]| if let Some(d) = d.get_mut(i) { *d = r.min(a) | g.min(a) << 8 | b.min(a) << 16 | a << 24 })
    }
}

kernel! {
    /// A row of points as the cameras of computers bring them: how light each is, and between them the two numbers of a colour for
    /// every two of them, by the measure of television. Each number is within half a step of what the exact one is.
    yuyv(d: &mut [u32], row: &[u8]) {
        for (d, row) in d.chunks_mut(16).zip(row.chunks(32)) {
            let (mut l, mut u, mut v) = ([0i32; 16], [0i32; 16], [0i32; 16]);
            for (((l, u), v), b) in l.as_chunks_mut::<2>().0.iter_mut().zip(u.as_chunks_mut::<2>().0).zip(v.as_chunks_mut::<2>().0).zip(row.as_chunks::<4>().0) {
                let [a, b, c, d] = b.map(|b| b as i32);
                (*l, *u, *v) = ([a, c], [b; 2], [d; 2]);
            }
            let mut out = [0u32; 16];
            for (((o, l), u), v) in out.iter_mut().zip(l).zip(u).zip(v) {
                let (l, u, v) = ((l - 16) * 76309 + (1 << 15), u - 128, v - 128);
                let of = |c: i32| ((l + c) >> 16).max(0).min(255) as u32;
                *o = of(104597 * v) | of(-25675 * u - 53279 * v) << 8 | of(132201 * u) << 16 | 255 << 24;
            }
            for (d, o) in d.iter_mut().zip(out) { *d = o }
        }
    }
}

#[cfg(test)]
mod tests {
extern crate std;
use super::*;
use std::vec;
/// Against the meaning of it: every old point counts by what of it lies under the new one, and the first and the last go on
/// for ever.
#[test]
fn a_scaled_picture_is_the_mean_of_what_lies_under_each_point() {
    let mut r = 77u32;
    let mut next = move |n: u32| { r ^= r << 13; r ^= r >> 17; r ^= r << 5; r % n };
    let all = |d: &mut Vec<u32>, px: &[u32], (w, h): (i32, i32), (a, b): (Side, Side), (n, m): (i32, i32), cut: i32| {
        let mut s = Scale::new(w, a, b, cut, (n - cut) as usize);
        assert_eq!(px.len() as i32, w * h);
        for y in 0..m { let mut row = vec![0; n as usize]; s.row(&mut row[cut as usize..], px, cut, y); d.extend(row) }
    };
    for round in 0..3000 {
        let (w, h, n, m) = (1 + next(40) as i32, 1 + next(40) as i32, 1 + next(60) as i32, 1 + next(60) as i32);
        let px: Vec<u32> = (0..w * h).map(|_| if round % 3 == 0 { !0 } else { let a = next(256); let mut c = || next(a + 1); c() | c() << 8 | c() << 16 | a << 24 }).collect();
        // filled to the edges, as a photo is
        let (num, den) = if w * m > h * n { (h, m) } else { (w, n) };
        let (a, b, cut) = (Side::new(w, n, num, den), Side::new(h, m, num, den), next(n as u32) as i32);
        let mut got = Vec::new();
        all(&mut got, &px, (w, h), (a, b), (n, m), cut);
        let step = num as f64 / den as f64;
        let under = |of: i32, n: i32, i: i32| -> Vec<f64> {
            let from = (of as f64 - n as f64 * step) / 2.0;
            // as large as it was, a point stays a point
            let (mid, half) = (if step == 1.0 { from.floor() } else { from } + (i as f64 + 0.5) * step, step.max(1.0) / 2.0);
            let (lo, hi) = (|p: i32| if p == 0 { -1e9 } else { p as f64 }, |p: i32| if p == of - 1 { 1e9 } else { p as f64 + 1.0 });
            (0..of).map(|p| (hi(p).min(mid + half) - lo(p).max(mid - half)).max(0.0) / (2.0 * half)).collect()
        };
        for y in 0..m { let rows = under(h, m, y); for x in cut..n {
            let cols = under(w, n, x);
            let g = got[(y * n + x) as usize].to_le_bytes();
            for k in 0..4 {
                let want: f64 = rows.iter().zip(px.chunks(w as usize)).map(|(a, r)| a * cols.iter().zip(r).map(|(b, p)| b * p.to_le_bytes()[k] as f64).sum::<f64>()).sum();
                assert!((want - g[k] as f64).abs() < 1.0 && (round % 3 != 0 || g[k] == 255) && g[k] <= g[3], "{w}x{h} to {n}x{m}, {x} {y}: {want} and not {g:?}");
            }
        } }
        let mut whole = Vec::new();
        all(&mut whole, &px, (w, h), (a, b), (n, m), 0);
        for (i, (a, b)) in whole.iter().zip(&got).enumerate() { assert!(i as i32 % n < cut || a == b, "a part of it is painted otherwise than the whole") }
        let mut same = Vec::new();
        all(&mut same, &px, (w, h), (Side::new(w, w, 1, 1), Side::new(h, h, 1, 1)), (w, h), 0);
        assert_eq!(same, px);
    }
}
#[test]
fn a_camera_says_colours_and_they_are_those() {
    // what the standard says, in broken numbers: all of 256 for light, and every 5th of the colours
    let all: Vec<[u8; 3]> = (0..52 * 52 * 256).map(|i| [i, (i >> 8) % 52 * 5, (i >> 8) / 52 * 5].map(|v| v as u8)).collect();
    let mut d = vec![0u32; all.len() * 2];
    let row: Vec<u8> = all.iter().flat_map(|[l, u, v]| [*l, *u, 255 - *l, *v]).collect();
    yuyv(&mut d, &row);
    for (d, [l, u, v]) in d.chunks(2).zip(&all) { for (d, l) in d.iter().zip([*l, 255 - *l]) {
        let (y, u, v) = ((l as f64 - 16.0) * 255.0 / 219.0, (*u as f64 - 128.0) * 255.0 / 224.0, (*v as f64 - 128.0) * 255.0 / 224.0);
        for (is, want) in d.to_le_bytes().into_iter().zip([y + 1.402 * v, y - 0.344136 * u - 0.714136 * v, y + 1.772 * u, 255.0]) { assert!((is as f64 - want.clamp(0.0, 255.0)).abs() < 0.52, "{l} {u} {v}: {is} and not {want}") }
    } }
    // a row that ends too early leaves the rest as if it was dark green, and touches nothing beyond
    let mut d = [7u32; 40];
    yuyv(&mut d[..33], &row[..70]);
    assert!(d[..32].iter().all(|p| p >> 24 == 255) && d[33..].iter().all(|p| *p == 7));
}
}
