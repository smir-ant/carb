//! What a window has around itself where the desktop gives nothing: a shadow and round corners.
use carb::Rect;

/// How wide it is, how round a corner, and how large one unit, in 1/16 px and 1/120.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub struct Rim { pub wide: i32, round: i32, scale: i32 }
/// The root, rounded down.
fn root(v: i32) -> i32 { v.max(0).isqrt() }
/// How dark the shadow is so far from the window, of 256; both in 1/16 of a unit. The first unit is a line around it.
fn dark(far: i32) -> i32 { let left = (16 * Rim::UNITS - far).max(0); if far < 16 { 90 } else { left * left * 52 / (256 * Rim::UNITS * Rim::UNITS) } }
impl Rim {
    pub const UNITS: i32 = 24;
    pub const ROUND: i32 = 12;
    pub fn new(scale: i32) -> Rim { let px = |v: i32| (v * scale + 60) / 120; Rim { wide: px(Rim::UNITS), round: px(Rim::ROUND), scale } }
    /// How far the middle of the pixel at `x`, `y` of the surface is outside of the window, in 1/16 px; below 0: inside.
    fn far(&self, x: i32, y: i32, w: i32, h: i32) -> i32 {
        let (m, r) = (self.wide, self.round);
        let past = |v: i32, n: i32| (16 * (m + r) - 16 * v - 8).max(16 * v + 8 - 16 * (n - m - r)).max(0);
        let (dx, dy) = (past(x, w), past(y, h));
        (if dx == 0 { dy } else if dy == 0 { dx } else { root(dx * dx + dy * dy) }) - 16 * r
    }
    /// The colour of the shadow there. Bytes B, G, R, A, the colour already thinned by the last.
    fn shade(&self, far: i32) -> u32 { (dark(far * 120 / self.scale.max(1)) as u32) << 24 }
    /// Paints all that is around the window into an empty picture.
    pub fn around(&self, px: &mut [u32], w: i32, h: i32) {
        if self.wide == 0 { return }
        for (y, row) in (0..h).zip(px.chunks_exact_mut(w.max(1) as usize)) {
            for (x, p) in (0..w).zip(row) { let far = self.far(x, y, w, h); if far >= 0 { *p = self.shade(far) } }
        }
    }
    /// Rounds the corners of what has just been copied to `new`, a place in the window.
    pub fn corners(&self, px: &mut [u32], w: i32, h: i32, new: Rect) {
        let (m, r) = (self.wide, self.round);
        for (cx, cy) in [(m, m), (w - m - r, m), (m, h - m - r), (w - m - r, h - m - r)] {
            let c = Rect::new(cx - m, cy - m, r, r).meet(new);
            for y in c.y + m..c.bottom() + m { for x in c.x + m..c.right() + m {
                let far = self.far(x, y, w, h);
                if far <= -8 { continue }
                let (Some(p), a) = (px.get_mut((y * w + x) as usize), (8 - far).max(0).min(16) as u32) else { continue };
                let part = |v: u32, a: u32| (v & 0xff_00ff) * a >> 4 & 0xff_00ff | (v >> 8 & 0xff_00ff) * a >> 4 << 8 & 0xff00_ff00;
                *p = part(*p, a) + part(self.shade(far.max(0)), 16 - a);
            } }
        }
    }
}
