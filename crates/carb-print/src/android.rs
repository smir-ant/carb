//! The print window of the system: it says which paper it has, and takes a file for it.
use crate::{Size, UNIT, WANTS};
use alloc::vec::Vec;
mod java {
    carb_android::part! { "carb/print/Print";
        java { fn can(); fn show(name: &str); fn made(many: i32, all: &[u8]); }
        rust { wants(_e, w: i32, h: i32, top: i32, right: i32, bottom: i32, left: i32) -> i32 { super::wants([w, h], [top, right, bottom, left]) } }
    }
}
pub use java::open;
pub fn can() -> bool { java::can() != 0 }
pub fn show(name: &str) -> bool { can() && java::show(name) != 0 }
pub fn made(_: Size, many: u32, file: Vec<u8>) { java::made(many as i32, &file); }
/// In thousandths of an inch.
fn wants(size: [i32; 2], edges: [i32; 4]) -> i32 {
    let of = |v: i32| (v.clamp(0, 1 << 20) * (UNIT / 8) + 62) / 125;
    WANTS.put(Size::said(size.map(of), edges.map(of)));
    // before the window of the system is answered, and it wants that at once
    carb_android::news_now()
}
