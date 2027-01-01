//! Text: a baked face, measuring, breaking, and an own exact-area rasterizer with a glyph cache. No float.
use crate::{Art, Drawing, Rect, canvas::{premultiplied, ratio, root, stamp}, grow::{Grow, put_in, rows}, letters::{Font, Packed, read}};
use alloc::{string::String, vec::Vec};

/// One weight of a font: which of the two, its units, and how far it goes above and below the line in them.
pub struct Face { pub font: &'static Font, pub weight: u8, pub upem: u16, pub asc: i16, pub desc: i16 }
impl Face {
    /// Font units to 1/64 px.
    pub const fn px64(&self, v: i32, px: i32) -> i32 { match (v * px * 64).checked_div(self.upem as i32) { Some(v) => v, None => 0 } }
    /// How wide a letter is, in units of the face, and where its drawing is.
    fn find(&self, c: char) -> Option<(i32, usize)> {
        // what is before the space is no letter: a text of another program has it at the ends of its lines and between columns
        let (spans, letters, c) = (self.font.spans, self.font.letters, (c as u32).max(' ' as u32));
        let next = spans.partition_point(|s| s.0 <= c);
        let s = spans.get(next.wrapping_sub(1))?;
        let i = s.1 as usize + (c - s.0) as usize;
        let (wide, at) = letters.get(..spans.get(next).map_or(letters.len(), |s| s.1 as usize))?.get(i)?;
        Some((wide[self.weight as usize & 1] as i32, *at as usize))
    }
    pub(crate) fn has(&self, c: char) -> bool { self.find(c).is_some() }
    /// The points of a letter in units of the face, `y` up (`letters::read`), and how wide it is. `None`: it is not there.
    #[cfg(feature = "paper")]
    pub fn outline(&self, c: char, f: &mut dyn FnMut(Option<(i32, i32, bool)>)) -> Option<i32> {
        let (wide, at) = self.find(c)?;
        read(&mut Packed::new(self.font, at), self.weight as usize, f);
        Some(wide)
    }
    /// How far one letter takes the pen, in 64ths of a point.
    pub fn advance(&self, c: char, px: i32) -> i32 { self.find(c).map_or(px * 40, |l| self.px64(l.0, px)) }
    /// How wide a text is, in 64ths of a point.
    pub fn width(&self, t: &str, px: i32) -> i32 { t.chars().map(|c| self.advance(c, px)).sum() }
    /// First line of `t` in `max` (1/64 px): where it ends, where the next one starts, its width.
    pub fn first_line(&self, t: &str, px: i32, max: i32) -> (usize, usize, i32) {
        let (mut x, mut brk, mut one) = (0, None, false);
        for (i, c) in t.char_indices() {
            if c == '\n' { return (i, i + 1, x) }
            let a = self.advance(c, px);
            if c <= ' ' { brk = Some((i, i + 1, x)) }
            // a space hangs over the edge; a word wider than the line is cut, but never inside of what is one sign
            else if x + a > max && i > 0 {
                if let Some(b) = brk { return b }
                // one sign, wider than the line, goes on to its end; where it began is not looked for again
                let s = if one { i * crate::edit::between(t, i) as usize } else { crate::edit::down(t, i) };
                if s > 0 { return (s, s, x - self.width(t.get(s..i).unwrap_or(""), px)) }
                one = true;
            }
            x += a;
        }
        (t.len(), t.len(), x)
    }
    /// Calls `f(line number, text, width, cut)` for at most `most` lines; returns (widest, count). `cut`: draw "…" after it.
    pub fn lines(&self, mut t: &str, px: i32, max: i32, most: i32, mut f: impl FnMut(i32, &str, bool)) -> (i32, i32) {
        let (mut widest, mut n) = (0, 0);
        loop {
            let (mut end, next, mut w) = self.first_line(t, px, max);
            let last = next >= t.len();
            let cut = !last && n + 1 >= most;
            if cut {
                w += self.advance('…', px);
                while w > max && end > 0 {
                    let to = crate::edit::prev(t, end);
                    w -= self.width(t.get(to..end).unwrap_or(""), px);
                    end = to;
                }
                // it would have had more in more room, so it asks for all there is
                w = max;
            }
            f(n, t.get(..end).unwrap_or(t), cut);
            (widest, n) = (widest.max(w), n + 1);
            if last || cut { return (widest, n) }
            t = t.get(next..).unwrap_or("");
        }
    }
}

/// Where a text getter writes. No `fmt`: nothing here can fail or pull the formatter in.
pub struct Out<'a>(pub &'a mut String);
impl Out<'_> {
    /// A text. One after another: `t.num(5).str(" min")`.
    pub fn str(&mut self, s: &str) -> &mut Self { self.0.add(s); self }
    /// A number.
    pub fn num(&mut self, n: u32) -> &mut Self {
        if n > 9 { self.num(n / 10); }
        self.0.add((b'0' + (n % 10) as u8) as char);
        self
    }
    /// Two digits of sixteen.
    pub fn hex(&mut self, b: u8) -> &mut Self { for d in [b >> 4, b & 15] { self.0.add(b"0123456789ABCDEF".get(d as usize).map_or('0', |&c| c as char)); } self }
    /// As it can stand in any address: whatever might mean something there is written by its number.
    pub fn plain(&mut self, s: &str) -> &mut Self {
        for b in s.bytes() { if b.is_ascii_alphanumeric() || b"-._~/".contains(&b) { self.0.add(b as char); } else { self.0.add('%'); self.hex(b); } }
        self
    }
    /// A number of two digits at least: 09.
    pub fn two(&mut self, n: u32) -> &mut Self { if n < 10 { self.0.add('0'); } self.num(n) }
}

/// Coverage: `h` rows of `q` groups of 4 pixels, from group `at`; `left` and `top` from the pen and the baseline. `once`: it
/// is only the part that is seen, and is not kept.
#[derive(Clone, Copy)]
pub(crate) struct Mask { key: Name, pub once: bool, pub at: usize, pub q: i32, pub h: i32, pub left: i32, pub top: i32 }
type Name = (usize, u32, i32);
/// Pictures of letters and icons, each made once per size.
#[derive(Default)]
pub(crate) struct Ink { have: Vec<Mask>, pub mask: Vec<[u8; 4]>, acc: Vec<i32>, /** what lies under a fading group */ pub under: Vec<u32> }
/// Past this many groups the store starts over between frames.
const FULL: usize = 1 << 18;
/// What has more pixels than this is drawn anew each time, and only where it is seen.
const LARGE: i64 = 1 << 16;
impl Ink {
    pub fn between_frames(&mut self) { if self.mask.len() > FULL { self.mask.clear(); self.have.clear() } }
    /// Of how many letters there are pictures, and what all of it takes in bytes.
    pub fn bytes(&self) -> (usize, usize) { (self.have.len(), self.mask.capacity() * 4 + self.have.capacity() * size_of::<Mask>() + (self.acc.capacity() + self.under.capacity()) * 4) }
    fn once(&mut self, key: Name, make: impl FnOnce(&mut Self) -> Mask) -> Mask {
        if let Some(m) = self.have.get(self.place(key)) && m.key == key { return *m }
        let m = make(self);
        if !m.once { self.put(m) }
        m
    }
    /// It is painted.
    pub fn over(&mut self, m: Mask) { if m.once { self.mask.truncate(m.at) } }
    fn place(&self, key: Name) -> usize { match self.have.binary_search_by_key(&key, |m| m.key) { Ok(i) | Err(i) => i } }
    /// In order of names.
    fn put(&mut self, m: Mask) { let i = self.place(m.key); put_in(&mut self.have, i, m) }
    /// `see`: what of it can be seen, from its pen; an icon has that in its corner.
    pub fn letter(&mut self, f: &'static Face, c: char, px: i32, see: Rect) -> Mask {
        let key = (core::ptr::from_ref(f).addr(), c as u32, px);
        self.once(key, |ink| {
            let Some((_, at)) = f.find(c) else {
                // a letter the font does not have is a visible box, not silence
                let (w, h, t) = ((px / 2).max(3) << 8, (px * 2 / 3).max(4) << 8, 256);
                return ink.draw(key, see, &mut |p| {
                    p.polygon(&mut [(0, -h), (w, -h), (w, 0), (0, 0)].into_iter());
                    p.polygon(&mut [(t, t - h), (t, -t), (w - t, -t), (w - t, t - h)].into_iter());
                });
            };
            // 1/256 px, y down
            let k = |v: i32| ratio(v, px * 256, f.upem as i32);
            ink.draw(key, see, &mut |pen| {
                let mut c = Contour::default();
                read(&mut Packed::new(f.font, at), f.weight as usize, &mut |p| c.goes(pen, p.map(|(x, y, on)| ((k(x), -k(y)), on))))
            })
        })
    }
    /// A picture in colours of its own, so wide and so high.
    pub fn art(&mut self, a: &'static Art, w: i32, h: i32) -> Drawing {
        Drawing::of(w, h, |px, all| for (i, s) in a.shapes.iter().enumerate() {
            let m = self.shape(a, i, [w, h], all);
            stamp(px, all, all, self, m, m.left, -m.top, premultiplied(s.0))
        })
    }
    /// One shape of it, where the picture is so wide and so high. It is known by the picture: of two pictures, what stands in them may be
    /// one thing for the compiler (`shapes` of one colour), and what is drawn is not.
    pub fn shape(&mut self, a: &'static Art, i: usize, [w, h]: [i32; 2], see: Rect) -> Mask {
        // no picture is wider than 1 << 14
        let key = (core::ptr::from_ref(a).addr(), (i as u32) << 16 | w as u32, h);
        let k = |v: i32, to: i32, i: usize| ratio(v, to * 256, a.size[i] as i32);
        self.once(key, |ink| ink.draw(key, see, &mut |pen| {
            let mut c = Contour::default();
            a.walk(i, &mut |p| c.goes(pen, p.map(|(x, y, on)| ((k(x, w, 0), k(y, h, 1)), on))))
        }))
    }
    /// The outline goes into lines first: from them is seen how large the picture is.
    fn draw(&mut self, key: Name, see: Rect, f: &mut dyn FnMut(&mut Pen)) -> Mask {
        let mut pen = Pen { lines: Vec::new(), at: (0, 0) };
        f(&mut pen);
        // every line begins where another one ends
        let mut r = Rect::ZERO;
        for [p, _] in &pen.lines { r = r.join(Rect::new(p.0 >> 8, p.1 >> 8, 1, 1)) }
        let once = r.area() > LARGE;
        if once { r = r.meet(see) }
        let (left, up, q, h) = (r.x, r.y, (r.w + 3) >> 2, r.h);
        let stride = q * 4 + 2;
        self.acc.clear();
        crate::fill(&mut self.acc, (0..stride * h).map(|_| 0));
        let mut cells = Cells { acc: &mut self.acc, stride, h };
        for l in &pen.lines { cells.line(l.map(|p| (p.0 - (left << 8), p.1 - (up << 8)))) }
        let at = self.mask.len();
        for row in rows(&self.acc, stride as usize) {
            let mut sum = 0;
            crate::fill(&mut self.mask, row.as_chunks::<4>().0.iter().take(q as usize).map(|g| g.map(|a| { sum += a; ((sum.abs() * 255 + 32768) >> 16).min(255) as u8 })));
        }
        Mask { key, once, at, q, h, left, top: -up }
    }
}
/// Where the contour that is being drawn began, and the point beside the curve that bends it.
#[derive(Default)] struct Contour { start: Option<(i32, i32)>, ctl: Option<(i32, i32)> }
impl Contour {
    /// The next point, and whether it is on the curve. `None`: closed.
    fn goes(&mut self, pen: &mut Pen, p: Option<((i32, i32), bool)>) {
        let (p, on) = match (p, self.start) {
            (Some(p), Some(_)) => p,
            (Some((p, _)), None) => { pen.at = p; self.start = Some(p); return }
            (None, _) => (self.start.take().unwrap_or(pen.at), true),
        };
        match (self.ctl, on) {
            (None, true) => pen.line(p),
            (None, false) => self.ctl = Some(p),
            (Some(q), true) => { pen.quad(q, p); self.ctl = None }
            (Some(q), false) => { pen.quad(q, ((q.0 + p.0) >> 1, (q.1 + p.1) >> 1)); self.ctl = Some(p) }
        }
    }
}
/// Turns an outline into lines.
struct Pen { lines: Vec<[(i32, i32); 2]>, at: (i32, i32) }
impl Pen {
    fn polygon(&mut self, pts: &mut dyn Iterator<Item = (i32, i32)>) {
        let Some(first) = pts.next() else { return };
        self.at = first;
        for p in pts { self.line(p) }
        self.line(first)
    }
    fn quad(&mut self, c: (i32, i32), b: (i32, i32)) {
        let a = self.at;
        let bend = (a.0 - 2 * c.0 + b.0).abs().max((a.1 - 2 * c.1 + b.1).abs());
        // the flattening error is a quarter of the bend over n squared: under 1/64 px
        let n = root((bend / 16).max(1) as i64) + 1;
        for i in 1..=n {
            let j = n - i;
            let f = |a: i32, c: i32, b: i32| (a as i64 * (j * j) as i64 + 2 * c as i64 * (i * j) as i64 + b as i64 * (i * i) as i64).checked_div((n * n) as i64).unwrap_or(0) as i32;
            self.line((f(a.0, c.0, b.0), f(a.1, c.1, b.1)));
        }
    }
    fn line(&mut self, b: (i32, i32)) { self.lines.add([core::mem::replace(&mut self.at, b), b]); }
}
/// Signed area accumulation: every line adds its exact coverage change to the cells it crosses. What is to the left of them
/// counts in full, what is above, below and to the right not at all.
struct Cells<'a> { acc: &'a mut [i32], stride: i32, h: i32 }
impl Cells<'_> {
    fn line(&mut self, [a, b]: [(i32, i32); 2]) {
        let (dir, (x0, y0), (x1, y1)) = if a.1 < b.1 { (1, a, b) } else { (-1, b, a) };
        let dy = y1 - y0;
        let x_at = |y: i32| x0 + ratio(x1 - x0, y - y0, dy);
        let (mut y, y1) = (y0.max(0), y1.min(self.h << 8));
        let mut x = x_at(y);
        while y < y1 {
            let row = y >> 8;
            let ny = ((row + 1) << 8).min(y1);
            let nx = x_at(ny);
            self.cells(row, x, nx, (ny - y) * dir);
            (x, y) = (nx, ny);
        }
    }
    fn cells(&mut self, row: i32, xa: i32, xb: i32, d: i32) {
        let (l, r) = (xa.min(xb), xa.max(xb));
        // how much of `d` lies before `x`: from the edge itself, so it is the same wherever the cells begin
        let before = |x: i32| if x >= r { d } else { ratio(d, x - l, r - l) };
        let (mut x, mut had) = (l, 0);
        loop {
            let cell = (x >> 8).max(0);
            if cell >= self.stride - 1 { return }
            let nx = if x < 0 { 0 } else { (cell + 1) << 8 }.min(r);
            let part = before(nx) - had;
            let frac = if x < 0 { 0 } else { (x + nx) / 2 - (cell << 8) };
            let at = (row * self.stride + cell) as usize;
            if let Some([p, q, ..]) = self.acc.get_mut(at..) { *p += part * (256 - frac); *q += part * frac }
            had += part;
            if nx >= r { return }
            x = nx;
        }
    }
}
