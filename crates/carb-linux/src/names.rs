//! What the desktop calls a letter: `Cyrillic_a` is `а`. Every name some layout of a keyboard uses, no others: a check goes
//! through all layouts there are.
use alloc::vec::Vec;
use carb::Grow;

/// One in a line, in the order of their bytes: the name, the letter, and the number X11 has for it unless it is that of the
/// letter. A mark that goes onto the next letter stands there as the letter Unicode puts behind one; what has none is in E000 to F8FF.
const TEXT: &str = include_str!("names.txt");
/// The same without what a name has in common with the one before it: how much that is (32 more: a number follows), how many
/// bytes the rest has, the rest, the letter, the number.
static SMALL: [u8; SIZE] = pack::<SIZE>().0;
const SIZE: usize = pack::<0>().1;
const fn pack<const N: usize>() -> ([u8; N], usize) {
    let (t, mut out, mut n, mut i, mut last) = (TEXT.as_bytes(), [0; N], 0, 0, 0);
    macro_rules! put { ($b:expr) => { if n < N { out[n] = $b } n += 1; } }
    while i < t.len() {
        let mut same = 0;
        while i > 0 && same < 31 && t[i + same] == t[last + same] && t[i + same] != b' ' { same += 1 }
        last = i;
        i += same;
        let (from, head) = (i, n);
        put!(same as u8);
        put!(0);
        while t[i] != b' ' { put!(t[i]); i += 1 }
        if head + 1 < N { out[head + 1] = (i - from) as u8 }
        let mut k = 0;
        while t[i] != b'\n' {
            i += 1;
            let mut v = 0u16;
            while t[i] != b' ' && t[i] != b'\n' { v = v << 4 | match t[i] { d @ b'0'..=b'9' => d - b'0', c => c - b'a' + 10 } as u16; i += 1 }
            let [a, b] = v.to_le_bytes();
            put!(a);
            put!(b);
            k += 1;
        }
        if k == 2 && head < N { out[head] |= 32 }
        i += 1;
    }
    (out, n)
}
#[derive(Clone, Copy)] struct Name { at: usize, len: usize, letter: char, number: u32 }
/// The names, spread out for as long as they are needed.
pub struct Names { bytes: Vec<u8>, all: Vec<Name> }
impl Names {
    #[allow(clippy::new_without_default, reason = "it is work, and not little")]
    pub fn new() -> Names {
        let mut n = Names { bytes: Vec::new(), all: Vec::new() };
        if !carb::KEYS { return n }
        let (mut rest, mut last) = (SMALL.as_slice(), 0);
        while let [head, len, more @ ..] = rest {
            let (at, same) = (n.bytes.len(), (*head & 31) as usize);
            for i in last..last + same { let b = n.bytes.get(i).copied().unwrap_or(0); n.bytes.add(b); }
            let (name, more) = more.split_at_checked(*len as usize).unwrap_or((&[], &[]));
            n.bytes.add(name);
            let two = |b: &[u8]| if let [a, b, ..] = b { u16::from_le_bytes([*a, *b]) as u32 } else { 0 };
            let (letter, own) = (two(more), head & 32 != 0);
            let after = more.get(2..).unwrap_or(&[]);
            n.all.add(Name { at, len: n.bytes.len() - at, letter: char::from_u32(letter).unwrap_or(' '), number: if own { two(after) } else if letter < 256 { letter } else { letter | 0x100_0000 } });
            (last, rest) = (at, if own { after.get(2..).unwrap_or(&[]) } else { after });
        }
        n
    }
    fn text(&self, n: &Name) -> &[u8] { self.bytes.get(n.at..n.at + n.len).unwrap_or(&[]) }
    /// The letter of this name: `a`, `U0430`, `Cyrillic_a`.
    pub fn letter(&self, name: &str) -> Option<char> {
        let mut c = name.chars();
        if let (Some(one), None) = (c.next(), c.next()) { return Some(one) }
        if let Some(n) = name.strip_prefix('U').and_then(|n| u32::from_str_radix(n, 16).ok()) { return char::from_u32(n) }
        if let Some(n) = name.strip_prefix("0x") { return u32::from_str_radix(n, 16).ok().and_then(|n| self.numbered(n)) }
        self.all.binary_search_by(|n| self.text(n).cmp(name.as_bytes())).ok().and_then(|i| self.all.get(i)).map(|n| n.letter)
    }
    /// The letter X11 has this number for.
    pub fn numbered(&self, n: u32) -> Option<char> {
        // the newer ones say themselves which letter they are
        match n { 0x20..0x7f | 0xa0..0x100 => char::from_u32(n), 0x100_0000..=0x110_ffff => char::from_u32(n - 0x100_0000), n => self.all.iter().find(|a| a.number == n).map(|a| a.letter) }
    }
}
