//! The motor of a phone.
//!
//! ```ignore
//! page.buzz.tick();                          // an answer under a finger, as short as the phone can
//! page.buzz.play(&[(200, 100), (400, 0)]);   // so many milliseconds on, so many off
//! ```
//!
//! Where there is none: `can` is `false`; and where there is one, `still` says why it keeps still.
#![no_std]
carb::sys!(android web);

/// Why a phone that has a motor lets it stand still.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Still {
    /// The phone spares its battery: nothing of it is felt.
    Battery,
    /// The person has switched off in the phone that touches are answered: `tick` is not felt in any app, `play` is.
    Touches,
}
/// `default()`: a motor that stands still, for the laws.
#[derive(Default)]
pub struct Buzz { live: bool }
impl Buzz {
    /// The motor of this machine. Once, where the app starts.
    pub fn open() -> Buzz { sys::open(); Buzz { live: true } }
    /// There is one.
    pub fn can(&self) -> bool { !self.live || sys::can() }
    /// What is not felt now, and why: a screen that is about it should say so.
    pub fn still(&self) -> Option<Still> { if self.live { sys::still() } else { None } }
    /// An answer under a finger, as short as the motor can.
    pub fn tick(&mut self) { if self.live { sys::tick() } }
    /// Something that is said by the motor, not an answer to a touch. Instead of whatever it does now. A length is ten seconds at most, and of these pairs a hundred are taken.
    pub fn play(&mut self, on_off: &[(u16, u16)]) { let (all, n) = list(on_off); if let (true, Some(l @ [_, ..])) = (self.live, all.get(..n)) { sys::play(l) } }
    /// Ends what `play` has begun.
    pub fn stop(&mut self) { if self.live { sys::stop() } }
}
/// The lengths one after another, and how many. None where nothing happens: Android ends an app that asks for that.
fn list(on_off: &[(u16, u16)]) -> ([u32; 200], usize) {
    let mut all = [0; 200];
    for (to, (on, off)) in all.as_chunks_mut::<2>().0.iter_mut().zip(on_off) { *to = [*on, *off].map(|ms| ms.min(10_000) as u32) }
    let any = all.iter().step_by(2).any(|ms| *ms > 0);
    (all, if any { on_off.len().min(100) * 2 } else { 0 })
}

#[cfg(test)]
mod tests {
    extern crate std;
    use super::*;
    use std::vec::Vec;
    fn of(l: &[(u16, u16)]) -> Vec<u32> { let (all, n) = list(l); all[..n].to_vec() }
    #[test]
    fn a_list_is_what_every_system_takes() {
        assert_eq!(of(&[(200, 100), (400, 0)]), [200, 100, 400, 0]);
        assert_eq!(of(&[(0, 50), (60_000, 10_001)]), [0, 50, 10_000, 10_000], "no motor runs for a minute");
        for nothing in [&[][..], &[(0, 0)], &[(0, 500), (0, 20)]] { assert!(of(nothing).is_empty(), "{nothing:?}") }
        assert_eq!(of(&[(1, 2); 101]), [1, 2].repeat(100), "a hundred of them");
    }
    #[test]
    fn the_still_one_can_everything_and_does_nothing() {
        let mut b = Buzz::default();
        assert!(b.can() && b.still().is_none(), "what a phone shows is what the laws see");
        b.tick();
        b.play(&[(20, 0)]);
        b.stop();
        assert_eq!((Buzz::open().can(), Buzz::open().still()), (sys::can(), sys::still()));
    }
}
