//! x86_64 SSE2 (baseline). Sixteen bytes = four pixels.
use core::arch::x86_64::*;
pub type B = __m128i;
// SAFETY, of both: a reference to sixteen bytes. As numbers they would go one by one, and that took the processor of a phone
// longer than all that was done to them.
#[inline] #[target_feature(enable = "sse2")]
pub fn load(p: &[u32; 4]) -> B { unsafe { _mm_loadu_si128(p.as_ptr().cast()) } }
#[inline] #[target_feature(enable = "sse2")]
pub fn store(p: &mut [u32; 4], v: B) { unsafe { _mm_storeu_si128(p.as_mut_ptr().cast(), v) } }
#[inline] #[target_feature(enable = "sse2")]
pub fn splat(c: u32) -> B { _mm_set1_epi32(c.cast_signed()) }
/// Byte i of `w` over the four bytes of pixel i.
#[inline] #[target_feature(enable = "sse2")]
pub fn spread(w: [u8; 4]) -> B { let v = _mm_cvtsi32_si128(i32::from_le_bytes(w)); let v = _mm_unpacklo_epi8(v, v); _mm_unpacklo_epi16(v, v) }
/// The alpha byte of each pixel over its four bytes.
#[inline] #[target_feature(enable = "sse2")]
pub fn alpha(v: B) -> B { let v = _mm_srli_epi32::<24>(v); let v = _mm_or_si128(v, _mm_slli_epi32::<8>(v)); _mm_or_si128(v, _mm_slli_epi32::<16>(v)) }
#[inline] #[target_feature(enable = "sse2")]
pub fn not(v: B) -> B { _mm_xor_si128(v, _mm_set1_epi32(-1)) }
/// Eight numbers and eight more to them.
#[inline] #[target_feature(enable = "sse2")]
pub fn add(a: B, b: B) -> B { _mm_add_epi16(a, b) }
/// Eight numbers with a sign, less eight more.
#[inline] #[target_feature(enable = "sse2")]
pub fn sub(a: B, b: B) -> B { _mm_sub_epi16(a, b) }
/// Eight numbers with a sign, times eight of 2^-15.
#[inline] #[target_feature(enable = "sse2")]
pub fn times(a: B, b: B) -> B { _mm_or_si128(_mm_slli_epi16::<1>(_mm_mulhi_epi16(a, b)), _mm_srli_epi16::<15>(_mm_mullo_epi16(a, b))) }
/// The upper byte of each such number.
#[inline] #[target_feature(enable = "sse2")]
pub fn high(a: B, b: B) -> B { _mm_packus_epi16(_mm_srli_epi16::<8>(a), _mm_srli_epi16::<8>(b)) }
/// This will be wanted soon.
#[inline(always)]
pub fn soon(p: &[u32]) { unsafe { _mm_prefetch::<_MM_HINT_T0>(p.as_ptr().cast()) } }
/// round((a * x + b * y) / 255) per byte; the sum must be <= 65,152.
#[inline] #[target_feature(enable = "sse2")]
pub fn mix(a: B, x: B, b: B, y: B) -> B {
    let z = _mm_setzero_si128();
    let h = |p, q| _mm_mulhi_epu16(_mm_add_epi16(_mm_add_epi16(p, q), _mm_set1_epi16(128)), _mm_set1_epi16(257));
    let l = h(_mm_mullo_epi16(_mm_unpacklo_epi8(a, z), _mm_unpacklo_epi8(x, z)), _mm_mullo_epi16(_mm_unpacklo_epi8(b, z), _mm_unpacklo_epi8(y, z)));
    let u = h(_mm_mullo_epi16(_mm_unpackhi_epi8(a, z), _mm_unpackhi_epi8(x, z)), _mm_mullo_epi16(_mm_unpackhi_epi8(b, z), _mm_unpackhi_epi8(y, z)));
    _mm_packus_epi16(l, u)
}
