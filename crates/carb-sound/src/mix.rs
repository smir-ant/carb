//! All sounds made one, in whole numbers.
use crate::{STOPS, asked, wave::{File, Kind, Note, Wave}};
use alloc::{boxed::Box, vec::Vec};
use carb::Grow;
use core::sync::atomic::Ordering::SeqCst;

/// To the left and to the right.
type Frame = [i32; 2];
/// Frames that are made at once: less than a millisecond.
const BLOCK: usize = 32;
/// Of these the oldest gives way to another one.
const AT_ONCE: usize = 16;
const MOST: i32 = i16::MAX as i32;
const ONE: i32 = 1 << 16;

pub(crate) struct Mix { /** of the device; it may become another one at any time */ pub rate: u32, all: Vec<Voice>, /** made, and not yet as loud as it goes out */ next: [Frame; BLOCK], /** goes out */ now: [[i16; 2]; BLOCK], at: usize,
    /** what `next` must be multiplied by at most, and by what `now` ended */ need: i32, gain: i32, /** frames since the last sound */ quiet: u32 }
impl Mix {
    pub fn new(rate: u32) -> Mix { Mix { rate, all: Vec::new(), next: [[0; 2]; BLOCK], now: [[0; 2]; BLOCK], at: BLOCK, need: ONE, gain: ONE, quiet: u32::MAX } }
    /// Nothing sounds, and nothing has for a second: whatever the device still had is out, and nobody taps in a row.
    pub fn rests(&self) -> bool { self.quiet > self.rate }
    pub fn next(&mut self) -> [i16; 2] {
        if self.at >= BLOCK { self.block(); self.at = 0 }
        self.at += 1;
        self.now.get(self.at - 1).copied().unwrap_or_default()
    }
    /// Too loud together, they are turned down as one and come back slowly. It is known a block before: the turn is
    /// over when the loud place comes, and no wave is cut off.
    fn block(&mut self) {
        for w in asked() { self.all.add(Voice::new(w)); }
        let (stops, too_many, rate) = (STOPS.load(SeqCst), self.all.len().saturating_sub(AT_ONCE), self.rate.max(1000));
        let (mut sum, mut i) = ([[0; 2]; BLOCK], 0);
        self.all.retain_mut(|v| { i += 1; v.add(&mut sum, rate, v.stops != stops || i <= too_many) });
        self.quiet = if self.all.is_empty() { self.quiet.saturating_add(BLOCK as u32) } else { 0 };
        let peak = sum.iter().flatten().fold(0, |p, v| p.max(v.unsigned_abs()));
        let need = if peak > MOST as u32 { ((MOST as u32) << 16).checked_div(peak).unwrap_or(0) as i32 } else { ONE };
        let (from, to) = (self.gain, (self.gain + ((ONE - self.gain + 127) >> 7)).min(self.need).min(need));
        for (i, (out, v)) in self.now.iter_mut().zip(self.next).enumerate() {
            let gain = from + (to - from) * i as i32 / BLOCK as i32;
            *out = v.map(|v| (v as i64 * gain as i64 >> 16) as i16);
        }
        (self.next, self.need, self.gain) = (sum, need, to);
    }
}
/// One sound that is heard.
struct Voice { stops: u32, loud: i32, /** `ONE`; less on its way to silence */ fade: i32, from: From }
enum From { Notes(Tones), File(Box<Reader<'static>>) }
impl Voice {
    fn new(w: &'static Wave) -> Voice {
        Voice { stops: STOPS.load(SeqCst), loud: w.loud as i32, fade: ONE, from: match w.kind { Kind::Notes(n) => From::Notes(Tones { left: n, at: 0, turn: 0 }), Kind::File(f) => From::File(Box::new(Reader::new(f))) } }
    }
    /// `false`: it is over. `ends`: within five milliseconds.
    fn add(&mut self, to: &mut [Frame; BLOCK], rate: u32, ends: bool) -> bool {
        let less = if ends { (ONE * 200).checked_div(rate as i32).unwrap_or(ONE).max(1) } else { 0 };
        let speed = match &self.from { From::File(r) => Speed::new(r.f.rate, rate), From::Notes(_) => Speed::new(1000, rate) };
        for to in to {
            let Some(v) = (match &mut self.from { From::Notes(t) => t.next(speed.step), From::File(r) => r.next(&speed) }) else { return false };
            for (to, v) in to.iter_mut().zip(v) { *to += (v as i64 * (self.loud * self.fade) as i64 / (100 * ONE as i64)) as i32 }
            self.fade -= less;
            if self.fade <= 0 { return false }
        }
        true
    }
}

/// Notes, one after another. A moment in a note is counted in milliseconds of 32 bits after the point.
struct Tones { left: &'static [Note], at: u64, turn: u32 }
impl Tones {
    fn next(&mut self, step: u64) -> Option<Frame> {
        while let Some((n, left)) = self.left.split_first() {
            let all = (n.ms as u64) << 32;
            if self.at >= all { (self.left, self.at, self.turn) = (left, 0, 0); continue }
            // it comes in five milliseconds and goes in forty, a short one in less
            let part = |at: u64, of: u64| ((at.min(of) << 15).checked_div(of).unwrap_or(0)) as u32;
            let e = part(self.at, (5 << 32).min(all / 4)).min(part(all - self.at, (40 << 32).min(all / 2)));
            let soft = (e * e >> 15) * (3 * (1 << 15) - 2 * e) >> 15;
            let v = sine(self.turn) * soft as i32 / ONE;
            self.at += step;
            self.turn = self.turn.wrapping_add((n.hz as u64 * step / 1000) as u32);
            return Some([v; 2])
        }
        None
    }
}
/// Of a turn in 32 bits: a parabola, bent until a thousandth is missing.
fn sine(turn: u32) -> i32 {
    let x = turn as i32 >> 16;
    let y = x * ((1 << 15) - x.abs()) >> 13;
    y + (((y * y.abs() >> 15) - y) * 7373 >> 15)
}

/// How a file of one rate is read at another: frames of the file for one of the device, with 32 bits after the point; how
/// much of what the file has the device can take (`ONE`: all); on how many frames to each side one of the device stands.
pub(crate) struct Speed { step: u64, takes: u32, side: u32 }
impl Speed {
    pub fn new(from: u32, to: u32) -> Speed {
        // more than eight times slower lets a little through that should not be there
        let takes = ((to as u64) << 16).checked_div(from as u64).unwrap_or(0).min(ONE as u64).max(ONE as u64 / 7) as u32;
        Speed { step: ((from as u64) << 32).checked_div(to as u64).unwrap_or(0), takes, side: (ZEROS << 16).div_ceil(takes.max(1)) }
    }
}
const RING: usize = 256;
const ZEROS: u32 = 16;
const PARTS: u32 = 32;
/// A wave that has nothing above half the rate, from its middle to the side: `sin(x)/x` under a window of Kaiser. Between
/// two frames a sound is made of the frames around, each times what this has at its distance.
static BELL: [i16; (ZEROS * PARTS) as usize + 2] = {
    /// The window without its size: a Bessel function by its series; `z`: a quarter of the square.
    const fn bessel(z: f64) -> f64 { let (mut sum, mut term, mut k) = (1.0, 1.0, 1.0); while k < 40.0 { term *= z / (k * k); sum += term; k += 1.0 } sum }
    const PI: f64 = core::f64::consts::PI;
    let (mut b, mut i) = ([i16::MAX; (ZEROS * PARTS) as usize + 2], 1);
    while i < b.len() {
        let (x, far) = (i as f64 / PARTS as f64, i as f64 / (ZEROS * PARTS) as f64);
        // the sine by its series, of the part after the last zero
        let part = PI * (i as u32 % PARTS) as f64 / PARTS as f64;
        let (mut sine, mut term, mut k) = (part, part, 1.0);
        while k < 12.0 { term *= -part * part / (2.0 * k * (2.0 * k + 1.0)); sine += term; k += 1.0 }
        if i as u32 / PARTS % 2 == 1 { sine = -sine }
        let v = sine / (PI * x) * bessel(16.0 * (1.0 - far * far)) / bessel(16.0) * 32767.0;
        b[i] = if far < 1.0 { (if v < 0.0 { v - 0.5 } else { v + 0.5 }) as i16 } else { 0 };
        i += 1;
    }
    b
};
/// A file on its way. `edge`: frames over which a jump at either end is spread.
pub(crate) struct Reader<'a> { f: File<'a>, left: &'a [u8], /** frame of the block that comes next */ nth: usize, sides: [Side; 2], frames: u32, first: Frame, last: Frame, begun: i32, ended: i32,
    ring: [Frame; RING], /** frames that went into the ring */ read: u32, /** where the device is */ at: u64, /** the frame after which there is nothing */ end: u32 }
#[derive(Clone, Copy, Default)] struct Side { level: i32, step: i32 }
const EDGE: i32 = 128;
impl<'a> Reader<'a> {
    pub fn new(f: File<'a>) -> Reader<'a> { Reader { f, left: f.data, nth: 0, sides: [Side::default(); 2], frames: 0, first: [0; 2], last: [0; 2], begun: EDGE, ended: EDGE, ring: [[0; 2]; RING], read: 0, at: 0, end: u32::MAX } }
    /// At the rate of the device.
    pub fn next(&mut self, s: &Speed) -> Option<Frame> {
        // the same rate: as it lies there
        if s.step == 1 << 32 { return self.frame() }
        let (at, part) = ((self.at >> 32) as u32, (self.at >> 16) as u16 as i32);
        while self.read <= at.saturating_add(s.side) {
            let v = self.frame().unwrap_or_else(|| { self.end = self.end.min(self.read); [0; 2] });
            if let Some(to) = self.ring.get_mut(self.read as usize % RING) { *to = v }
            self.read += 1;
        }
        if at >= self.end.saturating_add(s.side) { return None }
        self.at += s.step;
        let mut sum = [0i64; 2];
        for i in 1 - s.side as i32..=s.side as i32 {
            let far = ((((i << 16) - part).unsigned_abs() as u64 * s.takes as u64) >> 16) as u32;
            let (k, rest) = ((far / (ONE as u32 / PARTS)) as usize, (far % (ONE as u32 / PARTS)) as i32);
            let (Some([a, b]), Some(v)) = (BELL.get(k..).and_then(|b| b.first_chunk()), self.ring.get(at.wrapping_add(i as u32) as usize % RING)) else { continue };
            let much = *a as i32 + ((*b as i32 - *a as i32) * rest / (ONE / PARTS as i32));
            for (sum, v) in sum.iter_mut().zip(v) { *sum += *v as i64 * much as i64 }
        }
        Some(sum.map(|v| (v * s.takes as i64 + (1 << 30) >> 31) as i32))
    }
    /// The next frame. It begins and ends at zero even if the file does not: that would be a click.
    fn frame(&mut self) -> Option<Frame> {
        if self.ended == EDGE && let Some(v) = self.lies() {
            if self.begun == EDGE { self.first = v }
            let ([a, b], [x, y]) = (v, self.first.map(|v| v * self.begun / EDGE));
            self.last = [a - x, b - y];
            self.begun = (self.begun - 1).max(0);
            return Some(self.last)
        }
        self.ended -= 1;
        (self.ended > 0).then(|| self.last.map(|v| v * self.ended / EDGE))
    }
    /// The next frame as it lies in the file.
    pub fn lies(&mut self) -> Option<Frame> {
        let (sides, block) = (self.f.sides, self.f.block);
        if self.frames >= self.f.most { return None }
        let mut out = [0; 2];
        if block == 0 {
            for v in out.iter_mut().take(sides) { let (b, left) = self.left.split_first_chunk()?; (*v, self.left) = (i16::from_le_bytes(*b) as i32, left) }
        } else {
            for (i, (v, s)) in out.iter_mut().zip(&mut self.sides).take(sides).enumerate() {
                *v = if self.nth == 0 {
                    let [a, b, step, _] = *self.left.get(i * 4..)?.first_chunk()?;
                    *s = Side { level: i16::from_le_bytes([a, b]) as i32, step: step.min(88) as i32 };
                    s.level
                } else {
                    let n = self.nth - 1;
                    let b = *self.left.get(sides * 4 + n / 8 * sides * 4 + i * 4 + n % 8 / 2)?;
                    s.goes((b >> (n % 2 * 4)) as i32 & 15)
                }
            }
            self.nth += 1;
            if self.nth > (block - sides * 4) * (3 - sides) { self.nth = 0; self.left = self.left.split_at_checked(block).map_or(&[], |b| b.1) }
        }
        if sides == 1 { out[1] = out[0] }
        self.frames += 1;
        Some(out)
    }
}
/// A file as it plays from any place in it, for `carb-play`: two sides, at the pace of the device.
#[cfg(any(target_os = "linux", test))]
pub struct Tape<'a> { f: File<'a>, read: Reader<'a>, speed: (u32, Speed), /** frames of the file before its first one */ from: u32 }
#[cfg(any(target_os = "linux", test))]
impl<'a> Tape<'a> {
    /// `None`: it is no file of this kind.
    pub fn new(b: &'a [u8]) -> Option<Tape<'a>> { let f = crate::wave::file(b)?; Some(Tape { f, read: Reader::new(f), speed: (0, Speed::new(1, 1)), from: 0 }) }
    /// Bytes that are read together, and the frames in them.
    fn step(f: &File) -> [usize; 2] { if f.block == 0 { [f.sides * 2, 1] } else { [f.block, (f.block - f.sides * 4) * (3 - f.sides).max(1) + 1] } }
    fn frames(&self) -> u32 { let f = &self.f; let [bytes, frames] = Tape::step(f); f.most.min((f.data.len() as u64 / bytes.max(1) as u64 * frames as u64).min(u32::MAX as u64) as u32) }
    fn ms(&self, frames: u32) -> u32 { (frames as u64 * 1000).checked_div(self.f.rate as u64).unwrap_or(0) as u32 }
    /// All of it, in milliseconds.
    pub fn long(&self) -> u32 { self.ms(self.frames()) }
    /// Where it is.
    pub fn at(&self) -> u32 { let r = &self.read; self.ms(self.from.saturating_add(if r.at > 0 { (r.at >> 32) as u32 } else { r.frames }).min(self.frames())) }
    pub fn to(&mut self, ms: u32) {
        let f = self.f;
        let [bytes, frames] = Tape::step(&f);
        let blocks = (ms as u64 * f.rate as u64 / 1000).min(self.frames() as u64) as usize / frames.max(1);
        self.from = (blocks * frames) as u32;
        self.read = Reader::new(File { data: f.data.get(blocks * bytes..).unwrap_or(&[]), most: if f.most == u32::MAX { f.most } else { f.most.saturating_sub(self.from) }, ..f });
    }
    /// `None`: that was the end.
    pub fn next(&mut self, rate: u32) -> Option<[i16; 2]> {
        if self.speed.0 != rate { self.speed = (rate, Speed::new(self.f.rate, rate)) }
        self.read.next(&self.speed.1).map(|v| v.map(|v| v.max(i16::MIN as i32).min(MOST) as i16))
    }
}
impl Side {
    /// Three bits say how far, in steps that grow with the way, and one says where to.
    fn goes(&mut self, n: i32) -> i32 {
        const STEP: [u16; 89] = [7, 8, 9, 10, 11, 12, 13, 14, 16, 17, 19, 21, 23, 25, 28, 31, 34, 37, 41, 45, 50, 55, 60, 66, 73, 80, 88, 97, 107, 118, 130, 143, 157, 173, 190, 209, 230, 253, 279, 307, 337, 371, 408, 449, 494, 544, 598, 658, 724, 796, 876, 963, 1060, 1166, 1282, 1411, 1552, 1707, 1878, 2066, 2272, 2499, 2749, 3024, 3327, 3660, 4026, 4428, 4871, 5358, 5894, 6484, 7132, 7845, 8630, 9493, 10442, 11487, 12635, 13899, 15289, 16818, 18500, 20350, 22385, 24623, 27086, 29794, 32767];
        let step = STEP.get(self.step as usize).copied().unwrap_or(0) as i32;
        let far = (step >> 3) + if n & 4 != 0 { step } else { 0 } + if n & 2 != 0 { step >> 1 } else { 0 } + if n & 1 != 0 { step >> 2 } else { 0 };
        self.level = (if n & 8 != 0 { self.level - far } else { self.level + far }).max(i16::MIN as i32).min(MOST);
        self.step = (self.step + if n & 4 != 0 { (n & 3) * 2 + 2 } else { -1 }).max(0).min(88);
        self.level
    }
}
