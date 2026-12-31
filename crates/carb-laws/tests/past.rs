//! The buffers of a system, handed round in any order, some of them new, foreign or long forgotten: each shows the newest picture.
use carb::{Mark, Past, Rect};
use carb_laws::Rng;

const W: usize = 80;
const H: usize = 16;

#[test]
fn every_buffer_shows_the_newest_picture() {
    let mut copied = 0;
    for seed in 0..200 {
        let mut c = Rng::new(seed);
        let (mut past, mut ours) = (Past::default(), vec![0xff_00_00_00_u32; W * H]);
        let mut buffers = vec![vec![0_u32; W * H]; 2 + seed as usize % 4];
        let all = Rect::new(0, 0, W as i32, H as i32);
        for step in 0..300_u32 {
            let part = Rect::new(c.below(W as u64) as i32, c.below(H as u64) as i32, 1 + c.below(9) as i32, 1 + c.below(9) as i32).meet(all);
            for y in part.y..part.bottom() { for x in part.x..part.right() { ours[y as usize * W + x as usize] = 0xff_00_00_00 | step + 1 } }
            let i = c.below(buffers.len() as u64) as usize;
            // the system has given this one away and made another: empty, white, or with a picture of somebody
            match c.below(40) { 0 => buffers[i].fill(0), 1 => buffers[i].fill(!0), 2 => buffers[i].iter_mut().for_each(|p| *p = c.below(!0) as u32), _ => {} }
            let b = &mut buffers[i];
            let misses = past.misses(mark(b), part, all);
            copied += misses.w * misses.h;
            for y in misses.y..misses.bottom() { for x in misses.x..misses.right() { b[y as usize * W + x as usize] = ours[y as usize * W + x as usize] } }
            past.mark(mark(b));
            // only the first points may be off, by one step of blue
            assert!(b.iter().zip(&ours).enumerate().all(|(i, (a, b))| (a ^ b) & if i < 64 { 0xfe_ff_ff } else { 0xff_ff_ff } == 0), "seed {seed}, step {step}: a buffer shows an old picture");
        }
    }
    let whole = 200 * 300 * (W * H) as i32;
    assert!(copied < whole * 3 / 4, "{copied} of {whole} pixels were copied: the numbers in the buffers are not read");
}
fn mark(b: &mut [u32]) -> &mut Mark { b.first_chunk_mut().unwrap() }
