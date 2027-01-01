//! WebAssembly SIMD128. Sixteen bytes = four pixels.
use core::arch::wasm32::*;
pub type B = v128;
// SAFETY, of both: a reference to sixteen bytes. As numbers they would go one by one, and that took the processor of a phone
// longer than all that was done to them.
#[inline] #[target_feature(enable = "simd128")]
pub fn load(p: &[u32; 4]) -> B { unsafe { v128_load(p.as_ptr().cast()) } }
#[inline] #[target_feature(enable = "simd128")]
pub fn store(p: &mut [u32; 4], v: B) { unsafe { v128_store(p.as_mut_ptr().cast(), v) } }
#[inline] #[target_feature(enable = "simd128")]
pub fn splat(c: u32) -> B { u32x4_splat(c) }
/// Byte i of `w` over the four bytes of pixel i.
#[inline] #[target_feature(enable = "simd128")]
pub fn spread(w: [u8; 4]) -> B { i8x16_shuffle::<0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 2, 2, 3, 3, 3, 3>(u32x4_splat(u32::from_le_bytes(w)), u32x4_splat(0)) }
/// The alpha byte of each pixel over its four bytes.
#[inline] #[target_feature(enable = "simd128")]
pub fn alpha(v: B) -> B { i8x16_shuffle::<3, 3, 3, 3, 7, 7, 7, 7, 11, 11, 11, 11, 15, 15, 15, 15>(v, v) }
#[inline] #[target_feature(enable = "simd128")]
pub fn not(v: B) -> B { v128_not(v) }
/// Eight numbers and eight more to them.
#[inline] #[target_feature(enable = "simd128")]
pub fn add(a: B, b: B) -> B { u16x8_add(a, b) }
/// Eight numbers with a sign, less eight more.
#[inline] #[target_feature(enable = "simd128")]
pub fn sub(a: B, b: B) -> B { i16x8_sub(a, b) }
/// Eight numbers with a sign, times eight of 2^-15.
#[inline] #[target_feature(enable = "simd128")]
pub fn times(a: B, b: B) -> B { let half = |v| i32x4_shr(v, 15); i8x16_shuffle::<0, 1, 4, 5, 8, 9, 12, 13, 16, 17, 20, 21, 24, 25, 28, 29>(half(i32x4_extmul_low_i16x8(a, b)), half(i32x4_extmul_high_i16x8(a, b))) }
/// The upper byte of each such number.
#[inline] #[target_feature(enable = "simd128")]
pub fn high(a: B, b: B) -> B { i8x16_shuffle::<1, 3, 5, 7, 9, 11, 13, 15, 17, 19, 21, 23, 25, 27, 29, 31>(a, b) }
/// This will be wanted soon.
#[inline(always)]
pub fn soon(_: &[u32]) {}
/// round((a * x + b * y) / 255) per byte; the sum must be <= 65,152.
#[inline] #[target_feature(enable = "simd128")]
pub fn mix(a: B, x: B, b: B, y: B) -> B {
    let h = |t| { let t = u16x8_add(t, u16x8_splat(128)); u16x8_shr(u16x8_add(t, u16x8_shr(t, 8)), 8) };
    let l = h(u16x8_add(u16x8_extmul_low_u8x16(a, x), u16x8_extmul_low_u8x16(b, y)));
    let u = h(u16x8_add(u16x8_extmul_high_u8x16(a, x), u16x8_extmul_high_u8x16(b, y)));
    u8x16_narrow_i16x8(l, u)
}
