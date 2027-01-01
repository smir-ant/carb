//! A row of a picture in a few words. Most of a screen is of one colour, and a phone writes its memory six times faster than it
//! reads it: what is not kept is not read.
use super::*;

/// A run of one colour is `SAME` and how long it is, and the colour; any other is how long it is, and its points.
const SAME: u32 = 1 << 31;
/// So many points are of one colour together, or they are not.
const SIDE: usize = 16;
/// Room for the longest that a row of `w` points can come to.
pub const fn packed(w: usize) -> usize { w + w / SIDE + 2 }

kernel! {
    /// The row `s`, packed into `to`; how much of that it took.
    pack(to: &mut [u32], s: &[u32]) -> usize {
        // where the run that goes on has its first word, how long it is, and its colour, if it has one
        let (mut n, mut head, mut long, mut last) = (0, 0, 0, None);
        let (whole, rest) = s.as_chunks::<SIDE>();
        let mut one = |s: &[u32], kind: Option<u32>| {
            if long == 0 || last != kind {
                (head, long, last) = (n, 0, kind);
                n += 1;
                if let (Some(c), Some(p)) = (kind, to.get_mut(n)) { *p = c; n += 1 }
            }
            long += s.len() as u32;
            if let Some(p) = to.get_mut(head) { *p = long | if kind.is_some() { SAME } else { 0 } }
            if kind.is_none() { for (p, s) in to.get_mut(n..).unwrap_or(&mut []).iter_mut().zip(s) { *p = *s } n += s.len() }
        };
        for s in whole { let c = s[0]; one(s, (s.iter().fold(0, |d, p| d | (p ^ c)) == 0).then_some(c)) }
        if let Some(c) = rest.first() { one(rest, rest.iter().all(|p| p == c).then_some(*c)) }
        n
    }
}
kernel! {
    /// The points of a packed row from `from` on, as many as `d` takes.
    unpack(d: &mut [u32], s: &[u32], from: usize) {
        let (mut d, mut s, mut from) = (d, s, from);
        while let Some((n, rest)) = s.split_first() {
            let (n, same) = ((n & !SAME) as usize, n & SAME != 0);
            let Some((px, rest)) = rest.split_at_checked(if same { 1 } else { n }) else { return };
            s = rest;
            let skip = from.min(n);
            from -= skip;
            let most = (n - skip).min(d.len());
            let Some((to, later)) = core::mem::take(&mut d).split_at_mut_checked(most) else { return };
            d = later;
            if same { for c in px { fill(to, *c) } } else { copy(to, px.get(skip..).unwrap_or(&[])) }
            if d.is_empty() { return }
        }
    }
}
/// This row will be unpacked soon: a phone that waits for each piece of it when it comes to it is half of its time idle.
pub fn awaited(s: &[u32]) { for s in s.chunks(16) { v::soon(s) } }
