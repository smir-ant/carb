//! A browser tells of a gamepad when one of its buttons is pressed, and from then on it is asked for each picture.
use super::{Held, is};
use carb_web::{Word::N, ask};
carb_web::exports! {
    fn pad_is(a: i32, b: i32, c: i32, d: i32, l: i32, r: i32, buttons: u32) -> u32 { is(Some(Held::new([a, b, c, d], [l, r], buttons))) as u32 }
    fn pad_none() -> u32 { is(None) as u32 }
}
pub fn open() {}
pub fn look() {}
pub fn work(on: bool) -> bool { ask("pad", &[N(on as u32)]); on }
