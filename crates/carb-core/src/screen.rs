//! The picture of a window kept in memory, each row packed: an eighth of what its points take, and to show all of it, only
//! that much is read. A row that is scrolled is renamed: no pixel moves.
use crate::{Rect, grow::{reverse, rows_mut}, seen::Row, ui::BAND};
use alloc::vec::Vec;
use carb_kernels as k;

#[derive(Default)]
/// What a window shows, row by row: a page that moves moves its rows, and only what is new is painted.
#[doc(hidden)] pub struct Screen { rows: Vec<Vec<u32>>, /** which of them each row of the window is, and its number */ pub(crate) at: Vec<Row<u32>>, w: i32, /** a row on its way in */ one: Vec<u32>, /** where the rows are painted */ pub(crate) near: Vec<u32> }
impl Screen {
    /// How wide the window is, in points.
    pub fn w(&self) -> i32 { self.w }
    /// How high.
    pub fn h(&self) -> i32 { self.at.len() as i32 }
    /// All of it.
    pub fn window(&self) -> Rect { Rect::new(0, 0, self.w, self.h()) }
    pub(crate) fn size(&mut self, w: i32, h: i32) {
        let all = w.max(0) as usize;
        *self = Screen { rows: crate::gather((0..h).map(|_| Vec::new())), at: crate::gather((0..h.max(0) as u32).map(|i| (0, i))), w, one: k::points(k::packed(all)), near: k::points(all * BAND.min(h).max(0) as usize + 16) }
    }
    /// Row `y` of the window from `x` on, as many pixels as `to` takes: bytes R, G, B, A.
    pub fn row(&self, y: i32, x: i32, to: &mut [u32]) {
        let row = |y: usize| self.at.get(y).and_then(|at| self.rows.get(at.1 as usize));
        if let Some(r) = row(y as usize + AHEAD) { k::awaited(r) }
        if let Some(r) = row(y as usize) { k::unpack(to, r, x.max(0) as usize) }
    }
    /// The pixels of `r`, a part of the window, row after row.
    pub fn part(&self, r: Rect) -> Vec<u32> {
        let mut px = k::points(r.area().max(0) as usize);
        for (y, to) in (r.y..).zip(rows_mut(&mut px, r.w.max(0) as usize)) { self.row(y, r.x, to) }
        px
    }
    /// Row `y` is this now, and has this number.
    pub(crate) fn keep(&mut self, y: usize, n: u64, px: &[u32]) {
        let Some((of, at)) = self.at.get_mut(y) else { return };
        *of = n;
        let Some(row) = self.rows.get_mut(*at as usize) else { return };
        let n = k::pack(&mut self.one, px);
        let new = self.one.get(..n).unwrap_or(&[]);
        // memory that is there and not much too large serves again; what is beyond the end of a row is not looked at
        if (n..=2 * n + 32).contains(&row.len()) { k::copy(row, new) } else { *row = k::copied(new) }
    }
}
const AHEAD: usize = 1;
/// Each goes `by` places on, and those that go out come in at the other end.
pub(crate) fn roll<T>(s: &mut [T], by: i32) {
    let Some(n) = by.checked_rem_euclid(s.len() as i32) else { return };
    reverse(s);
    if let Some((a, b)) = s.split_at_mut_checked(n as usize) { reverse(a); reverse(b) }
}
