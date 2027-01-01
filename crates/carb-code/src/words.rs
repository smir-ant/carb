//! What the bytes of a QR say: numbers, letters and bytes, each packed in its own way.
use alloc::{string::String, vec::Vec};
use carb::Grow;

const LETTERS: &[u8; 45] = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ $%*+-./:";
/// How many bits say how long a piece is: in small codes, middle ones and large ones.
fn size(kind: u32, v: i32) -> u32 { let i = if v < 10 { 0 } else if v < 27 { 1 } else { 2 }; match kind { 1 => 10 + 2 * i, 2 => 9 + 2 * i, 4 => if i == 0 { 8 } else { 16 }, _ => 8 + 2 * i } }
struct Bits<'a> { b: &'a [u8], at: usize }
impl Bits<'_> {
    fn left(&self) -> usize { (self.b.len() * 8).saturating_sub(self.at) }
    fn take(&mut self, n: u32) -> Option<u32> {
        if self.left() < n as usize { return None }
        let v = (0..n as usize).fold(0, |v, i| v << 1 | self.b.get((self.at + i) / 8).map_or(0, |b| (*b >> (7 - (self.at + i) % 8) & 1) as u32));
        self.at += n as usize;
        Some(v)
    }
}
/// `None`: this is nothing that anybody would have written.
pub fn read(data: &[u8], v: i32) -> Option<String> {
    let mut b = Bits { b: data, at: 0 };
    let (mut text, mut some, mut signs, mut shops) = (String::new(), Vec::new(), None, false);
    while b.left() >= 4 {
        let kind = b.take(4)?;
        match kind {
            0 => break,
            1 => {
                let mut n = b.take(size(1, v))?;
                while n > 0 {
                    let k = n.min(3);
                    let mut d = b.take(1 + 3 * k)?;
                    let mut three = [0; 3];
                    for t in three.iter_mut().take(k as usize).rev() { *t = b'0' + (d % 10) as u8; d /= 10 }
                    if d > 0 { return None }
                    some.add(three.get(..k as usize)?);
                    n -= k;
                }
            }
            2 => {
                let mut n = b.take(size(2, v))?;
                let from = some.len();
                // for shops one `%` stands between two fields, and two are one that is meant
                let mut add = |k: usize| { match (LETTERS.get(k)?, some.get_mut(from..).and_then(|s| s.last_mut())) { (b'%', Some(l)) if shops && *l == 0x1d => *l = b'%', (b'%', _) if shops => some.add(0x1d), (l, _) => some.add(*l) } Some(()) };
                while n > 0 {
                    let d = b.take(if n > 1 { 11 } else { 6 })? as usize;
                    if n > 1 { add(d / 45)?; }
                    add(d % 45)?;
                    n -= n.min(2);
                }
            }
            4 => for _ in 0..b.take(size(4, v))? { some.add(b.take(8)? as u8); },
            // signs of Japan by a table of thousands: that there is one is said, not which
            8 => { says(&mut text, &mut some, signs); for _ in 0..b.take(size(8, v))? { b.take(13)?; text.add('\u{fffd}'); } }
            // from here on bytes mean the letters of another list
            7 => { says(&mut text, &mut some, signs); let first = b.take(8)?; signs = Some(if first < 128 { first } else if first < 192 { (first & 63) << 8 | b.take(8)? } else { (first & 31) << 16 | b.take(16)? }) }
            // one of several that belong together; signs for shops
            3 => { b.take(16)?; }
            5 => shops = true,
            9 => { b.take(8)?; shops = true }
            _ => return None,
        }
    }
    says(&mut text, &mut some, signs);
    // what is all light, or all dark, would be right too, and say nothing
    (!text.is_empty()).then_some(text)
}
/// The upper half of the letters of Windows and of the older ones of Unix, from the first Russian one on.
const KOI: &str = "юабцдефгхийклмнопярстужвьызшэщчъЮАБЦДЕФГХИЙКЛМНОПЯРСТУЖВЬЫЗШЭЩЧЪ";
fn windows(b: u8) -> char { match b { 0..128 => b as char, 0xa8 => 'Ё', 0xb8 => 'ё', 0xb9 => '№', 0xab => '«', 0xbb => '»', 0x96 => '–', 0x97 => '—', 0xa0 => ' ', 192.. => char::from_u32(0x410 + b as u32 - 192).unwrap_or('?'), _ => '\u{fffd}' } }
fn koi(b: u8) -> char { match b { 0..128 => b as char, 0xb3 => 'Ё', 0xa3 => 'ё', 192.. => KOI.chars().nth(b as usize - 192).unwrap_or('?'), _ => '\u{fffd}' } }
/// Bytes as letters. Which ones they are the code may say; the bills of Russia say it by their sixth sign; else it is UTF-8, and if
/// it is not, what the standard says, Latin.
fn says(text: &mut String, some: &mut Vec<u8>, signs: Option<u32>) {
    let bill = if some.starts_with(b"ST0001") { some.get(6).copied() } else { None };
    let list = match (signs, bill) { (Some(22), _) | (None, Some(b'1')) => 1, (None, Some(b'3')) => 2, (Some(1 | 3), _) => 3, _ if core::str::from_utf8(some).is_ok() => 0, (None, _) => 3, _ => 0 };
    match list {
        1 => for b in some.iter() { text.add(windows(*b)); },
        2 => for b in some.iter() { text.add(koi(*b)); },
        3 => for b in some.iter() { text.add(*b as char); },
        _ => for c in some.utf8_chunks() { text.add(c.valid()); if !c.invalid().is_empty() { text.add('\u{fffd}'); } },
    }
    some.clear();
}
/// `text` as the bytes of a code of the version `v`, that holds `room` of them. `None`: it does not go in.
pub fn write(text: &str, v: i32, room: usize) -> Option<Vec<u8>> {
    let (t, long) = (text.as_bytes(), size(4, v));
    if t.len() >= 1 << long || 4 + long as usize + t.len() * 8 > room * 8 { return None }
    let mut out = Vec::new();
    // four bits that say "bytes", how many there are, the bytes, four that say "no more"
    let (mut held, mut n) = (4u32 << long | t.len() as u32, 4 + long);
    for b in t.iter().copied().map(Some).chain([None]) {
        while n >= 8 { out.add((held >> (n - 8)) as u8); n -= 8; }
        (held, n) = match b { Some(b) => (held << 8 | b as u32, n + 8), None => (held << 4, n + 4) };
    }
    while n > 0 && out.len() < room { if n < 8 { held <<= 8 - n; n = 8 } out.add((held >> (n - 8)) as u8); n -= 8; }
    let rest = room.saturating_sub(out.len());
    carb::fill(&mut out, [0xec, 0x11].into_iter().cycle().take(rest));
    Some(out)
}
