//! PNG: every kind of point, row by row.
use super::{fit::Fit, flate::Flow, number};
use alloc::vec::Vec;
use carb::Grow;

/// The pieces of a file: name and content. A piece cut off is what there is of it.
fn piece<'a>(file: &mut &'a [u8]) -> Option<(&'a [u8], &'a [u8])> {
    let (n, name, rest) = (number(file, 0, 4)?, file.get(4..8)?, file.get(8..)?);
    let (inside, rest) = rest.split_at_checked(n).unwrap_or((rest, &[]));
    // a sum follows; whoever wants to know whether the file is whole may add it up
    *file = rest.get(4..).unwrap_or(&[]);
    Some((name, inside))
}
/// The packed points: what is inside of all `IDAT`, one after another.
#[derive(Clone, Copy)]
pub struct Packed<'a> { now: &'a [u8], file: &'a [u8] }
impl Iterator for Packed<'_> {
    type Item = u8;
    fn next(&mut self) -> Option<u8> {
        while self.now.is_empty() { if let (b"IDAT", inside) = piece(&mut self.file)? { self.now = inside } }
        let (b, rest) = self.now.split_first()?;
        self.now = rest;
        Some(*b)
    }
}

/// What a point of the file is made of.
struct Kind { size: [u32; 2], deep: u32, colour: u8, laced: bool }
impl Kind {
    fn read(file: &mut &[u8]) -> Option<Kind> {
        *file = file.strip_prefix(b"\x89PNG\r\n\x1a\n")?;
        let (b"IHDR", head) = piece(file)? else { return None };
        let (w, h) = (number(head, 0, 4)? as u32, number(head, 4, 4)? as u32);
        let [deep, colour, _, _, laced, ..] = *head.get(8..)? else { return None };
        let known = match colour { 0 => matches!(deep, 1 | 2 | 4 | 8 | 16), 3 => matches!(deep, 1 | 2 | 4 | 8), 2 | 4 | 6 => matches!(deep, 8 | 16), _ => false };
        (known && (w.wrapping_sub(1) | h.wrapping_sub(1)) >> 31 == 0).then_some(Kind { size: [w, h], deep: deep as u32, colour, laced: laced == 1 })
    }
    /// How many numbers a point has.
    fn many(&self) -> usize { match self.colour { 2 => 3, 4 => 2, 6 => 4, _ => 1 } }
    fn number(&self, row: &[u8], i: usize) -> u32 {
        let at = |i: usize| row.get(i).map_or(0, |b| *b as u32);
        match self.deep {
            16 => at(i * 2) << 8 | at(i * 2 + 1),
            8 => at(i),
            deep => { let bit = i * deep as usize; (at(bit >> 3) >> (8 - deep - (bit as u32 & 7))) & ((1 << deep) - 1) }
        }
    }
}
/// Where the first point of a pass stands, and how far it is to the next one, as a power of two; across and down.
type Place = ([u32; 2], [u32; 2]);
const PLAIN: [Place; 1] = [([0, 0], [0, 0])];
const LACED: [Place; 7] = [([0, 0], [3, 3]), ([4, 0], [3, 3]), ([0, 4], [2, 3]), ([2, 0], [2, 2]), ([0, 2], [1, 2]), ([1, 0], [1, 1]), ([0, 1], [0, 1])];
/// One of the pictures an interlaced file consists of; a plain file is the only one.
struct Pass<'a> { flow: Flow<'a>, place: Place, live: bool, row: Vec<u8> }
impl Pass<'_> {
    /// The next row takes the place of the one above it. `size`: of a point, in bits, but of no less than a byte. `None`: the
    /// file ends here.
    fn next(&mut self, size: u32) -> Option<()> {
        let filter = self.flow.next()?;
        // the last eight bytes of this row and of the one above
        let (mut left, mut corner) = (0u64, 0u64);
        for o in &mut self.row {
            let up = *o as u64;
            let [a, b, c] = [left >> (size - 8), up, corner >> (size - 8)].map(|v| (v & 255) as i32);
            let guess = match filter {
                1 => a,
                2 => b,
                3 => (a + b) >> 1,
                4 => { let (x, y, z) = ((b - c).abs(), (a - c).abs(), (a + b - c - c).abs()); if x <= y && x <= z { a } else if y <= z { b } else { c } }
                _ => 0,
            };
            *o = self.flow.next()?.wrapping_add(guess as u8);
            (left, corner) = (left << 8 | *o as u64, corner << 8 | up);
        }
        Some(())
    }
}

pub fn read(mut file: &[u8], most: [u64; 2]) -> Option<([u32; 2], Vec<u32>)> {
    let told = file.len();
    let kind = Kind::read(&mut file)?;
    let bits = kind.many() as u64 * kind.deep as u64;
    let mut fit = Fit::new(kind.size, 1, most, bits, told)?;
    let (mut palette, mut clear): (&[u8], &[u8]) = (&[], &[]);
    let packed = loop {
        match piece(&mut file)? {
            (b"PLTE", inside) => palette = inside,
            (b"tRNS", inside) => clear = inside,
            (b"IDAT", now) => break Packed { now, file },
            _ => {}
        }
    };
    let palette: [u32; 256] = core::array::from_fn(|i| {
        let at = |list: &[u8], i: usize| list.get(i).copied().unwrap_or(255);
        u32::from_le_bytes([at(palette, i * 3), at(palette, i * 3 + 1), at(palette, i * 3 + 2), at(clear, i)])
    });
    let at = |i: usize| number(clear, if kind.colour == 0 { 0 } else { i }, 2).map_or(!0, |v| v as u32);
    let clear = (at(0), at(2), at(4));
    let (many, whole) = (kind.many(), (1u32 << kind.deep) - 1);
    let unit = 0xffff_u32.checked_div(whole)?;
    let point = |row: &[u8], i: usize| {
        let n = |k| kind.number(row, i * many + k);
        if kind.colour == 3 { return palette[n(0) as usize & 255] }
        let [r, g, b] = if kind.colour & 2 == 0 { [n(0); 3] } else { [n(0), n(1), n(2)] };
        let a = if kind.colour & 4 != 0 { n(many - 1) } else if clear == (r, g, b) { 0 } else { whole };
        u32::from_le_bytes([r, g, b, a].map(|v| ((v * unit * 255 + 0x807f) >> 16) as u8))
    };

    // every pass is unpacked by itself from where it begins: so the rows of all of them come together, and nothing is kept
    let mut passes: Vec<Pass<'_>> = Vec::new();
    let mut before = 0;
    for place @ (first, step) in if kind.laced { &LACED[..] } else { &PLAIN } {
        let mut flow = Flow::new(packed, &mut fit)?;
        flow.by_ref().take(before).for_each(drop);
        let count = |size: u32, first: u32, step: u32| (size + (1 << step) - 1 - first) >> step;
        let (w, h) = (count(kind.size[0], first[0], step[0]), count(kind.size[1], first[1], step[1]));
        let long = usize::try_from((w as u64 * bits).div_ceil(8)).ok()?;
        if w > 0 { before = (long + 1).saturating_mul(h as usize).saturating_add(before) }
        passes.add(Pass { flow, place: *place, live: w > 0, row: fit.zeros(long)? });
    }
    let mut row: Vec<u32> = fit.zeros(kind.size[0] as usize)?;
    for y in 0..kind.size[1] {
        row.fill(0);
        for pass in &mut passes {
            let ([left, top], [across, down]) = pass.place;
            let y = y & ((1 << down) - 1);
            if y == top { pass.live = pass.live && pass.next((bits as u32).max(8)).is_some() }
            if y < top || !pass.live { continue }
            // a point also fills the places of the later passes beside it: those will come, or the file is cut off
            for (i, places) in row.get_mut(left as usize..).unwrap_or(&mut []).chunks_mut(1 << across).enumerate() {
                let p = point(&pass.row, i);
                for o in places.iter_mut().take((1 << across) - left as usize) { *o = p }
            }
        }
        if !passes.first()?.live { break }
        fit.row(&row, 1);
    }
    fit.end()
}
