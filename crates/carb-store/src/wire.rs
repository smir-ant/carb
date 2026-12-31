//! The one encoding, the same in memory, in the file and on the way to another device. Numbers are little-endian, `var`
//! is seven bits to a byte, the lowest first.
//!
//! ```text
//! file  = frame*                                    in any order and any number of times: facts do not mind
//! frame = "crb1" | length u32 | XXH64 u64 | fact*   the seed of the sum is the length and, above it, the "1"; later
//!                                                   versions change the "1" and what is inside, not this line
//! fact  = table u8 | row u64 | length var | cell*   a row or a part of one; the tags of the cells ascend
//! cell  = tag << 2 | kind u8 | var(stamp - row) | value
//! value = 0 nothing | 1 number: var | 2 bytes: length var, bytes | 3 as 2: for later versions, carried as it is
//! ```
//!
//! A stamp is 42 bits of milliseconds since 1970, 10 of a count within one, 12 of the device. A row is named by the stamp
//! of its birth. Tag 0 says whether the row is deleted.
use crate::xxh::xxh64;
use alloc::vec::Vec;
use carb::Grow;

const MARK: &[u8; 4] = b"crb1";
const HEAD: usize = 16;
pub const DEAD: u8 = 0;
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Val<'a> { Null, Int(u64), Bytes(&'a [u8]), Later(&'a [u8]) }
/// `raw`: the cell as it is written.
#[derive(Clone, Copy)]
pub struct Cell<'a> { pub tag: u8, pub stamp: u64, pub val: Val<'a>, pub(crate) raw: &'a [u8] }
impl<'a> Cell<'a> { fn age(self) -> (u64, &'a [u8]) { (self.stamp, self.raw) } }
#[derive(Clone, Copy)]
pub struct Fact<'a> { pub table: u8, pub row: u64, pub cells: &'a [u8] }

fn put_var(v: &mut Vec<u8>, mut x: u64) {
    while x > 127 { v.add(x as u8 | 128); x >>= 7 }
    v.add(x as u8)
}
fn var(b: &mut &[u8]) -> Option<u64> {
    let mut v = 0;
    for s in (0..64).step_by(7) {
        let (x, r) = b.split_first()?;
        *b = r;
        v |= ((x & 127) as u64) << s;
        if *x < 128 { return Some(v) }
    }
    None
}
fn take<'a>(b: &mut &'a [u8]) -> Option<&'a [u8]> {
    let n = var(b)?;
    let (h, r) = b.split_at_checked(usize::try_from(n).ok()?)?;
    *b = r;
    Some(h)
}
pub fn put_cell(v: &mut Vec<u8>, row: u64, tag: u8, stamp: u64, val: Val<'_>) {
    let kind = match val { Val::Null => 0, Val::Int(_) => 1, Val::Bytes(_) => 2, Val::Later(_) => 3 };
    v.add(tag << 2 | kind);
    put_var(v, stamp.wrapping_sub(row));
    match val {
        Val::Null => {}
        Val::Int(x) => put_var(v, x),
        Val::Bytes(b) | Val::Later(b) => { put_var(v, b.len() as u64); v.add(b) }
    }
}
pub fn put_fact(v: &mut Vec<u8>, f: Fact<'_>) { v.add(f.table); v.add(&f.row.to_le_bytes()[..]); put_var(v, f.cells.len() as u64); v.add(f.cells) }
/// The cells of a row; ends at the first byte that is not one.
#[derive(Clone)]
pub struct Cells<'a> { pub row: u64, pub rest: &'a [u8] }
impl<'a> Iterator for Cells<'a> {
    type Item = Cell<'a>;
    fn next(&mut self) -> Option<Cell<'a>> {
        let (all, mut b) = (self.rest, self.rest);
        let (h, r) = b.split_first()?;
        b = r;
        let stamp = self.row.wrapping_add(var(&mut b)?);
        let val = match h & 3 { 0 => Val::Null, 1 => Val::Int(var(&mut b)?), 2 => Val::Bytes(take(&mut b)?), _ => Val::Later(take(&mut b)?) };
        self.rest = b;
        Some(Cell { tag: h >> 2, stamp, val, raw: all.get(..all.len().wrapping_sub(b.len()))? })
    }
}
impl<'a> Fact<'a> {
    pub fn iter(&self) -> Cells<'a> { Cells { row: self.row, rest: self.cells } }
    pub fn cell(&self, tag: u8) -> Val<'a> { self.iter().find(|c| c.tag >= tag).filter(|c| c.tag == tag).map_or(Val::Null, |c| c.val) }
    /// Deleted, or never there.
    pub fn dead(&self) -> bool { self.cells.is_empty() || self.cell(DEAD) == Val::Int(1) }
}
/// Ends at the first byte that is not a fact.
#[derive(Clone)]
pub struct Facts<'a>(pub &'a [u8]);
impl<'a> Iterator for Facts<'a> {
    type Item = Fact<'a>;
    fn next(&mut self) -> Option<Fact<'a>> {
        let (table, b) = self.0.split_first()?;
        let (row, mut b) = b.split_first_chunk::<8>()?;
        let cells = take(&mut b)?;
        self.0 = b;
        Some(Fact { table: *table, row: u64::from_le_bytes(*row), cells })
    }
}
/// Facts to the last byte, each in order: what is taken over from a file or from another device.
fn sound(b: &[u8]) -> bool {
    let mut facts = Facts(b);
    facts.by_ref().all(|f| {
        let (mut cells, mut next) = (f.iter(), 0);
        cells.by_ref().all(|c| core::mem::replace(&mut next, c.tag + 1) <= c.tag) && cells.rest.is_empty()
    }) && facts.0.is_empty()
}
/// Puts the newer of each cell of `a` and `b`, two versions of one row, into `out`. The newer stamp wins, and of two
/// equal ones the greater bytes: whatever comes twice, late or in another order, the end is the same. `true`: `b` has
/// brought something.
pub fn merge(row: u64, a: &[u8], b: &[u8], out: &mut Vec<u8>) -> bool {
    let (mut a, mut b) = (Cells { row, rest: a }.peekable(), Cells { row, rest: b }.peekable());
    let mut new = false;
    loop {
        let (from_a, from_b) = match (a.peek(), b.peek()) {
            (None, None) => return new,
            (Some(_), None) => (true, false),
            (None, Some(_)) => (false, true),
            (Some(x), Some(y)) => (x.tag <= y.tag, y.tag <= x.tag),
        };
        let (x, y) = (if from_a { a.next() } else { None }, if from_b { b.next() } else { None });
        let wins = y.map(Cell::age) > x.map(Cell::age);
        new |= wins;
        if let Some(c) = if wins { y } else { x } { out.add(c.raw) }
    }
}
/// The sum speaks for the head too: a spoilt length or version is damage, and not a longer frame or a newer app.
pub fn sum(facts: &[u8], version: u8) -> u64 { xxh64(facts, facts.len() as u64 | (version as u64) << 32) }
/// Room for the head of a frame, whose facts then follow; `close` fills it.
pub fn open(v: &mut Vec<u8>) -> usize { let at = v.len(); v.add(&[0; HEAD][..]); at }
/// `false`: no head can say how long it is.
pub fn close(v: &mut Vec<u8>, at: usize) -> bool {
    let Some((head, facts)) = v.get_mut(at..).and_then(|v| v.split_first_chunk_mut::<HEAD>()) else { return false };
    let Ok(n) = u32::try_from(facts.len()) else { return false };
    let mut b = MARK.iter().copied().chain(n.to_le_bytes()).chain(sum(facts, MARK[3]).to_le_bytes());
    head.fill_with(|| b.next().unwrap_or(0));
    true
}
pub enum Frame<'a> { Facts(&'a [u8]), /** whole, and of a version that is not ours */ Newer }
/// The frame `b` begins with, and what follows it. `left`: so many bytes may still be summed up.
pub fn frame<'a>(b: &'a [u8], left: &mut usize) -> Option<(Frame<'a>, &'a [u8])> {
    let (head, rest) = b.split_first_chunk::<HEAD>()?;
    let [m, a, r, k, n0, n1, n2, n3, says @ ..] = head;
    if [m, a, r] != [&MARK[0], &MARK[1], &MARK[2]] { return None }
    let n = u32::from_le_bytes([*n0, *n1, *n2, *n3]);
    let (facts, rest) = rest.split_at_checked(n as usize)?;
    *left = left.checked_sub(facts.len())?;
    if u64::from_le_bytes(*says) != sum(facts, *k) { return None }
    if *k != MARK[3] { return Some((Frame::Newer, rest)) }
    sound(facts).then_some((Frame::Facts(facts), rest))
}
