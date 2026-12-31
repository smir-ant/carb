//! Android brings the picture to the screen itself, under the window, and we only say where. What it brings here is how light the
//! points are, for whoever looks for something among them, and the photo.
use super::{BOTH, EACH, LIGHT, MAY, May, NEW, PHOTO, Seen};
use carb::{Drawing, Grow, Rect};
use carb_android::{java::JBuffer, news};
mod java {
    use super::*;
    carb_android::part! { "carb/camera/Camera"; java { fn state(); fn work(side: i32, reads: i32); fn ask(); fn snap(); fn light(on: i32); fn at(x: i32, y: i32, w: i32, h: i32); }
        rust {
            is(_e, n: i32) -> () { MAY.is(n as u32); news() }
            has(_e, both: i32, light: i32) -> () { crate::has(BOTH, both != 0); crate::has(LIGHT, light != 0); news() }
            sees(_e, w: i32, h: i32, side: i32) -> () { NEW.put(Seen { by: side as u32, is: Drawing::under(w, h, super::at) }); news() }
            // on a thread aside
            looked(e, light: JBuffer, row: i32, w: i32, h: i32) -> () { if EACH.get().is_some_and(|f| f(e.seen(&light), row.max(0) as usize, [w, h].map(|v| v.max(0) as usize))) { news() } }
            photo(e, file: JBuffer) -> () { let mut all = alloc::vec::Vec::new(); all.add(e.seen(&file)); PHOTO.put(all); news() }
        } }
}
pub const UNDER: bool = true;
fn at(r: Rect) { java::at(r.x, r.y, r.w, r.h); }
pub use java::open;
/// Whether another app still has it shows when it is asked for.
pub fn look() { match java::state() as u32 { May::YES if MAY.last() == May::BUSY => MAY.anew(), n => MAY.is(n) } }
pub fn work(on: bool) -> bool { java::work(if on { super::SIDE.load(super::Relaxed) as i32 } else { -1 }, EACH.get().is_some() as i32) != 0 }
pub fn ask() { MAY.is(May::ASKED); MAY.is(java::ask() as u32) }
pub fn snap() { java::snap(); }
pub fn light(on: bool) { java::light(on as i32); }
#[allow(dead_code)] pub fn aside() {}
