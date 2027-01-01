use crate::{Notice, When};
use carb::Last;
use core::sync::atomic::{AtomicBool, Ordering::Relaxed};
pub const WAIT_FOR_US: bool = false;
/// The one that was tapped, and whether the person allows them.
static OPENED: Last<u32> = Last::new();
static MAY: AtomicBool = AtomicBool::new(false);
mod java {
    carb_android::part! { "carb/notice/Notices";
        java {
            fn begin();
            fn show(id: i32, title: &str, text: &str, end: &str, sign: &str, full: i32, ink: i32, lasts: i32, after: i32, day: i32, minute: i32, rings: i32, png: &[u8]);
            fn hide(id: i32);
            fn ask();
        }
        rust {
            is(_e, may: i32) -> () { super::MAY.store(may != 0, super::Relaxed); carb_android::news() }
            opened(_e, id: i32) -> () { super::OPENED.put(id as u32); carb_android::news() }
        }
    }
}
pub fn open() { java::open(); java::begin(); }
pub fn show(n: &Notice<'_>) {
    let (after, day, minute) = match n.when { When::In(s) => (s as i32, 0, 0), When::At(d, m) => (-1, d as i32, m as i32) };
    java::show(n.id as i32, n.title, n.text, n.end, n.sign, n.full as i32, n.ink as i32, n.lasts as i32, after, day, minute, n.rings as i32, &n.picture.map(carb_image::png).unwrap_or_default());
}
pub fn hide(id: u32) { java::hide(id as i32); }
pub fn opened() -> Option<u32> { OPENED.take() }
pub fn allowed() -> bool { MAY.load(Relaxed) }
pub fn ask() { java::ask(); }
