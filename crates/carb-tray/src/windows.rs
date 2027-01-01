//! The bar of Windows is a program of its own: it is told of a sign once, says what the mouse does there to our window, and when
//! it has come anew it wants to be told again.
#![allow(unsafe_code)]
use crate::Tray;
use carb::Once;
use carb_windows::{AWAY, Ear, ear, Hwnd, NEWS, SIGN, app, asked, news, stays, wide, window};
use core::{ffi::c_void, ptr::null_mut, sync::atomic::{AtomicBool, AtomicU32, AtomicUsize, Ordering::Relaxed}};
type P = *mut c_void;

#[link(name = "shell32", kind = "raw-dylib")] unsafe extern "system" { fn Shell_NotifyIconW(what: u32, s: *const Said) -> i32; }
#[link(name = "user32", kind = "raw-dylib")] unsafe extern "system" {
    safe fn CreatePopupMenu() -> P;
    fn AppendMenuW(m: P, how: u32, id: usize, name: *const u16) -> i32;
    fn DestroyMenu(m: P) -> i32;
    fn TrackPopupMenu(m: P, how: u32, x: i32, y: i32, no: i32, w: Hwnd, all: P) -> i32;
    fn SetForegroundWindow(w: Hwnd) -> i32;
    fn PostMessageW(w: Hwnd, m: u32, a: usize, b: isize) -> i32;
    fn RegisterWindowMessageW(name: *const u16) -> u32;
    fn LoadImageW(m: P, what: usize, kind: u32, w: i32, h: i32, how: u32) -> P;
    fn DestroyIcon(i: P) -> i32;
    safe fn GetSystemMetricsForDpi(what: i32, dpi: u32) -> i32;
}
#[link(name = "kernel32", kind = "raw-dylib")] unsafe extern "system" { fn GetModuleHandleW(name: *const u16) -> P; }
/// What the bar is told of a sign; the words it does not get here have no place in it.
#[repr(C)] struct Said { size: u32, window: Hwnd, id: u32, what: u32, says: u32, icon: P, tip: [u16; 128], no: [u32; 2], text: [u16; 256], version: u32, title: [u16; 64], flags: u32, name: [u32; 4], large: P }
const SAYS: u32 = NEWS + 1;

static ALL: Once<&'static Tray> = Once::new();
static LANGUAGE: AtomicUsize = AtomicUsize::new(0);
static ON: AtomicBool = AtomicBool::new(false);
/// Which message says that there is a new bar.
static ANEW: AtomicU32 = AtomicU32::new(0);
static EAR: Ear = Ear::new(hears);

pub fn has_place() -> bool { true }
pub fn keep(all: &'static Tray, language: usize, on: bool) {
    LANGUAGE.store(language, Relaxed);
    if ON.swap(on, Relaxed) == on { return }
    // a program that begins without its window waits for the sign
    if on && asked(AWAY) { stays(true) }
    if ALL.get().is_none() {
        ALL.set(all);
        // SAFETY: a string with its end.
        ANEW.store(unsafe { RegisterWindowMessageW(wide("TaskbarCreated").as_ptr()) }, Relaxed);
        ear(&EAR);
    }
    // the bar asks our window something before it answers, and the window is busy with whoever asks here. Where an app starts
    // there is none yet: it is told when that shows
    // SAFETY: a message to a window of ours.
    unsafe { PostMessageW(window(), SAYS, 0, 0) };
}
/// Tells the bar; `false`: there is none now.
fn tell(w: Hwnd, on: bool) -> bool {
    let mut s = Said { size: size_of::<Said>() as u32, window: w, id: 1, what: 1 | 2 | 4 | 0x80, says: SAYS, icon: null_mut(), tip: [0; 128], no: [0; 2], text: [0; 256], version: 4, title: [0; 64], flags: 0, name: [0; 4], large: null_mut() };
    // SAFETY: a structure of the size it says, read while the call lasts; the bar takes a copy of the icon.
    unsafe {
        if !on { return Shell_NotifyIconW(2, &s) != 0 }
        for (to, u) in s.tip.iter_mut().take(127).zip(app()[0].encode_utf16()) { *to = u }
        let side = |what| GetSystemMetricsForDpi(what, w.dpi());
        s.icon = LoadImageW(GetModuleHandleW(core::ptr::null()), 1, 1, side(49), side(50), 0);
        // told of one it has already it says no
        let is = Shell_NotifyIconW(0, &s) != 0 && Shell_NotifyIconW(4, &s) != 0 || Shell_NotifyIconW(1, &s) != 0;
        if !s.icon.is_null() { DestroyIcon(s.icon); }
        is
    }
}
/// A bar that is busy says no, and may never tell that it is there: while the person is logging in it is. So it is asked again.
fn is(w: Hwnd, on: bool) { let there = tell(w, on); stays(there && on); w.wake_in(SIGN, if on && !there { 2000 } else { u32::MAX }) }
fn hears(w: Hwnd, m: u32, a: usize, b: isize) -> Option<isize> {
    let on = ON.load(Relaxed);
    // the window goes, and the sign with it
    if m == 0x0002 { if on { tell(w, false); } return None }
    if m == 0x0018 && a != 0 || m == ANEW.load(Relaxed) && m != 0 { if on { is(w, true) } return None }
    if m == 0x0113 && a == SIGN { is(w, on); return Some(0) }
    if m != SAYS { return None }
    match b as u32 & 0xffff {
        // ours: whether it is to be there. Without a sign nobody could bring a hidden window back
        0 => is(w, on),
        0x0400 | 0x0401 => w.comes(),
        0x007b => if let Some(all) = ALL.get() { menu(all, w, a as u16 as i16 as i32, (a >> 16) as u16 as i16 as i32) },
        _ => {}
    }
    Some(0)
}
fn menu(all: &'static Tray, w: Hwnd, x: i32, y: i32) {
    let m = CreatePopupMenu();
    let last = all.all.len() + 1;
    // SAFETY: strings with their ends, of which the menu takes copies; the menu goes when it was asked. In front must our window
    // be, or the menu stays when the person presses beside it.
    let n = unsafe {
        for i in 0..last {
            if i + 1 == last && i > 0 { AppendMenuW(m, 0x800, 0, core::ptr::null()); }
            AppendMenuW(m, 0, i + 1, wide(all.line(i, LANGUAGE.load(Relaxed))).as_ptr());
        }
        SetForegroundWindow(w);
        let n = TrackPopupMenu(m, 0x100 | 0x80 | 2, x, y, 0, w, null_mut());
        DestroyMenu(m);
        n as usize
    };
    if n == last { stays(false); w.closes() }
    else if let Some(opens) = n.checked_sub(1).and_then(|n| all.press(n)) { if opens { w.comes() } news() }
}
