//! The window and the program itself, by calls of the system. No library of Rust or C is taken along.
#![allow(unsafe_code)]
use alloc::{string::String, vec::Vec};
use carb::{Grow, Hold, Key, Rect, Screen, Touch, gather};
use core::{alloc::{GlobalAlloc, Layout}, cell::RefCell, ffi::c_void, mem::transmute, ptr::{null, null_mut}, sync::atomic::{AtomicU32, Ordering::Relaxed}};

use carb_desk::{Button, Event, MOUSE};
pub type P = *mut c_void;
type Proc = unsafe extern "system" fn(Hwnd, u32, usize, isize) -> isize;
/// A window, as Windows itself has it: `HWND` in its calls.
#[repr(transparent)] #[derive(Clone, Copy)] pub struct Hwnd(P);
#[repr(C)] struct Class { size: u32, style: u32, proc: Proc, extra: [i32; 2], instance: P, icon: P, cursor: P, brush: P, menu: *const u16, name: *const u16, small: P }
#[repr(C)] #[derive(Clone, Copy)] struct Pt { x: i32, y: i32 }
#[repr(C)] #[derive(Clone, Copy)] struct Edges { l: i32, t: i32, r: i32, b: i32 }
#[repr(C)] struct Msg { w: Hwnd, m: u32, a: usize, b: isize, time: u32, at: Pt, _private: u32 }
#[repr(C)] struct Track { size: u32, flags: u32, w: Hwnd, hover: u32 }
#[repr(C)] struct Bitmap { size: u32, w: i32, h: i32, planes: u16, bits: u16, kind: u32, bytes: u32, per_metre: [i32; 2], used: u32, important: u32, masks: [u32; 3] }
#[link(name = "user32", kind = "raw-dylib")] unsafe extern "system" {
    fn RegisterClassExW(c: *const Class) -> u16;
    fn CreateWindowExW(ex: u32, class: *const u16, title: *const u16, style: u32, x: i32, y: i32, w: i32, h: i32, parent: P, menu: P, instance: P, p: P) -> Hwnd;
    fn DefWindowProcW(w: Hwnd, m: u32, a: usize, b: isize) -> isize;
    fn ShowWindow(w: Hwnd, how: i32) -> i32;
    safe fn GetMessageTime() -> i32;
    fn PeekMessageW(m: *mut Msg, w: P, from: u32, to: u32, how: u32) -> i32;
    fn TranslateMessage(m: *const Msg) -> i32;
    fn DispatchMessageW(m: *const Msg) -> isize;
    fn WaitMessage() -> i32;
    fn PostQuitMessage(code: i32);
    fn GetDC(w: Hwnd) -> P;
    fn ReleaseDC(w: Hwnd, dc: P) -> i32;
    fn ValidateRect(w: Hwnd, r: *const Edges) -> i32;
    fn SetProcessDpiAwarenessContext(c: isize) -> i32;
    fn GetDpiForWindow(w: Hwnd) -> u32;
    fn LoadCursorW(instance: P, name: usize) -> P;
    fn LoadIconW(instance: P, name: usize) -> P;
    fn TrackMouseEvent(t: *mut Track) -> i32;
    fn SetCapture(w: Hwnd) -> P;
    fn ReleaseCapture() -> i32;
    fn ScreenToClient(w: Hwnd, p: *mut Pt) -> i32;
    fn SetWindowPos(w: Hwnd, after: P, x: i32, y: i32, cx: i32, cy: i32, flags: u32) -> i32;
    fn SystemParametersInfoW(what: u32, a: u32, p: *mut i32, f: u32) -> i32;
    fn SetTimer(w: Hwnd, id: usize, ms: u32, f: P) -> usize;
    fn KillTimer(w: Hwnd, id: usize) -> i32;
    fn PostMessageW(w: Hwnd, m: u32, a: usize, b: isize) -> i32;
    fn SendMessageTimeoutW(w: Hwnd, m: u32, a: usize, b: *const c_void, how: u32, ms: u32, said: *mut usize) -> isize;
    fn FindWindowW(class: *const u16, title: *const u16) -> Hwnd;
    fn SetForegroundWindow(w: Hwnd) -> i32;
    fn IsIconic(w: Hwnd) -> i32;
    fn IsZoomed(w: Hwnd) -> i32;
    fn GetSystemMetricsForDpi(what: i32, dpi: u32) -> i32;
    fn GetSystemMenu(w: Hwnd, anew: i32) -> P;
    fn EnableMenuItem(m: P, what: u32, how: u32) -> i32;
    fn TrackPopupMenu(m: P, how: u32, x: i32, y: i32, _nothing: i32, w: Hwnd, r: *const Edges) -> i32;
    fn GetKeyState(k: i32) -> i16;
    fn SetCursor(c: P) -> P;
    fn OpenClipboard(w: Hwnd) -> i32;
    fn CloseClipboard() -> i32;
    fn EmptyClipboard() -> i32;
    fn GetClipboardData(kind: u32) -> P;
    fn SetClipboardData(kind: u32, h: P) -> P;
}
#[cfg(any(feature = "full", feature = "corner"))] type Was = carb::Last<[u32; 11]>;
#[cfg(any(feature = "full", feature = "corner"))] const NONE: Edges = Edges { l: 0, t: 0, r: 0, b: 0 };
#[cfg(any(feature = "full", feature = "corner"))] #[repr(C)] struct Monitor { size: u32, all: Edges, work: Edges, first: u32 }
#[cfg(any(feature = "full", feature = "corner"))] #[link(name = "user32", kind = "raw-dylib")] unsafe extern "system" {
    #[cfg(feature = "corner")] fn GetWindowRect(w: Hwnd, r: *mut Edges) -> i32;
    #[cfg(feature = "corner")] fn GetClientRect(w: Hwnd, r: *mut Edges) -> i32;
    fn GetWindowPlacement(w: Hwnd, p: *mut [u32; 11]) -> i32;
    fn SetWindowPlacement(w: Hwnd, p: *const [u32; 11]) -> i32;
    #[cfg(feature = "full")] fn GetWindowLongW(w: Hwnd, what: i32) -> i32;
    #[cfg(feature = "full")] fn SetWindowLongW(w: Hwnd, what: i32, to: i32) -> i32;
    fn MonitorFromWindow(w: Hwnd, or: u32) -> P;
    fn GetMonitorInfoW(m: P, i: *mut Monitor) -> i32;
}
/// The style of a window with a strip, edges and the three buttons.
const FRAME: u32 = 0x00cf_0000;
#[repr(C)] struct Taskbar { size: u32, w: Hwnd, message: u32, edge: u32, r: Edges, more: isize }
#[link(name = "shell32", kind = "raw-dylib")] unsafe extern "system" { fn SHAppBarMessage(m: u32, t: *mut Taskbar) -> usize; }
#[repr(C)] struct Form { style: u32, at: Pt, room: Edges }
#[link(name = "imm32", kind = "raw-dylib")] unsafe extern "system" {
    fn ImmGetContext(w: Hwnd) -> P;
    fn ImmReleaseContext(w: Hwnd, c: P) -> i32;
    fn ImmSetCompositionWindow(c: P, f: *const Form) -> i32;
}
#[link(name = "kernel32", kind = "raw-dylib")] unsafe extern "system" {
    safe fn SetDefaultDllDirectories(from: u32) -> i32;
    fn LoadLibraryExW(name: *const u16, file: P, how: u32) -> P;
    fn GetProcAddress(m: P, name: *const u8) -> P;
    fn GetModuleHandleW(name: *const u16) -> P;
    fn GetLocalTime(t: *mut [u16; 8]);
    fn SystemTimeToFileTime(t: *const [u16; 8], f: *mut [u32; 2]) -> i32;
    fn GetSystemTimeAsFileTime(f: *mut [u32; 2]);
    fn QueryPerformanceCounter(n: *mut i64) -> i32;
    fn QueryPerformanceFrequency(n: *mut i64) -> i32;
    safe fn Sleep(ms: u32);
    safe fn GetTickCount() -> u32;
    safe fn GetCurrentThreadId() -> u32;
    safe fn GetProcessHeap() -> P;
    fn HeapAlloc(heap: P, how: u32, n: usize) -> *mut u8;
    fn HeapReAlloc(heap: P, how: u32, p: *mut u8, n: usize) -> *mut u8;
    fn HeapFree(heap: P, how: u32, p: *mut u8) -> i32;
    safe fn ExitProcess(code: u32) -> !;
    fn GlobalAlloc(how: u32, n: usize) -> P;
    fn GlobalLock(h: P) -> *mut u16;
    fn GlobalUnlock(h: P) -> i32;
    fn GlobalSize(h: P) -> usize;
}
/// What `program!` needs.
pub fn end() -> ! { ExitProcess(0) }
/// Nobody defines it in what ships: code that can panic does not link.
#[cfg(not(debug_assertions))] pub fn hole() -> ! { unsafe extern "C" { fn a_panic_can_be_reached_from_here() -> !; } unsafe { a_panic_can_be_reached_from_here() } }
#[cfg(debug_assertions)] pub fn hole() -> ! { ExitProcess(3) }
pub struct Heap;
// SAFETY: the heap of the process, which aligns to 16; a larger alignment ends the program, and so does a lack of memory.
unsafe impl GlobalAlloc for Heap {
    #[inline] unsafe fn alloc(&self, l: Layout) -> *mut u8 { if l.align() > 16 { ExitProcess(4) } or_end(unsafe { HeapAlloc(GetProcessHeap(), 0, l.size()) }) }
    unsafe fn dealloc(&self, p: *mut u8, _: Layout) { unsafe { HeapFree(GetProcessHeap(), 0, p) }; }
    unsafe fn realloc(&self, p: *mut u8, _: Layout, n: usize) -> *mut u8 { or_end(unsafe { HeapReAlloc(GetProcessHeap(), 0, p, n) }) }
}
#[inline(always)] fn or_end(p: *mut u8) -> *mut u8 { if p.is_null() { ExitProcess(5) } p }
/// Libraries come from the folder of Windows only, also those that it takes itself later: else one that lies beside the
/// program, say among the downloads, would be in it. What the program names in its file (`link`) Windows looks for before
/// this, so there stand only those that it never looks for beside a program (`KnownDLLs`); all others go by `find`.
pub fn alone() { SetDefaultDllDirectories(0x800); }
/// A function in a library of the system: from its own folder only.
pub fn find(library: &str, name: &core::ffi::CStr) -> Option<P> { let l = wide(library); let f = unsafe { GetProcAddress(LoadLibraryExW(l.as_ptr(), null_mut(), 0x800), name.as_ptr().cast()) }; (!f.is_null()).then_some(f) }
/// All of an app's `main.rs`: `program!(app::run)`. The system starts it itself, and what the compiler expects of a C
/// library comes from the system as well. It stands in the program, not in the library: tests bring their own.
#[doc(hidden)]
#[macro_export]
macro_rules! program { ($run:path) => {
    #[unsafe(no_mangle)] extern "system" fn mainCRTStartup() -> ! { $crate::alone(); $run(); $crate::end() }
    #[global_allocator] static HEAP: $crate::Heap = $crate::Heap;
    #[panic_handler] fn panic(_: &core::panic::PanicInfo<'_>) -> ! { $crate::hole() }
    #[link(name = "ntdll", kind = "raw-dylib")] unsafe extern "C" {
        fn memcpy(to: *mut core::ffi::c_void, from: *const core::ffi::c_void, n: usize) -> *mut core::ffi::c_void;
        fn memmove(to: *mut core::ffi::c_void, from: *const core::ffi::c_void, n: usize) -> *mut core::ffi::c_void;
        fn memset(to: *mut core::ffi::c_void, b: i32, n: usize) -> *mut core::ffi::c_void;
        fn memcmp(a: *const core::ffi::c_void, b: *const core::ffi::c_void, n: usize) -> i32;
        fn strlen(s: *const core::ffi::c_char) -> usize;
        fn wcslen(s: *const u16) -> usize;
        fn __chkstk();
    }
    /// The compiler asks for it wherever numbers have a fraction.
    #[unsafe(no_mangle)] static _fltused: i32 = 0;
    /// Nothing unwinds here, so nobody calls it.
    #[unsafe(no_mangle)] extern "C" fn __CxxFrameHandler3() {}
} }
/// A value of the thread that set it: on any other it is not there.
pub struct Mine<T> { thread: AtomicU32, value: RefCell<Option<T>> }
// SAFETY: only the one thread gets past the number, which is written once.
unsafe impl<T> Sync for Mine<T> {}
impl<T> Mine<T> {
    pub const fn new() -> Mine<T> { Mine { thread: AtomicU32::new(0), value: RefCell::new(None) } }
    pub fn set(&self, v: T) { if self.thread.compare_exchange(0, GetCurrentThreadId(), Relaxed, Relaxed).is_ok() && let Ok(mut x) = self.value.try_borrow_mut() { *x = Some(v) } }
    /// `None` also while it is in use further up.
    pub fn with<R>(&self, f: impl FnOnce(&mut T) -> R) -> Option<R> {
        if self.thread.load(Relaxed) != GetCurrentThreadId() { return None }
        self.value.try_borrow_mut().ok()?.as_mut().map(f)
    }
}
/// Milliseconds that only go forward.
pub fn now() -> u32 {
    let (mut n, mut per) = (0, 0);
    // SAFETY: two numbers of our own.
    unsafe { QueryPerformanceCounter(&mut n); QueryPerformanceFrequency(&mut per) };
    (n as u64 / (per as u64 / 1000).max(1)) as u32
}
/// When it happened, what the system says now. It counts that in steps of 16 ms: what is no older is of this moment.
fn when() -> u32 { let old = GetTickCount().wrapping_sub(GetMessageTime() as u32); now().wrapping_sub(if old > 16 { old } else { 0 }) }
/// Tenths of a microsecond since 1601, in the two halves the system gives them in, as milliseconds since 1970.
fn since_1970(t: i64) -> u64 { (t as u64 / 10_000).saturating_sub(11_644_473_600_000) }
fn whole(f: [u32; 2]) -> i64 { f[0] as i64 | (f[1] as i64) << 32 }
pub fn moment() -> i64 { let mut f = [0; 2]; unsafe { GetSystemTimeAsFileTime(&mut f) }; whole(f) }
pub fn wall() -> u64 { since_1970(moment()) }
/// What the program was started with, and before that its file; with its end.
#[cfg(any(feature = "proof", feature = "parts"))]
pub fn line() -> &'static [u16] {
    #[link(name = "kernel32", kind = "raw-dylib")] unsafe extern "system" { safe fn GetCommandLineW() -> *const u16; }
    let (p, mut n) = (GetCommandLineW(), 0);
    // SAFETY: the system gives a string with its end, and it stays.
    unsafe { while *p.add(n) != 0 { n += 1 } core::slice::from_raw_parts(p, n + 1) }
}
/// Does it end with this word?
#[cfg(any(feature = "proof", feature = "parts"))]
pub fn asked(word: &str) -> bool { line().ends_with(&wide(word)) }
#[cfg(feature = "proof")] pub mod spoken {
    #[link(name = "kernel32", kind = "raw-dylib")] unsafe extern "system" {
        safe fn GetStdHandle(n: u32) -> super::P;
        fn WriteFile(f: super::P, from: *const u8, n: u32, put: *mut u32, later: super::P) -> i32;
    }
    pub fn say(b: &[u8]) { let mut n = 0; unsafe { WriteFile(GetStdHandle(-11i32 as u32), b.as_ptr(), b.len() as u32, &mut n, core::ptr::null_mut()) }; }
}
/// For the parts of the system an app may take.
#[cfg(feature = "parts")]
pub mod parts {
    use super::{Hwnd, NEWS, P, PERSON, PostMessageW, Relaxed, SystemTimeToFileTime, asked, halves, line, null, null_mut, registry, whole, wide};
    use crate::rt::Id;
    use carb::{Grow, Last, Once, utf16};
    use alloc::{boxed::Box, string::String, vec::Vec};
    use core::sync::atomic::{AtomicBool, AtomicPtr, AtomicU32, AtomicUsize};
    #[link(name = "user32", kind = "raw-dylib")] unsafe extern "system" {
        safe fn GetProcessWindowStation() -> P;
        fn GetUserObjectInformationW(o: P, what: i32, to: *mut [u32; 3], n: u32, need: *mut u32) -> i32;
        pub(super) fn IsWindowVisible(w: Hwnd) -> i32;
        fn SetWindowDisplayAffinity(w: Hwnd, how: u32) -> i32;
    }
    #[link(name = "kernel32", kind = "raw-dylib")] unsafe extern "system" {
        fn GetModuleFileNameW(m: P, to: *mut u16, n: u32) -> u32;
        fn GetCurrentDirectoryW(n: u32, to: *mut u16) -> u32;
        fn FileTimeToSystemTime(f: *const [u32; 2], t: *mut [u16; 8]) -> i32;
        fn TzSpecificLocalTimeToSystemTime(zone: P, t: *const [u16; 8], to: *mut [u16; 8]) -> i32;
        safe fn GetActiveProcessorCount(group: u16) -> u32;
        fn GlobalMemoryStatusEx(m: *mut [u64; 8]) -> i32;
        fn GetSystemPowerStatus(p: *mut [u8; 12]) -> i32;
        safe fn SetThreadExecutionState(what: u32) -> u32;
        fn GetUserPreferredUILanguages(how: u32, many: *mut u32, to: *mut u16, n: *mut u32) -> i32;
    }
    #[link(name = "advapi32", kind = "raw-dylib")] unsafe extern "system" { fn RegSetKeyValueW(root: isize, key: *const u16, name: *const u16, kind: u32, data: *const u16, size: u32) -> i32; fn RegDeleteKeyValueW(root: isize, key: *const u16, name: *const u16) -> i32; }
    #[link(name = "shell32", kind = "raw-dylib")] unsafe extern "system" { fn ShellExecuteW(w: P, how: *const u16, what: *const u16, with: *const u16, dir: *const u16, show: i32) -> P; }

    static WINDOW: AtomicPtr<core::ffi::c_void> = AtomicPtr::new(null_mut());
    static TOLD: AtomicUsize = AtomicUsize::new(0);
    /// Its name and its id.
    static APP: Once<([&'static str; 2], &'static carb::Art)> = Once::new();
    pub fn app() -> [&'static str; 2] { APP.get().map(|a| a.0).unwrap_or_default() }
    /// Its picture; the file of the program has it too, but not everything of the system looks there.
    pub fn picture() -> Option<&'static carb::Art> { APP.get().map(|a| a.1) }
    pub(crate) fn is(app: [&'static str; 2], icon: &'static carb::Art) { APP.set((app, icon)); told(word()) }
    pub(crate) fn opened(w: Hwnd) {
        WINDOW.store(w.0, Relaxed);
        // SAFETY: a window of ours, a name that lives for ever, and a function of the type that is called. Whoever is not told goes without.
        unsafe {
            if let Some(f) = super::find("wtsapi32.dll", c"WTSRegisterSessionNotification") { let f: unsafe extern "system" fn(Hwnd, u32) -> i32 = core::mem::transmute(f); f(w, 0); }
            RegisterPowerSettingNotification(w, &LIT, 0); SetWinEventHook(0x8017, 0x8018, null_mut(), cloaked, GetCurrentProcessId(), 0, 0);
        }
    }
    /// Why nobody can see our window, though it was not put away; 0: somebody can.
    pub(super) static DARK: AtomicU32 = AtomicU32::new(0);
    /// The machine is locked. The person sits at another one, or nobody does. The screen is off. Another desk of the person is in front, and ours is not.
    const LOCKED: u32 = 1;
    const FAR: u32 = 2;
    const OFF: u32 = 4;
    const CLOAKED: u32 = 8;
    fn dark(why: u32, is: bool) { let was = DARK.load(Relaxed); let now = if is { was | why } else { was & !why }; DARK.store(now, Relaxed); if now != was { news() } }
    /// The screen this person has before them: 0, it is off.
    static LIT: Id = Id(0x2b84c20e, 0xad23, 0x4ddf, [0x93, 0xdb, 0x05, 0xff, 0xbd, 0x7e, 0xfc, 0xa5]);
    #[link(name = "user32", kind = "raw-dylib")] unsafe extern "system" {
        fn RegisterPowerSettingNotification(w: Hwnd, what: *const Id, how: u32) -> P;
        fn SetWinEventHook(from: u32, to: u32, m: P, f: unsafe extern "system" fn(P, u32, Hwnd, i32, i32, u32, u32), process: u32, thread: u32, how: u32) -> P;
    }
    #[link(name = "kernel32", kind = "raw-dylib")] unsafe extern "system" { safe fn GetCurrentProcessId() -> u32; }
    unsafe extern "system" fn cloaked(_: P, e: u32, w: Hwnd, of: i32, _: i32, _: u32, _: u32) { if of == 0 && w.0 == window().0 { dark(CLOAKED, e == 0x8017) } }
    /// The window of the app; null before there is one.
    pub fn window() -> Hwnd { Hwnd(WINDOW.load(Relaxed)) }
    /// A part has something new, on whatever thread.
    pub fn news() { unsafe { PostMessageW(window(), NEWS, 0, 0) }; }
    /// The same, and the app has looked at it when this is over; also when the thread of the window itself says it. `false`: it
    /// does not answer.
    pub fn news_now() -> bool { window().says(NEWS, 0, null()) }
    static TURN: carb_desk::Turn = carb_desk::Turn::new();
    /// Does it away from the window, after all that was given before it; the program does not end before. Objects of the system
    /// live there too.
    pub fn turn(f: impl FnOnce() + Send + 'static) { TURN.add(Box::new(f), crate::rt::aside) }
    /// A part that hears what the system says to the window, before the window itself does. `Some`: that is the answer to it.
    /// What a message brings is there only until then.
    pub type Ear = carb_desk::Ear<fn(Hwnd, u32, usize, isize) -> Option<isize>>;
    static EARS: Once<&'static Ear> = Once::new();
    /// From now on; the window is still to come where an app starts.
    pub fn ear(e: &'static Ear) { e.joins(&EARS) }
    /// The person closes the window, and it is only put away: the program goes on. Whoever says so has to bring it back.
    static STAYS: AtomicBool = AtomicBool::new(false);
    pub fn stays(on: bool) { STAYS.store(on, Relaxed) }
    /// Put away by that. It is what the system says when it happens: at a desk that nobody sees it calls every window unseen.
    pub(super) static HIDDEN: AtomicBool = AtomicBool::new(false);
    /// The program begins without a window, for nobody has asked for one: it was started with the person's desk. The sign that
    /// brings the window has to come.
    pub(crate) fn begins_away() -> bool { let is = asked(AWAY) && STAYS.load(Relaxed); HIDDEN.store(is, Relaxed); is }
    #[doc(hidden)] impl Hwnd {
        /// As if the person closed it.
        pub fn closes(self) { unsafe { PostMessageW(self, 0x10, 0, 0) }; }
    }
    pub(super) fn heard(w: Hwnd, m: u32, a: usize, b: isize) -> Option<isize> {
        if m == 0x18 { HIDDEN.store(a == 0, Relaxed) }
        match (m, a) {
            (0x02b1, 7 | 8) => dark(LOCKED, a == 7),
            (0x02b1, 1..=4) => dark(FAR, a % 2 == 0),
            // SAFETY: with this message comes which setting it is, how long it is, and the setting. We asked for one.
            (0x0218, 0x8013) if b != 0 => dark(OFF, unsafe { *(b as *const u32).add(5) } == 0),
            _ => {}
        }
        if m == 0x10 && STAYS.load(Relaxed) { unsafe { super::ShowWindow(w, 0) }; return Some(0) }
        if m == NEWS && let Some(a) = GOES.take() { let a = wide(&a); unsafe { ShellExecuteW(null_mut(), null(), a.as_ptr(), null(), null(), 5) }; }
        Ear::each(&EARS, |f| f(w, m, a, b))
    }
    pub(super) fn told(word: usize) { if word > 0 { TOLD.store(word, Relaxed) } }
    /// What stands before the number an app is opened with: in an address the system knows it by (`id:key:7`), and in a word of
    /// its own (`*7`), for no file can be called so.
    pub const ADDRESS: u8 = b':';
    pub const WORD: u8 = b'*';
    /// The number the app was opened with after this sign, now or before; said once.
    pub fn opened_with(sign: u8) -> Option<u32> {
        let t = TOLD.load(Relaxed);
        if t >> 32 != sign as usize { return None }
        TOLD.store(0, Relaxed);
        (t as u32).checked_sub(1)
    }
    /// The last word there, for a program that is to begin without a window.
    pub const AWAY: &str = " away";
    /// That number plus one, and above it the sign; 0: the program was started without.
    pub(super) fn word() -> usize { said(line(), key(false)) }
    /// Any page in a browser can open an address of the app. So one counts only with a number that nobody else knows.
    fn said(line: &[u16], key: u32) -> usize {
        let end = if line.first() == Some(&(b'"' as u16)) { b'"' } else { b' ' } as u16;
        let (mut before, mut n, mut sign) = (0, 0u32, 0);
        for (i, c) in line.iter().skip(1).skip_while(|c| **c != end).filter(|c| !matches!(**c, 0 | 0x20 | 0x22)).enumerate() {
            if i == 0 && *c == WORD as u16 { sign = WORD }
            else if *c == ADDRESS as u16 { (before, n, sign) = (n, 0, ADDRESS) }
            else if let d @ 0..10 = (*c as u32).wrapping_sub(b'0' as u32) { n = n.wrapping_mul(10).wrapping_add(d) }
            else { (n, sign) = (0, 0) }
        }
        if sign == WORD || sign == ADDRESS && key != 0 && before == key { (sign as usize) << 32 | n.wrapping_add(1) as usize } else { 0 }
    }
    /// That number: it stands where the system knows the address, and only this person and the system read there. `new`: there is one from now on.
    pub fn key(new: bool) -> u32 {
        let (at, name, mut n) = (carb::one(&["Software\\Classes\\", app()[1]]), "key", [0]);
        if registry(PERSON, &at, name, 0x10, &mut n).is_some() && n != [0] { return n[0] }
        n = [0];
        // SAFETY: a function that is this, strings with their ends, and four bytes where four are said.
        unsafe {
            if new && let Some(f) = super::find("bcryptprimitives.dll", c"ProcessPrng") && super::transmute::<P, unsafe extern "system" fn(*mut u32, usize) -> i32>(f)(n.as_mut_ptr(), 4) != 0 {
                n[0] |= 1;
                RegSetKeyValueW(PERSON, wide(&at).as_ptr(), wide(name).as_ptr(), 4, n.as_ptr().cast(), 4);
            }
        }
        n[0]
    }
    #[repr(C)] struct Letter { what: usize, n: u32, p: *const u16 }
    /// What this one was started with goes to the one that is there: "carb", with where it stood and its command line, each
    /// with its end. An `Ear` hears it (0x4a).
    pub(super) fn tell(w: Hwnd) {
        let mut all = Vec::new();
        // SAFETY: room of the length that is said.
        unsafe {
            carb::fill(&mut all, core::iter::repeat_n(0, GetCurrentDirectoryW(0, null_mut()) as usize));
            GetCurrentDirectoryW(all.len() as u32, all.as_mut_ptr());
        }
        for c in line() { all.add(*c); }
        let l = Letter { what: 0x6272_6163, n: all.len() as u32 * 2, p: all.as_ptr() };
        w.says(0x4a, 0, (&raw const l).cast());
    }
    /// Another one of us was started, and has ended again: where it stood and its command line, each with its end. For an `Ear`,
    /// which lets others hear it too.
    pub fn other(m: u32, b: isize) -> Option<[Vec<u16>; 2]> {
        if m != 0x4a { return None }
        // SAFETY: the system has copied it for us, and it is there until we answer.
        let all = unsafe {
            let l = (b as *const Letter).as_ref()?;
            if l.what != 0x6272_6163 || l.p.is_null() || !l.p.is_aligned() { return None }
            core::slice::from_raw_parts(l.p, l.n as usize / 2)
        };
        let mut each = all.split(|c| *c == 0).map(|s| carb::gather(s.iter().copied().chain([0])));
        Some([each.next()?, each.next()?])
    }
    /// The file of the program.
    pub fn exe() -> String {
        let mut b = [0; 1 << 10];
        // SAFETY: into an array of that size.
        let n = unsafe { GetModuleFileNameW(null_mut(), b.as_mut_ptr(), b.len() as u32) } as usize;
        utf16(&mut b.iter().take(n).copied())
    }
    /// Writes into what the system knows of this person's programs. SAFETY of both: strings with their ends.
    pub fn register(key: &str, name: &str, value: &str) { let (k, n, v) = (wide(key), wide(name), wide(value)); unsafe { RegSetKeyValueW(PERSON, k.as_ptr(), n.as_ptr(), 1, v.as_ptr(), v.len() as u32 * 2) }; }
    /// Addresses that begin with this word open the program.
    pub fn answers(word: &str) {
        register(&carb::one(&["Software\\Classes\\", word]), "URL Protocol", "");
        register(&carb::one(&["Software\\Classes\\", word, "\\shell\\open\\command"]), "", &carb::one(&["\"", &exe(), "\" \"%1\""]));
    }
    pub fn forget(key: &str, name: &str) { let (k, n) = (wide(key), wide(name)); unsafe { RegDeleteKeyValueW(PERSON, k.as_ptr(), n.as_ptr()) }; }
    /// What stands there, whatever kind it is; `None`: nothing, or more than any path is long.
    pub fn registered(key: &str, name: &str) -> Option<Vec<u16>> {
        let mut b = [0; 300];
        let n = registry(PERSON, key, name, 0xffff, &mut b)?;
        Some(carb::gather(halves(&b).take(n / 2)))
    }
    /// For a test: whatever this process writes about the person's programs, and reads of it, is in a place of its own, which is
    /// gone with this. Nothing of the person is touched.
    #[cfg(feature = "proof")]
    pub struct Apart(Vec<u16>);
    #[cfg(feature = "proof")]
    const _: () = {
        #[link(name = "advapi32", kind = "raw-dylib")] unsafe extern "system" {
            fn RegCreateKeyExW(root: isize, key: *const u16, none: u32, class: *const u16, how: u32, may: u32, who: P, key: *mut isize, was: *mut u32) -> i32;
            safe fn RegOverridePredefKey(root: isize, to: isize) -> i32;
            safe fn RegCloseKey(key: isize) -> i32;
            fn RegDeleteTreeW(root: isize, key: *const u16) -> i32;
        }
        impl Apart {
            /// `None`: the system gives no such place, and then nothing may be tried.
            pub fn new(name: &str) -> Option<Apart> {
                let (name, mut key) = (wide(&carb::one(&["Software\\carb.trial.", name])), 0);
                // SAFETY: a string with its end, and room for a number. One that a stopped test has left goes first.
                if unsafe { RegDeleteTreeW(PERSON, name.as_ptr()); RegCreateKeyExW(PERSON, name.as_ptr(), 0, null_mut(), 0, 0xf003f, null_mut(), &mut key, null_mut()) } != 0 { return None }
                let is = RegOverridePredefKey(PERSON, key) == 0;
                RegCloseKey(key);
                is.then_some(Apart(name))
            }
        }
        // SAFETY: a string with its end.
        impl Drop for Apart { fn drop(&mut self) { RegOverridePredefKey(PERSON, 0); unsafe { RegDeleteTreeW(PERSON, self.0.as_ptr()) }; } }
    };
    /// A text that the system has about this machine; empty: it has none, or a longer one than any of these.
    pub fn known(key: &str, name: &str) -> String {
        let mut b = [0; 64];
        if registry(0x8000_0002u32 as i32 as isize, key, name, 2, &mut b).is_none() { return String::new() }
        utf16(&mut halves(&b).take_while(|u| *u != 0))
    }
    /// How many processors, and how many bytes of memory.
    pub fn size() -> (u32, u64) {
        let mut m = [64, 0, 0, 0, 0, 0, 0, 0];
        // SAFETY: a structure of 64 bytes that says so first; its second eight bytes are all the memory there is.
        unsafe { GlobalMemoryStatusEx(&mut m) };
        (GetActiveProcessorCount(0xffff), m[1])
    }
    /// What the person has chosen for Windows itself to speak, as `en-GB`.
    pub fn language() -> String {
        let (mut many, mut b, mut n) = (0, [0; 256], 256);
        // SAFETY: into an array of that size; the names come one after the other, each with its end.
        if unsafe { GetUserPreferredUILanguages(8, &mut many, b.as_mut_ptr(), &mut n) } == 0 { return String::new() }
        utf16(&mut b.into_iter().take_while(|u| *u != 0))
    }
    /// This session has a screen that a person can look at. A service has none, and neither has a window that is only tried.
    pub fn on_a_screen() -> bool { let mut is = [0; 3]; unsafe { GetUserObjectInformationW(GetProcessWindowStation(), 1, &mut is, 12, null_mut()) != 0 && is[2] & 1 != 0 } }
    /// How far the network reaches (1 nowhere, 2 the house, 3 the world, 4 the gate of a hotel; 0 and 5 nobody knows), what it
    /// costs (1 nothing, 2 and 3 by the amount), and whether it is that of a foreign country. `None`: Windows from before 2020.
    pub fn net() -> Option<[u32; 3]> {
        let mut is = [0u32; 3];
        // SAFETY: the function writes two numbers and three bytes.
        unsafe { if super::transmute::<P, unsafe extern "system" fn(P) -> u32>(super::find("iphlpapi.dll", c"GetNetworkConnectivityHint")?)(is.as_mut_ptr().cast()) != 0 { return None } }
        Some([is[0], is[1], is[2] >> 16 & 0xff])
    }
    /// How full the battery is, of a hundred, and whether the machine is fed from outside.
    pub fn power() -> Option<(u32, bool)> {
        let mut p = [0; 12];
        // SAFETY: a structure of 12 bytes: fed, what kind of battery (128: none, 255: nobody knows), how full.
        (unsafe { GetSystemPowerStatus(&mut p) } != 0 && p[1] < 128 && p[2] <= 100).then_some((p[2] as u32, p[0] == 1))
    }
    /// The screen stays lit, and the machine awake, though nobody touches it: until it is said otherwise, or this thread ends.
    /// Is it held?
    pub fn lit(on: bool) -> bool { SetThreadExecutionState(if on { 0x8000_0003 } else { 0x8000_0000 }) != 0 && on }
    /// The window is in no picture of the screen; before 2020 Windows has only the word for one that is black there.
    pub fn veiled(on: bool) -> bool { let how = |n| unsafe { SetWindowDisplayAffinity(window(), n) } != 0; if on { how(0x11) || how(1) } else { how(0); false } }
    #[test] fn a_word_is_for_the_part_it_is_for() {
        told((WORD as usize) << 32 | 8);
        assert_eq!([opened_with(ADDRESS), opened_with(WORD), opened_with(WORD)], [None, Some(7), None]);
    }
    #[test] fn nobody_else_says_what_was_pressed() {
        let of = |line: &str| { let t = said(&wide(line)[..line.encode_utf16().count()], 4_000_000_007); (t > 0).then(|| ((t >> 32) as u8, t as u32 - 1)) };
        for (line, is) in [("\"C:\\a b\\x1.exe\" *7", Some((WORD, 7))), ("x.exe *7", Some((WORD, 7))), ("\"C:\\x.exe\" \"app.x2:4000000007:12\"", Some((ADDRESS, 12))),
            // a page in a browser says these, and a person drops those
            ("\"C:\\x.exe\" \"app.x2:12\"", None), ("\"C:\\x.exe\" \"app.x2:*7\"", None), ("\"C:\\x.exe\" \"app.x2:4000000006:12\"", None), ("\"C:\\x.exe\" \"app.x2: *7\"", None),
            ("\"C:\\x.exe\"", None), ("", None), ("\"C:\\x.exe\" \"C:\\7\"", None), ("\"C:\\x.exe\" 7", None)] { assert_eq!(of(line), is, "said to the program: {line}") }
        assert_eq!(said(&wide("x \"app.x:0:1")[..12], 0), 0, "an app without a key is opened by none");
    }
    #[test] fn a_lit_screen_is_let_go() {
        // the system answers with what was said before
        assert!(lit(true) && SetThreadExecutionState(0x8000_0003) == 0x8000_0003, "it is held");
        assert!(!lit(false) && SetThreadExecutionState(0x8000_0000) == 0x8000_0000, "and no longer");
    }
    /// Where the person goes next: an address, or a page of the system's settings.
    static GOES: Last<String> = Last::new();
    /// Not at once: the system calls our window from inside of that, and the window is busy with whoever asks.
    pub fn visit(address: String) { GOES.put(address); news() }
    /// Moments here are counted in 1/10 000 000 of a second since 1601.
    pub const SECOND: i64 = 10_000_000;
    /// When it is this minute of this day (since 1970) where the person is, by the rules of that day.
    pub fn moment_of(day: u32, minute: u32) -> i64 {
        let t = (day as i64 * 1440 + minute as i64) * 60 * SECOND + 116_444_736_000_000_000;
        let (mut local, mut there, mut f) = ([0; 8], [0; 8], [0; 2]);
        // SAFETY: structures of the sizes the system reads and writes.
        unsafe { FileTimeToSystemTime(&[t as u32, (t >> 32) as u32], &mut local); TzSpecificLocalTimeToSystemTime(null_mut(), &local, &mut there); SystemTimeToFileTime(&there, &mut f) };
        whole(f)
    }
    /// The hour and the minute of a moment where the person is.
    pub fn clock(at: i64) -> (u32, u32) {
        #[link(name = "kernel32", kind = "raw-dylib")] unsafe extern "system" { fn SystemTimeToTzSpecificLocalTime(zone: P, t: *const [u16; 8], to: *mut [u16; 8]) -> i32; }
        let (mut t, mut local) = ([0; 8], [0; 8]);
        // SAFETY: as above.
        unsafe { FileTimeToSystemTime(&[at as u32, (at >> 32) as u32], &mut t); SystemTimeToTzSpecificLocalTime(null_mut(), &t, &mut local) };
        (local[4] as u32, local[5] as u32)
    }
}
/// Timers: the app wants to look again; a writing that failed, and the clipboard, are tried again.
pub const WAKE: usize = 2;
pub const AGAIN: usize = 3;
pub const CLIP: usize = 4;
/// The sign beside the clock looks for its place.
#[cfg(feature = "parts")] pub const SIGN: usize = 5;
const BELL: u32 = 0x8000;
/// A part has something new, or another one of us was started; with what.
pub const NEWS: u32 = 0x8001;
#[link(name = "gdi32", kind = "raw-dylib")] unsafe extern "system" {
    fn SetDIBitsToDevice(dc: P, x: i32, y: i32, w: u32, h: u32, sx: i32, sy: i32, first: u32, lines: u32, bits: *const u32, b: *const Bitmap, colors: u32) -> i32;
}
#[link(name = "advapi32", kind = "raw-dylib")] unsafe extern "system" {
    fn RegGetValueW(root: isize, key: *const u16, name: *const u16, flags: u32, kind: *mut u32, data: *mut u32, size: *mut u32) -> i32;
}
/// What the system knows of this person's programs.
const PERSON: isize = 0x8000_0001u32 as i32 as isize;
/// What stands there, if it is one of these `kinds` and there is room for it; how many bytes.
fn registry(root: isize, key: &str, name: &str, kinds: u32, to: &mut [u32]) -> Option<usize> {
    let (key, name, mut n) = (wide(key), wide(name), to.len() as u32 * 4);
    // SAFETY: strings with their ends, and room of the size that is said.
    (unsafe { RegGetValueW(root, key.as_ptr(), name.as_ptr(), kinds, null_mut(), to.as_mut_ptr(), &mut n) } == 0).then_some(n as usize)
}
#[cfg(feature = "parts")] fn halves(b: &[u32]) -> impl Iterator<Item = u16> + '_ { b.iter().flat_map(|w| [*w as u16, (*w >> 16) as u16]) }
/// A text as Windows takes it, UTF-16 with its end.
pub fn wide(s: &str) -> Vec<u16> { gather(s.encode_utf16().chain([0])) }

/// UTF-16: a letter outside the first plane comes in two halves, one message after the other.
fn letter(u: u16) -> Option<char> {
    static HALF: AtomicU32 = AtomicU32::new(0);
    match (HALF.swap(0, Relaxed) as u16, u) {
        (_, 0xd800..0xdc00) => { HALF.store(u as u32, Relaxed); None }
        (0, _) => char::from_u32(u as u32),
        (h, _) => char::decode_utf16([h, u]).next()?.ok(),
    }
}

unsafe extern "system" fn proc(w: Hwnd, m: u32, a: usize, b: isize) -> isize {
    #[cfg(feature = "parts")] if let Some(r) = parts::heard(w, m, a, b) { return r }
    let (x, y) = (b as i16 as i32, (b >> 16) as i16 as i32);
    // SAFETY: calls the system documents for these messages; `b` points to a rectangle in 0x02e0 only.
    let e = unsafe { match m {
        0x0002 => { PostQuitMessage(0); return 0 }
        0x0005 => Event::Size(x & 0xffff, y & 0xffff, a == 2),
        0x000f => { ValidateRect(w, null()); Event::Paint }
        0x0014 => return 1, // the background is ours
        0x001a | 0x031e => { crate::look(w); return 0 }
        // made large it is as it was
        #[cfg(feature = "corner")]
        0x0112 if carb_desk::CORNER.is() && a & 0xfff0 == 0xf030 => { w.corner(0); return 0 }
        #[cfg(feature = "full")]
        0x007e if carb_desk::FULL.is() => { w.covers(); return 0 }
        0x02e0 => { let r = *(b as *const Edges); SetWindowPos(w, null_mut(), r.l, r.t, r.r - r.l, r.b - r.t, 0x14); crate::look(w); #[cfg(feature = "full")] if carb_desk::FULL.is() { w.covers() } return 0 }
        // the system runs a loop of its own while the window is dragged or resized
        0x0231 => { SetTimer(w, 1, 10, null_mut()); return 0 }
        0x0232 => { KillTimer(w, 1); return 0 }
        0x0113 if a == WAKE => { KillTimer(w, WAKE); crate::told(); return 0 }
        0x0113 if a == AGAIN || a == CLIP => { KillTimer(w, a); return 0 }
        0x0113 => { crate::draw(w); return 0 }
        // the clock was set; the app comes to the front, perhaps after a night of sleep
        0x001e => { crate::told(); return 0 }
        0x001c if a != 0 => { carb::back(); crate::told(); return DefWindowProcW(w, m, a, b) }
        0x0016 if a != 0 => { crate::drain(); return 0 }
        BELL => return 0,
        NEWS => { #[cfg(feature = "parts")] parts::told(a); crate::told(); return 0 }
        0x0200 => { leaves(w, 2); Event::Mouse(x, y, when()) }
        0x02a3 => Event::Left,
        0x0083 => { room(w, a, b); return 0 }
        0x0084 => return part(w, a, b, at(w, x, y)),
        // or the system paints the frame there is no more
        0x0086 => { crate::on(w, Event::Front(a != 0)); return DefWindowProcW(w, m, a, -1) }
        0x00a0 => {
            leaves(w, 0x12);
            crate::on(w, Event::Over(button(a)));
            return if button(a).is_some() { 0 } else { DefWindowProcW(w, m, a, b) }
        }
        0x02a2 => Event::Over(None),
        // the other button on the strip
        0x00a4 if a == 2 => return 0,
        0x00a5 if a == 2 => { menu(w, x, y); return 0 }
        // the second of two quick ones as well
        0x00a1 | 0x00a3 if let Some(b) = button(a) => { SetCapture(w); Event::Held(b) }
        0x0201 => { SetCapture(w); Event::Finger(Touch::Press(a & 4 != 0), MOUSE, x, y, when()) }
        0x0205 => Event::Finger(Touch::Menu, MOUSE, x, y, when()),
        0x0202 => { crate::on(w, Event::Finger(Touch::Up, MOUSE, x, y, when())); ReleaseCapture(); return 0 }
        0x0215 => Event::Finger(Touch::Cancel, MOUSE, 0, 0, now()),
        // a finger or a pen: down, on its way, up, taken away. A pen that only hangs over the glass is a mouse to the system
        0x0245 if a >> 16 & 4 == 0 => return DefWindowProcW(w, m, a, b),
        0x0245 | 0x0246 | 0x0247 | 0x024c => {
            let (p, how) = (at(w, x, y), a >> 16);
            Event::Finger(match m { 0x0245 => Touch::Move, 0x0246 => if how & 0x20 != 0 { Touch::Menu } else { Touch::Down }, 0x0247 if how & 0x8000 == 0 => Touch::Up, _ => Touch::Cancel }, (a & 0xffff) as i32, p.x, p.y, when())
        }
        0x020a | 0x020e => {
            let (p, n) = (at(w, x, y), (a >> 16) as i16 as i32);
            // with `Shift` a wheel goes to the side
            let (to, by) = if m == 0x020e { (n, 0) } else if a & 4 != 0 { (-n, 0) } else { (0, -n) };
            crate::on(w, Event::Wheel(p.x, p.y, to, by, a & 8 != 0));
            return 0
        }
        0x0102 if carb::KEYS => match letter(a as u16) { Some(c) => Event::Char(c), None => return DefWindowProcW(w, m, a, b) },
        0x0100 => match key(a) { Some((k, h)) => Event::Stroke(k, h), None => return DefWindowProcW(w, m, a, b) },
        // what other programs send to a text: cut, copy, paste, undo
        0x0300..=0x0302 | 0x0304 if carb::WRITES => match carb::letter(match m { 0x0300 => 'x', 0x0301 => 'c', 0x0302 => 'v', _ => 'z' }) { Some(k) => Event::Stroke(k, COMMAND), None => return 0 },
        // the mouse over our part of the window
        0x0020 if b & 0xffff == 1 => { SetCursor(LoadCursorW(null_mut(), if crate::over_text() { 32513 } else { 32512 })); return 1 }
        // the system draws what its input method composes, where the cursor is
        0x010d if carb::WRITES => { if let Some(r) = crate::cursor() { let c = ImmGetContext(w); ImmSetCompositionWindow(c, &Form { style: 2, at: Pt { x: r.x, y: r.y }, room: Edges { l: 0, t: 0, r: 0, b: 0 } }); ImmReleaseContext(w, c); } return DefWindowProcW(w, m, a, b) }
        _ => return DefWindowProcW(w, m, a, b),
    } };
    match crate::on(w, e) { Some(()) => 0, None => unsafe { DefWindowProcW(w, m, a, b) } }
}
/// Asks to be told when the mouse has left.
#[inline(never)]
fn leaves(w: Hwnd, flags: u32) { unsafe { TrackMouseEvent(&mut Track { size: size_of::<Track>() as u32, flags, w, hover: 0 }) }; }
/// The names the system has for its three buttons: over the middle one it shows the places a window can have.
fn button(part: usize) -> Option<Button> { match part { 8 => Some(Button::Least), 9 => Some(Button::Most), 20 => Some(Button::Close), _ => None } }
/// The menu of the window. Over a frame of its own the system shows it by itself, over ours it does not.
fn menu(w: Hwnd, x: i32, y: i32) {
    // SAFETY: the menu belongs to the window.
    unsafe {
        let (m, most) = (GetSystemMenu(w, 0), w.is_most());
        // back, move, size, as large as the screen: what cannot be now is grey
        for (what, can) in [(0xf120, most), (0xf010, !most), (0xf000, !most), (0xf030, !most)] { EnableMenuItem(m, what, !can as u32); }
        let does = TrackPopupMenu(m, 0x100, x, y, 0, w, null());
        if does != 0 { PostMessageW(w, 0x0112, does as usize, 0); }
    }
}
/// How thick the edge is by which a window is pulled larger.
fn edge(w: Hwnd) -> i32 { let dpi = w.dpi(); unsafe { GetSystemMetricsForDpi(33, dpi) + GetSystemMetricsForDpi(92, dpi) } }
/// What of a window is ours: all but the edges at its sides and below, which nobody sees.
fn room(w: Hwnd, a: usize, b: isize) {
    #[cfg(feature = "full")] if carb_desk::FULL.is() { return }
    // SAFETY: the system gives a rectangle here, or a structure that begins with one.
    unsafe {
        let top = (*(b as *const Edges)).t;
        DefWindowProcW(w, 0x0083, a, b);
        let r = &mut *(b as *mut Edges);
        r.t = top;
        if !w.is_most() { return }
        // a window as large as the screen reaches beyond it by its edges
        r.t += edge(w);
        // a taskbar that hides comes back only where a window leaves it a line; `r` says on which screen
        let mut t = Taskbar { size: size_of::<Taskbar>() as u32, w, message: 0, edge: 0, r: *r, more: 0 };
        for (line, by) in [(&mut r.l, 2), (&mut r.t, 2), (&mut r.r, -2), (&mut r.b, -2)] {
            if SHAppBarMessage(11, &mut t) != 0 { *line += by }
            t.edge += 1;
        }
    }
}
/// What is there, for the system: it moves a window by its strip, pulls it by its edges and knows what its buttons are for.
fn part(w: Hwnd, a: usize, b: isize, p: Pt) -> isize {
    let is = unsafe { DefWindowProcW(w, 0x0084, a, b) };
    if is != 1 { return is }
    match crate::strip(p.x, p.y) {
        None => 1,
        _ if p.y < edge(w) && !w.is_most() => 12,
        Some(None) => 2,
        Some(Some(Button::Least)) => 8,
        Some(Some(Button::Most)) => 9,
        Some(Some(Button::Close)) => 20,
    }
}
/// A place of the screen in the window.
fn at(w: Hwnd, x: i32, y: i32) -> Pt { let mut p = Pt { x, y }; unsafe { ScreenToClient(w, &mut p) }; p }
const COMMAND: Hold = Hold { shift: false, ctrl: true };
/// A key that is no letter, or a letter with `Ctrl`: the system names it by its place, so a Russian layout has them too.
/// `Ctrl` with `Alt` writes letters on many layouts.
fn key(k: usize) -> Option<(Key, Hold)> {
    let down = |k: i32| unsafe { GetKeyState(k) } < 0;
    let h = Hold { shift: down(0x10), ctrl: down(0x11) && !down(0x12) };
    let k = match k {
        0x08 => Key::Erase, 0x0d => Key::Enter, 0x1b => Key::Back, 0x21 => Key::PageUp, 0x22 => Key::PageDown, 0x23 => Key::End, 0x24 => Key::Home,
        0x25 => Key::Left, 0x26 => Key::Up, 0x27 => Key::Right, 0x28 => Key::Down, 0x2e => Key::Delete,
        // the older names of copy and paste
        0x2d if h.ctrl => return Some((carb::letter('c')?, h)),
        0x2d if h.shift => return Some((carb::letter('v')?, COMMAND)),
        0x41..=0x5a if h.ctrl => carb::letter((k as u8 + 32) as char)?,
        _ => return None,
    };
    Some((k, h))
}
/// The clipboard, open for `f`. `None`: another program holds it, as the system itself does for a moment after every copy.
fn clipboard<T>(w: Hwnd, f: impl FnOnce() -> T) -> Option<T> { if unsafe { OpenClipboard(w) } == 0 { return None } let r = f(); unsafe { CloseClipboard() }; Some(r) }
#[doc(hidden)] impl Hwnd {
    /// To the clipboard. Programs of this system expect their own ends of lines.
    pub fn take(self, t: &str) -> bool {
        let mut u: Vec<u16> = Vec::new();
        for c in t.encode_utf16().chain([0]) { if c == 10 { u.add(13); } u.add(c); }
        // SAFETY: the block has room for `u`, and belongs to the system once `SetClipboardData` has taken it.
        clipboard(self, || unsafe {
            EmptyClipboard();
            let h = GlobalAlloc(2, u.len() * 2);
            let p = GlobalLock(h);
            if p.is_null() { return }
            core::ptr::copy_nonoverlapping(u.as_ptr(), p, u.len());
            GlobalUnlock(h);
            SetClipboardData(13, h);
        }).is_some()
    }
    /// Nothing, if it holds no text.
    pub fn give(self) -> Option<String> {
        // SAFETY: the block is locked while it is read, and no further than it goes.
        clipboard(self, || unsafe {
            let h = GetClipboardData(13);
            let (p, n) = (GlobalLock(h), GlobalSize(h) / 2);
            if p.is_null() { return String::new() }
            let t = carb::utf16(&mut (0..n).map(|i| *p.add(i)).take_while(|c| *c != 0));
            GlobalUnlock(h);
            t
        })
    }
    /// Its kind has the name of the app: two apps may have one title.
    pub fn open(id: &str, title: &str) -> Option<Hwnd> {
        let (class, title) = (wide(id), wide(title));
        // SAFETY: the strings outlive the calls; the class keeps no pointer to them.
        unsafe {
            SetProcessDpiAwarenessContext(-4);
            let c = Class { size: size_of::<Class>() as u32, style: 0, proc, extra: [0; 2], instance: null_mut(), icon: LoadIconW(GetModuleHandleW(null()), 1), cursor: LoadCursorW(null_mut(), 32512), brush: null_mut(), menu: null(), name: class.as_ptr(), small: null_mut() };
            if RegisterClassExW(&c) == 0 { return None }
            let by_system = i32::MIN;
            let w = CreateWindowExW(0, class.as_ptr(), title.as_ptr(), FRAME, by_system, by_system, by_system, by_system, null_mut(), null_mut(), null_mut(), null_mut());
            (!w.0.is_null()).then_some(w)
        }
    }
    /// Tells a window something and waits until it has heard: it may be busy for a while, and no longer be there then (`false`).
    fn says(self, m: u32, a: usize, b: *const c_void) -> bool { let mut said = 0usize; unsafe { SendMessageTimeoutW(self, m, a, b, 0, 20_000, &mut said) != 0 } }
    /// Wakes the window's thread, from any other as well.
    pub fn ring(self) { unsafe { PostMessageW(self, BELL, 0, 0) }; }
    /// `u32::MAX`: not at all.
    pub fn wake_in(self, timer: usize, ms: u32) { unsafe { if ms == u32::MAX { KillTimer(self, timer); } else { SetTimer(self, timer, ms, null_mut()); } } }
    pub fn show(self) { unsafe { ShowWindow(self, 5) }; }
    pub fn dpi(self) -> u32 { unsafe { GetDpiForWindow(self) }.clamp(48, 960) }
    /// `false`: the window is closed.
    pub fn messages(self) -> bool {
        let mut m = Msg { w: self, m: 0, a: 0, b: 0, time: 0, at: Pt { x: 0, y: 0 }, _private: 0 };
        // SAFETY: a message structure of our own.
        unsafe { while PeekMessageW(&mut m, null_mut(), 0, 0, 1) != 0 { if m.m == 0x0012 { return false } TranslateMessage(&m); DispatchMessageW(&m); } }
        true
    }
    /// Copies `r` of the picture to the window, but not what lies under the buttons in its corner: for a moment it would be
    /// there without them.
    pub fn put(self, s: &Screen, r: Rect, buttons: Rect) {
        let r = r.meet(s.window());
        let mut y = r.y;
        while y < r.bottom() {
            let (end, w) = if y < buttons.h { (buttons.h.min(r.bottom()), r.w.min(buttons.x - r.x).max(0)) } else { (r.bottom(), r.w) };
            // a part at a time: all of a large window is ten times what is kept of it
            let part = Rect { y, w, h: (end - y).min(128), ..r };
            self.bits(part, &s.part(part));
            y += part.h;
        }
    }
    /// These pixels, and no others, at `r`.
    pub fn bits(self, r: Rect, px: &[u32]) {
        if r.is_empty() || (px.len() as i64) < r.area() { return }
        let b = Bitmap { size: 40, w: r.w, h: -r.h, planes: 1, bits: 32, kind: 3, bytes: 0, per_metre: [0; 2], used: 0, important: 0, masks: [0xff, 0xff00, 0xff_0000] };
        // SAFETY: the rows the header describes are there.
        unsafe { let dc = GetDC(self); SetDIBitsToDevice(dc, r.x, r.y, r.w as u32, r.h as u32, 0, 0, 0, r.h as u32, px.as_ptr(), &b, 0); ReleaseDC(self, dc); }
    }
    /// Put away: only its button is seen.
    pub fn is_away(self) -> bool {
        #[cfg(feature = "parts")] if parts::HIDDEN.load(Relaxed) || parts::DARK.load(Relaxed) != 0 { return true }
        unsafe { IsIconic(self) != 0 }
    }
    /// Brings it to the front, wherever it was put.
    pub fn comes(self) {
        // SAFETY: a window of ours, of this program or of the one that runs.
        unsafe {
            #[cfg(feature = "parts")] if parts::IsWindowVisible(self) == 0 { ShowWindow(self, 5); }
            if IsIconic(self) != 0 { ShowWindow(self, 9); }
            SetForegroundWindow(self);
        }
    }
    /// As large as the screen.
    pub fn is_most(self) -> bool { unsafe { IsZoomed(self) != 0 } }
    /// What a button is for, said to the system as its own button says it.
    pub fn does(self, b: Button) { let what = match b { Button::Least => 0xf020, Button::Most => if self.is_most() { 0xf120 } else { 0xf030 }, Button::Close => 0xf060 }; unsafe { PostMessageW(self, 0x0112, what, 0) }; }
    /// Over the whole screen it is on, or back to where it was.
    #[cfg(feature = "full")]
    pub fn full(self, on: bool) {
        static WAS: Was = Was::new();
        if on == carb_desk::FULL.is() { return }
        // SAFETY: a window of ours, and structures of our own.
        unsafe {
            if on { self.stood(&WAS) }
            // before the system tells the new size: that is one without a strip, or with one
            crate::with(|v| v.full(on));
            let style = GetWindowLongW(self, -16) as u32;
            SetWindowLongW(self, -16, (if on { style & !FRAME } else { style | FRAME }) as i32);
            if on { return self.covers() }
            self.stands(&WAS);
            SetWindowPos(self, null_mut(), 0, 0, 0, 0, 0x227);
        }
    }
    /// Small, so many units wide and high, and over all others in the corner where the clock is; 0: back where it was. There it keeps its
    /// strip, to be moved by, and the button that makes it large brings it back.
    #[cfg(feature = "corner")]
    pub fn corner(self, size: u32) {
        static WAS: Was = Was::new();
        let on = size != 0;
        if on == carb_desk::CORNER.is() { return }
        #[cfg(feature = "full")] if on { self.full(false) }
        carb_desk::CORNER.so(on);
        crate::news();
        if !on { self.stands(&WAS) }
        // SAFETY: a window of ours, and rectangles of our own.
        unsafe {
            if !on { SetWindowPos(self, -2isize as P, 0, 0, 0, 0, 0x13); return }
            self.stood(&WAS);
            if self.is_most() { ShowWindow(self, 9); }
            let (units, mut all, mut page) = (|n: u32| (n * self.dpi() / 96) as i32, NONE, NONE);
            GetWindowRect(self, &mut all);
            GetClientRect(self, &mut page);
            let (w, h, r) = (all.r - all.l - page.r + units(size >> 16), all.b - all.t - page.b + units((size & 0xffff) + 32), self.screen().work);
            SetWindowPos(self, -1isize as P, r.r - w - units(16), r.b - h - units(16), w, h, 0);
        }
    }
    /// Where it is, is kept.
    #[cfg(any(feature = "full", feature = "corner"))]
    // SAFETY: a structure of 44 bytes that says so first.
    fn stood(self, was: &Was) { let mut p = [0; 11]; p[0] = 44; unsafe { GetWindowPlacement(self, &mut p) }; was.put(p) }
    #[cfg(any(feature = "full", feature = "corner"))]
    fn stands(self, was: &Was) { if let Some(p) = was.take() { unsafe { SetWindowPlacement(self, &p) }; } }
    /// The one it is on, or the nearest: there is always one.
    #[cfg(any(feature = "full", feature = "corner"))]
    // SAFETY: a structure that says its size.
    fn screen(self) -> Monitor { let mut m = Monitor { size: 40, all: NONE, work: NONE, first: 0 }; unsafe { GetMonitorInfoW(MonitorFromWindow(self, 2), &mut m) }; m }
    /// All of its screen, as large as that is now.
    #[cfg(feature = "full")]
    fn covers(self) {
        let r = self.screen().all;
        // SAFETY: a window of ours.
        unsafe { SetWindowPos(self, null_mut(), r.l, r.t, r.r - r.l, r.b - r.t, 0x220) };
    }
    /// The shadow and the menu of the window go with the app.
    pub fn frame_dark(self, dark: bool) {
        let v = dark as i32;
        // SAFETY: that is what this function is, and it reads four bytes.
        if let Some(f) = find("dwmapi.dll", c"DwmSetWindowAttribute") { unsafe { transmute::<P, unsafe extern "system" fn(Hwnd, u32, *const i32, u32) -> i32>(f)(self, 20, &v, 4) }; }
    }
}
impl From<P> for Hwnd { fn from(p: P) -> Hwnd { Hwnd(p) } }
impl From<Hwnd> for P { fn from(w: Hwnd) -> P { w.0 } }
/// The window of this app that is open already comes to the front, and hears what this one was started with. `false`: there is
/// none yet, or none any more.
pub fn forward(id: &str) -> bool {
    let class = wide(id);
    #[cfg(feature = "parts")] let word = parts::word();
    #[cfg(not(feature = "parts"))] let word = 0;
    // SAFETY: the string outlives the call.
    unsafe {
        let w = FindWindowW(class.as_ptr(), null());
        if w.0.is_null() || !w.says(NEWS, word, null()) { return false }
        w.comes();
        #[cfg(feature = "parts")] parts::tell(w);
    }
    true
}
pub fn pause(ms: u32) { Sleep(ms) }
/// Milliseconds since 1970, by the clock of the person.
pub fn here() -> u64 {
    let (mut t, mut f) = ([0; 8], [0; 2]);
    // SAFETY: two structures of the sizes the system writes.
    unsafe { GetLocalTime(&mut t); SystemTimeToFileTime(&t, &mut f) };
    since_1970(whole(f))
}
/// Waits for the next refresh of the screen.
pub fn refresh() {
    // SAFETY: that is what this function is.
    if find("dwmapi.dll", c"DwmFlush").is_none_or(|f| unsafe { transmute::<P, unsafe extern "system" fn() -> i32>(f)() } != 0) { Sleep(8) }
}
pub fn sleep() { unsafe { WaitMessage() }; }
pub fn dark() -> bool {
    let mut light = [1];
    registry(PERSON, r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize", "AppsUseLightTheme", 0x10, &mut light).is_some() && light == [0]
}
/// The person switched the animations of the system off.
pub fn still() -> bool { let mut on = 1; unsafe { SystemParametersInfoW(0x1042, 0, &mut on, 0) != 0 && on == 0 } }

/// No program may send another one the messages of a finger, so they are tried here, on a window that is never shown.
#[cfg(test)]
mod tests {
    use super::*;
    use crate::{WIN, with};
    use alloc::{boxed::Box, vec};
    use carb::{App, Build, Inside, Len, Look, Role, Window};
    use carb_desk::Win;
    static SAID: std::sync::Mutex<Vec<u8>> = std::sync::Mutex::new(Vec::new());
    struct Pad;
    fn plan(u: &mut Build<Pad, Inside, u8>) {
        u.col(|u| for i in 0..10u8 { u.row(|u| for j in 0..10u8 { u.draw(40, 40, |_, _| 0u32, if (i + j) % 2 == 0 { |_, r, c| c.fill(r, Role::Accent) } else { |_, r, c| c.fill(r, Role::Gold) }); }); }).wide(Len::Dp(400));
    }
    impl App for Pad {
        type Msg = u8;
        fn look() -> &'static Look { carb_laws::look::look() }
        fn screen(u: &mut Build<Pad, (), u8>) {
            u.stack(|_| {}).high(100).tap(1).hold(2);
            u.zoom(4, plan).high(300);
        }
        fn update(&mut self, m: u8) { if let Ok(mut s) = SAID.lock() { s.push(m) } }
    }
    /// The app hears what it was started with once, before its first picture, and nobody has to think of it.
    #[test]
    fn the_first_look_asks_the_app() {
        static ASKED: AtomicU32 = AtomicU32::new(0);
        struct Asks;
        impl App for Asks {
            type Msg = ();
            fn look() -> &'static Look { carb_laws::look::look() }
            fn screen(u: &mut Build<Asks, (), ()>) { u.stack(|_| {}); }
            fn update(&mut self, (): ()) {}
            fn news(&mut self) { ASKED.fetch_add(1, Relaxed); }
        }
        let mut w = Win::new(Box::new(Window::<Asks>::new(Asks)));
        for (dp, asked) in [(256, 1), (384, 1), (256, 1)] {
            w.looks(dp, false, false);
            assert_eq!(ASKED.load(Relaxed), asked, "the app has to hear once what it was started with, when it is looked at first");
        }
    }
    /// By another way than ours: what a program of the system prints.
    #[test]
    fn the_time_is_that_of_the_clock_on_the_wall() {
        let printed = || {
            let out = std::process::Command::new("cmd").args(["/c", "echo %time%"]).output().expect("the clock of the system").stdout;
            let n: Vec<u64> = std::str::from_utf8(&out).expect("digits").trim().split(':').take(2).map(|n| n.trim().parse().expect("digits")).collect();
            n[0] * 60 + n[1]
        };
        // the minute may end between the two
        let (was, is) = (printed(), here() / 60_000 % 1440);
        assert!(is == was || is == printed(), "{is} is the time of another place");
    }
    #[test]
    fn a_finger_and_a_pen_mean_what_they_do() {
        let w = Hwnd::open("nobody sees it", "").expect("a window");
        WIN.set(Win::new(Box::new(Window::<Pad>::new(Pad))));
        let at = |x: i32, y: i32| (y << 16 | x & 0xffff) as isize;
        // SAFETY: messages as the system sends them; none of these points anywhere.
        let tell = |m: u32, a: usize, b: isize| unsafe { proc(w, m, a, b) };
        tell(0x05, 0, at(400, 500));
        let on_screen = |x: i32, y: i32| { let mut p = Pt { x: 0, y: 0 }; unsafe { ScreenToClient(w, &mut p) }; at(x - p.x, y - p.y) };
        let finger = |m: u32, id: usize, how: usize, x: i32, y: i32| tell(m, how << 16 | id, on_screen(x, y));
        let said = |what: &str, want: Vec<u8>| assert!(core::mem::take(&mut *SAID.lock().expect("one thread")) == want, "{what}");
        let picture = || { crate::draw(w); with(|v| { let p = v.live.picture(); p.part(p.window()) }).expect("a picture") };
        let top = 50;
        let first = picture();
        finger(0x246, 7, 6, 200, top);
        finger(0x247, 7, 0, 200, top);
        said("a finger", vec![1]);
        finger(0x246, 7, 6, 200, top);
        finger(0x247, 7, 0x8000, 200, top);
        said("a finger the system takes away", vec![]);
        finger(0x246, 7, 0x26, 200, top);
        finger(0x247, 7, 0, 200, top);
        said("a pen with its button", vec![2]);
        finger(0x245, 7, 2, 200, top);
        said("a pen over the glass", vec![]);
        for (m, a) in [(0x201, 1), (0x202, 0), (0x205, 0)] { tell(m, a, at(200, top)); }
        said("the mouse and its other button", vec![1, 2]);
        // two fingers go away from each other, in turn as the system tells of them
        assert!(first == picture());
        finger(0x246, 7, 6, 180, 250);
        finger(0x246, 8, 6, 220, 250);
        for i in 1..=60 { finger(0x245, 7, 6, 180 - i, 250); finger(0x245, 8, 6, 220 + i, 250); }
        finger(0x247, 8, 0, 280, 250);
        finger(0x247, 7, 0, 120, 250);
        let near = picture();
        assert!(near != first, "two fingers make it larger");
        // a pad to the side and back, and with `Ctrl` smaller until all of it is there
        tell(0x20e, 30 << 16, on_screen(200, 250));
        let beside = picture();
        assert!(beside != near, "a pad moves it to the side");
        tell(0x20e, (-30i32 as u32 as usize) << 16, on_screen(200, 250));
        assert!(picture() == near);
        for _ in 0..20 { tell(0x20a, (-120i32 as u32 as usize) << 16 | 8, on_screen(200, 250)); }
        let whole = picture();
        for _ in 0..3 { tell(0x20a, (-120i32 as u32 as usize) << 16 | 8, on_screen(200, 250)); }
        assert!(whole != near && picture() == whole, "with `Ctrl` the wheel makes it smaller, down to all of it");
        // until there is more of it to both sides than a throw takes
        for _ in 0..3 { tell(0x20a, 120 << 16 | 8, on_screen(200, 250)); }
        assert!(picture() != whole, "and larger");
        // the program stands still while the mouse pulls it, rests or not, and lets it go: all of that comes at once
        for (rest, times, flies, what) in [(300, 1, false, "it was let go at rest, and flies"), (0, 20, true, "it was thrown again and again, and stands")] {
            // a computer with much else to do may leave no time for a throw: then it is thrown again, back where it came from
            let flew = (0..times).any(|n| {
                let post = |m: u32, a: usize, i: i32| unsafe { PostMessageW(w, m, a, at(if n % 2 == 0 { 200 - 5 * i } else { 170 + 5 * i }, 250)) };
                post(0x201, 1, 0);
                for i in 1..=6 { Sleep(10); post(0x200, 1, i); }
                Sleep(rest);
                post(0x202, 0, 6);
                w.messages();
                let there = picture();
                Sleep(50);
                picture() != there
            });
            assert!(flew == flies, "{what}");
        }
        said("none of it is a tap", vec![]);
    }
}
