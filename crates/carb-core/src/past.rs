//! What a buffer of a system misses. A system hands a few of them round, and each still holds the picture that was put into
//! it last; how long ago that was, nobody tells. So every picture carries its number, where no eye sees it: a step of blue in
//! each of its first points.
use crate::Rect;

/// The first points of a picture carry its number twice, a bit of it each, the second time turned round: what is not ours is no
/// number.
pub type Mark = [u32; 64];
/// What each of the last pictures has changed, the newest first.
#[derive(Default)]
pub struct Past { n: u32, parts: [Rect; 8] }
impl Past {
    /// One more picture of `all`, with `part` new in it: what is to be copied into the buffer that begins with `m`.
    pub fn misses(&mut self, m: &Mark, part: Rect, all: Rect) -> Rect {
        self.n = self.n.wrapping_add(1);
        let [a, b, c, d, e, f, g, _] = self.parts;
        self.parts = [part, a, b, c, d, e, f, g];
        let old = read(m).map_or(0, |of| self.n.wrapping_sub(of) as usize);
        match self.parts.get(..old) { Some(new @ [_, ..]) => new.iter().fold(Rect::ZERO, |a, r| a.join(*r)).meet(all), _ => all }
    }
    /// The buffer has all of the newest picture now.
    pub fn mark(&self, m: &mut Mark) {
        let n = self.n as u64 | (!self.n as u64) << 32;
        for (i, p) in m.iter_mut().enumerate() { *p = *p & !BIT | if n >> i & 1 != 0 { BIT } else { 0 } }
    }
}
fn read(m: &Mark) -> Option<u32> {
    let n = m.iter().rev().fold(0u64, |n, p| n << 1 | (p & BIT != 0) as u64);
    ((n >> 32) as u32 == !(n as u32)).then_some(n as u32)
}
/// The last step of blue.
const BIT: u32 = 1 << 16;
