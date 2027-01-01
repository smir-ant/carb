//! Something drawn by hand: with a pen that feels how hard it is pressed, with a finger, with a mouse.
//!
//! ```ignore
//! u.picture(|p, _| Some(p.ink.see())).wide(Fill).traces(|_, t| Msg::Ink(t))      // the sheet, in the page
//! Msg::Ink(t) => self.ink.trace(t, Nib { ink: Some(0x1b_1b_1f), wide: 6 })        // what it is drawn with
//! ```
//! What is kept are the ways of the hand and not their points on the screen: so a line can be taken back, and in another size the
//! sheet is drawn anew and as fine as before.
//!
//! Where there is none: a finger or a mouse draws as well as a pen, only always alike: `trace` takes them all.
#![no_std]
#[cfg(test)] extern crate std;
extern crate alloc;
use alloc::vec::Vec;
use carb::{Drawing, Grow, Stage, Trace};
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
carb::sys!(android web windows linux);

/// What it is drawn with: a colour, or what takes that away, and how wide it is, in thousandths of the width of the sheet.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Nib { pub ink: Option<u32>, pub wide: u16 }
/// So many parts has the width of the sheet: that is what a way is measured in.
const WHOLE: i32 = 1 << 14;
/// Points on the sheet have so many parts.
const FINE: i32 = 16;
struct Way { nib: Nib, /** where, and how hard: 0, nobody knows */ all: Vec<[i16; 3]> }
/// A sheet and what is drawn on it.
pub struct Ink { /** width to height */ form: [u32; 2], paper: u32, ways: Vec<Way>, see: Drawing, /** how much of each point the last way has */ mask: Vec<u8>, /** the last way is not at its end */ goes: bool }
impl Ink {
    /// A sheet of this form and of this colour.
    pub fn new(form: [u32; 2], paper: u32) -> Ink {
        sys::open();
        let mut i = Ink { form, paper, ways: Vec::new(), see: Drawing::solid(1, Vec::new()), mask: Vec::new(), goes: false };
        i.anew(320);
        i
    }
    /// The sheet as it is now, for `picture`.
    pub fn see(&self) -> &Drawing { &self.see }
    /// Nothing is drawn on it.
    pub fn is_empty(&self) -> bool { self.ways.is_empty() }
    /// The last line is gone.
    pub fn undo(&mut self) { self.ways.pop(); self.goes = false; self.anew(self.see.w()) }
    /// Takes all of it away.
    pub fn clear(&mut self) { self.ways.clear(); self.undo() }
    /// Where the hand is now. The other end of a pen takes away, whatever `nib` says.
    pub fn trace(&mut self, t: Trace, nib: Nib) {
        let [w, _] = t.size.map(|n| n as i32);
        if w > 0 && w != self.see.w() { self.anew(w) }
        let (press, turned) = held(t.ms);
        let p = [t.at[0], t.at[1]].map(|n| (n as i32 * WHOLE).checked_div(w).unwrap_or(0).clamp(-WHOLE, 2 * WHOLE - 1) as i16);
        if t.stage == Stage::Begins {
            self.ways.add(Way { nib: if turned { Nib { ink: None, wide: nib.wide.saturating_mul(4) } } else { nib }, all: Vec::new() });
            self.goes = true
        }
        if !self.goes { return }
        // a palm: nothing of it was meant
        if t.stage == Stage::Lost { return self.undo() }
        self.goes = t.stage != Stage::Ends;
        let Some(way) = self.ways.last_mut() else { return };
        // a pen that leaves the sheet presses no more, and that is no end of the line to be seen
        let press = if t.stage == Stage::Ends { way.all.last().map_or(press as i16, |p| p[2]) } else { press as i16 };
        let new = [p[0], p[1], press];
        let still = way.all.last().is_some_and(|l| l[..2] == new[..2]);
        if !still { way.all.add(new) }
        self.inks(|s, i| {
            let all = &i.ways.last()?.all;
            if !still { s.goes(all, all.len()) }
            if !i.goes { s.ends(all) }
            Some(())
        })
    }
    /// All of it, `w` points wide.
    fn anew(&mut self, w: i32) {
        let [fw, fh] = self.form;
        let w = w.clamp(1, 1 << 12);
        let h = (w as u32 * fh).checked_div(fw).unwrap_or(1).clamp(1, 1 << 12);
        let mut px = carb::points(w as usize * h as usize);
        px.fill(point(self.paper));
        self.see = Drawing::solid(w, px);
        self.mask = carb::bytes(w as usize * h as usize);
        self.inks(|s, i| { for (n, way) in i.ways.iter().enumerate() {
            s.begins(way.nib, i.paper);
            for n in 1..=way.all.len() { s.goes(&way.all, n) }
            if n + 1 < i.ways.len() || !i.goes { s.ends(&way.all) }
        } Some(()) })
    }
    fn inks(&mut self, f: impl FnOnce(&mut Sheet<'_>, &Ink) -> Option<()>) {
        let (w, h) = (self.see.w(), self.see.h());
        let mut px = core::mem::replace(&mut self.see, Drawing::solid(1, Vec::new())).into_px();
        let mut mask = core::mem::take(&mut self.mask);
        let nib = self.ways.last().map_or(Nib { ink: None, wide: 1 }, |w| w.nib);
        let mut s = Sheet { px: &mut px, mask: &mut mask, w, h, ink: 0, wide: 0 };
        s.takes(nib, self.paper);
        if self.ways.last().is_some_and(|w| w.all.len() < 2) { s.mask.fill(0) }
        f(&mut s, self);
        self.see = Drawing::solid(w, px);
        self.mask = mask
    }
}
/// As a picture has it.
fn point(c: u32) -> u32 { (c << 8 | 255).swap_bytes() }
/// The points of the sheet while something is drawn there.
struct Sheet<'a> { px: &'a mut [u32], mask: &'a mut [u8], w: i32, h: i32, ink: u32, /** half of it, in parts of a point */ wide: i32 }
impl Sheet<'_> {
    fn takes(&mut self, n: Nib, paper: u32) { (self.ink, self.wide) = (point(n.ink.unwrap_or(paper)), (n.wide as i32 * self.w * FINE / 2000).max(FINE / 2)) }
    fn begins(&mut self, n: Nib, paper: u32) { self.takes(n, paper); self.mask.fill(0) }
    /// A point of the way, on the sheet; and how wide it is there: a pen from a third of it to twice as much.
    fn at(&self, p: [i16; 3]) -> [i32; 3] { let on = |n: i16| (n as i64 * (self.w * FINE) as i64 / WHOLE as i64) as i32; [on(p[0]), on(p[1]), if p[2] == 0 { self.wide } else { self.wide * (85 + p[2] as i32 * 425 / 255) / 255 }] }
    /// The way as far as its point `n`. It bends at each one, from the middle of the last two to the middle of the next: so no corner
    /// is seen where the glass was asked.
    fn goes(&mut self, all: &[[i16; 3]], n: usize) {
        let Some(c) = n.checked_sub(1).and_then(|i| all.get(i)).map(|p| self.at(*p)) else { return };
        let Some(b) = n.checked_sub(2).and_then(|i| all.get(i)).map(|p| self.at(*p)) else { return self.line(c, c) };
        let a = n.checked_sub(3).and_then(|i| all.get(i)).map_or(b, |p| mid(self.at(*p), b));
        let to = mid(b, c);
        let steps = (far(a, b) + far(b, to)) / (4 * FINE) + 1;
        let mut last = a;
        for i in 1..=steps { let p = mix(mix(a, b, i, steps), mix(b, to, i, steps), i, steps); self.line(last, p); last = p }
    }
    /// The rest of it, to its very end.
    fn ends(&mut self, all: &[[i16; 3]]) { if let [.., a, b] = all { let (a, b) = (self.at(*a), self.at(*b)); self.pieces(mid(a, b), b) } }
    fn pieces(&mut self, a: [i32; 3], b: [i32; 3]) { let steps = far(a, b) / (4 * FINE) + 1; let mut last = a; for i in 1..=steps { let p = mix(a, b, i, steps); self.line(last, p); last = p } }
    /// Round at both ends. What this way has covered already it does not cover once more, or its edge would grow dark where it is slow.
    fn line(&mut self, a: [i32; 3], b: [i32; 3]) {
        let most = a[2].max(b[2]) + FINE;
        let span = |i: usize, end: i32| ((a[i].min(b[i]) - most) / FINE).max(0)..((a[i].max(b[i]) + most) / FINE + 1).min(end);
        let [dx, dy] = [b[0] - a[0], b[1] - a[1]].map(|n| n as i64);
        let long = dx * dx + dy * dy;
        for y in span(1, self.h) {
            for x in span(0, self.w) {
                let [px, py] = [x * FINE + FINE / 2 - a[0], y * FINE + FINE / 2 - a[1]].map(|n| n as i64);
                // the nearest point of the line, in parts of its length
                let t = ((px * dx + py * dy) * 1024).checked_div(long).unwrap_or(0).clamp(0, 1024);
                let [ox, oy] = [px * 1024 - dx * t, py * 1024 - dy * t];
                let off = (((ox * ox + oy * oy) as u64).isqrt() * 16 / 1024) as i32;
                let half = a[2] * 16 + (b[2] - a[2]) * t as i32 / 64;
                // how much of the point it covers, of 255
                let much = ((half - off + FINE * 8) * 255 / (FINE * 16)).clamp(0, 255);
                let i = (y * self.w + x) as usize;
                let (Some(p), Some(m)) = (self.px.get_mut(i), self.mask.get_mut(i)) else { continue };
                let was = *m as i32;
                if much <= was { continue }
                *m = much as u8;
                let part = ((much - was) * 256).checked_div(255 - was).unwrap_or(256) as u32;
                let blend = |s: u32| { let (o, n) = (*p >> s & 255, self.ink >> s & 255); ((o * (256 - part) + n * part + 128) >> 8) << s };
                *p = blend(0) | blend(8) | blend(16) | 0xff00_0000
            }
        }
    }
}
fn far(a: [i32; 3], b: [i32; 3]) -> i32 { (a[0] - b[0]).abs().max((a[1] - b[1]).abs()) }
fn mid(a: [i32; 3], b: [i32; 3]) -> [i32; 3] { mix(a, b, 1, 2) }
fn mix(a: [i32; 3], b: [i32; 3], i: i32, of: i32) -> [i32; 3] { core::array::from_fn(|n| a[n] + ((b[n] - a[n]) as i64 * i as i64).checked_div(of as i64).unwrap_or(0) as i32) }

/// What the pen said last, by the time of each: when, and how hard, and whether it is turned round.
static SAID: [[AtomicU32; 2]; 32] = [const { [const { AtomicU32::new(0) }; 2] }; 32];
static NEXT: AtomicU32 = AtomicU32::new(0);
/// `press`: 1 to 255; 0: it is no pen, or does not say.
#[allow(dead_code)]
fn says(ms: u32, press: u8, turned: bool) {
    let n = NEXT.load(Relaxed);
    if let Some([at, how]) = SAID.get(n as usize % SAID.len()) { at.store(ms, Relaxed); how.store(press as u32 | (turned as u32) << 8, Relaxed) }
    NEXT.store(n.wrapping_add(1), Relaxed)
}
/// At this time, or, if it said nothing then, the last of all.
fn held(ms: u32) -> (u8, bool) {
    let n = NEXT.load(Relaxed);
    let one = |back: usize| SAID.get((n as usize).wrapping_sub(back) % SAID.len());
    let how = (1..=SAID.len()).filter_map(one).find(|s| s[0].load(Relaxed) == ms).or(one(1)).map_or(0, |s| s[1].load(Relaxed));
    (how as u8, how >> 8 != 0)
}
#[cfg(test)]
mod tests {
    use super::*;
    const PEN: Nib = Nib { ink: Some(0x20_40_80), wide: 20 };
    fn draws(i: &mut Ink, nib: Nib, w: i16, way: &[[i16; 2]], last: Stage) {
        for (n, at) in way.iter().enumerate() { i.trace(Trace { stage: if n == 0 { Stage::Begins } else if n + 1 == way.len() { last } else { Stage::Goes }, at: *at, size: [w, w / 2], ms: 0 }, nib) }
    }
    /// Many ways over the whole sheet and over its edges.
    fn ways(seed: u32) -> Vec<[i16; 2]> {
        let mut r = seed;
        let mut next = |n: u32| { r = r.wrapping_mul(1_664_525).wrapping_add(1_013_904_223); (r >> 8) % n };
        let mut at = [next(400) as i32, next(200) as i32];
        (0..2 + next(30)).map(|_| { at = [at[0] + next(41) as i32 - 20, at[1] + next(41) as i32 - 20]; at.map(|n| n as i16) }).collect()
    }
    fn off(a: &Drawing, b: &Drawing) -> u32 { a.px().iter().zip(b.px()).flat_map(|(a, b)| a.to_le_bytes().into_iter().zip(b.to_le_bytes())).map(|(a, b)| a.abs_diff(b) as u32).max().unwrap_or(0) }
    #[test]
    fn drawn_anew_it_is_the_same() {
        let mut i = Ink::new([2, 1], 0xff_ff_ff);
        for seed in 0..40 { draws(&mut i, Nib { ink: (seed % 5 != 0).then_some(0x10_20_30 * (seed % 7)), wide: 2 + seed as u16 }, 400, &ways(seed), Stage::Ends) }
        let was = carb::Drawing::solid(400, i.see().px().to_vec());
        assert!(was.px().iter().filter(|p| **p != !0).count() > 5000);
        i.anew(400);
        assert_eq!(off(&was, i.see()), 0);
        // and in another size, and back
        draws(&mut i, PEN, 200, &[[9, 9], [30, 40]], Stage::Lost);
        assert_eq!((i.see().w(), i.see().h()), (200, 100));
        i.anew(400);
        assert_eq!(off(&was, i.see()), 0);
    }
    #[test]
    fn a_line_is_where_the_hand_was() {
        let mut i = Ink::new([2, 1], 0xff_ff_ff);
        draws(&mut i, PEN, 400, &[[50, 50], [90, 50], [200, 50]], Stage::Ends);
        // 20 thousandths of 400 are 8 points: from 46 to 54
        let (d, ink) = (i.see(), point(0x20_40_80));
        for x in 0..400usize { for y in 0..200usize {
            let p = d.px()[y * 400 + x];
            if (50..200).contains(&x) && (47..53).contains(&y) { assert_eq!(p, ink, "{x} {y}") }
            if !(45..205).contains(&x) || !(45..55).contains(&y) { assert_eq!(p, !0, "{x} {y}") }
        } }
        // a point is a round one, and a line there and back has the edge of one
        let was = i.see().px().to_vec();
        i.undo();
        assert!(i.is_empty() && i.see().px().iter().all(|p| *p == !0));
        draws(&mut i, PEN, 400, &[[50, 50], [200, 50], [50, 50], [200, 50]], Stage::Ends);
        assert!(off(&Drawing::solid(400, was), i.see()) <= 2, "its edge grows dark");
        draws(&mut i, PEN, 400, &[[300, 150]], Stage::Ends);
        assert_eq!([i.see().px()[150 * 400 + 300], i.see().px()[150 * 400 + 310]], [ink, !0]);
    }
    #[test]
    fn a_palm_leaves_nothing_and_a_rubber_takes_away() {
        let mut i = Ink::new([2, 1], 0xff_ff_ff);
        draws(&mut i, PEN, 400, &[[50, 50], [90, 50], [200, 50]], Stage::Lost);
        assert!(i.is_empty() && i.see().px().iter().all(|p| *p == !0));
        draws(&mut i, PEN, 400, &ways(3), Stage::Ends);
        draws(&mut i, Nib { ink: None, wide: 1000 }, 400, &[[0, 100], [400, 100]], Stage::Ends);
        assert!(i.see().px().iter().all(|p| *p == !0));
        // nothing goes on that has not begun
        i.clear();
        i.trace(Trace { stage: Stage::Goes, at: [5, 5], size: [400, 200], ms: 0 }, PEN);
        assert!(i.is_empty());
    }
    #[test]
    fn who_presses_harder_draws_wider() {
        let wide = |press: u8, turned: bool| {
            let mut i = Ink::new([2, 1], 0);
            says(7, press, turned);
            says(9, 1, !turned);
            for (stage, x) in [(Stage::Begins, 50), (Stage::Goes, 200), (Stage::Ends, 300)] { i.trace(Trace { stage, at: [x, 100], size: [400, 200], ms: 7 }, PEN) }
            (0..200).filter(|y| i.see().px()[y * 400 + 150] != 0xff00_0000).count()
        };
        let all = [1, 60, 120, 255].map(|p| wide(p, false));
        assert!(all.is_sorted() && all[3] >= 15 && all[0] <= 4, "{all:?}");
        assert_eq!([wide(0, false), wide(120, true)], [8, 0]);
        // of a time that is long gone the last word counts
        assert_eq!((held(9), held(7), held(1)), ((1, false), (120, true), (1, false)));
    }
}
