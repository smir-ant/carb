//! The way a camera was held, by the number EXIF has for it: 1 upright, from 5 on the picture lies on its side.
pub fn seen<T>([w, h]: [T; 2], turn: u8) -> [T; 2] { if turn < 5 { [w, h] } else { [h, w] } }
/// Row `y` of a file whose picture is `size` large there, put where the eye has it.
pub fn lay(to: &mut [u32], size: [u32; 2], turn: u8, y: u32, row: &[u32]) {
    let ([w, h], y) = (size.map(|v| v as usize), y as usize);
    let y = if matches!(turn, 3 | 4 | 6 | 7) { h.wrapping_sub(y + 1) } else { y };
    let (mut at, mut step) = if turn < 5 { (y * w, 1) } else { (y, h) };
    if matches!(turn, 2 | 3 | 7 | 8) { (at, step) = (at + (w - 1) * step, step.wrapping_neg()) }
    for p in row { if let Some(o) = to.get_mut(at) { *o = *p } at = at.wrapping_add(step); }
}
