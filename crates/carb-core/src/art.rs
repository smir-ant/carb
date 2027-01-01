//! Pictures in colours of their own. An SVG file is read while the app is compiled: an app has the points of it and nothing
//! that reads, and a picture that nobody shows is not in it at all.
//!
//! `static FLAG: Art = carb::art!("flags/ru.svg");`, and then `canvas.art(&FLAG, place, radius)`.
//!
//! It reads `path`, `rect`, `circle`, `ellipse` and `polygon`, each filled with one colour. Of all else (strokes, gradients, what is
//! turned) it says that it does not know it, and nothing is compiled: a picture that is not as it was drawn is seen too late.
use crate::{Drawing, Out, Rect, canvas::ratio, text::Ink};

/// Points as those of a letter: a contour begins on the curve. Every number is twice as large as it is, and the first of a
/// point beside the curve is odd. `ends`: where each contour ends among the points; a shape is a colour, and where it ends
/// among the contours.
pub struct Art { pub size: [i16; 2], pub points: &'static [(i16, i16)], pub ends: &'static [u16], pub shapes: &'static [([u8; 4], u16)] }
impl Art {
    /// The points of one shape: across, down, whether on the curve. `None`: the contour is closed, by a line or by the curve
    /// that was begun.
    #[doc(hidden)] pub fn walk(&self, shape: usize, f: &mut dyn FnMut(Option<(i32, i32, bool)>)) {
        let end = |i: Option<usize>| i.and_then(|i| self.shapes.get(i)).map_or(0, |s| s.1 as usize);
        let last = |i: Option<usize>| i.and_then(|i| self.ends.get(i)).map_or(0, |e| *e as usize);
        for c in end(shape.checked_sub(1))..end(Some(shape)) {
            for (x, y) in self.points.get(last(c.checked_sub(1))..last(Some(c))).unwrap_or(&[]) { f(Some((*x as i32 >> 1, *y as i32 >> 1, x & 1 == 0))) }
            f(None)
        }
    }
    /// One shape in the words that a `path` of SVG has and a `pathData` of Android, where the picture fills `r`.
    pub fn path(&self, shape: usize, r: Rect, t: &mut Out) {
        let (mut start, mut bent) = (None, false);
        let put = |t: &mut Out, x: i32, y: i32| for (v, after) in [(r.x + ratio(x, r.w, self.size[0] as i32), " "), (r.y + ratio(y, r.h, self.size[1] as i32), "")] { t.str(if v < 0 { "-" } else { "" }).num(v.unsigned_abs()).str(after); };
        self.walk(shape, &mut |p| {
            if let Some((x, y, on)) = p {
                t.str(match (start, bent, on) { (None, ..) => "M", (_, true, _) => " ", (_, _, true) => "L", _ => "Q" });
                put(t, x, y);
                start.get_or_insert((x, y));
                bent = !on
            } else {
                if let (Some((x, y)), true) = (start, bent) { t.str(" "); put(t, x, y) }
                t.str("Z");
                (start, bent) = (None, false)
            }
        })
    }
    /// A number that another picture does not have.
    pub fn mark(&self) -> u32 {
        let points = self.points.iter().map(|p| p.0 as u32 & 0xffff | (p.1 as u32) << 16);
        points.chain(self.ends.iter().map(|e| *e as u32)).chain(self.shapes.iter().flat_map(|s| [u32::from_le_bytes(s.0), s.1 as u32])).fold(0x811c_9dc5, |m, v| (m ^ v).wrapping_mul(0x0100_0193).rotate_left(5))
    }
    /// The whole picture as a file again, for whoever draws it without us.
    pub fn svg(&self, t: &mut Out) {
        // whoever asks no size of it gets a small one
        t.str("<svg xmlns=\"http://www.w3.org/2000/svg\" height=\"64\" viewBox=\"0 0 ").num(self.size[0] as u32).str(" ").num(self.size[1] as u32).str("\">");
        for (i, (c, _)) in self.shapes.iter().enumerate() {
            t.str("<path fill=\"#");
            // how much of it there is, only where that is not all
            for b in c.iter().take(if c[3] == 255 { 3 } else { 4 }) { t.hex(*b); }
            t.str("\" d=\"");
            self.path(i, Rect::new(0, 0, self.size[0] as i32, self.size[1] as i32), t);
            t.str("\"/>");
        }
        t.str("</svg>");
    }
}

impl Drawing {
    /// A picture in colours of its own, so wide and so high.
    pub fn art(a: &'static Art, w: i32, h: i32) -> Drawing { Ink::default().art(a, w, h) }
}

/// A picture, read while this is compiled: `art!("signs/bell.svg")`, the path from this source file on, or drawn here, on so many units
/// across and down, in the words of a `path` of SVG, filled: `art!(24, "M12 3l5 6v5l3 3H4l3-3V9z")`.
#[macro_export]
macro_rules! art {
    ($file:literal) => { $crate::art!(@ include_str!($file), false) };
    ($size:literal, $($path:literal)+) => { $crate::art!(@ concat!("<svg viewBox=\"0 0 ", $size, " ", $size, "\"><path d=\"", $($path,)+ "\"/></svg>"), false) };
    (@ $svg:expr, $icon:expr) => { const {
        const SVG: &str = $svg;
        const N: [usize; 3] = $crate::art::sizes(SVG, $icon);
        const A: $crate::art::Baked<{ N[0] }, { N[1] }, { N[2] }> = $crate::art::baked(SVG, $icon);
        $crate::Art { size: A.size, points: &A.points, ends: &A.ends, shapes: &A.shapes }
    } }
}
/// How many points, contours and shapes there are.
pub const fn sizes(svg: &str, icon: bool) -> [usize; 3] { let r = Reader::read(svg, icon, &mut [], &mut [], &mut []); if let Some((why, _)) = r.bad { panic!("{}", why) } r.n }
pub const fn baked<const P: usize, const C: usize, const S: usize>(svg: &str, icon: bool) -> Baked<P, C, S> {
    let (mut points, mut b) = ([(0.0, 0.0, false); P], Baked { size: [0; 2], points: [(0, 0); P], ends: [0; C], shapes: [([0; 4], 0); S] });
    b.size = Reader::read(svg, icon, &mut points, &mut b.ends, &mut b.shapes).whole(&mut b.points);
    b
}
pub struct Baked<const P: usize, const C: usize, const S: usize> { pub size: [i16; 2], pub points: [(i16, i16); P], pub ends: [u16; C], pub shapes: [([u8; 4], u16); S] }

type At = (f64, f64);
pub type Point = (f64, f64, bool);
/// Reads as much as there is room for, and counts all. An app has only what the compiler has worked out with it.
pub struct Reader<'a> {
    b: &'a [u8], at: usize, /** where the tag that is being read ends */ end: usize,
    points: &'a mut [Point], ends: &'a mut [u16], shapes: &'a mut [([u8; 4], u16)], pub n: [usize; 3],
    /** what is seen of it: from where, how large */ view: [f64; 4],
    pen: At, start: At, /** the first point of the contour that is being drawn, by its number */ from: usize,
    /** which corners of the view that contour has touched; 16: it was elsewhere too */ corners: u8,
    /** what is not said is as around it */ fill: [[u8; 4]; 8], deep: usize, /** inside `defs` */ aside: bool,
    /** the picture of an app: what fills all of it gets round corners */ icon: bool,
    /** colour of what fills all of it, first of all shapes */ pub ground: Option<[u8; 4]>,
    /** why it cannot be read, and where */ pub bad: Option<(&'static str, usize)>,
}
/// Of the size: what no eye sees.
const FINE: f64 = 1.0 / 2000.0;
impl<'a> Reader<'a> {
    pub const fn read(svg: &'a str, icon: bool, points: &'a mut [Point], ends: &'a mut [u16], shapes: &'a mut [([u8; 4], u16)]) -> Self {
        let mut r = Reader { b: svg.as_bytes(), at: 0, end: 0, points, ends, shapes, n: [0; 3], view: [0.0; 4], pen: (0.0, 0.0), start: (0.0, 0.0), from: 0, corners: 0,
            fill: [[0, 0, 0, 255]; 8], deep: 0, aside: false, icon, ground: None, bad: None };
        while r.next_tag() { r.tag() }
        if r.bad.is_none() && r.n[2] == 0 { r.at = r.b.len(); r.fail("there is no shape in this SVG") }
        r
    }
    const fn fail(&mut self, why: &'static str) { if self.bad.is_none() { self.bad = Some((why, self.at)) } }

    // ---- the words of the file --------------------------------------------------------------------------------------------
    const fn has(&self, at: usize, word: &[u8]) -> bool {
        let mut i = 0;
        while i < word.len() { if at + i >= self.b.len() || self.b[at + i] != word[i] { return false } i += 1 }
        true
    }
    const fn seek(&mut self, word: &[u8]) { while self.at < self.b.len() && !self.has(self.at, word) { self.at += 1 } }
    /// To the first letter of the next tag, beyond notes and what is said of the file.
    const fn next_tag(&mut self) -> bool {
        loop {
            if self.bad.is_some() { return false }
            self.at = if self.end > self.at { self.end } else { self.at };
            self.seek(b"<");
            if self.at >= self.b.len() { return false }
            if self.has(self.at, b"<!--") { self.seek(b"-->") } else if self.has(self.at, b"<?") || self.has(self.at, b"<!") { self.seek(b">") } else {
                self.at += 1;
                self.end = self.at;
                // a `>` may stand in a value
                let mut said = 0;
                while self.end < self.b.len() && (said != 0 || self.b[self.end] != b'>') {
                    let c = self.b[self.end];
                    if said == 0 && (c == b'"' || c == b'\'') { said = c } else if c == said { said = 0 }
                    self.end += 1
                }
                return true
            }
            self.end = self.at + 1
        }
    }
    const fn is(&self, name: &[u8]) -> bool {
        let n = self.at + name.len();
        self.has(self.at, name) && (n >= self.end || self.b[n] == b'/' || blank(self.b[n]))
    }
    /// What the tag says of this: from where to where.
    const fn said(&self, name: &[u8]) -> Option<(usize, usize)> {
        let mut i = self.at;
        while i < self.end {
            let c = self.b[i];
            if c == b'"' || c == b'\'' {
                let from = i + 1;
                i = from;
                while i < self.end && self.b[i] != c { i += 1 }
                let mut k = from - 1;
                while k > 0 && (self.b[k - 1] == b'=' || blank(self.b[k - 1])) { k -= 1 }
                if k > name.len() && self.has(k - name.len(), name) && blank(self.b[k - name.len() - 1]) { return Some((from, i)) }
            }
            i += 1
        }
        None
    }
    const fn says(&self, name: &[u8], what: &[u8]) -> bool { if let Some((from, to)) = self.said(name) { to - from == what.len() && self.has(from, what) } else { false } }
    /// A number at `i`, and where it ends; `None`: there is none.
    const fn number(&self, mut i: usize, end: usize) -> (Option<f64>, usize) {
        while i < end && (self.b[i] == b',' || blank(self.b[i])) { i += 1 }
        let begun = i;
        let less = i < end && self.b[i] == b'-';
        if i < end && matches!(self.b[i], b'-' | b'+') { i += 1 }
        let (mut v, mut one, mut dot, mut any) = (0.0, 1.0, false, false);
        while i < end {
            match self.b[i] { d @ b'0'..=b'9' => { any = true; v = v * 10.0 + (d - b'0') as f64; if dot { one *= 10.0 } } b'.' if !dot => dot = true, _ => break }
            i += 1
        }
        if !any { return (None, begun) }
        v /= one;
        if i + 1 < end && matches!(self.b[i], b'e' | b'E') {
            let down = self.b[i + 1] == b'-';
            i += if matches!(self.b[i + 1], b'-' | b'+') { 2 } else { 1 };
            let mut e = 0;
            while i < end && self.b[i].is_ascii_digit() { e = e * 10 + (self.b[i] - b'0') as u32; i += 1 }
            while e > 0 { if down { v /= 10.0 } else { v *= 10.0 } e -= 1 }
        }
        (Some(if less { -v } else { v }), i)
    }
    /// The number the tag says of this. A unit after it is a word we do not know, but for that of the picture itself.
    const fn of(&mut self, name: &[u8]) -> Option<f64> {
        let Some((from, to)) = self.said(name) else { return None };
        let (v, end) = self.number(from, to);
        if v.is_none() || end != to { self.fail("a length in this SVG is not a plain number") }
        v
    }
    const fn or(&mut self, name: &[u8], none: f64) -> f64 { if let Some(v) = self.of(name) { v } else { none } }

    // ---- tags ---------------------------------------------------------------------------------------------------------------
    const fn tag(&mut self) {
        if self.has(self.at, b"/") {
            if self.has(self.at, b"/g") || self.has(self.at, b"/svg") { self.deep = self.deep.saturating_sub(1) }
            if self.has(self.at, b"/defs") { self.aside = false }
            return
        }
        if self.is(b"title") || self.is(b"desc") || self.is(b"metadata") { let over: &[u8] = if self.is(b"title") { b"</title" } else if self.is(b"desc") { b"</desc" } else { b"</metadata" }; self.seek(over); self.end = self.at; return }
        const ALONE: &str = "this SVG has what is not a filled shape of one colour (`style`, `class`, `transform`, `stroke`, `filter`, `mask`): let the program that drew it write plain paths with `fill`";
        let mut i = 0;
        const NOT: [&[u8]; 6] = [b"style", b"class", b"transform", b"filter", b"mask", b"stroke"];
        while i < NOT.len() { if self.said(NOT[i]).is_some() && !self.says(NOT[i], b"none") { return self.fail(ALONE) } i += 1 }
        let shut = self.end > 0 && self.b[self.end - 1] == b'/';
        if self.is(b"defs") { self.aside = !shut; return }
        // programs that draw cut a picture by its own size
        if self.aside {
            if self.is(b"clipPath") { return }
            if !self.is(b"rect") || self.or(b"x", 0.0) > self.view[0] || self.or(b"y", 0.0) > self.view[1] || self.or(b"width", 0.0) < self.view[2] || self.or(b"height", 0.0) < self.view[3] { self.fail("`defs` of this SVG has more than a cut by the size of the picture") }
            return
        }
        let mut fill = self.fill[self.deep];
        if self.said(b"fill").is_some() { fill = self.colour(fill) }
        let seen = self.or(b"opacity", 1.0) * self.or(b"fill-opacity", 1.0);
        fill[3] = (fill[3] as f64 * seen + 0.5) as u8;
        let (svg, group) = (self.is(b"svg"), self.is(b"g"));
        if svg || group {
            if group && self.said(b"opacity").is_some() { return self.fail(ALONE) }
            if svg {
                if let Some((mut i, to)) = self.said(b"viewBox") {
                    let mut k = 0;
                    while k < 4 { let (v, end) = self.number(i, to); if let Some(v) = v { self.view[k] = v } i = end; k += 1 }
                } else { (self.view[2], self.view[3]) = (self.or(b"width", 0.0), self.or(b"height", 0.0)) }
                if !(self.view[2] > 0.0 && self.view[3] > 0.0) { return self.fail("this SVG does not say how large it is (`viewBox`)") }
            }
            if !shut { if self.deep + 1 >= self.fill.len() { return self.fail("this SVG has groups in groups in groups") } self.deep += 1; self.fill[self.deep] = fill }
            return
        }
        if self.view[2] == 0.0 { return self.fail("this is no SVG") }
        let was = self.n;
        if self.is(b"path") { self.path() } else if self.is(b"rect") {
            let (x, y, w, h) = (self.or(b"x", 0.0), self.or(b"y", 0.0), self.or(b"width", 0.0), self.or(b"height", 0.0));
            let (rx, ry) = match (self.of(b"rx"), self.of(b"ry")) { (Some(x), Some(y)) => (x, y), (Some(r), _) | (_, Some(r)) => (r, r), _ => (0.0, 0.0) };
            self.rect(x, y, w, h, rx.min(w / 2.0), ry.min(h / 2.0))
        } else if self.is(b"circle") || self.is(b"ellipse") {
            let (x, y, r) = (self.or(b"cx", 0.0), self.or(b"cy", 0.0), self.or(b"r", 0.0));
            let (rx, ry) = (self.or(b"rx", r), self.or(b"ry", r));
            self.begin((x + rx, y));
            let mut i = 0;
            let ends = [(x, y + ry), (x - rx, y), (x, y - ry), (x + rx, y)];
            while i < 4 { self.arc(rx, ry, false, true, ends[i]); i += 1 }
            self.close()
        } else if self.is(b"polygon") { if let Some((from, to)) = self.said(b"points") { self.lines(from, to) } }
        else { return self.fail("this SVG has a tag that is no shape: carb reads `path`, `rect`, `circle`, `ellipse` and `polygon`") }
        if fill[3] == 0 || self.n[1] == was[1] { self.n = was; return }
        if self.said(b"fill-rule").is_some() && !self.says(b"fill-rule", b"nonzero") { self.turned(was[1]) }
        // all of it, from corner to corner
        if self.n[2] == 0 && self.n[1] == 1 && self.corners == 15 && fill[3] == 255 {
            self.ground = Some(fill);
            if self.icon { (self.n, self.from) = ([0; 3], 0); let [x, y, w, h] = self.view; let r = w.min(h) * 0.22; self.rect(x, y, w, h, r, r) }
        }
        if self.n[2] < self.shapes.len() { self.shapes[self.n[2]] = (fill, self.n[1] as u16) }
        self.n[2] += 1
    }
    /// `#rgb`, `#rrggbb`, `#rrggbbaa`, `black`, `white`, `none`.
    const fn colour(&mut self, around: [u8; 4]) -> [u8; 4] {
        let Some((from, to)) = self.said(b"fill") else { return around };
        if self.says(b"fill", b"none") { return [0; 4] }
        if self.says(b"fill", b"black") { return [0, 0, 0, 255] }
        if self.says(b"fill", b"white") { return [255; 4] }
        let (mut out, mut i, n) = ([0, 0, 0, 255], 0, to - from - 1);
        while self.b[from] == b'#' && matches!(n, 3 | 6 | 8) && i < n {
            let d = match self.b[from + 1 + i] { d @ b'0'..=b'9' => d - b'0', d @ b'a'..=b'f' => d - b'a' + 10, d @ b'A'..=b'F' => d - b'A' + 10, _ => break };
            if n == 3 { out[i] = d * 17 } else if i % 2 == 0 { out[i / 2] = d << 4 } else { out[i / 2] |= d }
            i += 1
        }
        if i != n || i == 0 { self.fail("a colour in this SVG is to be written as `#rrggbb`") }
        out
    }

    // ---- shapes ---------------------------------------------------------------------------------------------------------------
    const fn point(&mut self, (x, y): At, off: bool) {
        let [x0, y0, w, h] = self.view;
        let (l, r, t, b) = (x == x0, x == x0 + w, y == y0, y == y0 + h);
        self.corners |= if off || !(l || r) || !(t || b) { 16 } else { 1 << (r as u8 + 2 * b as u8) };
        if self.n[0] < self.points.len() { self.points[self.n[0]] = (x, y, off) }
        self.n[0] += 1
    }
    const fn begin(&mut self, p: At) { self.close(); (self.from, self.corners, self.start) = (self.n[0], 0, p); self.pen = p; self.point(p, false) }
    const fn line(&mut self, p: At) { if p.0 != self.pen.0 || p.1 != self.pen.1 { self.point(p, false); self.pen = p } }
    const fn quad(&mut self, c: At, p: At) { self.point(c, true); self.point(p, false); self.pen = p }
    /// As many simpler curves as it takes: each has the ends and the middle of its part.
    const fn cubic(&mut self, c: At, d: At, p: At) {
        let a = self.pen;
        const fn bend(a: f64, c: f64, d: f64, p: f64) -> f64 { (p - 3.0 * d + 3.0 * c - a).abs() }
        let far = bend(a.0, c.0, d.0, p.0).max(bend(a.1, c.1, d.1, p.1)) * 0.0481;
        let most = self.view[2].max(self.view[3]) * FINE;
        let mut n = 1.0;
        while n < 16.0 && far > most * n * n * n { n += 1.0 }
        let mut i = 0.0;
        while i < n {
            let (s, e) = (i / n, (i + 1.0) / n);
            const fn on(a: f64, c: f64, d: f64, p: f64, t: f64) -> f64 { let u = 1.0 - t; u * u * u * a + 3.0 * u * u * t * c + 3.0 * u * t * t * d + t * t * t * p }
            const fn way(a: f64, c: f64, d: f64, p: f64, t: f64) -> f64 { let u = 1.0 - t; 3.0 * u * u * (c - a) + 6.0 * u * t * (d - c) + 3.0 * t * t * (p - d) }
            const fn beside(a: f64, c: f64, d: f64, p: f64, s: f64, e: f64) -> f64 { (on(a, c, d, p, s) + on(a, c, d, p, e)) / 2.0 + (e - s) / 4.0 * (way(a, c, d, p, s) - way(a, c, d, p, e)) }
            let to = if e == 1.0 { p } else { (on(a.0, c.0, d.0, p.0, e), on(a.1, c.1, d.1, p.1, e)) };
            self.quad((beside(a.0, c.0, d.0, p.0, s, e), beside(a.1, c.1, d.1, p.1, s, e)), to);
            i += 1.0
        }
    }
    /// On an ellipse that stands straight.
    const fn arc(&mut self, rx: f64, ry: f64, large: bool, right: bool, p: At) {
        let (a, rx, ry) = (self.pen, rx.abs(), ry.abs());
        if (a.0 == p.0 && a.1 == p.1) || rx == 0.0 || ry == 0.0 { return self.line(p) }
        // on a circle of radius 1; one that is too small to reach is made larger
        let half = ((p.0 - a.0) / rx / 2.0, (p.1 - a.1) / ry / 2.0);
        let sq = half.0 * half.0 + half.1 * half.1;
        let grow = if sq > 1.0 { root(sq) } else { 1.0 };
        let (rx, ry, half) = (rx * grow, ry * grow, (half.0 / grow, half.1 / grow));
        let sq = half.0 * half.0 + half.1 * half.1;
        let off = root((1.0 / sq - 1.0).max(0.0)) * if large == right { -1.0 } else { 1.0 };
        // from the middle of the circle to the middle of the chord
        let mid = (half.1 * off, -half.0 * off);
        let (mut v, end) = ((mid.0 - half.0, mid.1 - half.1), (mid.0 + half.0, mid.1 + half.1));
        let at = (a.0 - v.0 * rx, a.1 - v.1 * ry);
        let s = if right { 1.0 } else { -1.0 };
        let mut i = 0;
        while i < 4 {
            let last = (v.0 * end.1 - v.1 * end.0) * s > -1e-9 && v.0 * end.0 + v.1 * end.1 > -1e-9;
            let w = if last { end } else { (-v.1 * s, v.0 * s) };
            let half = unit((v.0 + w.0, v.1 + w.1));
            let mut from = v;
            let two = [half, w];
            let mut k = 0;
            while k < 2 {
                let to = two[k];
                let q = unit((from.0 + to.0, from.1 + to.1));
                let c = (2.0 * q.0 - (from.0 + to.0) / 2.0, 2.0 * q.1 - (from.1 + to.1) / 2.0);
                self.quad((at.0 + c.0 * rx, at.1 + c.1 * ry), if last && k == 1 { p } else { (at.0 + to.0 * rx, at.1 + to.1 * ry) });
                from = to;
                k += 1
            }
            if last { return }
            v = w;
            i += 1
        }
    }
    const fn close(&mut self) {
        if self.n[0] == self.from { return }
        // it comes back to where it began by itself
        if self.n[0] > self.from + 1 && self.pen.0 == self.start.0 && self.pen.1 == self.start.1 { self.n[0] -= 1 }
        // a point or a line has nothing inside
        if self.n[0] < self.from + 3 { self.n[0] = self.from } else {
            if self.n[1] < self.ends.len() { self.ends[self.n[1]] = self.n[0] as u16 }
            if self.n[0] > u16::MAX as usize { self.fail("this SVG has more than 65 535 points") }
            self.n[1] += 1
        }
        self.from = self.n[0];
        self.pen = self.start
    }
    const fn rect(&mut self, x: f64, y: f64, w: f64, h: f64, rx: f64, ry: f64) {
        if w <= 0.0 || h <= 0.0 { return }
        let (r, b) = (x + w, y + h);
        self.begin((x + rx, y));
        self.line((r - rx, y));
        self.arc(rx, ry, false, true, (r, y + ry));
        self.line((r, b - ry));
        self.arc(rx, ry, false, true, (r - rx, b));
        self.line((x + rx, b));
        self.arc(rx, ry, false, true, (x, b - ry));
        self.line((x, y + ry));
        self.arc(rx, ry, false, true, (x + rx, y));
        self.close()
    }
    const fn lines(&mut self, mut i: usize, to: usize) {
        let mut any = false;
        loop {
            let (x, end) = self.number(i, to);
            let (y, end) = self.number(end, to);
            let (Some(x), Some(y)) = (x, y) else { break };
            if any { self.line((x, y)) } else { self.begin((x, y)); any = true }
            i = end
        }
        self.close()
    }
    const fn path(&mut self) {
        const WRONG: &str = "a `path` of this SVG is not to be understood";
        let Some((mut i, to)) = self.said(b"d") else { return };
        let (mut word, mut c, mut kind) = (0u8, (0.0, 0.0), 0u8);
        self.pen = (0.0, 0.0);
        self.start = self.pen;
        self.from = self.n[0];
        loop {
            while i < to && (self.b[i] == b',' || blank(self.b[i])) { i += 1 }
            if i >= to { break }
            if self.b[i].is_ascii_alphabetic() { word = self.b[i]; i += 1 } else if matches!(word, b'z' | b'Z' | 0) { return self.fail(WRONG) }
            let (big, a) = (word.to_ascii_uppercase(), self.pen);
            if big == b'Z' { self.close(); continue }
            let many = match big { b'M' | b'L' | b'T' => 2, b'H' | b'V' => 1, b'C' => 6, b'S' | b'Q' => 4, b'A' => 7, _ => return self.fail(WRONG) };
            let (mut n, mut k) = ([0.0; 7], 0);
            while k < many {
                // the two flags of an arc are one sign each, and may touch what follows
                if big == b'A' && (k == 3 || k == 4) {
                    while i < to && (self.b[i] == b',' || blank(self.b[i])) { i += 1 }
                    if i >= to || !matches!(self.b[i], b'0' | b'1') { return self.fail(WRONG) }
                    n[k] = (self.b[i] - b'0') as f64;
                    i += 1
                } else { let (v, end) = self.number(i, to); let Some(v) = v else { return self.fail(WRONG) }; n[k] = v; i = end }
                k += 1
            }
            // small letters count from where the pen is
            if word != big {
                let mut k = if big == b'A' { 5 } else { 0 };
                while k < many { n[k] += if big == b'V' || (big != b'H' && (k + (big == b'A') as usize) % 2 == 1) { a.1 } else { a.0 }; k += 1 }
            }
            // what the last curve bent towards, seen in a mirror
            let same = matches!((big, kind), (b'S', b'C' | b'S') | (b'T', b'Q' | b'T'));
            let mirror = if same { (2.0 * a.0 - c.0, 2.0 * a.1 - c.1) } else { a };
            // after a contour is closed the next may go on from its beginning
            if big != b'M' && self.n[0] == self.from { let p = self.pen; self.begin(p) }
            match big {
                b'M' => { self.begin((n[0], n[1])); word = if word == b'm' { b'l' } else { b'L' } }
                b'L' => self.line((n[0], n[1])),
                b'H' => self.line((n[0], a.1)),
                b'V' => self.line((a.0, n[0])),
                b'C' => { c = (n[2], n[3]); self.cubic((n[0], n[1]), c, (n[4], n[5])) }
                b'S' => { c = (n[0], n[1]); self.cubic(mirror, c, (n[2], n[3])) }
                b'Q' => { c = (n[0], n[1]); self.quad(c, (n[2], n[3])) }
                b'T' => { c = mirror; self.quad(c, (n[0], n[1])) }
                _ => { if n[2] != 0.0 && n[0] != n[1] { return self.fail("a `path` of this SVG has an arc of an ellipse that is turned") } self.arc(n[0], n[1], n[3] == 1.0, n[4] == 1.0, (n[5], n[6])) }
            }
            kind = big
        }
        self.close()
    }
    /// `evenodd`: what lies in a shape inside a shape is a hole. The painter goes by the way a contour runs, so those that lie in
    /// an odd number of others run the other way.
    const fn turned(&mut self, first: usize) {
        if self.n[0] > self.points.len() || self.n[1] > self.ends.len() { return }
        let mut c = first;
        while c < self.n[1] {
            let (from, to) = self.contour(c);
            let (mut in_others, mut k) = (false, first);
            while k < self.n[1] { if k != c && self.around(k, self.points[from]).0 { in_others = !in_others } k += 1 }
            if (self.around(c, self.points[from]).1 > 0.0) == in_others {
                let (mut a, mut b) = (from + 1, to - 1);
                while a < b { (self.points[a], self.points[b]) = (self.points[b], self.points[a]); a += 1; b -= 1 }
            }
            c += 1
        }
    }
    const fn contour(&self, c: usize) -> (usize, usize) { (if c == 0 { 0 } else { self.ends[c - 1] as usize }, self.ends[c] as usize) }
    /// Is the point inside, and how large is the contour: less than nothing if it runs to the left.
    const fn around(&self, c: usize, p: Point) -> (bool, f64) {
        let (from, to) = self.contour(c);
        let (mut inside, mut area, mut i, mut a) = (false, 0.0, from, self.points[from]);
        while i < to {
            i += 1;
            let mut b = self.points[if i < to { i } else { from }];
            // a curve goes by its middle
            if b.2 { let e = self.points[if i + 1 < to { i + 1 } else { from }]; b = ((a.0 + 2.0 * b.0 + e.0) / 4.0, (a.1 + 2.0 * b.1 + e.1) / 4.0, false) }
            area += a.0 * b.1 - b.0 * a.1;
            if (a.1 > p.1) != (b.1 > p.1) && p.0 < (b.0 - a.0) * (p.1 - a.1) / (b.1 - a.1) + a.0 { inside = !inside }
            a = b
        }
        (inside, area)
    }

    // ---- what is left of it ----------------------------------------------------------------------------------------------------
    /// The points in the smallest whole numbers that say the same, as `Art` has them, and how large the picture is in these.
    pub const fn whole(&self, to: &mut [(i16, i16)]) -> [i16; 2] {
        let [x0, y0, w, h] = self.view;
        let most = w.max(h);
        let (sizes, mut i) = ([1.0, 2.0, 4.0, 10.0, 20.0, 50.0, 100.0], 0);
        let mut by = 0.0;
        while i < sizes.len() && by == 0.0 && most * sizes[i] <= 8000.0 {
            let (s, mut k) = (sizes[i], 0);
            const fn is(v: f64) -> bool { (v - near(v)).abs() < 1e-6 }
            let mut all = is(w * s) && is(h * s);
            while k < self.points.len() && all { all = is((self.points[k].0 - x0) * s) && is((self.points[k].1 - y0) * s); k += 1 }
            if all { by = s }
            i += 1
        }
        if by == 0.0 { by = near(8000.0 / most * w) / w }
        let mut k = 0;
        while k < to.len() {
            let (x, y, off) = self.points[k];
            to[k] = ((near((x - x0) * by).max(-16_383.0).min(16_383.0) as i16) << 1 | off as i16, (near((y - y0) * by).max(-16_383.0).min(16_383.0) as i16) << 1);
            k += 1
        }
        [near(w * by) as i16, near(h * by) as i16]
    }
}
/// What stands between two words of a drawing.
const fn blank(b: u8) -> bool { matches!(b, b' ' | b'\n' | b'\r' | b'\t') }
const fn near(v: f64) -> f64 { let d = v as i64 as f64; if v - d >= 0.5 { d + 1.0 } else if v - d <= -0.5 { d - 1.0 } else { d } }
/// By Newton; what it is of is never much more than a few.
const fn root(v: f64) -> f64 { if v <= 0.0 { return 0.0 } let (mut r, mut i) = (if v > 1.0 { v } else { 1.0 }, 0); while i < 60 { r = (r + v / r) / 2.0; i += 1 } r }
const fn unit((x, y): At) -> At { let l = root(x * x + y * y); (x / l, y / l) }
