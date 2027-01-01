//! The words of Wayland: how a message to the desktop lies in memory, and one from it.
use crate::sys::Fd;
use alloc::vec::Vec;
use carb::Grow;

pub enum Arg<'a> { U(u32), I(i32), S(&'a str), /** goes beside the message */ Fd(Fd) }
#[derive(Default)]
pub struct Out { pub bytes: Vec<u8>, pub with: Vec<Fd> }
impl Out {
    fn word(&mut self, v: u32) { self.bytes.add(v.to_le_bytes().as_slice()); }
    /// Asks the object `id` for its request `what`.
    #[inline(never)]
    pub fn ask<'a>(&mut self, id: u32, what: u16, args: impl IntoIterator<Item = Arg<'a>>) {
        let from = self.bytes.len();
        self.word(id);
        self.word(0);
        for a in args { match a {
            Arg::U(v) => self.word(v),
            Arg::I(v) => self.word(v as u32),
            Arg::Fd(f) => { self.with.add(f); }
            Arg::S(s) => {
                self.word(s.len() as u32 + 1);
                self.bytes.add(s.as_bytes());
                self.bytes.add(0);
                while self.bytes.len() % 4 != 0 { self.bytes.add(0) }
            }
        } }
        let head = ((self.bytes.len() - from) as u32) << 16 | what as u32;
        if let Some(h) = self.bytes.get_mut(from + 4..from + 8) { h.iter_mut().zip(head.to_le_bytes()).for_each(|(a, b)| *a = b) }
    }
}
/// What is left to read of a message. Past its end everything is zero and empty.
pub struct In<'a>(pub &'a [u8]);
impl<'a> In<'a> {
    pub fn some(&mut self, n: usize) -> &'a [u8] { let (a, b) = self.0.split_at_checked(n).unwrap_or((&[], &[])); self.0 = b; a }
    pub fn b(&mut self) -> u8 { self.some(1).first().copied().unwrap_or(0) }
    pub fn h(&mut self) -> u16 { self.some(2).as_array().map_or(0, |b| u16::from_le_bytes(*b)) }
    /** as X11 has places */ pub fn n(&mut self) -> i32 { self.h() as i16 as i32 }
    pub fn u(&mut self) -> u32 { self.some(4).as_array().map_or(0, |b| u32::from_le_bytes(*b)) }
    pub fn i(&mut self) -> i32 { self.u() as i32 }
    pub fn bytes(&mut self) -> &'a [u8] { let n = self.u() as usize; let b = self.some(n.next_multiple_of(4)); b.get(..n).unwrap_or(&[]) }
    pub fn s(&mut self) -> &'a str { let b = self.bytes(); core::str::from_utf8(b.get(..b.len().saturating_sub(1)).unwrap_or(&[])).unwrap_or("") }
}
/// Numbers as the other side has them.
pub fn words(all: &[u32]) -> Vec<u8> { carb::gather(all.iter().flat_map(|v| v.to_le_bytes())) }
/// The first message of `b`: whose it is, which, how long, and what it says. `None`: not all of it is here.
pub fn next(b: &[u8]) -> Option<(u32, u16, usize, In<'_>)> {
    let mut h = In(b.get(..8)?);
    let (id, head) = (h.u(), h.u());
    let n = (head >> 16) as usize;
    Some((id, head as u16, n.max(8), In(b.get(8..n.max(8))?)))
}
#[cfg(test)]
mod tests {
    use super::*;
    /// What was asked is read back word for word; of a part of a message nothing is taken for one; and what makes no sense is
    /// passed by in steps that end.
    #[test]
    fn a_message_is_read_as_it_was_written() {
        let mut o = Out::default();
        o.ask(7, 3, [Arg::U(9), Arg::S("да"), Arg::I(-5), Arg::S("")]);
        o.ask(8, 0, []);
        let (id, what, n, mut m) = next(&o.bytes).unwrap();
        assert_eq!((id, what, m.u(), m.s(), m.i(), m.s(), m.u(), m.s()), (7, 3, 9, "да", -5, "", 0, ""));
        assert_eq!(next(&o.bytes[n..]).map(|(id, what, n, _)| (id, what, n)), Some((8, 0, 8)));
        for cut in 0..n { assert!(next(&o.bytes[..cut]).is_none(), "{cut}") }
        let mut x = 1u32;
        for _ in 0..20_000 {
            let junk: Vec<u8> = (0..64).map(|_| { x ^= x << 13; x ^= x >> 17; x ^= x << 5; if x & 0x300 == 0 { (x >> 11) as u8 } else { (x >> 11) as u8 & 3 } }).collect();
            let mut rest = &junk[..];
            while let Some((_, _, n, mut m)) = next(rest) { for _ in 0..4 { m.s(); m.u(); } assert!(n >= 8 && n <= rest.len()); rest = &rest[n..] }
        }
    }
}
