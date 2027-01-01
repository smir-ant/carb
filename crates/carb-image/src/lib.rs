//! Pictures from files, read by the system or by a reader of our own, on a thread aside; and files from pictures.
//!
//! ```ignore
//! let n = page.images.read(file, (400, 400));                                // begins
//! while let Some((n, picture)) = page.images.take() { … }                    // in `news`: what has come meanwhile
//! page.share("card.png", &carb::image::png(&card));
//! ```
//! What a system reads itself costs an app nothing: Android, Windows and the browsers know JPEG, PNG, GIF, WebP and what
//! else they have learned (HEIC, AVIF). Linux has no such reader, so an app takes its own along, for JPEG and PNG.
//!
//! Where there is none: of a file that no reader here knows `take` brings `None`.
#![cfg_attr(not(test), no_std)]
#![deny(unsafe_code)]
extern crate alloc;
#[cfg(any(not(any(target_os = "android", target_arch = "wasm32", windows)), test))] mod own;
mod png;
carb::sys!(android web windows linux);
#[cfg(test)] mod tests;
#[cfg(any(not(any(target_os = "android", target_arch = "wasm32")), test))] mod turn;
use alloc::{sync::Arc, vec::Vec};
use carb::{Drawing, Grow};
use carb::Once;
pub use png::{pack, packed, png, png_of};

/// `default()`: no system, and every picture is a small grey one, at once: for the laws.
#[derive(Default)]
pub struct Images { live: bool, last: u32, /** what was begun and not taken yet */ begun: Vec<(u32, Answer)> }
/// Two have it: the list, and whoever reads the picture until it is done, whatever has come of it.
type Answer = Arc<Once<Arc<Drawing>>>;
impl Images {
    /// Those of this machine. Once, where the app starts.
    pub fn open() -> Images { sys::open(); Images { live: true, ..Images::default() } }
    /// Begins to read a file, and gives a number for it. The picture will be upright, however the camera was held, and no
    /// wider or higher than `most`: one that is gets smaller and keeps its ratio, its other side to the nearest point.
    pub fn read(&mut self, file: Vec<u8>, most: (i32, i32)) -> u32 {
        let mut job = Job { file, most: [most.0, most.1].map(|v| v.max(1) as u64), size: [0; 2], px: Vec::new(), to: Answer::default() };
        self.last = self.last.wrapping_add(1);
        self.begun.add((self.last, job.to.clone()));
        if self.live { sys::read(job) } else { let ok = job.fit(64, 48); job.px.fill(0xFF80_8080); job.is(ok) }
        self.last
    }
    /// One that is done, not always the first that was begun. `None` for its picture: there is none in the file, or a
    /// larger one than anybody shows.
    pub fn take(&mut self) -> Option<(u32, Option<Drawing>)> {
        let i = self.begun.iter_mut().position(|(_, to)| Arc::get_mut(to).is_some())?;
        let (n, mut to) = carb::swap_out(&mut self.begun, i)?;
        let p = Arc::get_mut(&mut to).and_then(|to| to.get().cloned());
        drop(to);
        Some((n, p.and_then(Arc::into_inner)))
    }
}

/// The same at once, for who is on a thread aside already: how large it is and its points, not premultiplied.
#[cfg(target_os = "linux")] #[doc(hidden)] pub fn read(file: &[u8], most: [u64; 2]) -> Option<([u32; 2], Vec<u32>)> { own::read(file, most) }

/// A file on its way to a picture. Dropped, it says that there is none.
struct Job { file: Vec<u8>, most: [u64; 2], size: [u32; 2], px: Vec<u32>, to: Answer }
impl Job {
    /// So large is the picture, upright; from now on `size` says how large it is to be, and `px` is room for it. `false`: it
    /// has no points, or more than anybody shows.
    fn fit(&mut self, w: u32, h: u32) -> bool {
        let Some([w, h]) = fit([w, h], self.most) else { return false };
        self.size = [w as u32, h as u32];
        zeros((w * h) as usize).map(|px| self.px = px).is_some()
    }
    /// It is over, and `news` may be told. The points are not premultiplied.
    fn is(self, ok: bool) { if ok { self.to.set(Arc::new(Drawing::read(self.size[0] as i32, self.px))) } }
}
/// How large a picture is to be: nothing of it is wider or higher than `most`.
fn fit(size: [u32; 2], [across, down]: [u64; 2]) -> Option<[u64; 2]> {
    let [w, h] = size.map(u64::from);
    let part = |a: u64, b: u64, of: u64| Some((a * b + of / 2).checked_div(of)?.max(1));
    if w == 0 || h == 0 { None } else if w <= across && h <= down { Some([w, h]) } else if w * down >= h * across { Some([across, part(h, across, w)?]) } else { Some([part(w, down, h)?, down]) }
}
/// The most memory one thing may take, in bytes: a picture of 64 million points. A header can ask for any size.
const MOST: usize = 1 << 28;
/// `None`: nobody needs so many.
fn zeros<T: Copy + Default>(n: usize) -> Option<Vec<T>> { (n.saturating_mul(size_of::<T>()) <= MOST).then(|| carb::gather(core::iter::repeat_n(T::default(), n))) }
pub use carb::whole;
