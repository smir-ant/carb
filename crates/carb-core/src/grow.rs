//! Growth and order without a panic path. std keeps a "capacity overflow" panic in every growing call and an index check
//! in its sorts; these keep neither, and a call of the std ones does not link in a shipped library.
use alloc::{string::String, vec::Vec};

/// What is added is there: where there is no memory, every system of ours ends the program.
pub trait Grow<T> { /** At the end. */ fn add(&mut self, x: T); }
impl<T> Grow<T> for Vec<T> { fn add(&mut self, x: T) { carb_kernels::one_more(self, x) } }
impl Grow<&str> for String { fn add(&mut self, x: &str) { carb_kernels::letters(self, x) } }
impl Grow<&[u8]> for Vec<u8> { fn add(&mut self, x: &[u8]) { carb_kernels::more(self, x) } }
impl Grow<char> for String { fn add(&mut self, x: char) { self.add(&*x.encode_utf8(&mut [0; 4])) } }
/// A text of UTF-16, as Windows, Java and a browser have it; half a letter gets a sign that says so.
pub fn utf16(units: &mut dyn Iterator<Item = u16>) -> String { let mut s = String::new(); for c in char::decode_utf16(units) { s.add(c.unwrap_or('\u{fffd}')); } s }
/// A text that somebody else has written: what is no letter gets a sign that says so.
pub fn utf8(b: &[u8]) -> String { let mut s = String::new(); for c in b.utf8_chunks() { s.add(c.valid()); if !c.invalid().is_empty() { s.add('\u{fffd}'); } } s }
/// A copy.
pub fn own(t: &str) -> String { let mut s = String::new(); s.add(t); s }
/// Texts one after another.
pub fn one(all: &[&str]) -> String { let mut s = String::new(); for t in all { s.add(*t); } s }
/// Everything an iterator gives.
pub fn gather<T>(it: impl IntoIterator<Item = T>) -> Vec<T> { let mut v = Vec::new(); fill(&mut v, it); v }
/// One by one: a million takes twenty milliseconds on a weak phone. Zeros and copies of pictures come at once from `points`,
/// `bytes` and `copied`.
pub fn fill<T>(v: &mut Vec<T>, it: impl IntoIterator<Item = T>) {
    let it = it.into_iter();
    carb_kernels::room(v, it.size_hint().0, true);
    for x in it { v.add(x) }
}

/// Turns it round: the last comes first.
pub fn reverse<T>(v: &mut [T]) {
    if let Some((a, b)) = v.split_at_mut_checked(v.len() / 2) { for (a, b) in a.iter_mut().zip(b.iter_mut().rev()) { core::mem::swap(a, b) } }
}

/// The first one goes to the end, and all the others a place nearer. Std's own turning of a part of a list can panic.
fn turn<'a, T: 'a>(mut it: impl Iterator<Item = &'a mut T>) { if let Some(mut a) = it.next() { for b in it { core::mem::swap(a, b); a = b } } }
/// Before the one that is there now, and out from its place: the others keep their order.
pub fn put_in<T>(v: &mut Vec<T>, i: usize, x: T) { v.add(x); turn(v.iter_mut().skip(i).rev()) }
/// Takes out what is at `i`; the others keep their order.
pub fn take_out<T>(v: &mut Vec<T>, i: usize) { if i < v.len() { turn(v.iter_mut().skip(i)); v.pop(); } }
/// Out from its place, and the last one comes there.
pub fn swap_out<T>(v: &mut Vec<T>, i: usize) -> Option<T> { let last = v.pop()?; Some(match v.get_mut(i) { Some(one) => core::mem::replace(one, last), None => last }) }

/// Whole rows of `n`; std's own asks at run time whether `n` is zero, and panics.
pub(crate) fn rows<T>(mut s: &[T], n: usize) -> impl Iterator<Item = &[T]> {
    core::iter::from_fn(move || { if n == 0 { return None } let (row, rest) = s.split_at_checked(n)?; s = rest; Some(row) })
}
pub(crate) fn rows_mut<T>(mut s: &mut [T], n: usize) -> impl Iterator<Item = &mut [T]> {
    core::iter::from_fn(move || { if n == 0 { return None } let (row, rest) = core::mem::take(&mut s).split_at_mut_checked(n)?; s = rest; Some(row) })
}
/// Sorts by a key, equal ones keep their order. Merge sort over a buffer of the same size, n log n always.
pub fn order<T: Copy, K: Ord>(v: &mut Vec<T>, key: impl Fn(&T) -> K) {
    let mut from = core::mem::take(v);
    let mut to: Vec<T> = Vec::new();
    let mut run = 1;
    while run < from.len() {
        to.clear();
        for pair in from.chunks(run.saturating_mul(2)) {
            let (a, b) = pair.split_at_checked(run).unwrap_or((pair, &[]));
            let (mut a, mut b) = (a.iter().peekable(), b.iter().peekable());
            while let Some(x) = match (a.peek(), b.peek()) { (Some(x), Some(y)) => if key(y) < key(x) { b.next() } else { a.next() }, (Some(_), None) => a.next(), _ => b.next() } { to.add(*x); }
        }
        core::mem::swap(&mut from, &mut to);
        run = run.saturating_mul(2);
    }
    *v = from;
}
#[test] fn what_is_turned_round_comes_back_to_front() {
    for n in 0..9 { let mut v = gather(0..n); reverse(&mut v); assert_eq!(v, (0..n).rev().collect::<Vec<u8>>()) }
}
#[test] fn what_is_in_order_keeps_it() {
    let mut x = 7u32;
    for n in 0..70 {
        let mut v: Vec<(u32, u32)> = (0..n).map(|i| { x = x.wrapping_mul(1_664_525).wrapping_add(1_013_904_223); (x >> 16 & 7, i) }).collect();
        let mut plain = v.clone();
        plain.sort_by_key(|v| v.0);
        order(&mut v, |v| v.0);
        assert_eq!(v, plain, "equal ones are in the order they came in")
    }
}
