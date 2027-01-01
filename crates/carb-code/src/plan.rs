//! How a QR is laid out: what each of its squares is for, and how its bytes are guarded against damage. As ISO/IEC 18004 says.
use alloc::vec::Vec;

/// What a square is for.
#[derive(Clone, Copy, PartialEq, Eq, Debug)] pub enum Is { /** the same in every code */ Fixed(bool), /** how the code is to be read */ Kept, Data }
/// Squares across a code of this version, 1 to 40.
pub fn across(v: i32) -> i32 { 17 + 4 * v }
/// The small eyes lie where two of these lines meet: the one near `c`.
fn near(v: i32, c: i32) -> Option<i32> {
    if v < 2 { return None }
    if (4..=8).contains(&c) { return Some(6) }
    let n = v / 7 + 2;
    let step = if v == 32 { 26 } else { (v * 4 + n * 2 + 1).checked_div(n * 2 - 2)? * 2 };
    (0..n - 1).map(|i| across(v) - 7 - i * step).find(|p| (c - p).abs() <= 2)
}
pub fn is(v: i32, x: i32, y: i32) -> Is {
    let n = across(v);
    for (a, b) in [(3, 3), (n - 4, 3), (3, n - 4)] { let d = (x - a).abs().max((y - b).abs()); if d < 5 { return Is::Fixed(d != 2 && d != 4) } }
    if let (Some(a), Some(b)) = (near(v, x), near(v, y)) && !matches!((a, b), (6, 6)) && !(a == 6 && b == n - 7) && !(b == 6 && a == n - 7) { return Is::Fixed((x - a).abs().max((y - b).abs()) != 1) }
    if x == 6 || y == 6 { return Is::Fixed((x + y) % 2 == 0) }
    if x == 8 && y == n - 8 { return Is::Fixed(true) }
    if x == 8 && (y < 9 || y > n - 8) || y == 8 && (x < 9 || x >= n - 8) { return Is::Kept }
    if v > 6 && (x < 6 && y >= n - 11 && y < n - 8 || y < 6 && x >= n - 11 && x < n - 8) { return Is::Kept }
    Is::Data
}
/// The squares of the bytes in their order: two columns at a time, from the right, up and down in turn.
pub fn path(v: i32) -> impl Iterator<Item = (i32, i32)> {
    let n = across(v);
    (0..(n - 1) / 2).flat_map(move |i| {
        let right = n - 1 - 2 * i;
        let right = if right <= 6 { right - 1 } else { right };
        (0..2 * n).map(move |k| (right - k % 2, if i % 2 == 0 { n - 1 - k / 2 } else { k / 2 }))
    }).filter(move |(x, y)| is(v, *x, *y) == Is::Data)
}
/// So that no large places of one colour come to be, the data is turned over in one of eight ways.
pub fn mask(how: u32, x: i32, y: i32) -> bool {
    match how {
        0 => (x + y) % 2 == 0,
        1 => y % 2 == 0,
        2 => x % 3 == 0,
        3 => (x + y) % 3 == 0,
        4 => (x / 3 + y / 2) % 2 == 0,
        5 => x * y % 2 + x * y % 3 == 0,
        6 => (x * y % 2 + x * y % 3) % 2 == 0,
        _ => ((x + y) % 2 + x * y % 3) % 2 == 0,
    }
}
/// `v` and what guards it: the rest of a division by `by`, which has so many bits after the first.
pub fn guarded(v: u32, bits: u32, by: u32) -> u32 { let mut r = v; for _ in 0..bits { r = r << 1 ^ (r >> (bits - 1)) * by } v << bits | r }
/// The word that tells how much is guarded and which mask there is, `what` of five bits.
pub fn how(what: u32) -> u32 { guarded(what, 10, 0x537) ^ 0x5412 }
/// The word that tells the version, from the seventh on.
pub fn which(v: i32) -> u32 { guarded(v as u32, 12, 0x1f25) }
/// Where the bits of these words are, the lowest first; each is there twice.
pub fn how_at(v: i32, i: i32) -> [(i32, i32); 2] {
    let n = across(v);
    [match i { 0..=5 => (8, i), 6 => (8, 7), 7 => (8, 8), 8 => (7, 8), _ => (14 - i, 8) }, if i < 8 { (n - 1 - i, 8) } else { (8, n - 15 + i) }]
}
pub fn which_at(v: i32, i: i32) -> [(i32, i32); 2] { let (a, b) = (across(v) - 11 + i % 3, i / 3); [(a, b), (b, a)] }
/// How much is guarded, by the two bits that stand for it: M, L, H, Q.
const GUARDS: [[[u8; 40]; 2]; 4] = [
    [[10, 16, 26, 18, 24, 16, 18, 22, 22, 26, 30, 22, 22, 24, 24, 28, 28, 26, 26, 26, 26, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28],
     [1, 1, 1, 2, 2, 4, 4, 4, 5, 5, 5, 8, 9, 9, 10, 10, 11, 13, 14, 16, 17, 17, 18, 20, 21, 23, 25, 26, 28, 29, 31, 33, 35, 37, 38, 40, 43, 45, 47, 49]],
    [[7, 10, 15, 20, 26, 18, 20, 24, 30, 18, 20, 24, 26, 30, 22, 24, 28, 30, 28, 28, 28, 28, 30, 30, 26, 28, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30],
     [1, 1, 1, 1, 1, 2, 2, 2, 2, 4, 4, 4, 4, 4, 6, 6, 6, 6, 7, 8, 8, 9, 9, 10, 12, 12, 12, 13, 14, 15, 16, 17, 18, 19, 19, 20, 21, 22, 24, 25]],
    [[17, 28, 22, 16, 22, 28, 26, 26, 24, 28, 24, 28, 22, 24, 24, 30, 28, 28, 26, 28, 30, 24, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30],
     [1, 1, 2, 4, 4, 4, 5, 6, 8, 8, 11, 11, 16, 16, 18, 16, 19, 21, 25, 25, 25, 34, 30, 32, 35, 37, 40, 42, 45, 48, 51, 54, 57, 60, 63, 66, 70, 74, 77, 81]],
    [[13, 22, 18, 26, 18, 24, 18, 22, 20, 24, 28, 26, 24, 20, 30, 24, 28, 28, 26, 30, 28, 30, 30, 30, 30, 28, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30],
     [1, 1, 2, 2, 4, 4, 6, 6, 8, 8, 8, 10, 12, 16, 12, 17, 16, 18, 21, 20, 23, 23, 25, 27, 29, 34, 34, 35, 38, 40, 43, 45, 48, 51, 53, 56, 59, 62, 65, 68]],
];
/// The bytes of a code lie in some blocks, of which the later ones may be longer by one; `guard` bytes of each guard the rest.
#[derive(Clone, Copy, Debug)] pub struct Blocks { pub all: usize, pub many: usize, pub guard: usize }
impl Blocks {
    pub fn of(v: i32, level: u32) -> Option<Blocks> {
        let mut bits = (16 * v + 128) * v + 64;
        if v > 1 { let n = v / 7 + 2; bits -= (25 * n - 10) * n - 55 }
        if v > 6 { bits -= 36 }
        let [guard, many] = GUARDS.get(level as usize)?.map(|t| t.get(v as usize - 1).map_or(0, |v| *v as usize));
        (many > 0).then_some(Blocks { all: bits as usize / 8, many, guard })
    }
    pub fn data(&self) -> usize { self.all - self.many * self.guard }
    fn short(&self) -> usize { self.all.checked_div(self.many).unwrap_or(0).saturating_sub(self.guard) }
    /// How much data the block `i` has.
    pub fn long(&self, i: usize) -> usize { self.short() + (i + self.all.checked_rem(self.many).unwrap_or(0) >= self.many) as usize }
    /// Which byte of which block comes next, one after another; those that guard come last.
    pub fn order(self) -> impl Iterator<Item = (usize, usize)> {
        let short = self.short();
        (0..short + 1 + self.guard).flat_map(move |k| (0..self.many).filter_map(move |i| if k <= short { (k < self.long(i)).then_some((i, k)) } else { Some((i, self.long(i) + k - short - 1)) }))
    }
}

/// Numbers of a field with 256 of them, in which every one but zero divides every other.
pub fn mul(a: u8, b: u8) -> u8 { let mut r = 0u16; for i in (0..8).rev() { r = r << 1 ^ (r >> 7) * 0x11d; if b >> i & 1 != 0 { r ^= a as u16 } } r as u8 }
fn pow(a: u8, n: usize) -> u8 { let (mut r, mut a, mut n) = (1, a, n); while n > 0 { if n & 1 != 0 { r = mul(r, a) } a = mul(a, a); n >>= 1 } r }
fn over(a: u8, b: u8) -> u8 { mul(a, pow(b, 254)) }
/// At most so many bytes guard one block.
const MOST: usize = 32;
/// The bytes that guard `data`.
pub fn guard(data: &[u8], n: usize) -> Vec<u8> {
    let (mut by, mut rest) = ([0u8; MOST], [0u8; MOST]);
    let n = n.min(MOST);
    // what is divided by: the product of `x - 2^i`
    if let Some(l) = by.get_mut(..n).and_then(|b| b.last_mut()) { *l = 1 }
    for i in 0..n { let root = pow(2, i); for k in 0..n { let next = if k + 1 < n { by.get(k + 1).copied().unwrap_or(0) } else { 0 }; if let Some(b) = by.get_mut(k) { *b = mul(*b, root) ^ next } } }
    for d in data {
        let f = d ^ rest[0];
        rest.rotate_left(1);
        if let Some(r) = rest.get_mut(n.wrapping_sub(1)) { *r = 0 }
        for (r, b) in rest.iter_mut().zip(by).take(n) { *r ^= mul(b, f) }
    }
    carb::gather(rest.into_iter().take(n))
}
/// Finds which bytes of a block are wrong and puts them right: about half as many as guard it. Of bytes that are known to
/// say nothing twice as many can be, so if that does not do, those that are least `sure` count as such. `false`: there are more.
pub fn mend(block: &mut [u8], sure: &[f32], guard: usize) -> bool {
    let guard = guard.min(MOST);
    let mut order = carb::gather(sure.iter().copied().enumerate());
    carb::order(&mut order, |(_, s)| (*s * 1000.0) as u32);
    let most = guard.saturating_sub(4);
    (0..4).any(|i| (i == 0 || most > 2) && mends(block, order.get(..most * i / 3).unwrap_or(&[]), guard))
}
fn mends(block: &mut [u8], none: &[(usize, f32)], guard: usize) -> bool {
    let tells = |b: &[u8]| { let mut s = [0u8; MOST]; for (i, s) in s.iter_mut().enumerate().take(guard) { let x = pow(2, i); *s = b.iter().fold(0, |s, b| mul(s, x) ^ b) } s };
    let s = tells(block);
    if s == [0; MOST] { return true }
    let at = |v: &[u8; MOST], i: usize| v.get(i).copied().unwrap_or(0);
    let last = block.len().wrapping_sub(1);
    // the shortest rule by which each of these follows from those before it; it begins with what is known to be wrong
    let (mut rule, known) = ([0u8; MOST], none.len());
    rule[0] = 1;
    for (i, _) in none { let (x, was) = (pow(2, last.wrapping_sub(*i)), rule); for (r, w) in rule.iter_mut().skip(1).zip(was) { *r ^= mul(w, x) } }
    let (mut old, mut long, mut since, mut by) = (rule, known, 1, 1u8);
    for n in known..guard {
        let d = (1..=long).fold(at(&s, n), |d, i| d ^ mul(at(&rule, i), at(&s, n.wrapping_sub(i))));
        if d == 0 { since += 1; continue }
        let (was, f) = (rule, over(d, by));
        for (i, r) in rule.iter_mut().enumerate().skip(since) { *r ^= mul(f, at(&old, i - since)) }
        if 2 * long <= n + known { (long, old, by, since) = (n + 1 + known - long, was, d, 1) } else { since += 1 }
    }
    // where nothing is left over anything can be put right, and it would be a code that nobody has made. So has the standard for the
    // smallest codes; and for what is only believed to be wrong so it must be always
    let spare = if known > 0 || guard < 10 { 3 } else if guard < 13 { 2 } else { 0 };
    if 2 * long + spare > guard + known { return false }
    // its roots are the places; how much is wrong there says the other one
    let mut other = [0u8; MOST];
    for (k, o) in other.iter_mut().enumerate().take(guard) { *o = (0..=k).fold(0, |v, i| v ^ mul(at(&s, i), at(&rule, k - i))) }
    let (mut found, mut new) = (0, carb::gather(block.iter().copied()));
    for (i, b) in new.iter_mut().enumerate() {
        let x = pow(2, last.wrapping_sub(i) % 255);
        let back = over(1, x);
        let of = |v: &[u8; MOST]| v.iter().rev().fold(0, |r, c| mul(r, back) ^ c);
        if of(&rule) != 0 { continue }
        let slope = (1..MOST).step_by(2).fold(0, |v, i| v ^ mul(at(&rule, i), pow(back, i - 1)));
        *b ^= mul(x, over(of(&other), slope));
        found += 1;
    }
    let ok = found == long && new.len() == block.len() && tells(&new) == [0; MOST];
    if ok { for (b, n) in block.iter_mut().zip(new) { *b = n } }
    ok
}
#[cfg(test)] pub fn bits(all: &[u8]) -> Vec<bool> { all.iter().flat_map(|b| (0..8).rev().map(move |i| b >> i & 1 != 0)).collect() }
