//! The letters that a file uses, as a font of its own ("TrueType"): with that a line stays text, which can be searched and
//! copied. The outlines in a `Face` are of this very kind, so they go over as they are.
use alloc::vec::Vec;
use carb::{Face, Grow};

/// Numbers with their large end first.
pub trait Large { fn two(&mut self, v: i32); fn four(&mut self, v: u32); }
impl Large for Vec<u8> {
    fn two(&mut self, v: i32) { self.add(&(v as i16).to_be_bytes()[..]); }
    fn four(&mut self, v: u32) { self.add(&v.to_be_bytes()[..]); }
}
/// How wide a letter is, in units of the face; and its outline. What is not in the face is a visible box, as on the screen.
fn letter(f: &Face, c: char, point: &mut dyn FnMut(Option<(i32, i32, bool)>)) -> i32 {
    f.outline(c, point).unwrap_or_else(|| {
        let (w, h, t) = (f.upem as i32 / 2, f.upem as i32 * 2 / 3, f.upem as i32 / 16);
        for way in [[(0, 0), (0, h), (w, h), (w, 0)], [(t, t), (w - t, t), (w - t, h - t), (t, h - t)]] { for (x, y) in way { point(Some((x, y, true))) } point(None) }
        f.upem as i32 * 5 / 8
    })
}
pub fn wide(f: &Face, c: char) -> i32 { letter(f, c, &mut |_| {}) }
fn sum(b: &[u8]) -> u32 { b.chunks(4).fold(0, |n, c| n.wrapping_add((0..4).fold(0, |n, i| n << 8 | c.get(i).copied().unwrap_or(0) as u32))) }
/// Letter 0 is empty, the others are these, in their order.
#[inline(never)]
pub fn font(f: &Face, letters: &[char]) -> Vec<u8> {
    let (mut glyf, mut loca, mut hmtx) = (Vec::new(), Vec::new(), Vec::new());
    let (mut all, mut most) = ([i32::MAX, i32::MAX, i32::MIN, i32::MIN], [0; 3]);
    loca.four(0);
    loca.four(0);
    hmtx.two(f.upem as i32 * 5 / 8);
    hmtx.two(0);
    for c in letters {
        let (mut b, mut ends, mut flags, mut xs, mut ys, mut last, mut n) = ([i32::MAX, i32::MAX, i32::MIN, i32::MIN], Vec::new(), Vec::new(), Vec::new(), Vec::new(), (0, 0), 0);
        let wide = letter(f, *c, &mut |p| {
            let Some((x, y, on)) = p else { return { ends.two(n - 1); } };
            b = [b[0].min(x), b[1].min(y), b[2].max(x), b[3].max(y)];
            flags.add(on as u8);
            xs.two(x - last.0);
            ys.two(y - last.1);
            (last, n) = ((x, y), n + 1)
        });
        hmtx.two(wide);
        hmtx.two(if n > 0 { b[0] } else { 0 });
        if n > 0 {
            for v in [ends.len() as i32 / 2, b[0], b[1], b[2], b[3]] { glyf.two(v) }
            for part in [&ends[..], &[0, 0], &flags, &xs, &ys] { glyf.add(part); }
            while glyf.len() % 4 > 0 { glyf.add(0) }
            all = [all[0].min(b[0]), all[1].min(b[1]), all[2].max(b[2]), all[3].max(b[3])];
        }
        most = [most[0].max(n), most[1].max(ends.len() as i32 / 2), most[2].max(wide)];
        loca.four(glyf.len() as u32);
    }
    if all[0] > all[2] { all = [0; 4] }
    let (mut head, mut hhea, mut maxp) = (Vec::new(), Vec::new(), Vec::new());
    for v in [0x10000, 0x10000, 0, 0x5f0f_3cf5] { head.four(v) }
    for v in [3, f.upem as i32, 0, 0, 0, 0, 0, 0, 0, 0, all[0], all[1], all[2], all[3], 0, 8, 2, 1, 0] { head.two(v) }
    hhea.four(0x10000);
    for v in [f.asc as i32, -f.desc as i32, 0, most[2], all[0], 0, all[2], 1, 0, 0, 0, 0, 0, 0, 0, letters.len() as i32 + 1] { hhea.two(v) }
    maxp.four(0x10000);
    for v in [letters.len() as i32 + 1, most[0], most[1], 0, 0, 2, 0, 0, 0, 0, 0, 0, 0, 0] { maxp.two(v) }
    let (names, table, marks) = (names(), codes(letters), marks(f, letters));
    let tables: [(&[u8; 4], &[u8]); 10] = [(b"OS/2", &marks), (b"cmap", &table), (b"glyf", &glyf), (b"head", &head), (b"hhea", &hhea), (b"hmtx", &hmtx), (b"loca", &loca), (b"maxp", &maxp), (b"name", &names), (b"post", &POST)];
    let mut file = Vec::new();
    file.four(0x10000);
    // how many, and what helps to look for one of them
    for v in [tables.len() as i32, 128, 3, tables.len() as i32 * 16 - 128] { file.two(v) }
    let (mut at, mut heads) = (12 + tables.len() as u32 * 16, 0);
    for (name, b) in tables {
        if name == b"head" { heads = at as usize }
        file.add(&name[..]);
        for v in [sum(b), at, b.len() as u32] { file.four(v) }
        at += b.len().next_multiple_of(4) as u32;
    }
    for (_, b) in tables { file.add(b); while file.len() % 4 > 0 { file.add(0) } }
    let all = 0xb1b0_afbau32.wrapping_sub(sum(&file));
    if let Some(to) = file.get_mut(heads + 8..heads + 12) { to.copy_from_slice(&all.to_be_bytes()) }
    file
}
/// Which letter of the font is which sign: every one a stretch of its own.
fn codes(letters: &[char]) -> Vec<u8> {
    let mut all = carb::gather((1u32..).zip(letters).map(|(i, c)| (*c as u32, i)));
    carb::order(&mut all, |a| a.0);
    let mut t = Vec::new();
    for v in [0, 1, 3, 10] { t.two(v) }
    for v in [12, 12 << 16, 16 + all.len() as u32 * 12, 0, all.len() as u32] { t.four(v) }
    for (c, i) in all { for v in [c, c, i] { t.four(v) } }
    t
}
/// What it is called, everywhere the same.
fn names() -> Vec<u8> {
    let mut t = Vec::new();
    for v in [0, 4, 6 + 4 * 12] { t.two(v) }
    for (i, n) in [(1, 4), (2, 7), (4, 4), (6, 4)] { for v in [3, 1, 0x409, i, n * 2, if i == 2 { 8 } else { 0 }] { t.two(v) } }
    for b in b"carbRegular" { t.two(*b as i32) }
    t
}
fn marks(f: &Face, letters: &[char]) -> Vec<u8> {
    let mut t = Vec::new();
    let (first, last) = letters.iter().fold((0xffff, 0), |(a, b), c| ((*c as u32).min(a), (*c as u32).min(0xffff).max(b)));
    for v in [4, f.upem as i32 / 2, 400, 5, 0] { t.two(v) }
    for _ in 0..11 { t.two(0) }
    for _ in 0..5 { t.two(0) }
    for _ in 0..4 { t.four(0) }
    t.add(&b"carb"[..]);
    for v in [0x40, first as i32, last as i32, f.asc as i32, -f.desc as i32, 0, f.asc as i32, f.desc as i32] { t.two(v) }
    for v in [1, 0] { t.four(v) }
    for v in [f.upem as i32 / 2, f.upem as i32 * 7 / 10, 0, 32, 0] { t.two(v) }
    t
}
/// It has no names of letters.
const POST: [u8; 32] = { let mut p = [0; 32]; p[1] = 3; p };
