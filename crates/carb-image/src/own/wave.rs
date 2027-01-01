//! From waves to points: the inverse cosine transform, for 1, 2, 4 or 8 points each way. The fewer are asked for, the
//! fewer waves are looked at: a photo is made smaller before it is made at all.

// √2 cos(kπ/16), 13 bits after the point
const C1: i32 = 11363;
const C2: i32 = 10703;
const C3: i32 = 9633;
const C5: i32 = 6436;
const C6: i32 = 4433;
const C7: i32 = 2260;

// Every second wave is the same question asked for half as many points.
fn two([a, b]: [i32; 2]) -> [i32; 2] { [(a + b) << 13, (a - b) << 13] }
fn four([a, b, c, d]: [i32; 4]) -> [i32; 4] {
    let ([p, q], [x, y]) = (two([a, c]), [b * C2 + d * C6, b * C6 - d * C2]);
    [p + x, q + y, q - y, p - x]
}
fn eight([a, b, c, d, e, f, g, h]: [i32; 8]) -> [i32; 8] {
    let [p, q, r, s] = four([a, c, e, g]);
    let [x, y] = [b * C1 + d * C3 + f * C5 + h * C7, b * C3 - d * C7 - f * C1 - h * C5];
    let [z, w] = [b * C5 - d * C1 + f * C7 + h * C3, b * C7 - d * C5 + f * C3 - h * C1];
    [p + x, q + y, r + z, s + w, s - w, r - z, q - y, p - x]
}
/// The sums stay within 32 bits, for what goes in is of 16.
fn line(waves: [i32; 8], n: usize) -> [i32; 8] {
    let [a, b, c, d, ..] = waves;
    match n {
        1 => [a << 13; 8],
        2 => { let [a, b] = two([a, b]); [a, b, 0, 0, 0, 0, 0, 0] }
        4 => { let [a, b, c, d] = four([a, b, c, d]); [a, b, c, d, 0, 0, 0, 0] }
        _ => eight(waves),
    }
}
fn sixteen(v: i32) -> i32 { v.clamp(-0x8000, 0x7fff) }
/// `w` by `h` waves, column by column, each to be multiplied by its `scale`, become points, row by row.
pub fn points<'a>(waves: &[i16], scale: &[u16], [w, h]: [usize; 2], rows: impl Iterator<Item = &'a mut [u8]>) {
    let mut half = [[0; 8]; 8];
    for (x, (waves, scale)) in waves.chunks(h.max(1)).zip(scale.chunks(h.max(1))).take(w).enumerate() {
        if waves.iter().fold(0, |s, v| s | *v) == 0 { continue }
        let mut down = [0; 8];
        for (o, (v, s)) in down.iter_mut().zip(waves.iter().zip(scale)) { *o = sixteen(*v as i32 * *s as i32) }
        for (row, v) in half.iter_mut().zip(line(down, h)) { if let Some(o) = row.get_mut(x) { *o = sixteen((v + (1 << 10)) >> 11) } }
    }
    for (row, across) in rows.zip(half).take(h) {
        for (o, v) in row.iter_mut().zip(line(across, w)).take(w) { *o = (((v + (1 << 17)) >> 18) + 128).clamp(0, 255) as u8 }
    }
}
