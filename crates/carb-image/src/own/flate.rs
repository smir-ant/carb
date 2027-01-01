//! Unpacks what a PNG has packed (deflate), byte by byte.
use super::{code::Code, fit::Fit, png::Packed};
use alloc::vec::Vec;

const WINDOW: usize = 1 << 15;
/// The kind of block that is being read, and how much of it is left when it is not packed.
#[derive(Clone, Copy)]
enum Block { None, Plain(u32), Coded }
pub struct Flow<'a> {
    file: Packed<'a>,
    /// Taken from the file and not used yet: the bits, the next one lowest, and how many.
    bits: u64,
    many: u32,
    block: Block,
    last: bool,
    signs: Code,
    ways: Code,
    /// What came out last, and where the next byte goes.
    window: Vec<u8>,
    at: usize,
    /// What is being said again: how much more, and from how far back.
    again: (u32, usize),
}
impl<'a> Flow<'a> {
    /// `None`: the picture has taken too much already.
    pub fn new(mut file: Packed<'a>, fit: &mut Fit) -> Option<Flow<'a>> {
        // two bytes say how it is packed, and there is one way only
        file.nth(1);
        Some(Flow { file, bits: 0, many: 0, block: Block::None, last: false, signs: Code::NONE, ways: Code::NONE, window: fit.zeros(WINDOW)?, at: 0, again: (0, 0) })
    }
    fn fill(&mut self) {
        while self.many <= 56 {
            let Some(b) = self.file.next() else { return };
            self.bits |= (b as u64) << self.many;
            self.many += 8;
        }
    }
    /// At most 16 bits.
    fn take(&mut self, n: u32) -> Option<u32> {
        if self.many < n { self.fill() }
        self.many = self.many.checked_sub(n)?;
        let v = self.bits & ((1 << n) - 1);
        self.bits >>= n;
        Some(v as u32)
    }
    fn sign(&mut self, of: fn(&Self) -> &Code) -> Option<u32> {
        if self.many < 16 { self.fill() }
        let (sign, n) = of(self).find((self.bits as u16).reverse_bits());
        if n == 0 { return None }
        self.take(n)?;
        Some(sign)
    }
    fn open(&mut self) -> Option<()> {
        if self.last { return None }
        self.last = self.take(1)? == 1;
        let mut long = [0u8; 320];
        let (signs, all) = match self.take(2)? {
            0 => {
                self.take(self.many & 7)?;
                self.block = Block::Plain(self.take(16)?);
                self.take(16)?;
                return Some(());
            }
            1 => {
                for (i, l) in long.iter_mut().enumerate() { *l = match i { 0..144 | 280..288 => 8, 144..256 => 9, 256..280 => 7, _ => 5 } }
                (288, 320)
            }
            2 => {
                let (signs, ways, given) = (self.take(5)? as usize + 257, self.take(5)? as usize + 1, self.take(4)? as usize + 4);
                let mut short = [0u8; 19];
                for i in [16u8, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15].iter().take(given) { if let Some(l) = short.get_mut(*i as usize) { *l = self.take(3)? as u8 } }
                self.signs = code(&short);
                let (mut left, mut was) = (long.iter_mut().take(signs + ways), 0);
                while left.len() > 0 {
                    let sign = self.sign(|s| &s.signs)?;
                    let (value, times) = match sign { 16 => (was, 3 + self.take(2)?), 17 => (0, 3 + self.take(3)?), 18 => (0, 11 + self.take(7)?), v => (v as u8, 1) };
                    for l in left.by_ref().take(times as usize) { *l = value }
                    was = value;
                }
                (signs, signs + ways)
            }
            _ => return None,
        };
        (self.signs, self.ways) = (code(long.get(..signs)?), code(long.get(signs..all)?));
        self.block = Block::Coded;
        Some(())
    }
}
/// The next byte. `None`: the end, or a file that makes no sense from here on.
impl Iterator for Flow<'_> {
    type Item = u8;
    fn next(&mut self) -> Option<u8> {
        let b = loop {
            let (left, back) = self.again;
            if left > 0 { self.again.0 = left - 1; break self.window.get(self.at.wrapping_sub(back) % WINDOW).copied()? }
            match self.block {
                Block::None => self.open()?,
                Block::Plain(0) => self.block = Block::None,
                Block::Plain(left) => { self.block = Block::Plain(left - 1); break self.take(8)? as u8 }
                Block::Coded => match self.sign(|s| &s.signs)? {
                    256 => self.block = Block::None,
                    sign @ 257.. => {
                        // the longest one has a sign of its own
                        let long = if sign == 285 { 255 } else { self.grown(sign - 257, 2)? };
                        let way = self.sign(|s| &s.ways)?;
                        self.again = (3 + long, 1 + self.grown(way, 1)? as usize);
                    }
                    sign => break sign as u8,
                },
            }
        };
        if let Some(w) = self.window.get_mut(self.at % WINDOW) { *w = b }
        self.at = self.at.wrapping_add(1);
        Some(b)
    }
}
impl Flow<'_> {
    /// Lengths and distances: `1 << fine` signs for every bit that follows the sign.
    fn grown(&mut self, sign: u32, fine: u32) -> Option<u32> {
        let more = (sign >> fine).saturating_sub(1);
        Some(((sign - (more << fine)) << more) + self.take(more)?)
    }
}
/// The code with codes of these lengths; 0: no such sign.
fn code(long: &[u8]) -> Code {
    Code::new(&mut (1..=15u32).flat_map(|n| (0u16..).zip(long).filter_map(move |(sign, l)| (*l as u32 == n).then_some((n, sign)))))
}
