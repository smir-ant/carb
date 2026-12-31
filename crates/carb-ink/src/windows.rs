//! A pen is a pointer like a finger, and says more when it is asked.
#![allow(unsafe_code)]
use super::says;
use carb_windows::{Hwnd, ear, Ear};
#[link(name = "user32", kind = "raw-dylib")] unsafe extern "system" { fn GetPointerPenInfo(id: u32, to: *mut [u32; 30]) -> i32; }
static HEARS: Ear = Ear::new(hears);
pub fn open() { ear(&HEARS) }
fn hears(_: Hwnd, m: u32, a: usize, _: isize) -> Option<isize> {
    if let 0x0245..=0x0247 | 0x0201 = m {
        let mut v = [0; 30];
        // SAFETY: a place of the size that it writes; of a finger it says nothing.
        let (press, turned) = if m != 0x0201 && unsafe { GetPointerPenInfo(a as u32 & 0xffff, &mut v) } != 0 { pen(&v) } else { (0, false) };
        says(0, press, turned)
    }
    None
}
/// After what every pointer says: whether it is turned round, what else it knows, and how hard it is pressed, of 1024.
fn pen(v: &[u32; 30]) -> (u8, bool) { (if v[25] & 1 != 0 { (v[26].min(1024) * 255 / 1024).max(1) as u8 } else { 0 }, v[24] & 6 != 0) }
#[test]
fn a_pen_says_how_hard() {
    let of = |flags, mask, press| { let mut v = [0; 30]; (v[24], v[25], v[26]) = (flags, mask, press); pen(&v) };
    assert_eq!([of(0, 1, 1024), of(0, 1, 512), of(2, 1, 1), of(4, 0, 700), of(0, 0, 0)], [(255, false), (127, false), (1, true), (0, true), (0, false)]);
}
