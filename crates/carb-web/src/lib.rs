//! The browser shell. One window per page, so its state is one cell the page reaches only through these exports.
//!
//! What a part takes from here is told; all else is for the shell, and may change. In its `web.js` it has: `asks.NAME`, what `ask` calls;
//! `x`, all that Rust exports; `load(bytes)`, which hands bytes over to `told` or `brought`; `news()`, something has come.
#![no_std]
#![cfg(target_arch = "wasm32")]
extern crate alloc;
use alloc::{boxed::Box, string::String, vec::Vec};
use carb::{Env, Grow, Hold, Key, Live, Out, Rect, Touch};
use carb_store::Start;
use core::{alloc::{GlobalAlloc, Layout}, arch::wasm32::{memory_grow, memory_size, unreachable}, cell::UnsafeCell, ptr::null_mut};

/// The one line of an app: `main!(start)`, where `start` makes the app: see `carb::store::Start`.
#[macro_export]
macro_rules! main { ($start:path) => {
    #[unsafe(no_mangle)]
    extern "C" fn open(n: i32) { $crate::open($start, n) }
} }

/// What a part of the system shows to its script.
#[macro_export]
macro_rules! exports { ($(fn $name:ident($($a:ident: $t:ty),*) $(-> $r:ty)? $body:block)*) => { $(#[unsafe(no_mangle)] extern "C" fn $name($($a: $t),*) $(-> $r)? $body)* } }

/// Blocks of 16 B, 32 B, 64 B… each size with its own free list; the memory only grows.
struct Heap(UnsafeCell<([*mut u8; 32], usize)>);
// SAFETY: a wasm module without threads has one caller at a time.
unsafe impl Sync for Heap {}
fn class(l: Layout) -> (usize, usize) { let n = l.size().max(l.align()).max(16).next_power_of_two(); (n.trailing_zeros() as usize & 31, n) }
/// Nobody has a block at 0. It is said where whoever asks can see it, and so the taking itself is another function: the "out of memory"
/// of std, which can panic, falls away then, also in an app that is built for speed.
#[inline(always)] fn there(p: *mut u8) -> *mut u8 { if p.is_null() { unreachable() } p }
impl Heap {
    #[inline(never)]
    unsafe fn take(&self, l: Layout) -> *mut u8 {
        let ((c, n), (free, top)) = (class(l), unsafe { &mut *self.0.get() });
        let p = free[c];
        if !p.is_null() { free[c] = unsafe { *(p as *mut *mut u8) }; return p }
        if *top == 0 { *top = memory_size(0) << 16 }
        let (at, have) = ((*top + 15) & !15, memory_size(0) << 16);
        // past the end of all there can be it would begin again at the bottom, where everything else lies
        let Some(to) = at.checked_add(n) else { unreachable() };
        if to > have && memory_grow(0, (to - have).div_ceil(1 << 16)) == usize::MAX { unreachable() }
        *top = to;
        at as *mut u8
    }
    #[inline(never)]
    unsafe fn moved(&self, p: *mut u8, l: Layout, n: usize) -> *mut u8 {
        let to = unsafe { Layout::from_size_align_unchecked(n, l.align()) };
        if class(l).0 == class(to).0 { return p }
        let q = unsafe { self.take(to) };
        unsafe { core::ptr::copy_nonoverlapping(p, q, l.size().min(n)); self.dealloc(p, l) };
        q
    }
}
// SAFETY: a block is handed out once: it leaves the list, or lies past `top`, which only grows.
unsafe impl GlobalAlloc for Heap {
    #[inline] unsafe fn alloc(&self, l: Layout) -> *mut u8 { there(unsafe { self.take(l) }) }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        let ((c, _), (free, _)) = (class(l), unsafe { &mut *self.0.get() });
        unsafe { *(p as *mut *mut u8) = free[c] };
        free[c] = p;
    }
    #[inline] unsafe fn realloc(&self, p: *mut u8, l: Layout, n: usize) -> *mut u8 { there(unsafe { self.moved(p, l, n) }) }
}
#[global_allocator] static HEAP: Heap = Heap(UnsafeCell::new(([null_mut(); 32], 0)));
// Nobody defines it: code that can panic does not link.
unsafe extern "C" { fn a_panic_can_be_reached_from_here() -> !; }
#[panic_handler] fn panic(_: &core::panic::PanicInfo<'_>) -> ! { unsafe { a_panic_can_be_reached_from_here() } }

/// What is said to a script: a number or a text. There it is a text, both ways.
#[derive(Clone, Copy)]
pub enum Word<'a> { N(u32), S(&'a str) }
/// Words with a zero between them, and bytes.
type Ask = (String, Vec<u8>);
/// Those to come, how many of them are over, the one that goes on, and where its two halves lie.
struct Asks(UnsafeCell<(Vec<Ask>, usize, Ask, [usize; 4])>);
// SAFETY: as `Heap`; no call here makes another one.
unsafe impl Sync for Asks {}
static ASKS: Asks = Asks(UnsafeCell::new((Vec::new(), 0, (String::new(), Vec::new()), [0; 4])));
/// What a part tells its script: `ask("buzz", &[N(200), N(100)])` comes to `asks.buzz = ([a, b]) => { … }`, once whatever goes on now
/// is over. So nobody has to look whether there is something to do.
pub fn ask(part: &str, words: &[Word<'_>]) { give(part, words, Vec::new()) }
/// The same, with bytes that are the script's from now on: `asks.buzz = ([a, b], bytes) => { … }`.
pub fn give(part: &str, words: &[Word<'_>], bytes: Vec<u8>) {
    let mut s = String::new();
    s.add(part);
    // nothing of a word is taken for the end of it
    for w in words { s.add('\0'); match w { Word::N(n) => { Out(&mut s).num(*n); } Word::S(w) => for w in w.split('\0') { s.add(w); } } }
    unsafe { &mut *ASKS.0.get() }.0.add((s, bytes));
}
/// The next one: where its words are, how many bytes of them, and the same of its bytes; null: there is none.
#[unsafe(no_mangle)] extern "C" fn asks() -> *const [usize; 4] {
    let (all, i, now, at) = unsafe { &mut *ASKS.0.get() };
    let Some(next) = all.get_mut(*i) else { (*all, *i, *now) = (Vec::new(), 0, Ask::default()); return core::ptr::null() };
    (*now, *i) = (core::mem::take(next), *i + 1);
    *at = [now.0.as_ptr().addr(), now.0.len(), now.1.as_ptr().addr(), now.1.len()];
    at
}
/// What the script has put at `load`, as words with a zero between them.
pub fn told() -> String { String::from_utf8(brought()).unwrap_or_default() }

#[allow(dead_code, reason = "an app that writes nothing, or keeps nothing, has no use for the last three")]
struct Page { live: Box<dyn Live>, wake: u32, /** what of the window is new */ parts: Vec<Rect>, place: [i32; 4], px: Vec<u32>, text: Vec<u16>, stands: [i32; 9], /** a job on its way to the disk */ job: Vec<u8> }
struct Cell(UnsafeCell<Option<Page>>);
// SAFETY: as `Heap`.
unsafe impl Sync for Cell {}
static PAGE: Cell = Cell(UnsafeCell::new(None));
/// What the page brings in from the disk, and the milliseconds since 1970 it knows, those of the whole world and those of the person.
struct Outside(UnsafeCell<(Vec<u8>, [u64; 2])>);
// SAFETY: as `Heap`.
unsafe impl Sync for Outside {}
static OUTSIDE: Outside = Outside(UnsafeCell::new((Vec::new(), [0; 2])));
fn wall() -> u64 { unsafe { (*OUTSIDE.0.get()).1[0] } }
fn here() -> u64 { unsafe { (*OUTSIDE.0.get()).1[1] } }
/// What the script has put at `load`; a part's too: `load(bytes)` there, and an export of the part right after it.
pub fn brought() -> Vec<u8> { unsafe { core::mem::take(&mut (*OUTSIDE.0.get()).0) } }
/// `n`: bytes at `load`, -1 if they cannot be read.
#[doc(hidden)] pub fn open<H, S: Start<H>>(start: S, n: i32) {
    // the check of the pictures has no clock: the same moment for ever
    if cfg!(feature = "proof") { clock(1099511627776.0, 0.0) } else { carb::clock(here) }
    let live = start.window(|| (n >= 0).then(brought), wall);
    unsafe { *PAGE.0.get() = Some(Page { live, wake: u32::MAX, parts: Vec::new(), place: [0; 4], px: Vec::new(), text: Vec::new(), stands: [0; 9], job: Vec::new() }) }
}
/// Room for `n` bytes that come before `open` or `heard`.
#[unsafe(no_mangle)] extern "C" fn load(n: usize) -> *mut u8 {
    let mut b = carb::bytes(n);
    let p = b.as_mut_ptr();
    unsafe { (*OUTSIDE.0.get()).0 = b };
    p
}
#[unsafe(no_mangle)] extern "C" fn clock(ms: f64, here: f64) { unsafe { (*OUTSIDE.0.get()).1 = [ms as u64, here as u64] } }
/// A part of the system has something new, or the time has come that `wake` said.
#[unsafe(no_mangle)] extern "C" fn news() { with(|p| p.live.news()) }
/// Whether anybody sees the page.
#[unsafe(no_mangle)] extern "C" fn seen(is: i32) { carb::seen(is != 0) }
/// After `frame`: in so many milliseconds the app wants to look again, though nothing happens; -1: it does not.
#[unsafe(no_mangle)] extern "C" fn wake() -> i32 { with(|p| i32::try_from(p.wake).unwrap_or(-1)) }
carb::keeps! {
/// What is to be written down now: its length times two, plus one if it takes the place of everything; -1: nothing.
#[unsafe(no_mangle)] extern "C" fn job() -> i32 { with(|p| p.live.job().map_or(-1, |j| { p.job = j.bytes; (p.job.len() as i32) << 1 | j.whole as i32 })) }
#[unsafe(no_mangle)] extern "C" fn bytes() -> *const u8 { with(|p| p.job.as_ptr()) }
#[unsafe(no_mangle)] extern "C" fn saved(ok: i32) { with(|p| { p.job = Vec::new(); p.live.saved(ok != 0) }) }
/// Another tab has written what is at `load` now.
#[unsafe(no_mangle)] extern "C" fn heard(whole: i32) { with(|p| p.live.heard(&carb::Job { whole: whole != 0, bytes: brought() })) }
}
fn with<T>(f: impl FnOnce(&mut Page) -> T) -> T {
    // SAFETY: no export calls another one, and the page has no way to enter during a call: the module imports nothing.
    match unsafe { &mut *PAGE.0.get() } { Some(p) => f(p), None => unreachable() }
}
#[unsafe(no_mangle)] extern "C" fn size(w: i32, h: i32, dp: i32, sp: i32, dark: i32, still: i32, top: i32, right: i32, bottom: i32, left: i32) {
    let unit = |v: i32| v.max(64).min(4096) as u16;
    with(|p| p.live.resize(Env { w, h, dp: unit(dp), sp: unit(sp), dark: dark != 0, still: still != 0, safe: [top, right, bottom, left], ..Env::EMPTY }))
}
/// 0 down, 1 up, 2 move, 3 taken away; of a mouse 4 down, 5 down with `Shift`, 6 its other button.
#[unsafe(no_mangle)] extern "C" fn touch(kind: i32, id: i32, x: i32, y: i32, now: u32) {
    let t = match kind { 0 => Touch::Down, 1 => Touch::Up, 2 => Touch::Move, 4 | 5 => Touch::Press(kind == 5), 6 => Touch::Menu, _ => Touch::Cancel };
    with(|p| p.live.touch(t, id, x, y, now));
}
#[unsafe(no_mangle)] extern "C" fn mouse(inside: i32, x: i32, y: i32) { with(|p| p.live.mouse((inside != 0).then_some((x, y)))) }
#[unsafe(no_mangle)] extern "C" fn wheel(x: i32, y: i32, to: i32, by: i32, zooms: i32) -> i32 { with(|p| p.live.wheel(x, y, (to, by), zooms != 0)) as i32 }
/// `k`: the place of the key in this row, -1 for a character. `held`: 1 `Shift`, 2 the key of commands.
#[unsafe(no_mangle)] extern "C" fn key(k: usize, c: u32, held: i32) -> i32 {
    const ROW: [Key; 12] = [Key::Enter, Key::Back, Key::Erase, Key::Delete, Key::Left, Key::Right, Key::Up, Key::Down, Key::Home, Key::End, Key::PageUp, Key::PageDown];
    let Some(k) = ROW.get(k).copied().or_else(|| carb::letter(char::from_u32(c)?)) else { return 0 };
    with(|p| p.live.key(k, Hold { shift: held & 1 != 0, ctrl: held & 2 != 0 })) as i32
}
/// Paints what changed: so many parts of the window, times two, plus one if something still moves.
#[unsafe(no_mangle)] extern "C" fn frame(now: u32) -> usize {
    with(|p| {
        let f = p.live.frame(now);
        p.wake = f.wake;
        p.parts.clear();
        // not all of a large window at once: the memory of a page never becomes smaller
        let (r, mut y) = (f.changed, f.changed.y);
        while y < r.bottom() { let part = Rect { y, h: (r.bottom() - y).min(128), ..r }; p.parts.add(part); y += part.h }
        p.parts.len() * 2 | f.again as usize
    })
}
/// The pixels of part `i`; where it lies is at `place()`: x, y, w, h.
#[unsafe(no_mangle)] extern "C" fn part(i: usize) -> *const u32 { with(|p| { if let Some(r) = p.parts.get(i) { p.place = [r.x, r.y, r.w, r.h]; p.px = p.live.picture().part(*r) } p.px.as_ptr() }) }
#[unsafe(no_mangle)] extern "C" fn place() -> *const i32 { with(|p| p.place.as_ptr()) }
#[unsafe(no_mangle)] extern "C" fn dark() -> i32 { with(|p| p.live.is_dark()) as i32 }
#[unsafe(no_mangle)] extern "C" fn knocks() -> i32 { with(|p| p.live.knocks()) as i32 }
/// What the mouse is over: see `Live::over`.
#[unsafe(no_mangle)] extern "C" fn over() -> i32 { with(|p| p.live.over()) as i32 }
carb::writes! {
/// The text being written, in UTF-16 at `letters()`; -1: nothing is being written.
#[unsafe(no_mangle)] extern "C" fn text() -> i32 {
    with(|p| {
        let Some(w) = p.live.writes() else { return -1 };
        let [from, at, a, b] = w.at.map(|v| v as i32);
        p.stands = [from, at, a, b, w.cursor.x, w.cursor.y, w.cursor.h, w.field as i32, w.sends as i32];
        put(&mut p.text, w.text)
    })
}
fn put(to: &mut Vec<u16>, t: &str) -> i32 { to.clear(); for u in t.encode_utf16() { to.add(u); } to.len() as i32 }
/// After `text`: as `Writes::at`, then the cursor's x, y and height, which field it is, and whether Enter sends.
#[unsafe(no_mangle)] extern "C" fn stands() -> *const i32 { with(|p| p.stands.as_ptr()) }
/// The person wants the keyboard back.
#[unsafe(no_mangle)] extern "C" fn calls() -> i32 { with(|p| p.live.calls()) as i32 }
/// For the clipboard: how much is at `letters`; -1: nothing, -2: what the clipboard has is wanted.
#[unsafe(no_mangle)] extern "C" fn clip() -> i32 { with(|p| match p.live.clip() { Some(carb::Clip::Take(t)) => put(&mut p.text, &t), Some(carb::Clip::Give) => -2, None => -1 }) }
#[unsafe(no_mangle)] extern "C" fn letters(room: usize) -> *mut u16 { with(|p| { let more = room.saturating_sub(p.text.len()); carb::fill(&mut p.text, core::iter::repeat_n(0, more)); p.text.as_mut_ptr() }) }
fn letters_of(p: &Page, n: usize) -> String { carb::utf16(&mut p.text.iter().take(n).copied()) }
/// The page's own field has these `n` letters now, its selection and what is composed.
#[unsafe(no_mangle)] extern "C" fn write(n: usize, from: usize, at: usize, a: usize, b: usize) { with(|p| { let s = letters_of(p, n); p.live.told(&s, [from, at, a, b]) }) }
#[unsafe(no_mangle)] extern "C" fn paste(n: usize) { with(|p| { let s = letters_of(p, n); p.live.paste(&s) }) }
}
/// To compare pictures: the page asks for the number instead of showing the app.
#[cfg(feature = "proof")]
#[unsafe(no_mangle)] extern "C" fn proof() -> u64 { with(|p| carb::proof::play(&mut *p.live)) }
