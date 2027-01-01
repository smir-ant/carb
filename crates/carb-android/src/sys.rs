//! All the unsafe of the shell: memory, the window's surface, and the table of native methods.
use crate::{disk, java::{Env, JString, JSurface, Java, Method, P, VERSION, sig}, shell::Shell};
use alloc::{boxed::Box, vec::Vec};
use carb::{Grow, Live, Mark, Past, Rect, Screen};
use carb_store::Start;
use core::{alloc::{GlobalAlloc, Layout}, cell::UnsafeCell, ffi::c_void, ptr::{NonNull, null_mut}};

#[repr(C)] struct Buffer { w: i32, h: i32, stride: i32, format: i32, bits: *mut u32, _r: [u32; 6] }
#[link(name = "android")] unsafe extern "C" {
    fn ANativeWindow_fromSurface(env: P, s: P) -> P;
    fn ANativeWindow_release(w: P);
    fn ANativeWindow_setBuffersGeometry(w: P, width: i32, height: i32, format: i32) -> i32;
    fn ANativeWindow_lock(w: P, b: *mut Buffer, dirty: P) -> i32;
    fn ANativeWindow_unlockAndPost(w: P) -> i32;
}
#[link(name = "nativewindow")] unsafe extern "C" { fn ANativeWindow_tryAllocateBuffers(w: P); }
#[link(name = "c")] unsafe extern "C" {
    fn malloc(n: usize) -> *mut u8;
    fn free(p: *mut u8);
    fn realloc(p: *mut u8, n: usize) -> *mut u8;
    fn android_set_abort_message(m: *const u8);
    safe fn abort() -> !;
    safe fn pthread_self() -> usize;
    /// Nobody defines it: code that can panic does not link, and the linker names the function that calls this one.
    fn a_panic_can_be_reached_from_here() -> !;
}
#[panic_handler] fn panic(_: &core::panic::PanicInfo<'_>) -> ! { unsafe { a_panic_can_be_reached_from_here() } }

/// Ends the process; the system writes the message into its own crash record.
#[cold] pub(crate) fn stop(why: &'static core::ffi::CStr) -> ! { unsafe { android_set_abort_message(why.as_ptr().cast()) }; abort() }

struct Heap;
// SAFETY: the C allocator, which aligns to 16; a larger alignment does not compile (`alloc`).
unsafe impl GlobalAlloc for Heap {
    #[inline] unsafe fn alloc(&self, l: Layout) -> *mut u8 { if l.align() > 16 { stop(c"alignment") } Heap::or_stop(unsafe { malloc(l.size()) }) }
    unsafe fn dealloc(&self, p: *mut u8, _: Layout) { unsafe { free(p) } }
    unsafe fn realloc(&self, p: *mut u8, _: Layout, n: usize) -> *mut u8 { Heap::or_stop(unsafe { realloc(p, n) }) }
}
impl Heap { #[inline(always)] fn or_stop(p: *mut u8) -> *mut u8 { if p.is_null() { stop(c"out of memory") } p } }
#[global_allocator] static HEAP: Heap = Heap;

pub use disk::now;

/// One reference to the window's surface, given back when dropped, and whether it has all its buffers.
pub struct Surface(NonNull<c_void>, core::cell::Cell<bool>);
impl Drop for Surface { fn drop(&mut self) { unsafe { ANativeWindow_release(self.0.as_ptr()) } } }
impl Surface {
    fn of(env: &Env, s: JSurface) -> Option<Surface> {
        if s.0.is_null() { return None }
        // SAFETY: a live local reference of the class the signature names, on its own thread.
        let w = Surface(NonNull::new(unsafe { ANativeWindow_fromSurface(env.raw(), s.0) })?, core::cell::Cell::new(false));
        // RGBA: the same bytes as ours. Whether anything is seen through them says the window, not they
        (unsafe { ANativeWindow_setBuffersGeometry(w.0.as_ptr(), 0, 0, 1) } == 0).then_some(w)
    }
    /// Shows our picture, in which `part` is new. The system gets it whole: with a smaller part it would copy the rest itself,
    /// all of it for every blink of a caret, because it never forgets what was once new. So the buffer says what it misses.
    pub fn show(&self, s: &Screen, part: Rect, past: &mut Past) -> bool {
        let mut b = Buffer { w: 0, h: 0, stride: 0, format: 0, bits: null_mut(), _r: [0; 6] };
        // SAFETY: the window is alive; the locked buffer has `stride * h` pixels until it is posted, and `all` is inside.
        unsafe {
            if ANativeWindow_lock(self.0.as_ptr(), &mut b, null_mut()) != 0 { return false }
            let all = Rect::new(0, 0, b.w.min(b.stride), b.h);
            let mark = b.bits.cast::<Mark>();
            let has_mark = all.h > 0 && all.w >= size_of::<Mark>() as i32 / 4;
            let r = if has_mark { past.misses(&*mark, part, all) } else { all }.meet(s.window());
            for y in r.y..r.bottom() { s.row(y, r.x, core::slice::from_raw_parts_mut(b.bits.add(y as usize * b.stride as usize + r.x as usize), r.w as usize)) }
            if has_mark { past.mark(&mut *mark) }
            let shown = ANativeWindow_unlockAndPost(self.0.as_ptr()) == 0;
            // The system makes a buffer only when none is free, and one that is still on the screen counts as free: with two
            // of them every late frame then waits for the screen, and the next is late too. So all of them, after the first
            // picture (before it the system does not know that a processor will write them).
            if shown && !self.1.replace(true) { ANativeWindow_tryAllocateBuffers(self.0.as_ptr()) }
            shown
        }
    }
}

// ---- the shell and who may touch it -----------------------------------------------------------------------------------------
struct Cell(UnsafeCell<State>);
struct State { start: Option<fn() -> Box<dyn Live>>, thread: usize, busy: bool, shell: Option<Shell> }
// SAFETY: `enter` lets in only the thread that loaded the library, one call at a time.
unsafe impl Sync for Cell {}
static CELL: Cell = Cell(UnsafeCell::new(State { start: None, thread: 0, busy: false, shell: None }));
/// The one call that is inside now.
struct Inside(&'static mut Shell);
#[inline(never)]
fn enter() -> Inside {
    let s = CELL.0.get();
    // SAFETY: the thread is compared before anything else is read; `busy` refuses a second borrow.
    unsafe {
        if (*s).thread != pthread_self() { stop(c"called outside the main thread") }
        if core::mem::replace(&mut (*s).busy, true) { stop(c"called from inside a call") }
        let start = (*s).start;
        Inside((*s).shell.get_or_insert_with(|| match start { Some(f) => Shell::new(f()), None => stop(c"not loaded") }))
    }
}
// SAFETY: made by `enter` only, on the one thread, and the borrow ends here.
impl Drop for Inside { fn drop(&mut self) { unsafe { (*CELL.0.get()).busy = false } } }
fn with<T>(f: impl FnOnce(&mut Shell) -> T) -> T { f(enter().0) }
/// As `news`, but before this is over, for Java that waits for what comes of it: the answer is for `Main.did`.
pub fn news_now() -> i32 { with(|v| { v.news(); v.done() }) }
pub fn window<H, S: Start<H>>(start: S) -> Box<dyn Live> { carb::clock(disk::here); start.window(disk::all, disk::wall) }
/// What Java calls away from the window's thread. An app that keeps nothing has no such method, and nothing of `disk`.
pub type Saver = extern "system" fn(Env, P) -> i32;
extern "system" fn save(_: Env, _: P) -> i32 { disk::SLOT.save(disk::Disk::default()) as i32 }
pub const fn saver<H, S: Start<H>>(_: &S) -> Option<Saver> { if S::KEEPS { Some(save) } else { None } }

// ---- Java --------------------------------------------------------------------------------------------------------------------
crate::natives! { METHODS;
    window(env, s: JSurface, w: i32, h: i32) -> i32 { with(|v| { v.window(Surface::of(&env, s), w, h); v.later() }) }
    // what is only numbers: `Rust.java` has the same list
    on(_e, what: i32, a: i32, b: i32, c: i32, d: i32) -> i32 {
        // outside of the shell: a part that begins or ends may call back
        if what == 0 { carb::seen(a != 0); if a == 0 { return 0 } }
        with(|v| {
            match what {
                0 | 1 => v.news(),
                2 => v.env(a, b, c),
                3 | 4 => v.safe([a, b, c, d], what == 4),
                5 => return v.redraw(),
                6 => return v.frame(a as u32),
                7 => return v.at(a),
                8 => return v.key(a, b, c) as i32,
                9 => { v.mouse((a != 0).then_some((b, c))); return 0 }
                10 | 11 => { v.wheel(a, b, (c, d), what == 11); return 0 }
                16.. => { v.touch(what - 16, a, b, c, d as u32); return 0 }
                _ => {}
            }
            v.done()
        })
    }
    hears(env, what: i32, s: JString, from: i32, at: i32, a: i32, b: i32) -> () {
        let s = env.string(s);
        if what == 0 { let mut p = Vec::new(); p.add(s.as_bytes()); disk::SLOT.at(p); return }
        if carb::WRITES { with(|v| if what == 1 { v.write(s, [from, at, a, b]) } else { v.paste(&s) }) }
    }
}
carb::writes! { crate::natives! { WRITING; says(env, what: i32) -> JString { with(|v| env.java(if what == 0 { v.text() } else { v.copied() })) } } }
/// The machine the library was loaded into.
#[repr(transparent)] pub struct Vm(P);
impl Vm {
    /// Registers the methods. A name or a type that differs from the Java side is refused here: the app does not start.
    pub fn load(self, start: fn() -> Box<dyn Live>, save: Option<Saver>) -> i32 {
        let Some(env) = Env::load(self.0) else { return -1 };
        let class = env.class("carb/rt/Rust\0");
        if !env.natives(class, &METHODS.0) { return -1 }
        carb::writes! { if !env.natives(class, &WRITING.0) { return -1 } }
        if let Some(f) = save && !env.natives(class, &[Method::new("save\0", const { &sig(&[], <i32 as Java>::SIG) }, f as *const c_void)]) { return -1 }
        // SAFETY: `JNI_OnLoad` runs on the thread that loads the library, before any method can be called.
        unsafe {
            let s = &mut *CELL.0.get();
            (s.start, s.thread) = (Some(start), pthread_self());
        }
        VERSION
    }
}
