//! The kernel itself. Its drivers name the buttons by where they are, and the desktop gives whoever sits at it the right to read a
//! gamepad, but not a keyboard.
#![allow(unsafe_code)]
use super::{EAR, Held, is};
use alloc::vec::Vec;
use carb::{Grow, one};
use carb_linux::{Fd, Runs, news, thread, wait};
extern crate alloc;
static RUNS: Runs = Runs::new(|| EAR.works(), hears);
pub fn open() {}
pub fn look() {}
pub fn work(on: bool) -> bool { on && RUNS.go(thread) }
/// One of them: its device, where its sticks and triggers begin and end, and whether its two upper buttons change places.
struct One { f: Fd, axes: [Option<[i32; 2]>; 8], turned: bool, seen: Vec<u8> }
/// Sideways and down of both sticks, the triggers, and the cross.
const AXES: [u32; 8] = [0, 1, 3, 4, 2, 5, 16, 17];
const HEAR: u32 = 2;
fn asks<const N: usize>(f: &Fd, n: u32) -> Option<[u32; N]> {
    let mut v = [0; N];
    // SAFETY: the kernel writes so many bytes, and none of these answers holds an address.
    unsafe { f.does(b'E', n, HEAR, &mut v) }.ok().map(|_| v)
}
fn has(v: &[u32], n: u32) -> bool { v.get(n as usize / 32).is_some_and(|w| w >> (n % 32) & 1 != 0) }
impl One {
    fn at(n: u32) -> Option<One> {
        let mut path = one(&["/dev/input/event"]);
        carb::Out(&mut path).num(n);
        let f = Fd::device(path.as_bytes()).ok()?;
        // it has the lower button of a gamepad
        if !has(&asks::<24>(&f, 0x21)?, 0x130) { return None }
        let name: Vec<u8> = carb::gather(asks::<16>(&f, 0x06).unwrap_or_default().into_iter().flat_map(u32::to_le_bytes));
        // the driver of these names the left one as if it were the upper
        let turned = [&b"X-Box"[..], b"Xbox"].iter().any(|x| (0..name.len()).any(|i| name.get(i..).is_some_and(|n| n.starts_with(x))));
        let is = asks::<2>(&f, 0x23).unwrap_or_default();
        Some(One { axes: AXES.map(|a| if has(&is, a) { asks::<6>(&f, 0x40 + a).map(|v| [v[1] as i32, v[2] as i32]) } else { None }), f, turned, seen: Vec::new() })
    }
    /// What it does now, all of it: so nothing is lost when much came at once.
    fn held(&mut self) -> Option<Held> {
        let keys = asks::<24>(&self.f, 0x18)?;
        let mut v = [0i32; 8];
        for ((v, a), ends) in v.iter_mut().zip(AXES).zip(&self.axes) { if let Some(ends) = ends { *v = part(asks::<6>(&self.f, 0x40 + a)?[0] as i32, *ends) } }
        let [a, b, c, d, l, r, x, y] = v;
        Some(held(&keys, [a, b, c, d], [l, r].map(|n| (n + 1024) / 2), self.axes[4].is_some(), [x, y], self.turned))
    }
}
/// From −1024 to 1024.
fn part(v: i32, [from, to]: [i32; 2]) -> i32 { ((v as i64 - from as i64) * 2048).checked_div(to as i64 - from as i64).unwrap_or(1024) as i32 - 1024 }
fn held(keys: &[u32], axes: [i32; 4], triggers: [i32; 2], real: bool, cross: [i32; 2], turned: bool) -> Held {
    let up = if turned { [0x133, 0x134] } else { [0x134, 0x133] };
    let to = [0x130, 0x131, up[0], up[1], 0x136, 0x137, 0x138, 0x139, 0x13a, 0x13b, 0x13d, 0x13e, 0x220, 0x221, 0x222, 0x223, 0x13c];
    let [x, y] = cross;
    let mut buttons = to.iter().enumerate().fold(0, |all, (i, k)| all | (has(keys, *k) as u32) << i);
    for (i, on) in [y < -512, y > 512, x < -512, x > 512].into_iter().enumerate() { buttons |= (on as u32) << (12 + i) }
    Held::new(axes, if real { triggers } else { [6, 7].map(|b| (buttons >> b & 1) as i32 * 1024) }, buttons)
}
fn hears() {
    let mut all: Vec<(u32, One)> = Vec::new();
    while EAR.works() {
        // one may have come: whoever is there already is not opened again
        for n in 0..32 { if all.iter().all(|o| o.0 != n) && let Some(mut o) = One::at(n) { if is(o.held()) { news() } all.add((n, o)) } }
        for _ in 0..20 {
            let fs = carb::gather(all.iter().map(|o| (&o.1.f, false)));
            let ready = wait(&fs, 100);
            let mut gone = None;
            for (i, (n, o)) in all.iter_mut().enumerate() {
                if ready >> i & 1 == 0 { continue }
                o.seen.clear();
                while o.f.read(&mut o.seen).is_some_and(|n| n > 0) {}
                match o.held() { Some(h) => if is(Some(h)) { news() }, None => gone = Some(*n) }
            }
            if let Some(n) = gone { all.retain(|o| o.0 != n); if all.is_empty() && is(None) { news() } }
        }
    }
}
#[test]
fn the_names_of_the_kernel_are_buttons() {
    use super::Button::{self, *};
    extern crate std;
    let keys = |k: u32| { let mut v = [0u32; 24]; v[k as usize / 32] = 1 << (k % 32); v };
    for (k, turned, b) in [(0x130, false, South), (0x131, false, East), (0x133, false, North), (0x134, false, West), (0x133, true, West), (0x134, true, North), (0x139, false, RightTrigger), (0x13c, false, Home), (0x223, false, Right)] {
        let h = held(&keys(k), [0; 4], [0; 2], false, [0; 2], turned);
        assert!(Button::ALL.iter().all(|o| h.is(*o) == (*o == b)), "{b:?}");
    }
    assert!(held(&[0; 24], [0; 4], [0; 2], true, [0, -1024], false).is(Up));
    assert_eq!([part(0, [0, 255]), part(255, [0, 255]), part(0, [-32768, 32767]), part(5, [5, 5])], [-1024, 1024, 0, 0]);
}
