//! The painter. One contract: fill these rows of this rectangle. A window, a tile, one line of an e-ink panel are the
//! same call; what is outside the clip cannot be written.
use alloc::vec::Vec;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use crate::{Art, grow::{Grow, rows, rows_mut}, motion::ONE, text::{Face, Ink, Mask}, rare::Zooms, zoom::Lens};
use carb_kernels as k;

#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
#[repr(C)]
/// A place: its left and upper edge, how wide and how high it is, in points of the screen.
pub struct Rect { pub x: i32, pub y: i32, pub w: i32, pub h: i32 }
impl Rect {
    /// No place at all.
    pub const ZERO: Rect = Rect { x: 0, y: 0, w: 0, h: 0 };
    /// From the left and upper edge, so wide and so high.
    pub const fn new(x: i32, y: i32, w: i32, h: i32) -> Rect { Rect { x, y, w, h } }
    /// Where it ends to the right.
    pub const fn right(self) -> i32 { self.x + self.w }
    /// Where it ends below.
    pub const fn bottom(self) -> i32 { self.y + self.h }
    /// Nothing has room in it.
    pub const fn is_empty(self) -> bool { self.w <= 0 || self.h <= 0 }
    #[inline(never)]
    /// This point is in it.
    pub const fn holds(self, x: i32, y: i32) -> bool { x >= self.x && y >= self.y && x < self.right() && y < self.bottom() }
    /// What both have.
    pub fn meet(self, o: Rect) -> Rect {
        let (x, y) = (self.x.max(o.x), self.y.max(o.y));
        let r = Rect { x, y, w: self.right().min(o.right()) - x, h: self.bottom().min(o.bottom()) - y };
        if r.is_empty() { Rect::ZERO } else { r }
    }
    /// The smallest place that holds both.
    pub fn join(self, o: Rect) -> Rect {
        // what is empty is nowhere, not at a corner of the window
        if self.is_empty() { return o }
        if o.is_empty() { return self }
        let (x, y) = (self.x.min(o.x), self.y.min(o.y));
        Rect { x, y, w: self.right().max(o.right()) - x, h: self.bottom().max(o.bottom()) - y }
    }
    /// The same, so much lower.
    pub const fn down(self, by: i32) -> Rect { Rect { y: self.y + by, ..self } }
    /// How many points it has.
    pub const fn area(self) -> i64 { self.w as i64 * self.h as i64 }
    /// Smaller by so much on every side.
    pub const fn inset(self, d: i32) -> Rect { Rect { x: self.x + d, y: self.y + d, w: self.w - 2 * d, h: self.h - 2 * d } }
}

/// What a colour is FOR. The theme says what it is. `Wash` lies over whatever is pressed or under the mouse.
#[derive(Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "own", derive(Hash))]
#[repr(u8)]
pub enum Role {
    /** behind everything */ Page, /** what lies on the page */ Card, /** what is sunk into it: a field, a button that is not the main one */ Well,
    /** letters */ Text, /** letters that matter less, and thin lines */ Dim, /** what is to be pressed, and what is on */ Accent, /** letters on `Accent` */ OnAccent,
    /** the ground of what is chosen: a letter, a line of a list */ Mark, /** seen through, over what is blurred */ Glass, /** over the page while a window is open */ Scrim, /** over what is pressed, thin */ Wash,
    /** four colours that say something by themselves */ Red, Green, Blue, Gold,
    /** a colour of the app's own, pink or orange: as many as it likes. `Look` gets the number and says what it is, by day and by night:
     the place of a colour in a list, or the colour itself, `Role::Own(rgb) => { let [_, r, g, b] = rgb.to_be_bytes(); [r, g, b, 255] }` */ #[cfg(feature = "own")] Own(u32),
}
/// Every role answered (a missing one does not compile): R, G, B, opacity.
pub type Theme = fn(Role) -> [u8; 4];
/// How an app looks: two themes and two faces, its own.
pub struct Look { pub light: Theme, pub dark: Theme, pub text: &'static Face, pub bold: &'static Face }

/// `px` holds the pixels of `area`, row by row; `clip` lies inside it by construction.
pub struct Canvas<'a> { px: &'a mut [u32], area: Rect, clip: Rect, /** what is drawn is seen through it; `area` and `clip` are places of the window */ glass: Zooms<Lens>, pub(crate) look: &'static Look, pub(crate) theme: Theme, /** the ground of what is painted now is dark */ pub(crate) night: bool, /** the thing that is painted: whatever covers all of it is its ground */ pub(crate) held: Rect, ink: &'a mut Ink,
    /// A premultiplied colour that will lie over the whole window; all is painted as seen through it, once and in the final
    /// colours, not painted and then painted over. Every blend here is linear, so both ways mean the same. 0: none.
    pub(crate) veil: u32,
    /// Then there are no pixels here, and all that is drawn is told.
    #[cfg(feature = "paper")] pub(crate) paper: Option<&'a mut dyn crate::Paper>,
    /// Of a window: what the system shows under it, and where all of that is.
    pub(crate) under: Option<&'a mut Vec<Under>>,
}
/// Whoever has the system show something under the window hears where all of it is.
pub(crate) type Under = (fn(Rect), Rect);

/// A picture: painted aside for a notice or a file, or one that came from somewhere. It never changes, so no picture is
/// ever compared point by point: each has a number of its own.
pub struct Drawing { w: i32, h: i32, px: Vec<u32>, id: u32, /** nothing is seen through it */ solid: bool, under: Option<fn(Rect)> }
static MADE: AtomicU32 = AtomicU32::new(0);
impl Drawing {
    /// Painted by `f`, so wide and so high, in these colours: what an app shows by `picture`, sends or keeps.
    pub fn new(look: &'static Look, dark: bool, w: i32, h: i32, f: impl FnOnce(Rect, &mut Canvas<'_>)) -> Drawing {
        Drawing::of(w, h, |px, all| f(all, &mut Canvas::new(px, all, look, dark, &mut Ink::default())))
    }
    pub(crate) fn of(w: i32, h: i32, f: impl FnOnce(&mut [u32], Rect)) -> Drawing {
        let all = Rect::new(0, 0, w.clamp(1, 1 << 14), h.clamp(1, 1 << 14));
        let mut px = k::points((all.w * all.h) as usize);
        if !px.is_empty() { f(&mut px, all) }
        Drawing::ready(all.w, px)
    }
    pub(crate) fn ready(w: i32, px: Vec<u32>) -> Drawing { let solid = px.iter().fold(!0, |a, p| a & p) >> 24 == 255; Drawing { solid, ..Drawing::solid(w, px) } }
    /// From points as files keep them, `w` in a row: red, green, blue, and how much of it there is.
    pub fn read(w: i32, mut px: Vec<u32>) -> Drawing {
        for p in px.iter_mut() { let a = *p >> 24; if a != 255 { *p = each(|s| if s == 24 { a } else { part(*p >> s & 255, a) }) } }
        Drawing::ready(w, px)
    }
    /// From points through which nothing is seen, as `read` has them.
    pub fn solid(w: i32, px: Vec<u32>) -> Drawing { Drawing { w: w.max(1), h: px.len().checked_div(w.max(1) as usize).unwrap_or(0) as i32, px, id: MADE.fetch_add(1, Relaxed) + 1, solid: true, under: None } }
    /// One that the system shows itself, under the window, `w` wide and `h` high: no point of it ever comes here, and the window
    /// has a hole in its place, through which it is seen. `at` hears where in the window all of it is, whenever there is a new
    /// picture of that. A film, a camera.
    pub fn under(w: i32, h: i32, at: fn(Rect)) -> Drawing { Drawing { h: h.max(1), under: Some(at), ..Drawing::solid(w, Vec::new()) } }
    /// The same in another size.
    #[cfg(feature = "paper")]
    pub fn sized(&self, w: i32, h: i32) -> Drawing {
        let d = Drawing::of(w, h, |px, all| {
            let mut scale = k::Scale::new(self.w, k::Side::new(self.w, all.w, self.w, all.w), k::Side::new(self.h, all.h, self.h, all.h), 0, all.w as usize);
            for (y, row) in (0..).zip(rows_mut(px, all.w as usize)) { scale.row(row, &self.px, 0, y) }
        });
        Drawing { id: self.id, ..d }
    }
    /// Nothing is seen through any of its points.
    pub fn is_solid(&self) -> bool { self.solid }
    /// Its points back: the room for the next one.
    pub fn into_px(self) -> Vec<u32> { self.px }
    /// No other picture has this one.
    pub fn id(&self) -> u32 { self.id }
    /// How wide it is, in points.
    pub fn w(&self) -> i32 { self.w }
    /// How high.
    pub fn h(&self) -> i32 { self.h }
    /// Row after row, each pixel as four bytes: red, green and blue, already only as much as there is of it, and how much
    /// that is.
    pub fn px(&self) -> &[u32] { &self.px }
}

/// A point as files have it, from one of `Drawing::px`, whose colours are only as much as there is of it. Nothing is lost:
/// made anew, that one is the same.
pub fn whole(p: u32) -> u32 {
    let [r, g, b, a] = p.to_le_bytes();
    if a == 255 { return p }
    let [r, g, b] = [r, g, b].map(|c| (c as u32 * 255 + a as u32 / 2).checked_div(a as u32).unwrap_or(0).min(255) as u8);
    u32::from_le_bytes([r, g, b, a])
}

/// What a shape is filled with. `edge`: so much (of 255) of one point is in the shape; each row begins with its left end.
trait Brush { fn run(&mut self, to: &mut Canvas, x: i32, y: i32, w: i32); fn edge(&mut self, to: &mut Canvas, x: i32, y: i32, much: u8); }
/// One colour, premultiplied.
impl Brush for u32 {
    fn run(&mut self, to: &mut Canvas, x: i32, y: i32, w: i32) { to.run(x, y, w, *self) }
    fn edge(&mut self, to: &mut Canvas, x: i32, y: i32, much: u8) { if let Some((_, d)) = to.span(x, y, 1) { k::mask(d, &[much], *self) } }
}
/// A picture in `at`; `row` is what is seen of its row `y`, from `x` on.
struct Photo<'a> { p: &'a Drawing, scale: k::Scale, row: Vec<u32>, x: i32, at: Rect, y: i32 }
impl Photo<'_> {
    fn lay(&mut self, to: &mut Canvas, x: i32, y: i32, w: i32, much: Option<u8>) {
        let (veil, Photo { p, scale, at, y: now, row, x: from }) = (to.veil, &mut *self);
        let mut scale = |d: &mut [u32], x: i32| { scale.row(d, &p.px, x - at.x, y - at.y); if veil != 0 { k::veil(d, veil) } };
        // it hides what is there: at once to its place
        if much.is_none() && p.solid && veil == 0 { if let Some((cut, d)) = to.span(x, y, w) { scale(d, x + cut as i32) } return }
        if *now != y { *now = y; scale(row, *from) }
        if let Some((cut, d)) = to.span(x, y, w) && let Some(s) = self.row.get_mut((x + cut as i32 - self.x) as usize..) {
            let s = s.get_mut(..d.len()).unwrap_or(&mut []);
            k::lay(d, s, much.unwrap_or(255))
        }
    }
}
impl Brush for Photo<'_> {
    fn run(&mut self, to: &mut Canvas, x: i32, y: i32, w: i32) { self.lay(to, x, y, w, None) }
    fn edge(&mut self, to: &mut Canvas, x: i32, y: i32, much: u8) { self.lay(to, x, y, 1, Some(much)) }
}

/// A picture that is as large as it is seen.
struct Laid { d: Drawing, x: i32, y: i32 }
impl Laid {
    fn lay(&self, to: &mut Canvas, x: i32, y: i32, w: i32, much: u8) {
        let from = (y - self.y) as usize * self.d.w as usize + (x - self.x) as usize;
        if let Some((cut, to)) = to.span(x, y, w) { k::lay(to, self.d.px.get(from + cut..).unwrap_or(&[]), much) }
    }
}
impl Brush for Laid {
    fn run(&mut self, to: &mut Canvas, x: i32, y: i32, w: i32) { self.lay(to, x, y, w, 255) }
    fn edge(&mut self, to: &mut Canvas, x: i32, y: i32, much: u8) { self.lay(to, x, y, 1, much) }
}

/// What is there already, and nothing around it; `y`: the row that is being cut.
struct Cut { all: Rect, y: i32 }
impl Brush for Cut {
    fn run(&mut self, _: &mut Canvas, _: i32, _: i32, _: i32) {}
    fn edge(&mut self, to: &mut Canvas, x: i32, y: i32, much: u8) {
        let n = x - self.all.x;
        if core::mem::replace(&mut self.y, y) != y { for x in [self.all.x, self.all.right() - n] { if let Some((_, d)) = to.span(x, y, n) { d.fill(0) } } }
        if let Some((_, d)) = to.span(x, y, 1) { k::cut(d, &[much]) }
    }
}
/// Nothing, but for the veil that lies over everything.
struct Hole(u32);
impl Brush for Hole {
    fn run(&mut self, to: &mut Canvas, x: i32, y: i32, w: i32) { if let Some((_, d)) = to.span(x, y, w) { d.fill(self.0) } }
    fn edge(&mut self, to: &mut Canvas, x: i32, y: i32, much: u8) {
        let (m, veil) = (much as u32, self.0);
        if let Some((_, [d])) = to.span(x, y, 1) { *d = each(|s| part(*d >> s & 255, 255 - m) + part(veil >> s & 255, m)) }
    }
}

/// Lays a colour through a mask at `x`, `y`: `px` holds the pixels of `area`, and only those in `clip` change.
#[allow(clippy::too_many_arguments)]
pub(crate) fn stamp(px: &mut [u32], area: Rect, clip: Rect, ink: &mut Ink, m: Mask, x: i32, y: i32, c: u32) {
    let (q, r) = (m.q as usize, Rect::new(x, y, m.q * 4, m.h));
    let v = r.meet(clip);
    if v.is_empty() { return ink.over(m) }
    let at = (v.y - area.y) as usize * area.w as usize + (v.x - area.x) as usize;
    let from = m.at + (v.y - y) as usize * q;
    let Some(b) = ink.mask.get(from..from + v.h as usize * q) else { return };
    if v.w == r.w { if let Some(d) = px.get_mut(at..) { k::glyph(d, area.w as usize, b, q, c) } }
    else { for (i, b) in rows(b.as_flattened(), q * 4).enumerate() {
        let at = at + i * area.w as usize;
        if let (Some(d), Some(b)) = (px.get_mut(at..at + v.w as usize), b.get((v.x - x) as usize..)) { k::mask(d, b, c) }
    } }
    ink.over(m)
}
pub(crate) fn premultiplied([r, g, b, a]: [u8; 4]) -> u32 { let a = a as u32; part(r as u32, a) | part(g as u32, a) << 8 | part(b as u32, a) << 16 | a << 24 }
/// `v` times `n` / `of`, exact until the last step; nothing where there is nothing to divide by.
#[inline(never)]
pub(crate) fn ratio(v: i32, n: i32, of: i32) -> i32 { (v as i64 * n as i64).checked_div(of as i64).unwrap_or(0).min(i32::MAX as i64) as i32 }
pub(crate) fn root(v: i64) -> i32 { carb_kernels::root(v.max(0) as u64) as i32 }
/// The four bytes of a colour, each by its shift.
fn each(f: impl Fn(u32) -> u32) -> u32 { f(0) | f(8) << 8 | f(16) << 16 | f(24) << 24 }
const fn part(c: u32, a: u32) -> u32 { let v = c * a + 128; (v + (v >> 8)) >> 8 }
impl<'a> Canvas<'a> {
    /// A slice shorter than `area` just has fewer rows.
    pub(crate) fn new(px: &'a mut [u32], area: Rect, look: &'static Look, dark: bool, ink: &'a mut Ink) -> Canvas<'a> {
        Canvas { px, area, clip: area, glass: Zooms::default(), look, theme: if dark { look.dark } else { look.light }, night: dark, held: Rect::ZERO, ink, veil: 0, #[cfg(feature = "paper")] paper: None, under: None }
    }
    /// What a colour is here: red, green, blue, opacity.
    pub fn color(&self, r: Role) -> [u8; 4] {
        #[cfg(feature = "paper")] if self.paper.is_some() && r == Role::Page { return [255; 4] }
        (self.theme)(r)
    }
    /// What of the drawing may show here.
    pub fn clip(&self) -> Rect { self.glass.as_ref().map_or(self.clip, |g| g.back(self.clip)) }
    /// Draws all of `f` through a glass.
    pub(crate) fn through(&mut self, g: Lens, f: impl FnOnce(&mut Self)) { self.glass.replace(g); f(self); self.glass.take(); }
    /// Where it is seen, and how long.
    fn rect(&self, r: Rect) -> Rect { self.glass.as_ref().map_or(r, |g| g.rect(r)) }
    fn len(&self, v: i32) -> i32 { self.glass.as_ref().map_or(v, |g| g.len(v)) }
    /// Draws with a smaller clip; it can never grow.
    pub fn within(&mut self, r: Rect, f: impl FnOnce(&mut Self)) {
        let old = self.clip;
        self.clip = old.meet(self.rect(r));
        if !self.clip.is_empty() { f(self) }
        self.clip = old;
    }
    /// Nothing is here, and what is behind the window is seen.
    pub(crate) fn clear(&mut self) { let r = self.clip; for y in r.y..r.bottom() { if let Some((_, d)) = self.span(r.x, y, r.w) { d.fill(0) } } }
    /// Everything `f` draws, shown at one opacity as a whole: overlapping parts do not show through each other.
    pub(crate) fn faded(&mut self, level: i32, f: impl FnOnce(&mut Self)) {
        if level >= ONE { return f(self) }
        let mut under = core::mem::take(&mut self.ink.under);
        let r = self.clip;
        let need = (r.w * r.h) as usize;
        if under.len() < need { under = k::points(need) }
        for (y, keep) in (r.y..r.bottom()).zip(rows_mut(&mut under, r.w as usize)) { if let Some((_, d)) = self.span(r.x, y, r.w) { k::copy(keep, d) } }
        f(self);
        for (y, back) in (r.y..r.bottom()).zip(rows(&under, r.w as usize)) {
            if let Some((_, d)) = self.span(r.x, y, r.w) { k::toward(d, back, (level * 255 >> 10) as u8) }
        }
        self.ink.under = under;
    }
    fn at(&self, x: i32, y: i32) -> usize { (y - self.area.y) as usize * self.area.w as usize + (x - self.area.x) as usize }
    /// The visible part of a row of pixels, and how much was cut on the left.
    fn span(&mut self, x: i32, y: i32, w: i32) -> Option<(usize, &mut [u32])> {
        let r = Rect::new(x, y, w, 1).meet(self.clip);
        if r.is_empty() { return None }
        let at = self.at(r.x, r.y);
        Some(((r.x - x) as usize, self.px.get_mut(at..)?.get_mut(..r.w as usize)?))
    }
    /// Premultiplied, at `level` of its own opacity, seen through the veil.
    pub(crate) fn colour(&self, c: Role, level: i32) -> u32 {
        let [r, g, b, a] = self.color(c);
        let mut c = [premultiplied([r, g, b, (a as u32 * level.max(0).min(ONE) as u32 >> 10) as u8])];
        if self.veil != 0 { k::veil(&mut c, self.veil) }
        c[0]
    }
    fn run(&mut self, x: i32, y: i32, w: i32, c: u32) {
        if let Some((_, d)) = self.span(x, y, w) { if c >> 24 == 255 { k::fill(d, c) } else { k::tint(d, c) } }
    }
    /// All of the place in one colour.
    pub fn fill(&mut self, r: Rect, c: Role) { self.shape(r, 0, 0, c, ONE) }
    /// A box with round corners; `ring > 0`: only its border of that width.
    pub fn round(&mut self, r: Rect, radius: i32, ring: i32, c: Role) { self.shape(r, radius, ring, c, ONE) }
    /// The same, as strongly as `level` says: of 1024.
    pub fn shape(&mut self, r: Rect, radius: i32, ring: i32, c: Role, level: i32) {
        if ring == 0 && level > ONE / 2 && r.join(self.held) == r { self.ground(c) }
        let (r, mut c) = (self.rect(r), self.colour(c, level));
        #[cfg(feature = "paper")] if let Some(p) = &mut self.paper { return p.shape(self.clip, r, radius, ring, whole(c)) }
        self.brush(r, radius, ring, &mut c)
    }
    /// (To an eye most of what is bright is green.)
    pub(crate) fn ground(&mut self, c: Role) { let [r, g, b, _] = self.color(c).map(i32::from); self.night = 2 * r + 5 * g + b < 8 * 144 }
    /// What is pressed: on a dark ground lighter, on a light one darker, whatever colour that has.
    pub(crate) fn wash(&mut self, r: Rect, radius: i32, level: i32) {
        self.theme = if self.night { self.look.dark } else { self.look.light };
        self.shape(r, radius, 0, Role::Wash, level)
    }
    /// A picture that fills `r`, with round corners; what is too much of it is cut off on both sides alike.
    pub fn picture(&mut self, p: &Drawing, r: Rect, radius: i32) {
        let r = self.rect(r);
        self.part_of(p, r, if p.w as i64 * r.h as i64 > p.h() as i64 * r.w as i64 { (p.h(), r.h) } else { (p.w, r.w) }, r, radius)
    }
    /// What of a picture in `at` is in `r`; `num / den` of its points for each pixel. Both are places as they are seen.
    pub(crate) fn part_of(&mut self, p: &Drawing, at: Rect, (num, den): (i32, i32), r: Rect, radius: i32) {
        // all of it, as large as it is seen, its middle in the middle of `at`
        let all = || { let (w, h) = (ratio(p.w, den, num), ratio(p.h, den, num)); Rect::new(at.x + (at.w - w) / 2, at.y + (at.h - h) / 2, w, h) };
        if let Some(tell) = p.under {
            // anywhere but in a window it is only a place
            let Some(under) = &mut self.under else { return self.shape(r, radius, 0, Role::Well, ONE) };
            under.retain(|u| u.0 as usize != tell as usize);
            under.add((tell, all()));
            return self.brush(r, radius, 0, &mut Hole(self.veil))
        }
        #[cfg(feature = "paper")] if let Some(to) = &mut self.paper { return to.picture(self.clip, p, all(), r, radius) }
        let (x, w) = (r.x.max(self.clip.x), r.right().min(self.clip.right()) - r.x.max(self.clip.x));
        let n = w.max(0) as usize;
        if p.h == 0 || n == 0 { return }
        let scale = k::Scale::new(p.w, k::Side::new(p.w, at.w, num, den), k::Side::new(p.h, at.h, num, den), x - at.x, n);
        self.brush(r, radius, 0, &mut Photo { p, scale, row: k::points(n), x, at, y: i32::MIN })
    }
    /// Nothing is left beyond these round corners.
    pub(crate) fn cut(&mut self, r: Rect, radius: i32) { self.brush(r, radius, 0, &mut Cut { all: r, y: i32::MIN }) }
    fn brush(&mut self, r: Rect, radius: i32, ring: i32, c: &mut dyn Brush) {
        let radius = self.len(radius);
        let ring = if ring > 0 { self.len(ring).max(1) } else { 0 };
        let small = r.w.min(r.h);
        // 1/64 px: the radius of a circle 13 px wide is 6.5 px. A border as wide as half of the box is the whole box.
        let (round, ring) = ((radius as i64 * 64).min(small as i64 * 32).max(0) as i32, if ring * 2 >= small { 0 } else { ring });
        let side = ((round + 63) >> 6).max(ring);
        for y in r.y.max(self.clip.y)..r.bottom().min(self.clip.bottom()) {
            let deep = (y - r.y).min(r.bottom() - 1 - y);
            if deep >= side {
                if ring == 0 { c.run(self, r.x, y, r.w) } else { c.run(self, r.x, y, ring); c.run(self, r.right() - ring, y, ring) }
                continue
            }
            // in whole numbers, so an edge is the same on every machine
            let up = (round - deep * 64 - 32).max(0) as i64;
            // of 64, how much of a pixel so far from its middle is in a circle of this radius; in the middle there is no edge
            let disc = |r: i32, far: i32| if far == 0 { 64 } else { (r - far + 32).max(0).min(64) };
            // the first pixel of the row that may be as near
            let within = |far: i32| { let far = far.max(0) as i64; (round - 32 - root(far * far - up * up)).max(0) >> 6 };
            let solid = ring == 0 || deep < ring;
            let (r1, r2) = (round, (round - ring * 64).max(0));
            let last = (within(if solid { r1 } else { r2 } - 32) + 2).min(side);
            for x in within(r1 + 32)..last {
                let far = { let to = (round - x * 64 - 32).max(0) as i64; root(to * to + up * up) };
                let much = ((disc(r1, far) - if solid { 0 } else { disc(r2, far) }) * 255 / 64) as u8;
                let (left, right) = (r.x + x, r.right() - 1 - x);
                c.edge(self, left, y, much);
                // the middle column of an odd circle belongs to both halves and is painted once
                if right != left { c.edge(self, right, y, much) }
            }
            if solid { c.run(self, r.x + last, y, r.w - 2 * last) }
        }
    }
    /// The clip, from this point.
    fn seen(&self, x: i32, y: i32) -> Rect { Rect { x: self.clip.x - x, y: self.clip.y - y, ..self.clip } }
    fn mask(&mut self, m: Mask, x: i32, y: i32, c: u32) {
        stamp(self.px, self.area, self.clip, self.ink, m, x, y, c)
    }
    /// A picture in colours of its own (`art`), which fills `r`, with round corners.
    pub fn art(&mut self, a: &'static Art, r: Rect, radius: i32) {
        let r = self.rect(r);
        // on paper there are more points in the same place
        #[cfg(feature = "paper")] if let Some(to) = &mut self.paper { return to.picture(self.clip, &self.ink.art(a, r.w * 8, r.h * 8), r, r, radius) }
        let mut d = self.ink.art(a, r.w, r.h);
        if self.veil != 0 { k::veil(&mut d.px, self.veil) }
        self.brush(r, radius, 0, &mut Laid { d, x: r.x, y: r.y })
    }
    /// A picture as large as it is, through which so much (of 255) of what is below is not seen.
    pub(crate) fn lay(&mut self, d: &Drawing, x: i32, y: i32, level: u8) {
        for (y, s) in (y..).zip(rows(&d.px, d.w as usize)) { if let Some((cut, to)) = self.span(x, y, d.w) { k::lay(to, s.get(cut..).unwrap_or(&[]), level) } }
    }
    /// One line of text, baseline from the face; returns the pen's end. Pen in 1/64 px.
    pub fn line(&mut self, face: &'static Face, px: i32, mut pen: i32, top: i32, h: i32, t: &str, c: Role) -> i32 {
        let c = self.colour(c, ONE);
        let (ox, oy) = self.glass.as_ref().map_or((0, 0), |g| (g.x, g.y));
        let base = oy + (self.len(top * 128 + h * 64 + face.px64(face.asc as i32 - face.desc as i32, px)) + 64 >> 7);
        #[cfg(feature = "paper")] if let Some(p) = &mut self.paper {
            let end = pen + face.width(t, px);
            p.text(self.clip, face, px, Rect::new(pen >> 6, top, (end - pen) >> 6, h), base, t, whole(c));
            return end
        }
        // the letters stand where they were laid out, whatever whole size they are drawn in
        let seen = self.len(px).max(1);
        for ch in t.chars() {
            let (x, adv) = (ox + ((self.len(pen) + 32) >> 6), face.advance(ch, px));
            if x < self.clip.right() && x + (self.len(adv) >> 6) + seen >= self.clip.x {
                let m = self.ink.letter(face, ch, seen, self.seen(x, base));
                self.mask(m, x + m.left, base - m.top, c);
            }
            pen += adv;
        }
        pen
    }
    /// A picture in this one colour, whatever it has of its own: a sign. As large as `r` has room for it, in the middle.
    pub fn icon(&mut self, a: &'static Art, r: Rect, c: Role) {
        let r = self.rect(r);
        let [wide, high] = a.size.map(|s| s.max(1) as i32);
        let (w, h) = (r.w.min(ratio(r.h, wide, high)), r.h.min(ratio(r.w, high, wide)));
        let (x, y, c) = (r.x + (r.w - w) / 2, r.y + (r.h - h) / 2, self.colour(c, ONE));
        let at = Rect::new(x, y, w, h);
        #[cfg(feature = "paper")] if let Some(p) = &mut self.paper { return p.icon(self.clip.meet(at), a, at, whole(c)) }
        // what of it is past its edge is not seen
        let clip = self.clip;
        self.clip = clip.meet(at);
        for i in 0..a.shapes.len() { let m = self.ink.shape(a, i, [w, h], self.seen(x, y)); self.mask(m, x + m.left, y - m.top, c) }
        self.clip = clip
    }
}
