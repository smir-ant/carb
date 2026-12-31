//! Those that speak as the pad of an Xbox does, and most do. Windows tells nothing by itself: it is asked for every picture, and
//! for one that is not there every two seconds, for that takes it long.
#![allow(unsafe_code)]
use super::{Held, is};
use carb::Every;
use core::{ffi::c_void, sync::atomic::{AtomicPtr, AtomicU32, Ordering::Relaxed}};
#[repr(C)] #[derive(Default)] struct State { n: u32, buttons: u16, triggers: [u8; 2], sticks: [[i16; 2]; 2] }
type Ask = unsafe extern "system" fn(u32, *mut State) -> u32;
static ASK: AtomicPtr<c_void> = AtomicPtr::new(core::ptr::null_mut());
/// Who of the four is there, a bit for each; and what each has said last, for the last to move counts.
static THERE: AtomicU32 = AtomicU32::new(0);
static LAST: [AtomicU32; 4] = [const { AtomicU32::new(0) }; 4];
static NOW: AtomicU32 = AtomicU32::new(0);
static SEEKS: Every = Every::new();
pub fn open() {}
/// Not every Windows has this library: then there is no gamepad.
pub fn work(on: bool) -> bool {
    if on && ASK.load(Relaxed).is_null() { ASK.store(carb_windows::find("xinput1_4.dll", c"XInputGetState").unwrap_or_default().cast(), Relaxed) }
    on && !ASK.load(Relaxed).is_null()
}
pub fn look() {
    let ask = ASK.load(Relaxed);
    if ask.is_null() { return }
    // SAFETY: the library stays loaded, and that is what this function is.
    let ask = unsafe { core::mem::transmute::<*mut c_void, Ask>(ask) };
    let all = SEEKS.is_due(2000);
    let mut there = THERE.load(Relaxed);
    let mut seen = [const { None }; 4];
    for (i, seen) in seen.iter_mut().enumerate() {
        if !all && there >> i & 1 == 0 { continue }
        let mut s = State::default();
        // SAFETY: a place for what it says.
        let is = unsafe { ask(i as u32, &mut s) } == 0;
        there = there & !(1 << i) | (is as u32) << i;
        if is { if LAST.get(i).is_some_and(|l| l.swap(s.n, Relaxed) != s.n) { NOW.store(i as u32, Relaxed) } *seen = Some(s) }
    }
    THERE.store(there, Relaxed);
    if there >> NOW.load(Relaxed) & 1 == 0 { NOW.store(there.trailing_zeros() & 3, Relaxed) }
    is(seen.get(NOW.load(Relaxed) as usize).and_then(Option::as_ref).map(held));
    carb::again(if there != 0 { 8 } else { 2000 })
}
fn held(s: &State) -> Held {
    // the bits of Windows, in the order of `Button`; and up is more there
    let to = [12u32, 13, 14, 15, 8, 9, 32, 32, 5, 4, 6, 7, 0, 1, 2, 3];
    let buttons = to.iter().enumerate().fold(0, |all, (i, bit)| all | (s.buttons as u32).checked_shr(*bit).unwrap_or(0) << 31 >> 31 - i as u32);
    let [[a, b], [c, d]] = s.sticks;
    Held::new([a as i32, -(b as i32), c as i32, -(d as i32)].map(|n| n * 1024 / 32767), s.triggers.map(|t| t as i32 * 1024 / 255), buttons)
}
#[test]
fn the_bits_of_windows_are_buttons() {
    use super::Button::{self, *};
    extern crate std;
    for (bit, b) in [Up, Down, Left, Right, Start, Select, LeftStick, RightStick, LeftShoulder, RightShoulder].into_iter().enumerate().chain([(12, South), (13, East), (14, West), (15, North)]) {
        let h = held(&State { buttons: 1 << bit, ..State::default() });
        assert!(Button::ALL.iter().all(|o| h.is(*o) == (*o == b)), "{b:?}");
    }
    assert_eq!(held(&State { sticks: [[i16::MIN, i16::MIN], [0, i16::MAX]], triggers: [255, 0], ..State::default() }), Held::new([-1024, 1024, 0, -1024], [1024, 0], 0));
    // whatever lies on this table, the system answers
    let ask = carb_windows::find("xinput1_4.dll", c"XInputGetState").expect("Windows has it");
    let mut s = State::default();
    let said = unsafe { core::mem::transmute::<*mut c_void, Ask>(ask.cast())(3, &mut s) };
    assert!([0, 1167].contains(&said), "{said}");
}
