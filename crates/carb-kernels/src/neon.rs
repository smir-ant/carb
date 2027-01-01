//! AArch64 NEON (baseline). Sixteen bytes = four pixels.
use core::arch::aarch64::*;
pub type B = uint8x16_t;
// SAFETY, of both: a reference to sixteen bytes. As numbers they would go one by one, and that took the processor of a phone
// longer than all that was done to them.
#[inline] #[target_feature(enable = "neon")]
pub fn load(p: &[u32; 4]) -> B { unsafe { vld1q_u8(p.as_ptr().cast()) } }
#[inline] #[target_feature(enable = "neon")]
pub fn store(p: &mut [u32; 4], v: B) { unsafe { vst1q_u8(p.as_mut_ptr().cast(), v) } }
#[inline] #[target_feature(enable = "neon")]
pub fn splat(c: u32) -> B { vreinterpretq_u8_u32(vdupq_n_u32(c)) }
/// Byte i of `w` over the four bytes of pixel i.
#[inline] #[target_feature(enable = "neon")]
pub fn spread(w: [u8; 4]) -> B { let v = vcreate_u8(u64::from(u32::from_le_bytes(w))); let v = vzip1_u8(v, v); vzip1q_u8(vcombine_u8(v, v), vcombine_u8(v, v)) }
/// The alpha byte of each pixel over its four bytes.
#[inline] #[target_feature(enable = "neon")]
pub fn alpha(v: B) -> B { vreinterpretq_u8_u32(vmulq_n_u32(vshrq_n_u32::<24>(vreinterpretq_u32_u8(v)), 0x0101_0101)) }
#[inline] #[target_feature(enable = "neon")]
pub fn not(v: B) -> B { vmvnq_u8(v) }
/// Two halves of a colour's step each: eight numbers and eight more to them.
#[inline] #[target_feature(enable = "neon")]
pub fn add(a: B, b: B) -> B { vreinterpretq_u8_u16(vaddq_u16(vreinterpretq_u16_u8(a), vreinterpretq_u16_u8(b))) }
/// Eight numbers with a sign, less eight more.
#[inline] #[target_feature(enable = "neon")]
pub fn sub(a: B, b: B) -> B { vreinterpretq_u8_u16(vsubq_u16(vreinterpretq_u16_u8(a), vreinterpretq_u16_u8(b))) }
/// Eight numbers with a sign, times eight of 2^-15.
#[inline] #[target_feature(enable = "neon")]
pub fn times(a: B, b: B) -> B { vreinterpretq_u8_s16(vqdmulhq_s16(vreinterpretq_s16_u8(a), vreinterpretq_s16_u8(b))) }
/// The upper byte of each such number.
#[inline] #[target_feature(enable = "neon")]
pub fn high(a: B, b: B) -> B { vuzp2q_u8(a, b) }
/// This will be wanted soon.
#[inline(always)]
pub fn soon(p: &[u32]) { unsafe { core::arch::asm!("prfm pldl1keep, [{0}]", in(reg) p.as_ptr(), options(nostack, preserves_flags, readonly)) } }
/// round((a * x + b * y) / 255) per byte; the sum must be <= 65,152.
#[inline] #[target_feature(enable = "neon")]
pub fn mix(a: B, x: B, b: B, y: B) -> B {
    let l = vmlal_u8(vmull_u8(vget_low_u8(a), vget_low_u8(x)), vget_low_u8(b), vget_low_u8(y));
    let h = vmlal_high_u8(vmull_high_u8(a, x), b, y);
    vraddhn_high_u16(vraddhn_u16(l, vrshrq_n_u16::<8>(l)), h, vrshrq_n_u16::<8>(h))
}
