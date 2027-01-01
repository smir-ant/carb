//! On a thread of its own: to paint them and to have them kept takes longer than a frame, and most starts have nothing to say.
use crate::Shortcuts;
use carb::Once;
use core::sync::atomic::{AtomicI32, AtomicUsize, Ordering::Relaxed};
pub const IS: bool = true;
static ALL: Once<&'static Shortcuts> = Once::new();
static OPENED: AtomicI32 = AtomicI32::new(-1);
static SPEAKS: AtomicUsize = AtomicUsize::new(0);
mod java {
    use super::{ALL, OPENED, Relaxed, SPEAKS};
    carb_android::part! { "carb/shortcut/Shortcuts";
        java {
            fn tell(mark: i32);
            fn add(id: i32, name: &str, px: &[u32], wide: i32);
        }
        rust {
            opened(_e, id: i32) -> () { OPENED.store(id, Relaxed) }
            draw(_e, side: i32) -> () {
                // a launcher cuts its shape out of the middle, two thirds of the side
                if let Some(a) = ALL.get() { for s in a.all { let d = a.picture(s, side.clamp(1, 1024), 66); add(s.id as i32, s.name(SPEAKS.load(Relaxed)), d.px(), d.w()); } }
            }
        }
    }
}
pub fn open(all: &'static Shortcuts, language: usize) {
    SPEAKS.store(language, Relaxed);
    if ALL.get().is_none() { ALL.set(all); java::open(); }
    java::tell(all.mark(language) as i32);
}
pub fn opened() -> Option<u32> { u32::try_from(OPENED.swap(-1, Relaxed)).ok() }
