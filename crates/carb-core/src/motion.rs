//! Time. Every movement is a function of (where it began, when, now) in whole numbers: a slow phone shows fewer frames
//! of the same movement, never a slower one, and every movement ends.

/// 1.0 of a level.
pub(crate) const ONE: i32 = 1024;
/// A side of the window, or of the place a thing has.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Edge { Left, Top, Right, Bottom }
/// How something comes and goes. `Unfold`: it takes more and more of the height it needs.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Motion { Cut, Fade, From(Edge), Unfold }
impl Motion {
    /// How far from its place something so large is, when so much of the way is done.
    pub fn off(self, (w, h): (i32, i32), there: i32) -> (i32, i32) {
        let far = |v: i32| (v * (ONE - there)) >> 10;
        match self { Motion::From(Edge::Left) => (-far(w), 0), Motion::From(Edge::Top) => (0, -far(h)), Motion::From(Edge::Right) => (far(w), 0), Motion::From(Edge::Bottom) => (0, far(h)), _ => (0, 0) }
    }
}
/// What a drawing follows. `Turns`: once around in so many milliseconds, as long as it is seen.
#[derive(Clone, Copy, Default)]
pub(crate) enum Aim { #[default] Nothing, To(i32), Turns(u32) }

/// A level on its way from one value to another. Turned around half-way, it goes back from where it is.
#[derive(Clone, Copy, Default)]
pub(crate) struct Level { from: i32, to: i32, start: u32 }
impl Level {
    pub const FULL: Level = Level { from: ONE, to: ONE, start: 0 };
    /// Coming takes a little longer than leaving; the end is the same for any number of frames between.
    const fn lasts(to: i32) -> u32 { if to == 0 { 150 } else { 220 } }
    pub fn go(&mut self, to: i32, now: u32) { if self.to != to { *self = Level { from: self.at(now), to, start: now } } }
    pub fn snap(&mut self, to: i32) { (self.from, self.to) = (to, to) }
    pub fn at(&mut self, now: u32) -> i32 {
        let t = now.wrapping_sub(self.start);
        if t >= Level::lasts(self.to) { self.from = self.to }
        if self.from == self.to { return self.to }
        // fast at first, then settling: 1 - (1 - t)^3
        let left = ONE - (t * ONE as u32).checked_div(Level::lasts(self.to)).unwrap_or(0) as i32;
        self.to + ((self.from as i64 - self.to as i64) * ((left * left >> 10) * left >> 10) as i64 >> 10) as i32
    }
    /// So much of a turn; it never gets there.
    pub fn turns(&mut self, every: u32, now: u32) -> i32 { (self.from, self.to) = (0, i32::MAX); (now.checked_rem(every).unwrap_or(0) as i64 * ONE as i64).checked_div(every as i64).unwrap_or(0) as i32 }
    pub fn moves(&self) -> bool { self.from != self.to }
    pub fn is_endless(&self) -> bool { self.to == i32::MAX }
}

/// The run of a list after the finger left it. Counted by whole milliseconds, so the path does not depend on frames.
pub(crate) struct Fling { /** what moves */ pub who: u32, /** to the side and down, 1/65536 px per ms */ speed: [i32; 2], /** slower than this it stands: 30 units a second */ least: i32, part: [i32; 2], last: u32 }
impl Fling {
    /// `None`: too slow to be meant as a throw. `dp`: 1/256 px per unit.
    pub fn new(who: u32, px: [i32; 2], ms: u32, dp: i32, now: u32) -> Option<Fling> {
        // 50 units a second start it, 12 units a millisecond are the most
        let most = dp as i64 * 256 * 12;
        let speed = px.map(|v| ((v as i64) << 16).checked_div(ms.max(1) as i64).unwrap_or(0).max(-most).min(most) as i32);
        if speed.iter().all(|v| v.abs() < dp * 256 / 20) { return None }
        Some(Fling { who, speed, least: dp * 8, part: [0; 2], last: now })
    }
    /// Pixels to go since the last call.
    pub fn step(&mut self, now: u32) -> [i32; 2] {
        // a pause of the whole program is not a jump of the list
        let gone = now.wrapping_sub(self.last);
        if gone >= 1 << 31 { return [0; 2] }
        for _ in 0..gone.min(100) {
            for (part, speed) in self.part.iter_mut().zip(&mut self.speed) {
                *part += *speed;
                *speed -= *speed / 325;
                if speed.abs() < self.least { *speed = 0 }
            }
        }
        self.last = now;
        let px = self.part.map(|p| p >> 16);
        for p in &mut self.part { *p &= 0xffff }
        px
    }
    /// `left`: what there was no room for. That way is at its end, the other one goes on.
    pub fn goes_on(&mut self, left: [i32; 2]) -> bool {
        for (speed, left) in self.speed.iter_mut().zip(left) { if left != 0 { *speed = 0 } }
        self.speed != [0; 2]
    }
}
