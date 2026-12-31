//! Reads QR codes, and the bar codes of shops and parcels (EAN, UPC, Code 128), without anybody's help: no system, no service, no
//! network. And makes a QR.
//!
//! ```ignore
//! page.camera.each(carb::code::see);                       // once, where the app starts: from now on every picture is looked at
//! if let Some(c) = carb::code::take() { … }                // in `news`: a code that has just come before the camera
//! for c in carb::code::read(&photo) { … }                  // all codes of one picture, on a thread aside
//! let picture = carb::code::qr("https://…");               // black on white, with the edge that readers need
//! ```
//! What a code says was written by somebody else: it is shown, and nothing is opened before the person says so.
#![no_std]
#![deny(unsafe_code)]
#[cfg(test)] extern crate std;
extern crate alloc;
mod bars;
mod find;
mod grey;
mod plan;
mod sheet;
#[cfg(test)] mod tests;
mod words;
use alloc::{string::String, vec::Vec};
use carb::{Drawing, Grow};
use carb::Last;
use grey::{Grey, Own};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
/// What sort of code it is.
pub enum Kind { Qr, /** 13 digits, as on all that is sold; 8 on what is small; 12 are those with a zero before them */ Ean, /** letters and digits, as on parcels */ Code128 }
/// `at`: its corners, in points of the picture.
#[derive(PartialEq, Eq, Debug)]
pub struct Code { pub kind: Kind, pub text: String, pub at: [[i32; 2]; 4] }
impl Code {
    fn again(&self) -> Code { Code { kind: self.kind, text: carb::own(&self.text), at: self.at } }
    fn is(&self, o: &Code) -> bool { self.kind == o.kind && self.text == o.text }
}
/// Takes out the one that comes first by this measure.
fn first<T>(all: &mut Vec<T>, by: impl Fn(&T) -> f32) -> Option<T> {
    carb::swap_out(all, all.iter().enumerate().map(|(i, t)| (by(t), i)).min_by(|a, b| a.0.total_cmp(&b.0))?.1)
}

/// All codes in a picture. It takes its time: a tenth of a second for a photo.
pub fn read(d: &Drawing) -> Vec<Code> { Own::new(d).grey().map_or(Vec::new(), |g| look(&g, None)) }
/// `turn`: which part of the work is done with this picture; the next one is there soon.
fn look(g: &Grey, turn: Option<u32>) -> Vec<Code> {
    let mut found = bars::codes(g, turn);
    find::codes(g, turn, &mut found);
    found
}

static NEW: Last<Code> = Last::new();
/// What the pictures so far have left.
struct Seen { turn: u32, /** and with which picture each was there last */ codes: Vec<(Code, u32)> }
static SEEN: Last<Seen> = Last::new();
/// So many pictures without it, and it is a new one when it comes again: a second or two.
const AWAY: u32 = 12;
/// For `Camera::each`: how light each point is, how far a row is from the next, and the size. `true`: `take` has a code.
pub fn see(light: &[u8], row: usize, size: [usize; 2]) -> bool {
    let Seen { turn, codes } = SEEN.take().unwrap_or(Seen { turn: 0, codes: Vec::new() });
    let mut s = Seen { turn: turn.wrapping_add(1), codes: carb::gather(codes.into_iter().filter(|c| turn.wrapping_sub(c.1) <= AWAY)) };
    let mut new = false;
    for c in Grey::new(light, row, size).map_or(Vec::new(), |g| look(&g, Some(turn))) {
        if let Some(l) = s.codes.iter_mut().find(|l| l.0.is(&c)) { *l = (c, turn) }
        // of two that come at once the other is there in the next picture too
        else if !new { NEW.put(c.again()); s.codes.add((c, turn)); new = true }
    }
    SEEN.put(s);
    new
}
/// A code that has come before the camera; once, as long as it stays there.
pub fn take() -> Option<Code> { NEW.take() }

/// A code that says `text`, guarded as well as its size lets: at least a seventh of it may be damaged. `None`: more than 2331 bytes.
pub fn qr(text: &str) -> Option<Drawing> {
    let (v, dark) = squares(text)?;
    // four squares of white around it, and eight points for each of them
    let n = plan::across(v) + 8;
    let px = carb::gather((0..n * n * 64).map(|i| { let (x, y) = place(i, n * 8); if dark.get(at(v, x / 8 - 4, y / 8 - 4)).is_some_and(|d| *d) { 0xff00_0000 } else { 0xffff_ffff } }));
    (!px.is_empty()).then(|| Drawing::solid(n * 8, px))
}
/// Which square is the one with this number: how far to the right, and how far down.
fn place(i: i32, n: i32) -> (i32, i32) { (i.checked_rem(n).unwrap_or(0), i.checked_div(n).unwrap_or(0)) }
/// The place of a square in a list of them; a place that is none, outside.
fn at(v: i32, x: i32, y: i32) -> usize { let n = plan::across(v); if x < 0 || y < 0 || x >= n || y >= n { usize::MAX } else { (y * n + x) as usize } }
/// The version, and which of its squares are dark, row by row.
fn squares(text: &str) -> Option<(i32, Vec<bool>)> {
    use plan::{Blocks, Is};
    // M, Q, H: the best of them that does not make it larger
    let (v, data) = (1..=40).find_map(|v| Some((v, words::write(text, v, Blocks::of(v, 0)?.data())?)))?;
    let (level, data) = [2, 3].into_iter().find_map(|l| Some((l, words::write(text, v, Blocks::of(v, l)?.data())?))).unwrap_or((0, data));
    let blocks = Blocks::of(v, level)?;
    let (mut all, mut rest): (Vec<Vec<u8>>, &[u8]) = (Vec::new(), &data);
    for i in 0..blocks.many { let (b, more) = rest.split_at_checked(blocks.long(i))?; rest = more; let mut one = Vec::new(); one.add(b); one.add(plan::guard(b, blocks.guard).as_slice()); all.add(one); }
    let n = plan::across(v);
    let mut dark = carb::gather((0..n * n).map(|i| { let (x, y) = place(i, n); plan::is(v, x, y) == Is::Fixed(true) }));
    let mut path = plan::path(v);
    for (i, k) in blocks.order() {
        let b = *all.get(i)?.get(k)?;
        for (bit, (x, y)) in (0..8).rev().zip(path.by_ref()) { *dark.get_mut(at(v, x, y))? = b >> bit & 1 != 0 }
    }
    // the mask that leaves the least of what confuses a reader
    (0..8).filter_map(|m| {
        let mut d = carb::gather(dark.iter().copied());
        for (x, y) in plan::path(v) { if plan::mask(m, x, y) { let p = d.get_mut(at(v, x, y))?; *p = !*p } }
        let how = plan::how(level << 3 | m);
        for i in 0..15 { for (x, y) in plan::how_at(v, i) { *d.get_mut(at(v, x, y))? = how >> i & 1 != 0 } }
        if v > 6 { for i in 0..18 { for (x, y) in plan::which_at(v, i) { *d.get_mut(at(v, x, y))? = plan::which(v) >> i & 1 != 0 } } }
        Some((ugly(v, &d), d))
    }).min_by_key(|(u, _)| *u).map(|(_, d)| (v, d))
}
/// As the standard counts: long runs of one colour, squares of it, what looks like an eye, more dark than light.
fn ugly(v: i32, d: &[bool]) -> i32 {
    let n = plan::across(v);
    let is = |x: i32, y: i32| d.get(at(v, x, y)).copied();
    let mut sum = 0;
    for turned in [false, true] { for a in 0..n {
        let of = |b: i32| if turned { is(a, b) } else { is(b, a) };
        let (mut run, mut last) = (0, None);
        for b in 0..=n { let now = of(b); if now.is_some() && now == last { run += 1 } else { if run >= 5 { sum += run - 2 } (run, last) = (1, now) } }
        // dark, light, three dark, light, dark, and four light on one side of it
        for b in -4..n { let eye = |from: i32| (0..7).all(|i| of(from + i) == Some(!matches!(i, 1 | 5))); let light = |from: i32| (0..4).all(|i| of(from + i) != Some(true)); if light(b) && eye(b + 4) { sum += 40 }
            if eye(b) && light(b + 7) { sum += 40 } }
    } }
    for y in 0..n - 1 { for x in 0..n - 1 { let c = is(x, y); if c == is(x + 1, y) && c == is(x, y + 1) && c == is(x + 1, y + 1) { sum += 3 } } }
    let dark = d.iter().filter(|d| **d).count() as i32;
    sum + (dark * 20 - n * n * 10).abs().checked_div(n * n).unwrap_or(0) * 10
}
