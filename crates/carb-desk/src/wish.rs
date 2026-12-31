//! What a part wants of the window, and how it is. A system may refuse, and a person changes it past the app, so only the shell
//! says that it is so.
use core::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};
pub struct Wish { is: AtomicBool, wants: AtomicU64 }
impl Wish {
    pub(crate) const fn new() -> Wish { Wish { is: AtomicBool::new(false), wants: AtomicU64::new(0) } }
    pub fn is(&self) -> bool { self.is.load(Relaxed) }
    /// So, or 0: no longer. From any thread; the shell hears of it when it is woken.
    pub fn wants(&self, how: u32) { self.wants.store(1 << 32 | how as u64, Relaxed) }
    /// For the shell: what is wanted, once.
    pub fn wanted(&self) -> Option<u32> { let w = self.wants.swap(0, Relaxed); (w != 0).then_some(w as u32) }
    /// For the shell: so it is now. Was it otherwise?
    pub fn so(&self, is: bool) -> bool { self.is.swap(is, Relaxed) != is }
}
/// Over the whole screen, without its strip and its buttons.
#[cfg(feature = "full")] pub static FULL: Wish = Wish::new();
/// Small and over all others; as large as the two halves of the number say, in units.
#[cfg(feature = "corner")] pub static CORNER: Wish = Wish::new();
#[cfg(feature = "full")]
impl crate::Win {
    pub fn full(&mut self, is: bool) {
        if !FULL.so(is) { return }
        self.env.safe[0] = crate::high(self.env.dp as i32);
        self.whole = true;
        self.place();
    }
}
