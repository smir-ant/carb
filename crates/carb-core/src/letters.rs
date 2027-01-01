//! The letters of an app as they lie in it: every one packed on its own, so that only what is drawn is read, and straight out
//! of the program. They are the points of the font, each of them; nothing is rounded.
//!
//! What comes next is guessed from what came before, and what was guessed well takes a small part of a bit. How often each
//! guess is right (`Font::chances`) is counted by `carb_bake` in the very letters of the app, so no font is better
//! off here than another.
use core::slice::Iter;

/// `spans`: letters that follow each other: the first one, and which one of `letters` it is. `letters`: how wide in either
/// weight, and where the drawing is in `shapes`, in steps of so many bytes: of one, and only a font of a thousand letters and
/// more needs a longer one. `A` and `А` are one drawing, and so are the two weights: they differ little.
pub struct Font { pub spans: &'static [(u32, u16)], pub letters: &'static [([u16; 2], u16)], pub step: usize, pub chances: &'static [u8], pub shapes: &'static [u8] }

/// Yes or no, guessed by the chance with this number. The app reads them out of `Font::shapes`. The writer knows them, and
/// learns from the same `read` what each is guessed by: so the two cannot disagree.
pub trait Bits { fn bit(&mut self, guess: usize) -> bool; }
/// The number of a chance that is even.
pub const EVEN: usize = usize::MAX;
/// How many chances there are.
pub const CHANCES: usize = SIGN + 18;
const AGAIN: usize = 512;
const LIGHT: usize = AGAIN + 32;
const BOLD: usize = LIGHT + 5 * 32;
const SIGN: usize = BOLD + 3 * 32;

/// `size` numbers are left to choose among, and the one meant is `at`: every bit takes its share of them.
pub(crate) struct Packed { b: Iter<'static, u8>, chances: &'static [u8], size: u32, at: u32 }
impl Packed {
    pub fn new(f: &'static Font, at: usize) -> Packed {
        let mut p = Packed { b: f.shapes.get(at * f.step..).unwrap_or(&[]).iter(), chances: f.chances, size: u32::MAX, at: 0 };
        for _ in 0..4 { p.more() }
        p
    }
    /// Past the end every answer is no, so whatever is read there ends.
    fn more(&mut self) { self.at = self.at << 8 | self.b.next().copied().unwrap_or(255) as u32 }
}
impl Bits for Packed {
    fn bit(&mut self, guess: usize) -> bool {
        let yes = (self.size >> 8) * self.chances.get(guess).copied().unwrap_or(128) as u32;
        let is = self.at < yes;
        if is { self.size = yes } else { (self.size, self.at) = (self.size - yes, self.at - yes) }
        while self.size < 1 << 24 { self.size <<= 8; self.more() }
        is
    }
}
/// How many digits the number has (in twos), then the digits; only the first one after the leading one can be guessed.
fn number<B: Bits>(b: &mut B, guess: usize) -> i32 {
    let mut n = 0;
    while n < 20 && b.bit(guess + n.min(15)) { n += 1 }
    (0..n).fold(1, |v, i| v << 1 | b.bit(if i == 0 { guess + 16 + n.min(15) } else { EVEN }) as i32) - 1
}
/// So many digits, each guessed by those before it.
fn one_of<B: Bits>(b: &mut B, guess: usize, digits: u32) -> usize {
    (0..digits).fold(1, |v, _| v << 1 | b.bit(guess + v) as usize) - (1 << digits)
}

/// All points of a letter in one of its weights: across, up, whether on the curve. `None`: the contour is closed, by a line or
/// by the curve that was begun. A contour begins on the curve.
pub fn read<B: Bits>(b: &mut B, weight: usize, f: &mut dyn FnMut(Option<(i32, i32, bool)>)) {
    // For both axes and both weights: where the pen is, and the last places where a point was. Most points lie as high as
    // another one does, or as far.
    let (mut at, mut seen, mut many) = ([[0; 2]; 2], [[[0; 2]; 32]; 2], [0usize; 2]);
    loop {
        // 0: that was all. 1: a contour of the same points in both weights; 2 and 3: of one weight only.
        let of = one_of(b, 0, 2);
        if of == 0 { return }
        let mine = of == 1 || of == weight + 2;
        // this kind of a point and the one before it, and the way it went last
        let (mut kind, mut last, mut way) = (6, 7, [0; 2]);
        loop {
            // 1 to 3 beside the curve, 4 to 6 on it; of each three: as high as the last point, right above or below it, neither
            let on = kind > 3;
            let from = [at[0][0], at[1][0]];
            for a in 0..2 {
                if kind % 3 + a == 2 { continue }
                let r = number(b, AGAIN) as usize;
                if r > 0 { at[a] = seen[a][many[a].wrapping_sub(r) & 31]; continue }
                let c = if last == 7 { 4 } else { on as usize * 2 + (last > 3) as usize };
                let mut d = number(b, LIGHT + c * 32);
                if d != 0 && b.bit(SIGN + a * 9 + (way[0] * 3 + way[1] + 4) as usize) { d = -d }
                let more = if of == 1 { number(b, BOLD + ((d.abs() > 63) as usize + (d.abs() > 255) as usize) * 32) } else { 0 };
                at[a] = [at[a][0] + d, if of == 1 { at[a][1] + d + (more >> 1 ^ -(more & 1)) } else { at[a][0] + d }];
                seen[a][many[a] & 31] = at[a];
                many[a] += 1;
            }
            for a in 0..2 { if at[a][0] != from[a] { way[a] = (at[a][0] - from[a]).signum() } }
            if mine { f(Some((at[0][weight & 1], at[1][weight & 1], on))) }
            let guess = kind * 8 + last;
            last = kind;
            kind = one_of(b, guess * 8, 3);
            if kind == 0 { break }
        }
        if mine { f(None) }
    }
}
