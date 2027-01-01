//! What a browser prints is what the page shows on paper: the pages lie there as drawings (SVG), and nobody sees them on the
//! screen. It does not say which paper there is: it is that of the place the person lives in.
use crate::{Size, WANTS};
use alloc::string::String;
use carb_web::{Word::S, ask};
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
static CAN: AtomicU32 = AtomicU32::new(0);
carb_web::exports! {
    // 1: there is a window for it; 3: and the paper there is that of America.
    fn print_can(what: u32) { CAN.store(what, Relaxed) }
}
pub fn open() {}
pub fn can() -> bool { CAN.load(Relaxed) > 0 }
pub fn show(_: &str) -> bool {
    if !can() { return false }
    WANTS.put(if CAN.load(Relaxed) > 1 { Size::LETTER } else { Size::A4 });
    // the app hears of it by its `news`
    ask("print", &[]);
    true
}
pub fn made(_: Size, _: u32, file: String) { ask("print", &[S(&file)]) }
