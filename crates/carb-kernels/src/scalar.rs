//! Plain Rust, any target (MCU): four pixels as four `u32`, two channels per multiplication.
pub type B = [u32; 4];
#[inline(always)]
pub fn load(p: &[u32; 4]) -> B { *p }
#[inline(always)]
pub fn store(p: &mut [u32; 4], v: B) { *p = v }
#[inline(always)]
pub fn splat(c: u32) -> B { [c; 4] }
/// Byte i of `w` over the four bytes of pixel i.
#[inline(always)]
pub fn spread(w: [u8; 4]) -> B { w.map(|v| u32::from(v) * 0x0101_0101) }
/// The alpha byte of each pixel over its four bytes.
#[inline(always)]
pub fn alpha(v: B) -> B { v.map(|v| (v >> 24) * 0x0101_0101) }
#[inline(always)]
pub fn not(v: B) -> B { v.map(|v| !v) }
/// What `f` makes of eight numbers and eight more, two in each `u32`.
#[inline(always)]
fn halves(a: B, b: B, f: impl Fn(u32, u32) -> u32) -> B { core::array::from_fn(|i| f(a[i] & 0xffff, b[i] & 0xffff) & 0xffff | f(a[i] >> 16, b[i] >> 16) << 16) }
#[inline(always)]
pub fn add(a: B, b: B) -> B { halves(a, b, |a, b| a + b) }
#[inline(always)]
pub fn sub(a: B, b: B) -> B { halves(a, b, u32::wrapping_sub) }
/// Eight numbers with a sign, times eight of 2^-15.
#[inline(always)]
pub fn times(a: B, b: B) -> B { halves(a, b, |a, b| (a as i16 as i32 * b as i16 as i32 >> 15) as u32) }
/// The upper byte of each such number.
#[inline(always)]
pub fn high(a: B, b: B) -> B { let h = |v: u32| v >> 8 & 0xff | v >> 16 & 0xff00; [h(a[0]) | h(a[1]) << 16, h(a[2]) | h(a[3]) << 16, h(b[0]) | h(b[1]) << 16, h(b[2]) | h(b[3]) << 16] }
/// This will be wanted soon.
#[inline(always)]
pub fn soon(_: &[u32]) {}
/// round((a * x + b * y) / 255) per byte; the sum must be <= 65,152; `x` and `y` hold one value per pixel.
#[inline(always)]
pub fn mix(a: B, x: B, b: B, y: B) -> B {
    #[inline(always)]
    fn half(a: u32, p: u32, b: u32, q: u32) -> u32 {
        const M: u32 = 0x00FF_00FF;
        let t = (a & M).wrapping_mul(p).wrapping_add((b & M).wrapping_mul(q)).wrapping_add(0x0080_0080);
        (t.wrapping_add((t >> 8) & M) >> 8) & M
    }
    let mut o = [0; 4];
    for (o, (((a, x), b), y)) in o.iter_mut().zip(a.iter().zip(x).zip(b).zip(y)) {
        let (p, q) = (x & 255, y & 255);
        *o = half(*a, p, b, q) | half(*a >> 8, p, b >> 8, q) << 8;
    }
    o
}
