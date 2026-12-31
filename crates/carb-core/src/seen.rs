//! What has changed on the screen is found out, and not told. Everything that is painted adds to a number of each row it is in;
//! a row whose number is still the same has the same pixels, and one whose number was another row's a moment ago has only
//! moved. So nobody can forget to say that something changed.
use crate::{Rect, mix, screen::roll, ui::BAND};
use alloc::vec::Vec;

pub(crate) const fn two(a: i32, b: i32) -> u64 { (a as u64) << 32 | b as u32 as u64 }
#[derive(Default)]
pub(crate) struct Seen { pub rows: Vec<u64>, /** all of it in one number */ pub all: u64, /** it goes on paper: a page has no row that is kept */ #[cfg(feature = "paper")] pub paper: bool }
impl Seen {
    /// Nothing is there yet. `look`: what all of it depends on.
    pub fn begin(&mut self, h: i32, look: u64) {
        #[cfg(feature = "paper")] let h = if self.paper { 0 } else { h };
        self.rows.clear();
        self.all = look;
        crate::fill(&mut self.rows, (0..h).map(|_| look))
    }
    /// Of a thing in `r` this is seen, and `look` says all about its picture but where it is. `even`: each of these rows is
    /// like the others.
    #[inline(never)]
    pub fn add(&mut self, r: Rect, vis: Rect, look: u64, even: bool) {
        let look = mix(mix(look, two(r.x, r.w)), two(vis.x, vis.w));
        let look = if even { look } else { mix(look, r.h as u64) };
        self.all = mix(mix(mix(self.all, look), two(r.y, r.h)), two(vis.y, vis.h));
        for (y, n) in (vis.y..vis.bottom()).zip(self.rows.iter_mut().skip(vis.y.max(0) as usize)) {
            *n = (*n ^ if even { look } else { look.wrapping_add((y - r.y) as u64) }).wrapping_mul(0xd6e8_feb8_6659_fd93).rotate_left(29)
        }
    }
}
/// Rows that are kept, each with the number it had when it was made.
pub(crate) type Row<T> = (u64, T);
/// From where to where they are other ones than `now` says.
fn other<T>(was: &[Row<T>], now: &[u64]) -> Option<(usize, usize)> {
    let mut at = was.iter().zip(now).enumerate().filter(|(_, (w, n))| w.0 != **n).map(|r| r.0);
    let a = at.next()?;
    Some((a, at.last().unwrap_or(a) + 1))
}
/// Rows that have only moved go to their new places: by how much, and between which ones something changed.
pub(crate) fn follow<T>(was: &mut [Row<T>], now: &[u64]) -> Option<(i32, usize, usize)> {
    let (a, b) = other(was, now)?;
    let (was, now) = (was.get_mut(a..b)?, now.get(a..b)?);
    let same = |by: i32| was.iter().skip(-by.min(0) as usize).zip(now.iter().skip(by.max(0) as usize)).filter(|(w, n)| w.0 == **n).count();
    let mut best = (same(0), 0);
    // the empty ones are all alike and say nothing: so a few are asked where they were
    for (i, n) in now.iter().enumerate().step_by((b - a >> 4).max(1)) {
        if best.0 * 2 > b - a { break }
        if let Some(o) = was.iter().position(|w| w.0 == *n) { let by = i as i32 - o as i32; best = best.max((same(by), by)) }
    }
    roll(was, best.1);
    Some((best.1, a, b))
}
/// The next ones from `from` on that must be made anew, not more than a band of them.
pub(crate) fn next<T>(was: &[Row<T>], now: &[u64], from: usize) -> Option<(usize, usize)> {
    let a = from + other(was.get(from..)?, now.get(from..)?)?.0;
    let end = (a + BAND as usize).min(was.len()).min(now.len());
    Some((a, a + other(was.get(a..end)?, now.get(a..end)?)?.1))
}
#[test] fn whatever_makes_other_pixels_makes_another_number() {
    let rows = |r: Rect, vis: Rect, look, even| { let mut s = Seen::default(); s.begin(9, 1); s.add(r, vis, look, even); s.rows };
    let (r, vis) = (Rect::new(2, 1, 6, 6), Rect::new(3, 2, 4, 4));
    for even in [false, true] {
        let was = rows(r, vis, 7, even);
        assert!(was[2..6].iter().all(|n| *n != 1) && was[..2] == [1; 2] && was[6..] == [1; 3], "it is in the rows where it is seen, and in no other");
        for (what, now) in [("it stands beside", rows(Rect { x: 1, ..r }, vis, 7, even)), ("it is wider", rows(Rect { w: 7, ..r }, vis, 7, even)), ("it looks other", rows(r, vis, 8, even)),
            ("less of it is seen at the left", rows(r, Rect { x: 4, w: 3, ..vis }, 7, even)), ("less of it is seen at the right", rows(r, Rect { w: 3, ..vis }, 7, even))] {
            assert!((2..6).all(|y| was[y] != now[y]), "{what}, and the number is the same")
        }
        // what grows is another one in all its rows, unless they are like each other
        assert!(rows(Rect { h: 7, ..r }, vis, 7, even).iter().zip(&was).skip(2).take(4).all(|(a, b)| (a == b) == even), "it is higher");
        // a row further down it is all the same, one row down
        assert_eq!(rows(Rect { y: 2, ..r }, Rect { y: 3, ..vis }, 7, even)[1..], was[..8], "it has only moved");
        assert_eq!(was[2] == was[3], even, "its rows are like each other, or not");
    }
}
