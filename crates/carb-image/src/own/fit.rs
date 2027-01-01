//! Takes the rows of a picture as they stand in its file and lays it down as it is to be seen: turned the right way up, and
//! every point the average of all that it covers.
use crate::{MOST, fit, turn::{lay, seen}, zeros};
use alloc::vec::Vec;

pub struct Fit {
    /// How large the picture is in the file, and here, before it is turned.
    from: [u64; 2],
    pub to: [u64; 2],
    /// How the camera was held, by the number EXIF has for it.
    turn: u8,
    /// How many rows are finished, and how much of the next one is still to come.
    rows: u64,
    room: u64,
    /// The row that is being made: four sums for a point, of R, G and B, each by its opacity, and of the opacity.
    sums: Vec<u64>,
    row: Vec<u32>,
    points: Vec<u32>,
    /// So many bytes of memory may still be taken for this picture.
    left: usize,
}
impl Fit {
    /// `bits`: so many has a point in the file, once it is unpacked; `told`: so long is the file. `None`: a file
    /// that is made to take time and memory. No camera has more than 268 million points, and nothing is packed so tightly that
    /// a byte of a file becomes two thousand.
    pub fn new(size: [u32; 2], turn: u8, most: [u64; 2], bits: u64, told: usize) -> Option<Fit> {
        let (from, to) = (size.map(u64::from), fit(size, seen(most, turn))?);
        let all = from[0] * from[1];
        if all >> 28 > 0 || (all * bits) >> 14 > told as u64 { return None }
        let mut f = Fit { from, to, turn, rows: 0, room: from[1], sums: Vec::new(), row: Vec::new(), points: Vec::new(), left: 2 * MOST };
        (f.sums, f.row, f.points) = (f.zeros((to[0] as usize).saturating_mul(4))?, f.zeros(to[0] as usize)?, f.zeros(usize::try_from(to[0] * to[1]).ok()?)?);
        Some(f)
    }
    /// All the memory of a picture comes from here.
    pub fn zeros<T: Copy + Default>(&mut self, n: usize) -> Option<Vec<T>> { self.left = self.left.checked_sub(n.checked_mul(size_of::<T>())?)?; zeros(n) }
    /// The next row; every point of it stands for a square of `unit` points of the file.
    pub fn row(&mut self, row: &[u32], unit: u64) {
        if self.from == self.to && unit == 1 { return self.lay(row) }
        let mut left = unit * self.to[1];
        while left > 0 && self.rows < self.to[1] {
            let part = left.min(self.room);
            self.sum(row, unit, part);
            left -= part;
            self.room -= part;
            if self.room == 0 { self.finish() }
        }
    }
    /// `high`: how much of the row belongs to the points that are being made.
    fn sum(&mut self, row: &[u32], unit: u64, high: u64) {
        let mut sums = self.sums.as_chunks_mut::<4>().0.iter_mut();
        let Some(mut sum) = sums.next() else { return };
        let mut room = self.from[0];
        for p in row {
            let [r, g, b, a] = p.to_le_bytes();
            let mut left = unit * self.to[0];
            while left > 0 {
                let part = left.min(room);
                let a = a as u64 * part * high;
                *sum = [sum[0] + r as u64 * a, sum[1] + g as u64 * a, sum[2] + b as u64 * a, sum[3] + a];
                left -= part;
                room -= part;
                if room == 0 { let Some(next) = sums.next() else { return }; (sum, room) = (next, self.from[0]) }
            }
        }
    }
    fn finish(&mut self) {
        let whole = self.from[0] * self.from[1];
        let part = |a: u64, of: u64| (a + of / 2).checked_div(of).unwrap_or(0) as u8;
        let mut row = core::mem::take(&mut self.row);
        for (o, [r, g, b, a]) in row.iter_mut().zip(self.sums.as_chunks().0) { *o = u32::from_le_bytes([part(*r, *a), part(*g, *a), part(*b, *a), part(*a, whole)]) }
        self.lay(&row);
        self.row = row;
        self.sums.fill(0);
        self.room = self.from[1];
    }
    fn lay(&mut self, row: &[u32]) {
        lay(&mut self.points, self.to.map(|v| v as u32), self.turn, self.rows as u32, row);
        self.rows += 1;
    }
    /// `None`: not a row has come.
    pub fn end(mut self) -> Option<([u32; 2], Vec<u32>)> {
        if self.room < self.from[1] { self.finish() }
        (self.rows > 0).then_some((seen(self.to.map(|v| v as u32), self.turn), self.points))
    }
}
