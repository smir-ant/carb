//! What a reader of codes does with every point of a picture.

/// A place in a picture, in points.
pub type At = [f32; 2];
pub fn plus([a, b]: At, [x, y]: At, k: f32) -> At { [a + x * k, b + y * k] }
/// How light each point is: rows of `w` bytes, each `row` from the next.
/// From places in one plane to places in another: `[a, b, c, d, e, f, g, h, 1]`.
pub type View = [f32; 9];
#[inline]
pub fn view(v: &View, [x, y]: At) -> At {
    let k = v[6] * x + v[7] * y + v[8];
    let k = if k.abs() < 1e-6 { 1e6 } else { 1.0 / k };
    [(v[0] * x + v[1] * y + v[2]) * k, (v[3] * x + v[4] * y + v[5]) * k]
}
/// Where a place of a sheet is seen, see `Grey::sheet`.
#[inline]
pub fn laid([x, y]: At, far: f32, by: &View, [a, b, c, d, e, f]: &[f32; 6]) -> At {
    let (x, y) = (x * far, y * far);
    let (p, q) = (x * (1.0 - x), y * (1.0 - y));
    view(by, [x + p * (a + b * (1.0 - 2.0 * x)) + q * c, y + q * (d + e * (1.0 - 2.0 * y)) + p * f])
}
#[derive(Clone, Copy)]
pub struct Grey<'a> { pub w: i32, pub h: i32, px: &'a [u8], row: usize }
impl<'a> Grey<'a> {
    /// `None`: there is nothing in it, or not all that is said.
    pub fn new(px: &'a [u8], row: usize, [w, h]: [usize; 2]) -> Option<Grey<'a>> {
        (w > 0 && h > 0 && w < 1 << 14 && h < 1 << 14 && row >= w && row.checked_mul(h - 1)?.checked_add(w)? <= px.len()).then_some(Grey { w: w as i32, h: h as i32, px, row })
    }
    pub fn row(&self, y: i32) -> &'a [u8] { self.px.get((y as usize).wrapping_mul(self.row)..).and_then(|r| r.get(..self.w as usize)).unwrap_or(&[]) }
    #[inline(always)]
    fn between(&self, [x, y]: At) -> f32 {
        let (x, y) = ((x - 0.5).max(0.0).min(self.w as f32 - 1.001), (y - 0.5).max(0.0).min(self.h as f32 - 1.001));
        let (i, j) = (x as usize, y as usize);
        let (p, q) = (x - i as f32, y - j as f32);
        let from = j * self.row + i;
        let two = |from: usize| if let Some(&[a, b]) = self.px.get(from..).and_then(|r| r.first_chunk()) { a as f32 + (b as f32 - a as f32) * p } else { 255.0 };
        // one row less to be fetched, for lines that go along the points
        let a = two(from);
        if q == 0.0 { a } else { a + (two(from + self.row) - a) * q }
    }
    /// How light it is there, between the four points around it; beyond the edge as at the edge.
    #[inline(never)]
    pub fn at(&self, at: At) -> f32 { self.between(at) }
    /// The same at places of a sheet that lies in the picture: `far` is what lies between its corners, `view` takes it to where they are
    /// seen, and it is bent so much between them.
    #[inline(never)]
    pub fn sheet(&self, to: &mut [f32], at: &[At], far: f32, view: &View, bend: &[f32; 6]) { for (to, at) in to.iter_mut().zip(at) { *to = self.between(laid(*at, far, view, bend)) } }
    /// The same at places one after another.
    #[inline(never)]
    pub fn line(&self, to: &mut [u8], from: At, step: At) { for (i, to) in to.iter_mut().enumerate() { *to = self.between(plus(from, step, i as f32)) as u8 } }
    /// How much darker the dark squares of a large eye are there than the light ones and what is around it, and how different all
    /// 81 are: the sum of squares of what they are off their middle. `p`, `q`: the sides of one of its squares.
    #[inline(never)]
    pub fn eye(&self, at: At, p: At, q: At) -> [f32; 2] {
        let (mut a, mut sum, mut all) = (0.0, 0.0, 0.0);
        for i in -4i32..=4 { for j in -4i32..=4 {
            let v = self.between(plus(plus(at, p, i as f32), q, j as f32));
            // 33 of the 81 are dark
            a += if matches!(i.abs().max(j.abs()), 2 | 4) { v / 48.0 } else { v / -33.0 };
            (sum, all) = (sum + v, all + v * v);
        } }
        [a, all - sum * sum / 81.0]
    }
}

/// Two pieces of two rows show the same thing; what is only noise is another one in each row.
#[inline(never)]
pub fn alike(a: &[u8], b: &[u8]) -> bool {
    let (mut p, mut q, mut pp, mut qq, mut pq) = (0i32, 0i32, 0i32, 0i32, 0i32);
    for (a, b) in a.iter().zip(b) { let (a, b) = (*a as i32 - 128, *b as i32 - 128); (p, q, pp, qq, pq) = (p + a, q + b, pp + a * a, qq + b * b, pq + a * b); }
    let n = a.len().min(b.len()).max(1) as f32;
    let (p, q) = (p as f32, q as f32);
    let (both, a, b) = (pq as f32 - p * q / n, pp as f32 - p * p / n, qq as f32 - q * q / n);
    both > 0.0 && both * both > a * b * 0.1
}
/// Near enough for a light: one in a thousand.
pub fn root(v: f32) -> f32 { crate::root((v * 1048576.0) as u64) as f32 / 1024.0 }
/// Which of them looks most like `v`, how much: 1 is the same; and how much the next one does.
#[inline(never)]
pub fn nearest(v: &[f32; 16], all: &[[f32; 16]]) -> (f32, usize, f32) {
    let mut best = (0.0, 0, 0.0);
    for (i, a) in all.iter().enumerate() {
        // four sums at once: the order of the parts does not matter here
        let mut sum = [0.0f32; 4];
        for (a, v) in a.as_chunks::<4>().0.iter().zip(v.as_chunks::<4>().0) { for ((s, a), v) in sum.iter_mut().zip(a).zip(v) { *s += a * v } }
        let sum = sum.iter().sum();
        if sum > best.0 { best = (sum, i, best.0) } else if sum > best.2 { best.2 = sum }
    }
    best
}
/// The first `n` squares from `x` on, so `wide` where they begin and so much where they end (less than nothing: the other way), dark
/// is more; off their middle, and all as much; and how much that was. `light`: how much there is up to each point.
#[inline(never)]
pub fn squares(light: &[f32], x: f32, [wide, last_wide]: [f32; 2], n: usize) -> ([f32; 16], f32) {
    let end = light.len().saturating_sub(1);
    let up_to = |at: f32| {
        let i = (at.max(0.0) as usize).min(end.saturating_sub(1));
        let (a, b) = (light.get(i).copied().unwrap_or(0.0), light.get(i + 1).copied().unwrap_or(0.0));
        // outside of the picture it is light
        if at < 0.0 { at * 255.0 } else if at > end as f32 { b + (at - end as f32) * 255.0 } else { a + (b - a) * (at - i as f32) }
    };
    let (n, mut last, mut to) = (n.min(16), up_to(x), [0.0f32; 16]);
    let mut l = 0.0;
    let more = (last_wide - wide) / (2 * n) as f32;
    for (i, to) in to.iter_mut().take(n).enumerate() {
        let i = (i + 1) as f32;
        let now = up_to(x + i * (wide + more * i));
        (*to, last) = ((last - now) / (wide + more * (2.0 * i - 1.0)), now);
    }
    let mid = to.iter().sum::<f32>() / n as f32;
    for to in to.iter_mut().take(n) { *to -= mid; l += *to * *to }
    let l = l.max(1e-3);
    let by = 1.0 / root(l);
    (to.map(|v| v * by), l)
}
/// How much a picture changes along its rows, across them, and both at once, added to what is in `to` for each sixteen points of a
/// row that lies between two others.
#[inline(never)]
pub fn slopes(to: &mut [[i32; 3]], above: &[u8], row: &[u8], below: &[u8]) {
    let (Some(above), Some(right), Some(below)) = (above.get(1..), row.get(2..), below.get(1..)) else { return };
    let rows = [above, row, right, below].map(|r| r.as_chunks::<16>().0);
    for ((((to, a), b), c), d) in to.iter_mut().zip(rows[0]).zip(rows[1]).zip(rows[2]).zip(rows[3]) {
        let (mut along, mut across, mut both) = (0, 0, 0);
        for (((a, b), c), d) in a.iter().zip(b).zip(c).zip(d) {
            let (x, y) = ((*c as i16 - *b as i16) as i32, (*d as i16 - *a as i16) as i32);
            (along, across, both) = (along + x * x, across + y * y, both + x * y);
        }
        for (to, v) in to.iter_mut().zip([along, across, both]) { *to += v }
    }
}
/// How light each point is: green counts most, as in an eye.
#[inline(never)]
pub fn grey(to: &mut [u8], px: &[u32]) { for (to, p) in to.iter_mut().zip(px) { *to = ((p & 255) * 77 + (p >> 8 & 255) * 150 + (p >> 16 & 255) * 29 >> 8) as u8 } }
/// Two rows become one, half as long.
#[inline(never)]
pub fn half(to: &mut [u8], a: &[u8], b: &[u8]) {
    for ((to, [a, b]), [c, d]) in to.iter_mut().zip(a.as_chunks::<2>().0).zip(b.as_chunks::<2>().0) { *to = ((*a as u16 + *b as u16 + *c as u16 + *d as u16 + 2) / 4) as u8 }
}
/// What is blurred over so many points becomes sharp: what a point has more than those beside it, it gets twice more.
#[inline(never)]
pub fn sharp(to: &mut [u8], line: &[u8], by: usize) {
    // at the ends there is nobody beside it
    for (to, v) in to.iter_mut().zip(line) { *to = *v }
    let Some(to) = to.get_mut(by..) else { return };
    for (((to, a), v), b) in to.iter_mut().zip(line).zip(line.iter().skip(by)).zip(line.iter().skip(by * 2)) { *to = (*v as i16 * 3 - *a as i16 - *b as i16).clamp(0, 255) as u8 }
}
/// What `edges` has to know of a line before, three bytes for every sixteen points: how dark and how light they get, and how much
/// it must change there to be an edge. That is a quarter of all that there is around them, and more than the noise where it is
/// calmest.
#[inline(never)]
pub fn parts(to: &mut [u8], line: &[u8]) {
    let Some((dark, rest)) = to.split_at_mut_checked(to.len() / 3) else { return };
    let Some((light, step)) = rest.split_at_mut_checked(dark.len()) else { return };
    // the least and the most apart, so that sixteen are looked at at once
    let mut calm = 255;
    for ((dark, light), px) in dark.iter_mut().zip(light.iter_mut()).zip(line.as_chunks::<16>().0) {
        (*dark, *light) = (px.iter().fold(255, |a, v| a.min(*v)), px.iter().fold(0, |a, v| a.max(*v)));
        calm = calm.min(*light - *dark);
    }
    if let Some(((dark, light), px)) = dark.iter_mut().zip(light.iter_mut()).zip(line.chunks(16)).last() { (*dark, *light) = px.iter().fold((255, 0), |(a, b), v| (a.min(*v), b.max(*v))) }
    let least = (calm.saturating_mul(5) / 4).max(5);
    let n = dark.len();
    for (i, to) in step.iter_mut().enumerate() {
        let near = |all: &[u8], f: fn(u8, u8) -> u8, from: u8| all.get(i.saturating_sub(3)..(i + 4).min(n)).unwrap_or(&[]).iter().fold(from, |a, v| f(a, *v));
        *to = (near(light, u8::max, 0).saturating_sub(near(dark, u8::min, 255)) / 4).max(least);
    }
}
/// Where a line goes from light to dark and back: from the last lightest or darkest place to the next. (`dyn`: so it is built here,
/// for speed, and not where it is called, for weight.)
#[inline(never)]
pub fn edges(line: &[u8], parts: &[u8], f: &mut dyn FnMut(usize, usize)) {
    let Some((darks, rest)) = parts.split_at_checked(parts.len() / 3) else { return };
    let Some((lights, steps)) = rest.split_at_checked(darks.len()) else { return };
    let (mut light, mut dark, mut way) = ((0u8, 0), (255u8, 0), 0i8);
    for ((((px, from), a), b), step) in line.chunks(16).zip((0..).step_by(16)).zip(darks).zip(lights).zip(steps) {
        // most of a picture is calm: nothing in these sixteen is far enough from the last lightest or darkest place
        if way > 0 && a.saturating_add(*step) > light.0.max(*b) { if *b > light.0 { light = (*b, from + 8) } continue }
        if way < 0 && b.saturating_sub(*step) < dark.0.min(*a) { if *a < dark.0 { dark = (*a, from + 8) } continue }
        for (v, i) in px.iter().zip(from..) {
            // it goes down, or it is not known yet
            if way <= 0 { if *v < dark.0 { dark = (*v, i) } else if *v >= dark.0.saturating_add(*step) && *v > dark.0 { if way < 0 { f(light.1, dark.1) } (light, way) = ((*v, i), 1); continue } }
            if way >= 0 { if *v > light.0 { light = (*v, i) } else if v.saturating_add(*step) <= light.0 { if way > 0 { f(dark.1, light.1) } (dark, way) = ((*v, i), -1) } }
        }
    }
    // the last one is where the line ends
    if way < 0 { f(light.1, dark.1) } else if way > 0 { f(dark.1, light.1) }
}
