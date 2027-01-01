//! A gamepad, by a cable or without one. It is heard while something on the screen reads it, and until then its buttons are what the
//! system makes of them. Buttons are named by where they are and not by what is written on them, for each maker writes something else.
//! What several of them say counts as one: the last to move is the one that is held.
//!
//! ```ignore
//! if let Some(h) = p.pad.held() { let [left, right] = h.sticks; if h.is(Button::South) { … } }
//! ```
//!
//! Where there is none: `held` is `None`.
#![no_std]
#[cfg(test)] extern crate std;
use carb::Shown;
use core::sync::atomic::{AtomicU64, Ordering::Relaxed};
carb::sys!(android web windows linux);

/// The order is that of a browser, and so of the bits in which every system tells it here.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Button { South, East, West, North, /** over the triggers */ LeftShoulder, RightShoulder, LeftTrigger, RightTrigger, Select, Start, /** a stick that is pressed */ LeftStick, RightStick, Up, Down, Left, Right, Home }
impl Button { /** All of them. */ pub const ALL: [Button; 17] = { use Button::*; [South, East, West, North, LeftShoulder, RightShoulder, LeftTrigger, RightTrigger, Select, Start, LeftStick, RightStick, Up, Down, Left, Right, Home] }; }
/// What a person does with it now.
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub struct Held { /** the left and the right one: to the right and down, −100 to 100; one that is let go is at 0 */ pub sticks: [[i8; 2]; 2], /** 0 to 100 */ pub triggers: [u8; 2], buttons: u32 }
impl Held {
    /// It is held down.
    pub fn is(&self, b: Button) -> bool { self.buttons >> b as u32 & 1 != 0 }
    /// Axes from −1024 to 1024, triggers from 0 to 1024.
    #[allow(dead_code)]
    fn new(axes: [i32; 4], triggers: [i32; 2], buttons: u32) -> Held {
        let [a, b, c, d] = axes;
        let mut h = Held { sticks: [stick([a, b]), stick([c, d])], triggers: triggers.map(|t| (t.clamp(0, 1024) * 100 >> 10) as u8), buttons: buttons & 0x1_ffff };
        // not each has a button at the end of the way
        for (i, t) in h.triggers.iter().enumerate() { if *t > 50 { h.buttons |= 1 << (Button::LeftTrigger as usize + i) } }
        h
    }
    /// In one number, whose last bit says that there is one at all.
    fn packed(self) -> u64 {
        let [[a, b], [c, d]] = self.sticks;
        let [e, f] = self.triggers;
        u32::from_le_bytes([a, b, c, d].map(|n| n as u8)) as u64 | (e as u64) << 32 | (f as u64) << 39 | (self.buttons as u64) << 46 | 1 << 63
    }
    fn of(n: u64) -> Option<Held> {
        let [a, b, c, d] = (n as u32).to_le_bytes().map(|n| n as i8);
        (n >> 63 != 0).then_some(Held { sticks: [[a, b], [c, d]], triggers: [32, 39].map(|at| (n >> at & 127) as u8), buttons: (n >> 46 & 0x1_ffff) as u32 })
    }
}
impl carb::Value for Held { fn bits(self) -> u64 { self.packed() } }
/// No stick comes back to its middle quite: what is so near to it is the middle, and the way begins there.
#[allow(dead_code)]
fn stick(at: [i32; 2]) -> [i8; 2] {
    const REST: i32 = 160;
    let far = (at[0] * at[0] + at[1] * at[1]).unsigned_abs().isqrt() as i32;
    at.map(|n| (n * (far - REST).max(0).min(1024 - REST) * 100).checked_div(far * (1024 - REST)).unwrap_or(0) as i8)
}
static HELD: AtomicU64 = AtomicU64::new(0);
/// No test has the one that lies on this table.
static EAR: Shown = Shown::new(|on| { if !on { HELD.store(0, Relaxed) } cfg!(test) && on || !cfg!(test) && sys::work(on) });
/// `false`: that is nothing new.
#[allow(dead_code)]
fn is(h: Option<Held>) -> bool { let n = h.map_or(0, Held::packed); HELD.swap(n, Relaxed) != n }
/// `default()`: there is none, for the laws.
#[derive(Default)]
pub struct Pad { live: bool }
impl Pad {
    /// Those of this machine. Once, where the app starts.
    pub fn open() -> Pad { sys::open(); Pad { live: true } }
    /// `None`: there is none, or nobody has touched it yet: a browser and Android say nothing of it before that. Who reads this
    /// hears it.
    pub fn held(&self) -> Option<Held> {
        if !self.live { return None }
        EAR.read();
        sys::look();
        Held::of(HELD.load(Relaxed))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn what_is_held_goes_through_one_number() {
        for (i, b) in Button::ALL.into_iter().enumerate() {
            assert_eq!(i, b as usize);
            let h = Held { sticks: [[-100, 100], [i as i8, -1]], triggers: [100, i as u8], buttons: 1 << i };
            assert_eq!(Held::of(h.packed()), Some(h));
            assert!(Button::ALL.iter().all(|o| h.is(*o) == (*o == b)));
        }
        assert_eq!((Held::of(0), Held::of(Held::default().packed())), (None, Some(Held::default())));
    }
    #[test]
    fn a_stick_that_is_let_go_stands_in_the_middle() {
        assert_eq!([[0, 0], [100, -90], [1024, 0], [0, -1024], [-1024, -1024], [4096, 0]].map(stick), [[0, 0], [0, 0], [100, 0], [0, -100], [-70, -70], [100, 0]]);
        // it goes on without a leap, in every direction
        for way in [[1, 0], [0, -1], [3, 4], [-7, 2]] { let mut last = 0i32; for n in 0..400 { let [x, y] = stick(way.map(|w| w * n)); let far = (x as i32).abs().max((y as i32).abs()); assert!((0..=2).contains(&(far - last)), "{way:?} {n}: from {last} to {far}"); last = far } }
        let h = Held::new([0, 0, 512, 0], [1024, 400], 1);
        assert_eq!((h.sticks, h.triggers, h.is(Button::South), h.is(Button::LeftTrigger), h.is(Button::RightTrigger)), ([[0, 0], [40, 0]], [100, 39], true, true, false));
    }
}
