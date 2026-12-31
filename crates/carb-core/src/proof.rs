//! The same picture on every machine: one random game, played by the real program on each of them, gives one number.
//! Two live machines are compared; no picture and no number is stored anywhere.
use crate::{Clip, Env, Hold, Key, Live, Touch, mix};

/// Fingers, keys, sizes and themes, the same everywhere. The number holds every pixel that was shown, every byte that was
/// to be kept, and the kernels' own check on this processor.
pub fn play(w: &mut dyn Live) -> u64 {
    let mut h = (1..=8).fold(0, |h, seed| mix(h, carb_kernels::proof(seed) as u64));
    w.today(20_000);
    let mut clip = alloc::string::String::new();
    let (mut r, mut now) = (0x9e37_79b9_7f4a_7c15u64, 0u32);
    let mut below = |n: u32| { r ^= r << 13; r ^= r >> 7; r ^= r << 17; ((r >> 32) * n as u64 >> 32) as u32 };
    for (i, (wide, high, unit)) in [(720, 1520, 448), (411, 731, 269), (1080, 1080, 700), (1300, 700, 320)].into_iter().enumerate() {
        w.resize(Env { w: wide, h: high, dp: unit, sp: unit + 40, dark: i % 2 == 1, still: false, safe: [48, 0, 32, 0], ..Env::EMPTY });
        // all of it is looked at first, from its beginning to its end, and it goes back: whatever is another thing on one of them is seen
        loop { w.wheel(0, high / 2, (0, high << 7), false); let was = h; h = shown(w, now, h, false); if h == was { break } }
        w.wheel(0, high / 2, (0, -1 << 28), false);
        for _ in 0..150 {
            let (x, mut y) = (below(wide as u32) as i32, below(high as u32) as i32);
            match below(12) {
                0..=4 => { w.touch(Touch::Down, 0, x, y, now); now += below(60); h = shown(w, now, h, false); w.touch(Touch::Up, 0, x, y, now); }
                5..=8 => {
                    let by = below(240) as i32 - 120;
                    w.touch(Touch::Down, 0, x, y, now);
                    for _ in 0..4 { now += 9; y += by; w.touch(Touch::Move, 0, x, y, now); h = shown(w, now, h, false) }
                    w.touch(Touch::Up, 0, x, y, now);
                }
                9 => for _ in 0..below(9) {
                    let all = [Key::Erase, Key::Delete, Key::Left, Key::Right, Key::Up, Key::Down, Key::Home, Key::End, Key::Enter, Key::Back];
                    let held = Hold { shift: below(3) == 0, ctrl: below(5) == 0 };
                    match all.get(below(40) as usize) { Some(k) => w.key(*k, held), None => match crate::letter(char::from_u32(if held.ctrl { 0x61 + below(26) } else { 0x430 + below(32) }).unwrap_or('?')) { Some(k) => w.key(k, held), None => false } };
                }
                10 => { w.touch(if below(2) == 0 { Touch::Menu } else { Touch::Press(below(2) == 0) }, 0, x, y, now); now += below(60); h = shown(w, now, h, false); w.touch(Touch::Up, 0, x, y, now); }
                _ => w.mouse((below(3) > 0).then_some((x, y))),
            }
            match w.clip() { Some(Clip::Take(t)) => clip = t, Some(Clip::Give) => w.paste(&clip), None => {} }
            // what goes to the disk is the same everywhere as well
            while let Some(j) = w.job() { h = j.bytes.iter().fold(mix(h, j.whole as u64), |h, b| mix(h, *b as u64)); w.saved(true) }
            now += below(90);
            h = shown(w, now, h, false);
        }
        h = shown(w, now, h, true);
    }
    h
}
fn shown(w: &mut dyn Live, now: u32, h: u64, whole: bool) -> u64 {
    let p = w.frame(now);
    let r = if whole { p.screen.window() } else { p.changed };
    if r.is_empty() { return h }
    let h = mix(mix(h, (r.x as u64) << 32 | r.y as u64), (r.w as u64) << 32 | r.h as u64);
    p.screen.part(r).iter().fold(h, |h, v| mix(h, *v as u64))
}
/// The number as it is said.
pub fn hex(h: u64) -> [u8; 16] { core::array::from_fn(|i| match (h >> (60 - 4 * i) & 15) as u8 { d @ 0..10 => b'0' + d, d => b'a' + d - 10 }) }
