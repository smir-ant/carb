//! The squares of a code as they were seen, and what they say.
use crate::{plan::{self, Blocks, Is}, words};
use alloc::{string::String, vec::Vec};
use carb::Grow;

/// Reach of the place a square is compared with, in squares.
const NEAR: i32 = 4;
/// The mean around each of them.
pub fn around(v: &[f32], n: i32) -> Vec<f32> {
    let pass = |v: &[f32]| carb::gather((0..n * n).map(|i| {
        // turned over, so that the second time it goes the other way
        let (b, a) = super::place(i, n);
        let (from, end) = ((a - NEAR).max(0), (a + NEAR + 1).min(n));
        v.get((b * n + from) as usize..(b * n + end) as usize).unwrap_or(&[]).iter().sum::<f32>() / (end - from).max(1) as f32
    }));
    pass(&pass(v))
}
/// How dark each square of a code is, more than nothing or less, against what is around it: about 1 as a dark one, -1 as a light one.
/// With one more on each side, where all is light.
pub struct Sheet { v: i32, dark: Vec<f32> }
/// Each square within, by its number, with the nine that it is in the middle of.
fn near(all: &[f32], w: usize, mut f: impl FnMut(usize, [f32; 9])) {
    let row = |y: usize| all.get(y * w..).unwrap_or(&[]).windows(3);
    for y in 1..w.saturating_sub(1) {
        for (x, ((a, b), c)) in row(y - 1).zip(row(y)).zip(row(y + 1)).take(w - 2).enumerate() {
            if let ([a, b, c], [d, e, g], [h, i, j]) = (a, b, c) { f(y * w + x + 1, [*a, *b, *c, *d, *e, *g, *h, *i, *j]) }
        }
    }
}
fn dot(a: &[f32; 9], b: &[f32; 9]) -> f32 { a.iter().zip(b).map(|(a, b)| a * b).sum() }
impl Sheet {
    /// `light`: how light each of them is; it is below nothing where the light ones are to count as dark.
    pub fn new(v: i32, seen: Vec<f32>) -> Sheet {
        let n = plan::across(v);
        // the same paper gives half as much in half the light
        let dark = carb::gather(seen.iter().zip(around(&seen, n)).map(|(v, m)| (v - m) / (m.abs() + 8.0)));
        let all = dark.iter().map(|v| v.abs()).sum::<f32>() / (n * n) as f32 + 1e-3;
        Sheet { v, dark: carb::gather((0..(n + 2) * (n + 2)).map(|i| { let (x, y) = super::place(i, n + 2); dark.get(super::at(v, x - 1, y - 1)).map_or(0.0, |v| v / all) })) }
    }
    /// The picture is blurred, so each square has something of its neighbours in it. How much of which one, is seen where it is
    /// known what they are; and then it is looked for what they all must be, none darker than dark or lighter than light, to
    /// be seen like this.
    pub fn says(&self) -> Option<String> {
        let (n, w) = (plan::across(self.v), plan::across(self.v) as usize + 2);
        let mut is = carb::gather(self.dark.iter().copied());
        if let Some(t) = read(self.v, w, &is) { return Some(t) }
        let known = |i| { let (x, y) = super::place(i, n + 2); let (x, y) = (x - 1, y - 1); if x < 0 || y < 0 || x >= n || y >= n { -1.0 } else if let Is::Fixed(d) = plan::is(self.v, x, y) { if d { 1.0 } else { -1.0 } } else { 0.0 } };
        let fixed = carb::gather((0..(n + 2) * (n + 2)).map(known));
        for (i, k) in is.iter_mut().zip(&fixed) { *i = if *k == 0.0 { i.clamp(-1.0, 1.0) } else { *k } }
        let (mut parts, mut rest) = ([0.0f32; 9], carb::gather(is.iter().map(|_| 0.0)));
        let mut off: Vec<f32> = carb::gather(is.iter().map(|_| 0.0));
        for turn in 0..6 {
            // the parts, so that the least is left over
            let (mut a, mut b) = ([[0.0f32; 9]; 9], [0.0f32; 9]);
            near(if turn == 0 { &fixed } else { &is }, w, |i, nine| {
                if turn == 0 && nine.contains(&0.0) { return }
                let v = self.dark.get(i).unwrap_or(&0.0) - off.get(i).unwrap_or(&0.0);
                for ((a, b), k) in a.iter_mut().zip(&mut b).zip(&nine) { *b += v * k; for (a, l) in a.iter_mut().zip(&nine) { *a += k * l } }
            });
            for _ in 0..20 { for k in 0..9 { if let (Some(a), Some(b)) = (a.get(k), b.get(k)) { let more = (b - dot(a, &parts)) / (a.get(k).unwrap_or(&0.0) + 1.0); if let Some(p) = parts.get_mut(k) { *p += more } } } }
            let most: f32 = parts.iter().map(|p| p.abs()).sum::<f32>().max(0.1);
            let mut back = parts;
            carb::reverse(&mut back);
            // each step goes on a little the way the last one went: so it is there in a tenth of the steps
            let mut last = carb::gather(is.iter().copied());
            for step in 0..15 {
                near(&is, w, |i, nine| if let (Some(r), Some(v), Some(o)) = (rest.get_mut(i), self.dark.get(i), off.get(i)) { *r = v - o - dot(&parts, &nine) });
                near(&rest, w, |i, nine| if let (Some(to), Some(0.0)) = (is.get_mut(i), fixed.get(i)) { *to = (*to + dot(&back, &nine) / (most * most)).clamp(-1.0, 1.0) });
                let on = if step < 14 { step as f32 / (step + 3) as f32 } else { 0.0 };
                for (i, l) in is.iter_mut().zip(&mut last) { let now = *i; *i += (now - *l) * on; *l = now }
            }
            // what is left over in a whole place is the light there
            for (o, r) in off.iter_mut().zip(around(&rest, w as i32)) { *o += r }
            if let Some(t) = read(self.v, w, &is) { return Some(t) }
        }
        None
    }
}
/// What a code says whose squares are so dark: more than nothing is dark, and the farther from it the surer.
/// `w` in a row, one of them before the first.
pub fn read(v: i32, w: usize, is: &[f32]) -> Option<String> {
    let dark = |x: i32, y: i32| is.get((y + 1) as usize * w + (x + 1) as usize).copied().unwrap_or(0.0);
    [false, true].into_iter().find_map(|m| one_way(v, |x, y| if m { dark(y, x) } else { dark(x, y) }))
}
fn one_way(v: i32, dark: impl Fn(i32, i32) -> f32) -> Option<String> {
    // the word that says how it is to be read is the one of the 32 that looks most like what is there
    let word = |h: u32| -> f32 { (0..15).map(|i| { let s: f32 = plan::how_at(v, i).iter().map(|(x, y)| dark(*x, *y).clamp(-1.0, 1.0)).sum(); if plan::how(h) >> i & 1 != 0 { s } else { -s } }).sum() };
    let (fit, how) = (0..32).map(|h| (word(h), h)).max_by(|a, b| a.0.total_cmp(&b.0))?;
    if fit < 8.0 { return None }
    let blocks = Blocks::of(v, how >> 3)?;
    let mut all: Vec<(Vec<u8>, Vec<f32>)> = Vec::new();
    for i in 0..blocks.many { let n = 0..blocks.long(i) + blocks.guard; all.add((carb::gather(n.clone().map(|_| 0)), carb::gather(n.map(|_| 0.0)))); }
    let mut squares = plan::path(v);
    for (i, k) in blocks.order() {
        let (b, sure) = squares.by_ref().take(8).fold((0, f32::MAX), |(b, sure), (x, y)| { let d = dark(x, y); (b << 1 | ((d > 0.0) != plan::mask(how & 7, x, y)) as u8, sure.min(d.abs())) });
        if let Some((bs, ss)) = all.get_mut(i) && let (Some(to), Some(s)) = (bs.get_mut(k), ss.get_mut(k)) { (*to, *s) = (b, sure) }
    }
    let mut data = Vec::new();
    for (i, (b, sure)) in all.iter_mut().enumerate() { if !plan::mend(b, sure, blocks.guard) { return None } data.add(b.get(..blocks.long(i))?); }
    words::read(&data, v)
}
