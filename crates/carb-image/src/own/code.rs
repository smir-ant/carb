//! The prefix codes of both kinds of file: shorter ones first, and those of one length in a row.

#[derive(Clone, Copy)]
pub struct Code {
    /// What the next 9 bits begin with: sign << 4 | length. 0: a longer code, or none.
    short: [u16; 512],
    /// For every length: where its codes end, as 16 bits, and what to add to a code to get the place of its sign.
    long: [(u32, u32); 17],
    signs: [u16; 288],
}
impl Code {
    pub const NONE: Code = Code { short: [0; 512], long: [(0, 0); 17], signs: [0; 288] };
    /// From the length of every code, 1 to 16, and its sign, in the order of the codes.
    pub fn new(all: &mut dyn Iterator<Item = (u32, u16)>) -> Code {
        let mut new = Code::NONE;
        let mut short = new.short.iter_mut();
        let mut next = 0u32;
        for ((i, place), (len, sign)) in (0u32..).zip(&mut new.signs).zip(all) {
            *place = sign;
            for s in short.by_ref().take(512 >> len) { *s = sign << 4 | len as u16 }
            let Some(long) = new.long.get_mut(len as usize) else { break };
            if long.0 == 0 { long.1 = i.wrapping_sub(next >> (16 - len)) }
            next += 0x1_0000 >> len;
            long.0 = next;
        }
        new
    }
    /// What 16 bits begin with: a sign and the length of its code. Length 0: nothing that is known.
    pub fn find(&self, bits: u16) -> (u32, u32) {
        let short = self.short[bits as usize >> 7] as u32;
        if short > 0 { return (short >> 4, short & 15) }
        for (len, (end, add)) in (0u32..).zip(&self.long).skip(10) {
            if (bits as u32) < *end { return (self.signs.get((bits as u32 >> (16 - len)).wrapping_add(*add) as usize).map_or(0, |s| *s as u32), len) }
        }
        (0, 0)
    }
}
