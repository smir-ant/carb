//! How far it is from one place to another, in whole numbers: the core of Rust has no sine.

/// A quarter of a circle, and one: the sine at its end.
const ONE: i64 = 1 << 30;
/// The earth is flatter at its poles by this part of `ONE`.
const FLAT: i64 = 3_600_053;
/// A quarter of the equator in metres.
const QUARTER: i64 = 10_018_754;

/// Metres between two places along the ground, each as `Spot` has it: to the north, to the east. Right to a fifth of a
/// percent, and much closer within a city.
pub fn metres(a: (i32, i32), b: (i32, i32)) -> u32 {
    let ((a, high_a), (b, high_b)) = (point(a), point(b));
    // straight through the earth, and from there the arc over it: the greatest half of an angle whose sine is not too much
    let through = long(a.iter().zip(b).map(|(a, b)| a - b));
    let high = (high_a + high_b) / 2;
    let half = (0..30).rev().fold(0, |x, bit| if 2 * mul(sine(x | 1 << bit), high) <= through { x | 1 << bit } else { x });
    ((2 * half * mul(QUARTER, high) + ONE / 2) / ONE) as u32
}
fn mul(a: i64, b: i64) -> i64 { a * b >> 30 }
fn long(way: impl Iterator<Item = i64>) -> i64 { way.map(|w| w * w).sum::<i64>().unsigned_abs().isqrt() as i64 }
/// From the middle of the earth, in parts of the radius of the equator: towards Africa, India and the north pole; and how far
/// that is. The ground is a little further from the axis than on a ball, and nearer to the equator.
fn point((lat, lon): (i32, i32)) -> ([i64; 3], i64) {
    let turn = |a: i32| a as i64 * ONE / 900_000_000;
    let (lat, lon) = (turn(lat).min(ONE).max(-ONE), turn(lon));
    let (up, out) = (sine(lat), sine(ONE - lat.abs()));
    let flat = mul(FLAT, mul(up, up));
    let out = mul(out, ONE + flat);
    let at = [mul(out, sine(ONE - lon.abs())), mul(out, sine(lon)), mul(mul(up, ONE + flat), ONE - 2 * FLAT + mul(FLAT, FLAT))];
    (at, long(at.iter().copied()))
}
/// Of any angle a place can have; the first seven steps of its series, right to the last place.
fn sine(a: i64) -> i64 {
    let a = if a > ONE { 2 * ONE - a } else if a < -ONE { -2 * ONE - a } else { a };
    let aa = mul(a, a);
    mul([61, 3_864, 172_272, 5_026_995, 85_569_306, 693_598_668, 1_686_629_713].iter().fold(0, |s, c| c - mul(aa, s)), a)
}
