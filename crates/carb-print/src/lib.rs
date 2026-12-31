//! A screen of the app on paper: in the print window of the system, which shows the pages and sends them to a printer or into a
//! file; or as a file of the app's own (PDF). Such a screen is written as every other one. It is as wide as the paper and as
//! high as it likes, and where a page is full the next one begins.
//!
//! ```ignore
//! page.print.show("Задачи");                                                  // the window of the system
//! page.print.pages(self, paper);                                              // always in `news`: that window asks for the pages, and again when the person takes another paper
//! page.files.save("Задачи.pdf", pdf(self, paper, "Задачи", Size::A4));
//! fn paper(u: &mut Build<Page, (), Msg>) { u.col(|u| { … }).full(); }
//! ```
//!
//! Where there is none: `can` is `false`; `pdf` makes the file everywhere.
#![cfg_attr(not(test), no_std)]
extern crate alloc;
use alloc::{string::String, vec::Vec};
use carb::{App, Build, Paper, Rect, Sheet};
use carb::Last;
use core::{cell::Cell, sync::atomic::{AtomicBool, Ordering::Relaxed}};
mod font;
#[cfg(all(test, target_os = "linux"))] #[path = "../../carb-linux/src/pretend.rs"] mod pretend;
#[cfg(test)] mod tests;
mod pdf;
#[cfg(any(target_arch = "wasm32", test))] mod svg;
#[cfg(target_arch = "wasm32")] use svg::Svg as Kind;
#[cfg(not(target_arch = "wasm32"))] use pdf::Pdf as Kind;
// a name of a file has one rule
carb::sys!(android web windows linux);

/// So many points of the layout are an inch, eight for each unit of it.
const UNIT: i32 = 768;
/// 15 mm: so much stays free at an edge.
const EDGE: i32 = 454;
/// A page: how large it is, and what stays free at its top, right, bottom and left. 768 are an inch.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Size { pub w: i32, pub h: i32, pub edges: [i32; 4] }
impl Size {
    /// The paper of most of the world.
    pub const A4: Size = Size { w: 6350, h: 8980, edges: [EDGE; 4] };
    /// Of America.
    pub const LETTER: Size = Size { w: 6528, h: 8448, edges: [EDGE; 4] };
    /// As a system says it. `edges`: where this printer cannot print; on a small paper less stays free.
    #[cfg_attr(not(any(target_os = "android", windows, target_os = "linux")), allow(dead_code))]
    fn said(size: [i32; 2], edges: [i32; 4]) -> Size {
        let [w, h] = size.map(|v| v.clamp(UNIT / 2, UNIT * 100));
        Size { w, h, edges: edges.map(|e| e.max(EDGE.min(w.min(h) / 10)).min(w.min(h) / 4)) }
    }
}
/// `default()`: a window that takes whatever paper and shows nothing, for the laws.
#[derive(Default)]
pub struct Print { live: bool, asked: Cell<bool> }
/// The paper pages are wanted for, and how the document is called.
static WANTS: Last<Size> = Last::new();
static NAME: Last<String> = Last::new();
static FAILED: AtomicBool = AtomicBool::new(false);
impl Print {
    /// That of this machine. Once, where the app starts.
    pub fn open() -> Print { sys::open(); Print { live: true, ..Print::default() } }
    /// There is a print window here.
    pub fn can(&self) -> bool { !self.live || sys::can() }
    /// Opens it; in a browser after a tap. `name`: of the document, and of the file if it becomes one.
    pub fn show(&self, name: &str) {
        let name = carb::named(name);
        if !self.live { self.asked.set(true) } else { NAME.put(name.clone()); FAILED.store(false, Relaxed); if !sys::show(&name) { FAILED.store(true, Relaxed) } }
    }
    /// The last time no window came, and nothing that shows the pages.
    pub fn failed(&self) -> bool { self.live && FAILED.load(Relaxed) }
    /// Always in `news`: the pages, when that window wants them.
    pub fn pages<A: App>(&self, app: &A, screen: fn(&mut Build<A, (), A::Msg>)) {
        let Some(size) = (if self.live { WANTS.take() } else { self.asked.take().then_some(Size::A4) }) else { return };
        let (name, mut to) = (NAME.with(|n| n.clone()).unwrap_or_default(), Kind::new());
        let many = laid(app, screen, size, &mut to);
        let file = to.file(&name);
        if self.live { sys::made(size, many, file) }
    }
}
/// A screen of the app as a file (PDF), whose letters stay letters: they can be searched and copied.
pub fn pdf<A: App>(app: &A, screen: fn(&mut Build<A, (), A::Msg>), name: &str, size: Size) -> Vec<u8> {
    let mut to = pdf::Pdf::new();
    laid(app, screen, size, &mut to);
    to.file(name)
}
trait Pages: Paper { /** The next page begins; `part` of what is told is on it. */ fn page(&mut self, size: Size, part: Rect); }
/// How many pages there are.
fn laid<A: App>(app: &A, screen: fn(&mut Build<A, (), A::Msg>), size: Size, to: &mut impl Pages) -> u32 {
    let ([t, r, b, l], mut many) = (size.edges, 0);
    let mut all = Sheet::new(app, screen, [size.w - l - r, size.h - t - b], 2048);
    while let Some(part) = all.next(app) { to.page(size, part); all.tell(app, part, to); many += 1 }
    many
}
