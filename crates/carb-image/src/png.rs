//! A picture as a PNG file. What was there before is said by its place, and what comes often in few bits ("deflate"). It is
//! points that are looked at and not bytes: in a picture that was drawn the same is most often just before or in the row
//! above, and that takes no more time than to see it.
use crate::whole;
use alloc::vec::Vec;
use carb::{Drawing, Grow, gather, order};
use carb_kernels as k;

/// A file of a picture, to share or to keep. Empty: there is nothing in the picture.
pub fn png(d: &Drawing) -> Vec<u8> { file(d.w(), d.px(), !d.is_solid(), true) }
/// The same of points whose bytes are red, green, blue and how much of it is there, `w` of them in a row.
pub fn png_of(w: i32, px: &[u32]) -> Vec<u8> { file(w, px, is_through(px), false) }
fn is_through(px: &[u32]) -> bool { k::common(px) >> 24 < 255 }
/// `through`: something is seen through it; `less`: then of the colours there is only as much as of the point.
fn file(w: i32, px: &[u32], through: bool, less: bool) -> Vec<u8> {
    let (mut file, w) = (Vec::new(), w.max(1) as usize);
    let rows = Pack::new(3 + through as usize, 0).rows(w, px, less && through);
    if rows.is_empty() { return file }
    let mut head: Vec<u8> = Vec::new();
    for v in [w, px.len() / w] { head.add(&(v as u32).to_be_bytes()[..]); }
    head.add(&[8, if through { 6 } else { 2 }, 0, 0, 0][..]);
    file.add(&b"\x89PNG\r\n\x1a\n"[..]);
    for (name, b) in [(b"IHDR", &head[..]), (b"IDAT", &rows), (b"IEND", &[])] {
        file.add(&(b.len() as u32).to_be_bytes()[..]);
        file.add(&name[..]);
        file.add(b);
        let sum = !name.iter().chain(b).fold(!0, |c, v| four(four(c ^ *v as u32)));
        file.add(&sum.to_be_bytes()[..]);
    }
    file
}
/// Four bits more in the sum by which a PNG knows that nothing was lost.
fn four(c: u32) -> u32 {
    const ALL: [u32; 16] = { let (mut all, mut i) = ([0; 16], 0); while i < 64 { let c = if i < 16 { i as u32 } else { all[i & 15] }; all[i & 15] = c >> 1 ^ (0xedb8_8320 & (c & 1).wrapping_neg()); i += 1 } all };
    c >> 4 ^ ALL[c as usize & 15]
}
/// So many of the four bytes of every point, packed row by row: so has it PNG, and PDF.
pub fn packed(w: i32, px: &[u32], from: u32, many: usize) -> Vec<u8> { Pack::new(many, from).rows(w.max(1) as usize, px, false) }
/// Bytes as "zlib" packs them.
pub fn pack(b: &[u8]) -> Vec<u8> {
    let (px, mut to) = (gather(b.iter().map(|b| *b as u32)), Pack::new(1, 0));
    to.row(&px, px.len(), 0, &px, (&[], 0), true);
    to.end()
}

/// The bits of a sign for what is said: a byte, `END`, how many bytes come again from 257 on, from how far back from `FAR` on.
const END: u32 = 256;
const FAR: u32 = 286;
/// How far back can be pointed.
const PAST: usize = 1 << 15;
struct Pack {
    /** of a point, from this one on */ many: usize, from: u32,
    /** signs that are not packed yet: 9 bits, then how many more bits there are, 4, then those */ said: Vec<u32>, often: [u32; FAR as usize + 30],
    /** where two or four points with such a sum were last, and one more */ seen: Vec<u32>, /** by which "zlib" knows that nothing was lost */ sums: [u64; 2],
    out: Vec<u8>, /** bits on their way out, the lowest first */ hold: u64, n: u32,
}
impl Pack {
    fn new(many: usize, from: u32) -> Pack { Pack { many, from, said: Vec::new(), often: [0; FAR as usize + 30], seen: k::points(1 << 15), sums: [1, 0], out: gather([0x78, 1]), hold: 0, n: 0 } }
    /// A row says itself; or, where nothing in it comes again, as in a photo, how it differs from the one above; and if that is
    /// nothing at all, there is little to say. `less`: as for `file`.
    fn rows(mut self, w: usize, px: &[u32], less: bool) -> Vec<u8> {
        if w == 0 || px.len() < w { return Vec::new() }
        let (mut old, mut differs, mut mine): (&[u32], _, _) = (&[], false, k::points(w));
        // the last row that has said itself, and how far back that is
        let mut past: (&[u32], usize) = (&[], 0);
        for (y, row) in px.chunks_exact(w).enumerate() {
            past.1 += w * self.many + 1;
            if k::same(row, old) == w {
                self.byte(2, 1);
                self.byte(0, w * self.many);
                continue
            }
            let through = less && is_through(row);
            differs = !through && if differs { (k::alike(row, row.get(1..).unwrap_or(&[])) + k::alike(row, old)) * 4 < w } else { false };
            if differs && less && is_through(old) { differs = false }
            self.byte(differs as u32 * 2, 1);
            if differs { k::apart(&mut mine, row, old) } else if through { for (to, p) in mine.iter_mut().zip(row) { *to = whole(*p) } }
            let own = !differs && !through;
            let news = self.row(px, w, y, if own { row } else { &mine }, if differs { (&[], 0) } else { past }, own);
            if own { past = (row, 0) } else if differs { past = (&[], 0) }
            differs |= !through && news * 4 > w * 3;
            old = row;
        }
        self.end()
    }
    /// A byte, so many times.
    fn byte(&mut self, v: u32, n: usize) {
        self.sign(v, 0, 0);
        if n > 3 { self.again(n - 1, 1) } else { for _ in 1..n { self.sign(v, 0, 0) } }
        self.sums = k::sums_of(self.sums, &[v], 0, 1, n as u64);
    }
    fn sign(&mut self, sign: u32, n: u32, rest: u32) {
        if let Some(n) = self.often.get_mut(sign as usize) { *n += 1 }
        self.said.add(sign | n << 9 | rest << 13);
    }
    /// So many bytes again, from so far back. Every power of two has 4 signs, of a distance 2; the most that can be said, 258,
    /// has one of its own.
    fn again(&mut self, mut n: usize, far: usize) {
        while n > 0 {
            let m = if n > 260 { 258 } else if n > 258 { n - 3 } else { n };
            for (v, k, from) in [(m as u32 - 3, 2, 257), (far as u32 - 1, 1, FAR)] {
                let n = v.max(1).ilog2().saturating_sub(k);
                if v == 255 && k == 2 { self.sign(285, 0, 0) } else { self.sign(from + (n << k) + (v >> n), n, v & ((1 << n) - 1)) }
            }
            n -= m
        }
    }
    /// `row`: what row `y` of `px` says, `own`: just that. `above`: one that has said itself, and how far back it is. Comes back:
    /// how many of its points were not there before.
    fn row(&mut self, px: &[u32], w: usize, y: usize, row: &[u32], above: (&[u32], usize), own: bool) -> usize {
        let (many, mut x, mut last, mut news) = (self.many, 0, None, 0);
        while let Some(rest) = row.get(x..) && let Some(&p) = rest.first() {
            let (mut n, mut far) = (if last == Some(p) { k::run(rest, p) } else { 0 }, many);
            let mut or = |m: usize, back: usize| if m > n && back.wrapping_sub(1) < PAST && m * many > (n * many + 2) { (n, far) = (m, back) };
            or(k::same(rest, above.0.get(x..).unwrap_or(&[])), above.1);
            if let Some(from) = self.place(rest, if own { y * w + x } else { usize::MAX }) {
                let (fy, fx) = (from.checked_div(w).unwrap_or(0), from.checked_rem(w).unwrap_or(0));
                or(k::same(rest, px.get(from..).and_then(|p| p.get(..w - fx)).unwrap_or(&[])), ((y - fy) * (w * many + 1) + x * many).wrapping_sub(fx * many))
            }
            // what is far takes more bits than a few bytes do
            if n * many < 3 + far.max(1).ilog2() as usize / 4 {
                for i in 0..many as u32 { self.sign(p >> (8 * (self.from + i)) & 255, 0, 0) }
                self.sums = k::sums_of(self.sums, &[p], self.from, many as u32, 1);
                (x, last, news) = (x + 1, Some(p), news + 1);
                continue
            }
            self.again(n * many, far);
            let (s, times) = if far == many { (1, n) } else { (n, 1) };
            self.sums = k::sums_of(self.sums, rest.get(..s).unwrap_or(&[]), self.from, many as u32, times as u64);
            x += n;
            last = row.get(x - 1).copied();
        }
        self.sums = self.sums.map(|s| s % 65521);
        if self.said.len() >= 1 << 15 { self.block(false) }
        news
    }
    /// Where what `s` begins with was last; and from now on it is `at`, if that is a place.
    fn place(&mut self, s: &[u32], at: usize) -> Option<usize> {
        let sum = s.get(..if self.many == 1 { 4 } else { 2 })?.iter().fold(0u32, |a, p| (a ^ p).wrapping_mul(0x9e37_79b1).rotate_left(15));
        let to = self.seen.get_mut(sum as usize & (1 << 15) - 1)?;
        let old = *to;
        if at != usize::MAX { *to = at as u32 + 1 }
        (old as usize).checked_sub(1)
    }
    fn put(&mut self, v: u32, n: u32) {
        self.hold |= (v as u64) << (self.n & 63);
        self.n += n;
        if self.n >= 32 { self.out.add(&(self.hold as u32).to_le_bytes()[..]); self.hold >>= 32; self.n -= 32 }
    }
    fn end(mut self) -> Vec<u8> {
        self.block(true);
        self.put(0, 7);
        for i in 0..self.n / 8 { self.out.add((self.hold >> (8 * i)) as u8); }
        let [one, all] = self.sums.map(|s| (s % 65521) as u32);
        self.out.add(&(all << 16 | one).to_be_bytes()[..]);
        self.out
    }
    fn block(&mut self, last: bool) {
        self.sign(END, 0, 0);
        // two of each kind at least, or a single one would have no bits
        for i in [0, FAR, FAR + 1] { if let Some(n) = self.often.get_mut(i as usize) { *n += 1 } }
        let mut codes = [(0, 0); FAR as usize + 30];
        let (a, b) = codes.split_at_mut(FAR as usize);
        for (to, often) in [(a, 0), (b, FAR as usize)] { codes_of(self.often.get(often..).unwrap_or(&[]), to) }
        self.put(last as u32 | 2 << 1 | 29 << 3 | 29 << 8 | 15 << 13, 17);
        // how many bits each sign has is said in four bits; the first three of these 19 say other things, which are not used
        for i in 0..19 { self.put(if i < 3 { 0 } else { 4 }, 3) }
        for (_, n) in &codes { self.put(n.reverse_bits() >> 28, 4) }
        for v in core::mem::take(&mut self.said) { if let Some((c, n)) = codes.get(v as usize & 511) { self.put(c | v >> 13 << n, n + (v >> 9 & 15)) } }
        self.often.fill(0);
    }
}
/// The bits of every sign, and how many: the more often it comes the fewer (Huffman), none if it never does, and never more
/// than 15.
fn codes_of(often: &[u32], to: &mut [(u32, u32)]) {
    let mut least = 1;
    loop {
        let mut signs = gather((0..to.len()).zip(often).filter(|v| *v.1 > 0).map(|(i, n)| ((*n).max(least), i)));
        order(&mut signs, |v| v.0);
        // the two that come least hang on a new one, which comes as often as both, until all hang on the last: those come in order too
        let mut all = gather(signs.iter().map(|v| (v.0, 0)));
        let (mut one, mut new) = (0, signs.len());
        for at in signs.len()..(2 * signs.len()).saturating_sub(1) {
            let mut sum = 0;
            for _ in 0..2 {
                let is_new = one >= signs.len() || all.get(new).is_some_and(|n| all.get(one).is_some_and(|o| n.0 < o.0));
                let i = if is_new { &mut new } else { &mut one };
                if let Some(v) = all.get_mut(*i) { sum += v.0; v.1 = at }
                *i += 1;
            }
            all.add((sum, 0));
        }
        // now it is how deep they hang that counts
        let top = all.len();
        for i in (0..top).rev() { let n = all.get(i).filter(|_| i + 1 < top).and_then(|v| all.get(v.1)).map_or(0, |v| v.0 + 1); if let Some(v) = all.get_mut(i) { v.0 = n } }
        // too deep: what comes seldom is taken to come more often
        if all.iter().any(|v| v.0 > 15) { least *= 2; continue }
        for ((_, i), (n, _)) in signs.iter().zip(&all) { if let Some(to) = to.get_mut(*i) { to.1 = *n } }
        // the shorter ones come first, and those of one length in their order
        let mut next = 0u32;
        for n in 1..16 { next <<= 1; for v in to.iter_mut().filter(|v| v.1 == n) { v.0 = next.reverse_bits() >> (32 - n); next += 1 } }
        return
    }
}
