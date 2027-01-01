//! A photo as a file, for a system whose camera brings only points: baseline JPEG, a colour for every four points.
use alloc::vec::Vec;
use carb::Grow;

/// How coarse each of the 64 waves may be, in the order in which they are written, and what order that is.
const LIGHT: [u8; 64] = coarse([16, 11, 12, 14, 12, 10, 16, 14, 13, 14, 18, 17, 16, 19, 24, 40, 26, 24, 22, 22, 24, 49, 35, 37, 29, 40, 58, 51, 61, 60, 57, 51, 56, 55, 64, 72, 92, 78, 64, 68, 87, 69, 55, 56, 80, 109, 81, 87, 95, 98, 103, 104, 103, 62, 77, 113, 121, 112, 100, 120, 92, 101, 103, 99]);
const COLOUR: [u8; 64] = coarse([17, 18, 18, 24, 21, 24, 47, 26, 26, 47, 99, 66, 56, 66, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99]);
/// The tables of the standard for a quality of 92 of 100.
const fn coarse(mut t: [u8; 64]) -> [u8; 64] { let mut i = 0; while i < 64 { let v = (t[i] as u32 * 16 + 50) / 100; t[i] = if v == 0 { 1 } else { v as u8 }; i += 1 } t }
const ORDER: [u8; 64] = [0, 1, 8, 16, 9, 2, 3, 10, 17, 24, 32, 25, 18, 11, 4, 5, 12, 19, 26, 33, 40, 48, 41, 34, 27, 20, 13, 6, 7, 14, 21, 28, 35, 42, 49, 56, 57, 50, 43, 36, 29, 22, 15, 23, 30, 37, 44, 51, 58, 59, 52, 45, 38, 31, 39, 46, 53, 60, 61, 54, 47, 55, 62, 63];
/// The codes of the standard: how many are of each length, and what they mean. First those that say how long the first number of
/// a block is, then those for the rest; and both again for colours.
const TABLES: [(u8, &[u8]); 4] = [
    (0x00, &[0, 1, 5, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11]),
    (0x10, &[0, 2, 1, 3, 3, 2, 4, 3, 5, 5, 4, 4, 0, 0, 1, 0x7d,
        0x01, 0x02, 0x03, 0x00, 0x04, 0x11, 0x05, 0x12, 0x21, 0x31, 0x41, 0x06, 0x13, 0x51, 0x61, 0x07, 0x22, 0x71, 0x14, 0x32, 0x81, 0x91, 0xa1, 0x08, 0x23, 0x42, 0xb1, 0xc1, 0x15, 0x52, 0xd1, 0xf0, 0x24, 0x33, 0x62, 0x72, 0x82, 0x09,
        0x0a, 0x16, 0x17, 0x18, 0x19, 0x1a, 0x25, 0x26, 0x27, 0x28, 0x29, 0x2a, 0x34, 0x35, 0x36, 0x37, 0x38, 0x39, 0x3a, 0x43, 0x44, 0x45, 0x46, 0x47, 0x48, 0x49, 0x4a, 0x53, 0x54, 0x55, 0x56, 0x57, 0x58, 0x59, 0x5a, 0x63, 0x64, 0x65,
        0x66, 0x67, 0x68, 0x69, 0x6a, 0x73, 0x74, 0x75, 0x76, 0x77, 0x78, 0x79, 0x7a, 0x83, 0x84, 0x85, 0x86, 0x87, 0x88, 0x89, 0x8a, 0x92, 0x93, 0x94, 0x95, 0x96, 0x97, 0x98, 0x99, 0x9a, 0xa2, 0xa3, 0xa4, 0xa5, 0xa6, 0xa7, 0xa8, 0xa9,
        0xaa, 0xb2, 0xb3, 0xb4, 0xb5, 0xb6, 0xb7, 0xb8, 0xb9, 0xba, 0xc2, 0xc3, 0xc4, 0xc5, 0xc6, 0xc7, 0xc8, 0xc9, 0xca, 0xd2, 0xd3, 0xd4, 0xd5, 0xd6, 0xd7, 0xd8, 0xd9, 0xda, 0xe1, 0xe2, 0xe3, 0xe4, 0xe5, 0xe6, 0xe7, 0xe8, 0xe9, 0xea,
        0xf1, 0xf2, 0xf3, 0xf4, 0xf5, 0xf6, 0xf7, 0xf8, 0xf9, 0xfa]),
    (0x01, &[0, 3, 1, 1, 1, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11]),
    (0x11, &[0, 2, 1, 2, 4, 4, 3, 4, 7, 5, 4, 4, 0, 1, 2, 0x77,
        0x00, 0x01, 0x02, 0x03, 0x11, 0x04, 0x05, 0x21, 0x31, 0x06, 0x12, 0x41, 0x51, 0x07, 0x61, 0x71, 0x13, 0x22, 0x32, 0x81, 0x08, 0x14, 0x42, 0x91, 0xa1, 0xb1, 0xc1, 0x09, 0x23, 0x33, 0x52, 0xf0, 0x15, 0x62, 0x72, 0xd1, 0x0a, 0x16,
        0x24, 0x34, 0xe1, 0x25, 0xf1, 0x17, 0x18, 0x19, 0x1a, 0x26, 0x27, 0x28, 0x29, 0x2a, 0x35, 0x36, 0x37, 0x38, 0x39, 0x3a, 0x43, 0x44, 0x45, 0x46, 0x47, 0x48, 0x49, 0x4a, 0x53, 0x54, 0x55, 0x56, 0x57, 0x58, 0x59, 0x5a, 0x63, 0x64,
        0x65, 0x66, 0x67, 0x68, 0x69, 0x6a, 0x73, 0x74, 0x75, 0x76, 0x77, 0x78, 0x79, 0x7a, 0x82, 0x83, 0x84, 0x85, 0x86, 0x87, 0x88, 0x89, 0x8a, 0x92, 0x93, 0x94, 0x95, 0x96, 0x97, 0x98, 0x99, 0x9a, 0xa2, 0xa3, 0xa4, 0xa5, 0xa6, 0xa7,
        0xa8, 0xa9, 0xaa, 0xb2, 0xb3, 0xb4, 0xb5, 0xb6, 0xb7, 0xb8, 0xb9, 0xba, 0xc2, 0xc3, 0xc4, 0xc5, 0xc6, 0xc7, 0xc8, 0xc9, 0xca, 0xd2, 0xd3, 0xd4, 0xd5, 0xd6, 0xd7, 0xd8, 0xd9, 0xda, 0xe2, 0xe3, 0xe4, 0xe5, 0xe6, 0xe7, 0xe8, 0xe9,
        0xea, 0xf2, 0xf3, 0xf4, 0xf5, 0xf6, 0xf7, 0xf8, 0xf9, 0xfa]),
];
/// For every meaning its code and how long that is.
type Codes = [(u16, u8); 256];
fn codes((_, t): &(u8, &[u8])) -> Codes {
    let (mut out, mut code) = ([(0, 0); 256], 0u16);
    let Some((many, means)) = t.split_at_checked(16) else { return out };
    let mut means = means.iter();
    for (long, many) in (1u8..).zip(many) { for m in means.by_ref().take(*many as usize) { if let Some(o) = out.get_mut(*m as usize) { *o = (code, long) } code += 1 } code <<= 1 }
    out
}
/// The waves themselves: `cos((2x + 1) u pi / 16)`, in 2^-13 and so that all of them are equally loud.
const COS: [[i32; 8]; 8] = [[2896; 8], [4017, 3406, 2276, 799, -799, -2276, -3406, -4017], [3784, 1567, -1567, -3784, -3784, -1567, 1567, 3784], [3406, -799, -4017, -2276, 2276, 4017, 799, -3406],
    [2896, -2896, -2896, 2896, 2896, -2896, -2896, 2896], [2276, -4017, 799, 3406, -3406, -799, 4017, -2276], [1567, -3784, 3784, -1567, -1567, 3784, -3784, 1567], [799, -2276, 3406, -4017, 4017, -3406, 2276, -799]];

struct Bits { out: Vec<u8>, held: u32, n: u32 }
impl Bits {
    fn put(&mut self, v: u32, n: u32) {
        self.held = self.held << n | v & ((1 << n) - 1);
        self.n += n;
        while self.n >= 8 { self.n -= 8; let b = (self.held >> self.n) as u8; self.out.add(b); if b == 255 { self.out.add(0); } }
    }
    /// A number after the code that says how long it is, and how many waves before it are silent.
    fn number(&mut self, codes: &Codes, silent: u32, v: i32) {
        let n = 32 - v.unsigned_abs().leading_zeros();
        let (code, long) = codes.get((silent << 4 | n) as usize).copied().unwrap_or_default();
        self.put(code as u32, long as u32);
        self.put((if v < 0 { v - 1 } else { v }) as u32, n)
    }
    /// Eight by eight numbers; `was`: how light the one before was.
    fn block(&mut self, b: &[[i32; 8]; 8], by: &[u8; 64], [first, rest]: [&Codes; 2], was: &mut i32) {
        // a wave across and then down, or the other way round: it is the same sum
        let across = |b: &[[i32; 8]; 8], round: u32| -> [[i32; 8]; 8] { COS.map(|c| { let mut out = [0; 8]; for (o, row) in out.iter_mut().zip(b) { *o = row.iter().zip(c).map(|(v, c)| v * c).sum::<i32>() + (1 << round >> 1) >> round } out }) };
        let waves = across(&across(b, 10), 16);
        let mut silent = 0;
        for (i, (at, by)) in ORDER.iter().zip(by).enumerate() {
            let (v, by) = (waves.as_flattened().get(*at as usize).copied().unwrap_or(0), *by as i32);
            let v = (v + if v < 0 { -by / 2 } else { by / 2 }).checked_div(by).unwrap_or(0);
            if i == 0 { self.number(first, 0, v - *was); *was = v; continue }
            if v == 0 { silent += 1; continue }
            while silent > 15 { self.number(rest, 15, 0); silent -= 16 }
            self.number(rest, silent, v);
            silent = 0;
        }
        if silent > 0 { self.number(rest, 0, 0) }
    }
}
fn part(out: &mut Vec<u8>, kind: u8, all: &[&[u8]]) { let n = all.iter().map(|a| a.len()).sum::<usize>() + 2; out.add(&[0xff, kind, (n >> 8) as u8, n as u8][..]); for a in all { out.add(*a); } }
fn tables(out: &mut Vec<u8>) { for (name, t) in &TABLES { part(out, 0xc4, &[&[*name], t]) } }
/// What a camera sends for one picture of a film leaves the tables of codes out: everybody knows those of the standard. In a
/// file they must be. As it was, where they are there or it is no such picture.
#[cfg(any(target_os = "linux", test))]
pub fn whole(film: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut at = 2;
    // from part to part: 0xc4 has codes, with 0xda the picture begins
    while let Some([0xff, kind, a, b]) = film.get(at..).and_then(|f| f.first_chunk()) {
        if *kind == 0xc4 { break }
        if *kind == 0xda { if let Some((head, rest)) = film.split_at_checked(at) { out.add(head); tables(&mut out); out.add(rest); } return out }
        at += 2 + ((*a as usize) << 8 | *b as usize);
    }
    out.add(film);
    out
}
/// Points R, G, B, A, `w` in a row. Empty: there is no picture.
pub fn of(w: usize, px: &[u32]) -> Vec<u8> {
    let h = px.len().checked_div(w).unwrap_or(0);
    let mut b = Bits { out: Vec::new(), held: 0, n: 0 };
    if h == 0 || w.max(h) > 0xffff { return b.out }
    let [first, rest, first_colour, rest_colour] = TABLES.each_ref().map(codes);
    b.out.add(&[0xff, 0xd8][..]);
    part(&mut b.out, 0xe0, &[b"JFIF\0", &[1, 1, 0, 0, 1, 0, 1, 0, 0]]);
    part(&mut b.out, 0xdb, &[&[0], &LIGHT, &[1], &COLOUR]);
    part(&mut b.out, 0xc0, &[&[8, (h >> 8) as u8, h as u8, (w >> 8) as u8, w as u8, 3, 1, 0x22, 0, 2, 0x11, 1, 3, 0x11, 1]]);
    tables(&mut b.out);
    part(&mut b.out, 0xda, &[&[3, 1, 0, 2, 0x11, 3, 0x11, 0, 63, 0]]);
    let mut was = [0; 3];
    for y in (0..h).step_by(16) { for x in (0..w).step_by(16) {
        // sixteen by sixteen points; past the edge the last one goes on
        let (mut light, mut red, mut blue) = ([[[0; 8]; 8]; 4], [[0; 8]; 8], [[0; 8]; 8]);
        for dy in 0..16 { for dx in 0..16 {
            let p = px.get((y + dy).min(h - 1) * w + (x + dx).min(w - 1)).copied().unwrap_or(0);
            let [r, g, bl, _] = p.to_le_bytes().map(|v| v as i32);
            if let Some(v) = light.get_mut(dy / 8 * 2 + dx / 8).and_then(|b| b.get_mut(dy % 8)?.get_mut(dx % 8)) { *v = (19595 * r + 38470 * g + 7471 * bl + 32768 >> 16) - 128 }
            if let Some(v) = blue.get_mut(dy / 2).and_then(|b| b.get_mut(dx / 2)) { *v += -11059 * r - 21709 * g + 32768 * bl }
            if let Some(v) = red.get_mut(dy / 2).and_then(|b| b.get_mut(dx / 2)) { *v += 32768 * r - 27439 * g - 5329 * bl }
        } }
        let [l, u, v] = &mut was;
        for part in &light { b.block(part, &LIGHT, [&first, &rest], l) }
        for (part, was) in [(&mut blue, u), (&mut red, v)] { for p in part.as_flattened_mut() { *p = (*p + (1 << 17)) >> 18 } b.block(part, &COLOUR, [&first_colour, &rest_colour], was) }
    } }
    b.put(127, 7);
    b.out.add(&[0xff, 0xd9][..]);
    b.out
}
