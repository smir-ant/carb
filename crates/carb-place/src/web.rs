use super::{May, is};
carb_web::exports! {
    fn place_is(n: u32) { is(n) }
    fn place_found(lat: f64, lon: f64, near: f64, when: f64) { super::found(lat, lon, near, when as u32) }
}
pub fn open() {}
pub fn look() {}
pub fn work(on: bool) -> bool { carb_web::ask("place", &[carb_web::Word::N(on as u32)]); on }
/// A browser has no other question than the one it asks when a page looks for the place.
pub fn ask() { is(May::YES) }
