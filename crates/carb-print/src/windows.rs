//! The print window of Windows, which shows the pages before they are printed. It asks for them page by page, on threads of its
//! own, and for all of them anew when the person takes another paper. The file is drawn by the part of Windows that reads such
//! files, on the screen and on paper alike, so letters stay letters on the way to the printer. All these libraries are loaded
//! when something is printed first.
#![allow(unsafe_code)]
use crate::{NAME, Size, UNIT, WANTS};
use alloc::{sync::Arc, vec::Vec};
use carb::Last;
use carb_windows::{Hwnd, find, objects, rt::{self, Any, At, Event, FREE, Got, Id, Object, Ptr, Text, hold, lent, named, to}, window};
use core::{ffi::c_void, mem::transmute, ptr::null_mut, sync::atomic::{AtomicBool, Ordering::SeqCst}};

objects! {
    Managers(0xc5435a42, 0x8d43, 0x4e7b, [0xa6, 0x8a, 0xef, 0x31, 0x1e, 0x39, 0x20, 0x87]) { 6 of(w: Hwnd, id: &'static Id) -> Manager; 7 show(w: Hwnd, id: &'static Id) -> Shows; }
    Manager(0xff2a9694, 0x8c99, 0x44fd, [0xae, 0x4a, 0x19, 0xd9, 0xaa, 0x9a, 0x0f, 0x0a]) { 6 asked(f: &'static Event<Asked>) -> i64; }
    Asked(0xd0aff924, 0xa31b, 0x454c, [0xa7, 0xb6, 0x5d, 0x0c, 0xc5, 0x22, 0xfc, 0x16]) { 6 request() -> Request; }
    Request(0x6ff61e2e, 0x2722, 0x4240, [0xa6, 0x7c, 0xf3, 0x64, 0x84, 0x9a, 0x17, 0xf3]) { 7 task(name: &Text, f: At<c_void>) -> Task; }
    Task(0x61d80247, 0x6cf6, 0x4fad, [0x84, 0xe2, 0xa5, 0xe8, 0x2e, 0x2d, 0x4c, 0xeb]) { 15 over(f: &'static Event<How>) -> i64; }
    How(0x5bcd34af, 0x24e9, 0x4c10, [0x8d, 0x07, 0x14, 0xc3, 0x46, 0xba, 0x3f, 0xce]) {}
    Able(0x35a99955, 0xe6ab, 0x4139, [0x9a, 0xbd, 0xb8, 0x6a, 0x72, 0x9b, 0x35, 0x98]) { 6 is() -> u32; }
    Wants(0xf9f067be, 0xf456, 0x41f0, [0x9c, 0x98, 0x5c, 0xe7, 0x3e, 0x85, 0x14, 0x10]) { 7 is(source: At<c_void>); }
    Shows(0xcdb5efb3, 0x5788, 0x509d, [0x9b, 0xe1, 0x71, 0xcc, 0xb8, 0xa3, 0x36, 0x2a]) {}
    Choice(0x1bdbb474, 0x4ed1, 0x41eb, [0xbe, 0x3c, 0x72, 0xd1, 0x8e, 0xd6, 0x73, 0x37]) { 6 paper(page: u32, is: At<Paper>); }
    Target(0x1b8efec4, 0x3019, 0x4c27, [0x96, 0x4e, 0x36, 0x72, 0x02, 0x15, 0x69, 0x06]) { 4 of(kind: &'static Id, id: &'static Id) -> Preview; }
    Preview(0x1a6dd0ad, 0x1e2a, 0x4e99, [0xa5, 0xba, 0x91, 0xf1, 0x78, 0x18, 0x29, 0x0e]) { 3 count(last: u32, n: u32); }
    Files(0x433a0b5f, 0xc007, 0x4788, [0x90, 0xf2, 0x08, 0x14, 0x3d, 0x92, 0x25, 0x99]) { 8 open(s: &rt::Stream) -> Opens; }
    Opens(0, 0, 0, [0; 8]) { 8 is() -> File; }
    File(0xac7ebedd, 0x80fa, 0x4089, [0x84, 0x6e, 0x81, 0xb7, 0x7f, 0xf5, 0xa8, 0x6c]) { 6 page(i: u32) -> Page; 7 many() -> u32; }
    Page(0x9db4b0c8, 0x5320, 0x4cfc, [0xad, 0x76, 0x49, 0x3f, 0xda, 0xd0, 0xe5, 0x94]) {}
    Device(0xdb6f6ddb, 0xac77, 0x4e88, [0x82, 0x53, 0x81, 0x9d, 0xf9, 0xbb, 0xf1, 0x40]) { 5 picture(what: At<[u32; 11]>, from: At<c_void>) -> Surface; }
    Dxgi(0x54ec77fa, 0x1377, 0x44e6, [0x8c, 0x32, 0x88, 0xfd, 0x5f, 0x44, 0xc8, 0x4c]) {}
    Surface(0xcafcb56c, 0x6ac3, 0x4889, [0xbf, 0x47, 0x9e, 0x23, 0xbb, 0xd2, 0x60, 0xec]) {}
    Draws(0x7d9dcd91, 0xd277, 0x4947, [0x85, 0x27, 0x07, 0xa0, 0xda, 0xed, 0xa9, 0x4a]) { 3 on(p: &Page, to: &Surface, at: i64, how: At<Look>); 4 commands(p: &Page, to: &Context, how: At<Look>); }
    Drawing(0x47dd575d, 0xac05, 0x4cdd, [0x80, 0x49, 0x9b, 0x02, 0xcd, 0x16, 0xf4, 0x4c]) { 4 context(how: u32) -> Context; 5 printer(pictures: &Pictures, to: &Target, how: At<c_void>) -> Prints; }
    Context(0xe8f7fe7a, 0x191c, 0x466d, [0xad, 0x95, 0x97, 0x56, 0x78, 0xbd, 0xa9, 0x98]) { 49 ends(at: At<c_void>, tag: At<c_void>); 67 commands() -> Commands; }
    Commands(0xb4f34a19, 0x2383, 0x4d76, [0x94, 0xf6, 0xec, 0x34, 0x36, 0x57, 0xc3, 0xdc]) { 5 ends(); }
    Prints(0x2c1d867d, 0xc290, 0x41c8, [0xae, 0x7e, 0x34, 0xa9, 0x87, 0x02, 0xe9, 0xa5]) { 3 page(p: &Commands, size: i64, ticket: At<c_void>, a: At<c_void>, b: At<c_void>); 4 ends(); }
    Pictures(0xec5ec8a9, 0xc395, 0x4314, [0x9c, 0x77, 0x54, 0xd7, 0xa9, 0x35, 0xff, 0x70]) {}
}
const WIC: Id = Id(0xcacaf262, 0x9370, 0x4615, [0xa1, 0x3b, 0x9f, 0x55, 0x39, 0xda, 0x4c, 0x0a]);
/// What the window says about a paper, in 1/96 inch: its size, what of it can be printed on, and how finely.
#[repr(C)] #[derive(Default)] pub struct Paper { w: f32, h: f32, x: f32, y: f32, wide: f32, high: f32, dpi: [u32; 2] }
/// How a page is drawn: which part of it, how large, on what, and as on every other day.
#[repr(C)] pub struct Look { part: [f32; 4], w: u32, h: u32, on: [f32; 4], plain: u32 }
const NO: i32 = 0x8000_4005u32 as i32;

/// The file that was made for a paper.
static MADE: Last<(Size, Vec<u8>)> = Last::new();
/// What the window looks at now, and where it wants to see it. Nobody holds these while something is asked of the system: it
/// calls back from inside its own calls.
static OPEN: Last<Arc<Work>> = Last::new();
static FRONT: Last<Arc<Preview>> = Last::new();
struct Work { size: Size, file: File, draws: Draws, device: Device }
// SAFETY: any thread may call these objects: they say so of themselves.
unsafe impl Send for Work {}
unsafe impl Sync for Work {}
unsafe impl Send for Preview {}
unsafe impl Sync for Preview {}

pub fn open() {}
pub fn can() -> bool { rt::factory::<Able>(CLASS).and_then(|a| a.is()).is_some_and(|b| b & 0xff != 0) }
pub fn made(size: Size, _: u32, file: Vec<u8>) { MADE.put((size, file)) }
const CLASS: &str = "Windows.Graphics.Printing.PrintManager";
pub fn show(_: &str) -> bool { can() && opens().is_some() }
fn opens() -> Option<()> {
    static ASKS: AtomicBool = AtomicBool::new(false);
    static ASKED: Event<Asked> = Event::new(Id(0x8a8cb877, 0x70c5, 0x54ce, [0x8b, 0x42, 0xd7, 0x90, 0xe2, 0x91, 0x48, 0x59]), |a| {
        let name = Text::new(&NAME.with(|n| n.clone()).unwrap_or_default());
        if let Some(t) = a.request().and_then(|r| r.task(&name, At((&raw const HEARS).cast_mut().cast()))) { t.over(&OVER); }
    });
    // printed, or the person has turned away: nothing of it stays in memory
    static OVER: Event<How> = Event::new(Id(0xb0b02549, 0xb9ad, 0x5226, [0x89, 0x8a, 0x7b, 0x56, 0x3b, 0x46, 0x64, 0x0c]), |_| { OPEN.take(); FRONT.take(); });
    rt::pool();
    OPEN.take();
    let all = rt::factory::<Managers>(CLASS)?;
    if !ASKS.swap(true, SeqCst) && all.of(window(), &Manager::ID).and_then(|m| m.asked(&ASKED)).is_none() { ASKS.store(false, SeqCst); return None }
    all.show(window(), &Shows::ID).map(drop)
}

// ---- what the window calls ---------------------------------------------------------------------------------------------
type Ask = unsafe extern "system" fn(Ptr, *const Id, *mut Ptr) -> i32;
type Count = extern "system" fn(Ptr) -> u32;
#[repr(C)] struct Hears { ask: Ask, hold: Count, drop: Count, call: unsafe extern "system" fn(Ptr, Ptr) -> i32 }
#[repr(C)] struct Source { ask: Ask, hold: Count, drop: Count, names: unsafe extern "system" fn(Ptr, *mut u32, *mut Ptr) -> i32, class: unsafe extern "system" fn(Ptr, *mut Ptr) -> i32, trust: unsafe extern "system" fn(Ptr, *mut u32) -> i32 }
#[repr(C)] struct Pages { ask: Ask, hold: Count, drop: Count, look: unsafe extern "system" fn(Ptr, Ptr, *mut Ptr) -> i32, print: unsafe extern "system" fn(Ptr, Ptr, Ptr) -> i32 }
#[repr(C)] struct Sheets { ask: Ask, hold: Count, drop: Count, lay: unsafe extern "system" fn(Ptr, u32, Ptr) -> i32, page: unsafe extern "system" fn(Ptr, u32, f32, f32) -> i32 }
/// One object with three names. They are constants: nobody counts them.
static SOURCE: &Source = &Source { ask, hold, drop: hold, names, class, trust };
static PAGES: &Pages = &Pages { ask, hold, drop: hold, look, print };
static SHEETS: &Sheets = &Sheets { ask, hold, drop: hold, lay, page };
static HEARS: &Hears = &Hears { ask: ask_hears, hold, drop: hold, call: hears };
unsafe extern "system" fn ask(_: Ptr, id: *const Id, out: *mut Ptr) -> i32 {
    // SAFETY: a name and a place for the answer.
    unsafe { named(match *id {
        Any::ID | FREE | Id(0xaf86e2e0, 0xb12d, 0x4c6a, [0x9c, 0x5a, 0xd7, 0xaa, 0x65, 0x10, 0x1e, 0x90]) | Id(0xdedc0c30, 0xf1eb, 0x47df, [0xaa, 0xe6, 0xed, 0x54, 0x27, 0x51, 0x1f, 0x01]) => Some((&raw const SOURCE).cast_mut().cast()),
        Id(0xa96bb1db, 0x172e, 0x4667, [0x82, 0xb5, 0xad, 0x97, 0xa2, 0x52, 0x31, 0x8f]) => Some((&raw const PAGES).cast_mut().cast()),
        Id(0x0b31cc62, 0xd7ec, 0x4747, [0x9d, 0x6e, 0xf2, 0x53, 0x7d, 0x87, 0x0f, 0x2b]) => Some((&raw const SHEETS).cast_mut().cast()),
        _ => None,
    }, out) }
}
unsafe extern "system" fn ask_hears(this: Ptr, id: *const Id, out: *mut Ptr) -> i32 { unsafe { named(matches!(*id, Any::ID | FREE | Id(0x6c109fa8, 0x5cb6, 0x4b3a, [0x86, 0x63, 0xf3, 0x9c, 0xb0, 0x2d, 0xc9, 0xb4])).then_some(this), out) } }
unsafe extern "system" fn names(_: Ptr, n: *mut u32, all: *mut Ptr) -> i32 { unsafe { (*n, *all) = (0, null_mut()) }; 0 }
unsafe extern "system" fn class(_: Ptr, name: *mut Ptr) -> i32 { unsafe { *name = null_mut() }; 0 }
unsafe extern "system" fn trust(_: Ptr, level: *mut u32) -> i32 { unsafe { *level = 0 }; 0 }
fn answer(r: Option<()>) -> i32 { if r.is_some() { 0 } else { NO } }
unsafe extern "system" fn hears(_: Ptr, args: Ptr) -> i32 { answer(unsafe { lent::<Wants>(args).and_then(|a| a.is(At((&raw const SOURCE).cast_mut().cast()))) }) }
unsafe extern "system" fn look(_: Ptr, target: Ptr, out: *mut Ptr) -> i32 {
    // SAFETY: as the window calls it: where the pages go, and a place for who draws them.
    unsafe {
        *out = null_mut();
        answer(lent::<Target>(target).and_then(|t| { FRONT.put(Arc::new(t.of(&Preview::ID, &Preview::ID)?)); *out = (&raw const SHEETS).cast_mut().cast(); Some(()) }))
    }
}
unsafe extern "system" fn lay(_: Ptr, _: u32, options: Ptr) -> i32 { answer((|| { let w = work(unsafe { size(options) }?)?; front()?.count(0, w.file.many()?) })()) }
fn front() -> Option<Arc<Preview>> { FRONT.with(|f| f.clone()) }
/// `n` counts from 1; all bits: whichever the app likes. `w` and `h` are 1/96 inch on the screen, which is finer than that.
unsafe extern "system" fn page(_: Ptr, n: u32, w: f32, h: f32) -> i32 {
    let n = if n == u32::MAX { 1 } else { n };
    answer((|| {
        let (s, f) = (OPEN.with(|o| o.clone())?.surface(n.checked_sub(1)?, [w, h].map(|v| (v * 2.0 + 0.99) as u32))?, front()?);
        // SAFETY: `DrawPage`: which one, what is on it, and how many points an inch has there.
        unsafe { f.obj().at::<unsafe extern "system" fn(Ptr, u32, Ptr, f32, f32) -> i32>(4)(f.obj().raw(), n, s.obj().raw(), 192.0, 192.0) >= 0 }.then_some(())
    })())
}
unsafe extern "system" fn print(_: Ptr, options: Ptr, target: Ptr) -> i32 { answer(unsafe { size(options).and_then(work).and_then(|w| lent::<Target>(target).and_then(|t| w.print(&t))) }) }

/// The paper that was chosen.
unsafe fn size(options: Ptr) -> Option<Size> {
    let mut p = Paper::default();
    // SAFETY: what was chosen is lent to us; it says so by another of its names.
    unsafe {
        lent::<Any>(options).and_then(|o| to::<Choice>(&*o)?.paper(1, At(&mut p)))?;
    }
    let of = |v: f32| (v * (UNIT / 96) as f32 + 0.5) as i32;
    Some(Size::said([p.w, p.h].map(of), [p.y, p.w - p.x - p.wide, p.h - p.y - p.high, p.x].map(of)))
}
/// The pages for this paper: those that are there, or new ones, which the app lays out on the thread of its window.
fn work(size: Size) -> Option<Arc<Work>> {
    if let Some(w) = OPEN.with(|o| o.clone()).filter(|w| w.size == size) { return Some(w) }
    MADE.take();
    WANTS.put(size);
    #[cfg(not(test))] carb_windows::news_now();
    #[cfg(test)] tests::news_now();
    let w = Arc::new(Work::new(size, MADE.take().filter(|m| m.0 == size)?.1)?);
    OPEN.put(w.clone());
    Some(w)
}
impl Work {
    fn new(size: Size, bytes: Vec<u8>) -> Option<Work> {
        // SAFETY: each function is of the type it is called by, and what comes back is of the name that was asked for.
        unsafe {
            // a file in memory is open in some milliseconds, and there is nothing else to do
            let file = rt::over(rt::factory::<Files>("Windows.Data.Pdf.PdfDocument")?.open(&rt::stream(&bytes)?)?)?.is()?;
            let (device, _) = rt::graphics::<Device, rt::Any>()?;
            let draws: unsafe extern "system" fn(Ptr, *mut Ptr) -> i32 = transmute(find("windows.data.pdf.dll", c"PdfCreateRenderer")?);
            let mut p = null_mut();
            draws(to::<Dxgi>(&device)?.obj().raw(), &mut p);
            Some(Work { size, file, draws: Draws::got(p)?, device, })
        }
    }
    fn surface(&self, i: u32, [w, h]: [u32; 2]) -> Option<Surface> {
        // one picture of bytes blue, green, red and opacity, to be drawn on and to be read
        let s = to::<Surface>(&self.device.picture(At(&mut [w, h, 1, 1, 87, 1, 0, 0, 0x28, 0, 0]), At(null_mut()))?)?;
        self.draws.on(&self.file.page(i)?, &s, 0, At(&mut Look { part: [0.0; 4], w, h, on: [1.0; 4], plain: 1 }))?;
        Some(s)
    }
    fn print(&self, t: &Target) -> Option<()> {
        // SAFETY: as above; the two that are called by their place give nothing back.
        unsafe {
            let first: unsafe extern "system" fn(Ptr, Ptr, *mut Ptr) -> i32 = transmute(find("d2d1.dll", c"D2D1CreateDevice")?);
            let mut p = null_mut();
            first(to::<Dxgi>(&self.device)?.obj().raw(), null_mut(), &mut p);
            let (d, pictures) = (Drawing::got(p)?, rt::create::<Pictures>(&WIC)?);
            let (c, prints) = (d.context(0)?, d.printer(&pictures, t, At(null_mut()))?);
            let [w, h] = [self.size.w, self.size.h].map(|v| v as f32 * 96.0 / UNIT as f32);
            for i in 0..self.file.many()? {
                let all = c.commands()?;
                c.obj().at::<unsafe extern "system" fn(Ptr, Ptr)>(74)(c.obj().raw(), all.obj().raw());
                c.obj().at::<unsafe extern "system" fn(Ptr)>(48)(c.obj().raw());
                let drawn = self.draws.commands(&self.file.page(i)?, &c, At(null_mut()));
                c.ends(At(null_mut()), At(null_mut()))?;
                drawn?;
                all.ends()?;
                prints.page(&all, (h.to_bits() as i64) << 32 | w.to_bits() as i64, At(null_mut()), At(null_mut()), At(null_mut()))?;
            }
            prints.ends()
        }
    }
}
const _: () = assert!(size_of::<Look>() == 44 && size_of::<Paper>() == 32);

#[cfg(test)]
mod tests {
    extern crate std;
    use super::*;
    use crate::{pdf, tests::{PAGE, page as app, paper}};
    use std::{format, sync::Mutex, vec};
    objects! {
        Factory(0xd2959bf7, 0xb31b, 0x4a3d, [0x96, 0x00, 0x71, 0x2e, 0xb1, 0x33, 0x5b, 0xa4]) { 3 of(printer: At<u16>, job: At<u16>, to: At<c_void>, ticket: At<c_void>) -> Target; }
        Points(0xc0bfa96c, 0xe089, 0x44fb, [0x8e, 0xaf, 0x26, 0xf8, 0x79, 0x61, 0x90, 0xda]) { 14 map(what: &Surface, part: u32, kind: u32, how: u32, to: At<Mapped>); }
        Texture(0x6f15aaf2, 0xd208, 0x4e89, [0x9a, 0xb4, 0x48, 0x95, 0x35, 0xd3, 0x4f, 0x9c]) {}
        Bytes(0xc, 0, 0, [0xc0, 0, 0, 0, 0, 0, 0, 0x46]) { 5 seek(to: i64, from: u32) -> i64; 3 read(to: At<u8>, n: u32, got: At<u32>); }
    }
    #[repr(C)] struct Mapped { at: *const u8, row: u32, all: u32 }
    /// What is in a picture of the processor of the pictures, red first.
    fn points(w: &Work, s: &Surface, [wide, high]: [u32; 2]) -> Vec<u32> {
        unsafe {
            let (raw, mut p) = (w.device.obj().raw(), null_mut());
            w.device.obj().at::<unsafe extern "system" fn(Ptr, *mut Ptr)>(40)(raw, &mut p);
            let (c, to) = (Points::got(p).unwrap(), w.device.picture(At(&mut [wide, high, 1, 1, 87, 1, 0, 3, 0, 0x20000, 0]), At(null_mut())).unwrap());
            c.obj().at::<unsafe extern "system" fn(Ptr, Ptr, Ptr)>(47)(c.obj().raw(), to.obj().raw(), rt::to::<Texture>(s).unwrap().obj().raw());
            let mut m = Mapped { at: core::ptr::null(), row: 0, all: 0 };
            c.map(&to, 0, 1, 0, At(&mut m)).unwrap();
            (0..high).flat_map(|y| (0..wide).map(move |x| { let p = m.at.add((y * m.row + x * 4) as usize); u32::from_le_bytes([*p.add(2), *p.add(1), *p, *p.add(3)]) })).collect()
        }
    }
    /// What the screen shows of it, red first.
    fn screen(dense: i32) -> Vec<u32> {
        use carb::Live;
        let mut w = carb::Window::new(app(6));
        w.resize(carb::Env { w: 800 * dense, h: 1120 * dense, dp: 256 * dense as u16, sp: 256 * dense as u16, still: true, ..carb::Env::EMPTY });
        w.frame(0);
        let s = w.picture();
        // paper is white
        let all = s.part(s.window());
        let ground = all[0];
        all.into_iter().map(|p| if p == ground { !0 } else { p }).collect()
    }
    /// How many points are nowhere near what they should be, two points further in any direction. Nobody smooths the edge of a
    /// letter as another does.
    fn apart(a: &[u32], b: &[u32], wide: usize) -> usize {
        assert_eq!(a.len(), b.len());
        let far = |a: u32, b: u32| a.to_le_bytes().iter().zip(b.to_le_bytes()).take(3).any(|(a, b)| a.abs_diff(b) > 130);
        let one = |a: &[u32], b: &[u32]| (wide * 2 + 2..a.len() - wide * 2 - 2).filter(|i| far(a[*i], b[*i]) && (0..25).all(|j| far(a[*i], b[i + j % 5 + j / 5 * wide - wide * 2 - 2]))).count();
        one(a, b).max(one(b, a))
    }
    #[test]
    fn windows_reads_the_file_as_the_screen_shows_it() {
        rt::pool();
        let w = Work::new(PAGE, pdf(&app(6), paper, "Задачи", PAGE)).expect("Windows reads it");
        assert_eq!(w.file.many(), Some(1));
        let size = [1600, 2240];
        let (is, want) = (points(&w, &w.surface(0, size).unwrap(), size), screen(2));
        let n = apart(&is, &want, 1600);
        if n > 0 { for (name, px) in [("is", &is), ("want", &want)] { std::fs::write(std::env::temp_dir().join(format!("carb-print-{name}.png")), carb_image::png_of(1600, px)).unwrap(); } }
        std::println!("{n} points");
        assert!(n < 5, "{n} points are nowhere near what the screen shows: carb-print-is.png and carb-print-want.png in the folder for temporary files");
    }
    /// The app, whose window has heard that something is wanted.
    pub fn news_now() { crate::Print::open().pages(&app(60), paper) }

    // ---- the print window, played -------------------------------------------------------------------------------------
    #[repr(C)] struct Options { ask: Ask, hold: Count, drop: Count, rest: [usize; 3], paper: extern "system" fn(Ptr, u32, *mut Paper) -> i32 }
    #[repr(C)] struct Ways { ask: Ask, hold: Count, drop: Count, kinds: usize, of: unsafe extern "system" fn(Ptr, *const Id, *const Id, *mut Ptr) -> i32 }
    #[repr(C)] struct Glass { ask: Ask, hold: Count, drop: Count, count: extern "system" fn(Ptr, u32, u32) -> i32, draw: unsafe extern "system" fn(Ptr, u32, Ptr, f32, f32) -> i32 }
    static OPTIONS: &Options = &Options { ask: itself, hold, drop: hold, rest: [0; 3], paper: says };
    static WAYS: &Ways = &Ways { ask: itself, hold, drop: hold, kinds: 0, of };
    static GLASS: &Glass = &Glass { ask: itself, hold, drop: hold, count, draw };
    static CHOSEN: Mutex<[f32; 2]> = Mutex::new([800.0, 1120.0]);
    static SEEN: Mutex<(u32, u32, Vec<u32>)> = Mutex::new((0, 0, Vec::new()));
    unsafe extern "system" fn itself(this: Ptr, _: *const Id, out: *mut Ptr) -> i32 { unsafe { *out = this }; 0 }
    extern "system" fn says(_: Ptr, _: u32, to: *mut Paper) -> i32 { let [w, h] = *CHOSEN.lock().unwrap(); unsafe { *to = Paper { w, h, x: 60.0, y: 60.0, wide: w - 120.0, high: h - 120.0, dpi: [600; 2] } }; 0 }
    unsafe extern "system" fn of(_: Ptr, _: *const Id, _: *const Id, out: *mut Ptr) -> i32 { unsafe { *out = (&raw const GLASS).cast_mut().cast() }; 0 }
    extern "system" fn count(_: Ptr, _: u32, n: u32) -> i32 { SEEN.lock().unwrap().0 = n; 0 }
    unsafe extern "system" fn draw(_: Ptr, n: u32, s: Ptr, x: f32, y: f32) -> i32 {
        assert_eq!([x, y], [192.0; 2]);
        let px = unsafe { lent::<Surface>(s).and_then(|s| { let w: Option<Arc<Work>> = OPEN.with(|o| o.clone()); Some(points(&*w?, &s, [1600, 2240])) }) }.unwrap();
        let mut to = SEEN.lock().unwrap();
        (to.1, to.2) = (n, px);
        0
    }
    fn it<T>(o: &'static &'static T) -> Ptr { (&raw const *o).cast_mut().cast() }
    /// It looks at the pages, takes another paper, looks again and prints; the printer makes a file.
    #[test]
    fn the_print_window_gets_the_pages_for_its_paper() {
        rt::pool();
        let (mut p, mut out) = (null_mut(), null_mut());
        unsafe {
            assert_eq!((SOURCE.ask)(it(&SOURCE), &Id(0xa96bb1db, 0x172e, 0x4667, [0x82, 0xb5, 0xad, 0x97, 0xa2, 0x52, 0x31, 0x8f]), &mut p), 0);
            assert!(p == it(&PAGES) && (PAGES.look)(p, it(&WAYS), &mut out) == 0 && out == it(&SHEETS), "it asks for the pages");
            assert_eq!((SHEETS.lay)(out, 1, it(&OPTIONS)), 0);
            let many = SEEN.lock().unwrap().0;
            assert_eq!((SHEETS.page)(out, u32::MAX, 800.0, 1120.0), 0);
            let (n, first) = { let s = SEEN.lock().unwrap(); (s.1, s.2.clone()) };
            assert!(n == 1 && (3..9).contains(&many), "{many} pages, and it sees the page {n}");
            // the top of the first page is that of a short one
            let top = 1600 * 1100;
            assert!(apart(&first[..top], &screen(2)[..top], 1600) < 5, "it sees another page");
            assert_eq!((SHEETS.page)(out, 2, 800.0, 1120.0), 0);
            assert!(apart(&first, &SEEN.lock().unwrap().2, 1600) > 1000, "every page is the first");
            assert!((SHEETS.page)(out, many + 1, 800.0, 1120.0) < 0 && (SHEETS.page)(out, 0, 800.0, 1120.0) < 0, "there are pages that are not there");
            *CHOSEN.lock().unwrap() = [1120.0, 800.0];
            assert_eq!((SHEETS.lay)(out, 1, it(&OPTIONS)), 0);
            let lying = SEEN.lock().unwrap().0;
            assert!(lying > many, "{lying} pages of a paper that lies, and {many} of one that stands");
            let made = printed(|t| (PAGES.print)(p, it(&OPTIONS), t));
            let Some(made) = made else { return std::println!("this Windows has no printer that makes files: nothing was printed") };
            let count = |what: &str| made.windows(what.len()).filter(|w| *w == what.as_bytes()).count();
            assert_eq!(count("/MediaBox [ 0.0 0.0 840.0 600.0 ]"), lying as usize, "so many pages as large as the paper");
            // and letters stay letters
            assert!(count("/BaseFont") > 0 && made.len() < 200_000, "{} bytes, and {} fonts", made.len(), count("/BaseFont"));
        }
    }
    /// What comes out of the printer of Windows that makes files; `None`: there is none.
    fn printed(f: impl FnOnce(Ptr) -> i32) -> Option<Vec<u8>> {
        unsafe {
            let made: unsafe extern "system" fn(*const u8, u32) -> Ptr = transmute(find("shlwapi.dll", c"SHCreateMemStream")?);
            let s = Bytes::got(made(core::ptr::null(), 0))?;
            let wide = |s: &str| s.encode_utf16().chain([0]).collect::<Vec<u16>>();
            let f_ = rt::create::<Factory>(&Id(0x348ef17d, 0x6c81, 0x4982, [0x92, 0xb4, 0xee, 0x18, 0x8a, 0x43, 0x86, 0x7a]))?;
            let to = f_.of(At(wide("Microsoft Print to PDF").as_mut_ptr()), At(wide("carb").as_mut_ptr()), At(s.obj().raw().cast()), At(null_mut()))?;
            assert_eq!(f(to.obj().raw()), 0, "it does not print");
            drop(to);
            let mut all = vec![0; 1 << 20];
            for _ in 0..200 {
                let mut n = 0;
                s.seek(0, 0)?;
                s.read(At(all.as_mut_ptr()), all.len() as u32, At(&mut n));
                if all[..n as usize].trim_ascii_end().ends_with(b"%%EOF") { all.truncate(n as usize); return Some(all) }
                std::thread::sleep(std::time::Duration::from_millis(50))
            }
            panic!("the printer never ends")
        }
    }
}
