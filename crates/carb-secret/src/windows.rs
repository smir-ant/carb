//! The credentials of the person, which the list of the control panel shows by their names: Windows encrypts them with a key that
//! the sign-in opens, and answers at once.
use super::{Said, came, said};
use alloc::vec::Vec;
use carb_windows::{app, news, wide};
use core::{ffi::c_void, ptr::null_mut};
type P = *mut c_void;
#[repr(C)] struct Credential { flags: u32, kind: u32, name: *mut u16, comment: *mut u16, written: [u32; 2], size: u32, blob: *mut u8, stays: u32, more: u32, attributes: P, alias: *mut u16, user: *mut u16 }
#[link(name = "advapi32", kind = "raw-dylib")] unsafe extern "system" {
    fn CredWriteW(c: *const Credential, flags: u32) -> i32;
    fn CredReadW(name: *const u16, kind: u32, flags: u32, c: *mut *mut Credential) -> i32;
    fn CredDeleteW(name: *const u16, kind: u32, flags: u32) -> i32;
    safe fn CredFree(c: P);
}
#[link(name = "kernel32", kind = "raw-dylib")] unsafe extern "system" { safe fn GetLastError() -> u32; }
const PLAIN: u32 = 1;
const ABSENT: u32 = 1168;
fn whose(name: &str) -> Vec<u16> { wide(&carb::one(&[if cfg!(test) { "carb.trial" } else { app()[1] }, "/", name])) }
pub fn open() {}
pub fn keep(name: &str, what: &[u8]) {
    let mut n = whose(name);
    // a test leaves nothing behind that outlives the sign-in
    let c = Credential { flags: 0, kind: PLAIN, name: n.as_mut_ptr(), comment: null_mut(), written: [0; 2], size: what.len() as u32, blob: what.as_ptr().cast_mut(), stays: if cfg!(test) { 1 } else { 2 }, more: 0, attributes: null_mut(), alias: null_mut(), user: null_mut() };
    // SAFETY: a string with its end and so many bytes, which Windows only reads.
    said(if unsafe { CredWriteW(&c, 0) } != 0 { Said::Done } else { Said::Cannot });
    news()
}
pub fn forget(name: &str) {
    // SAFETY: a string with its end.
    said(if unsafe { CredDeleteW(whose(name).as_ptr(), PLAIN, 0) } != 0 || GetLastError() == ABSENT { Said::Done } else { Said::Cannot });
    news()
}
pub fn ask(name: &str) {
    let mut c = null_mut();
    // SAFETY: a string with its end, and a place for what Windows gives: that is ours until it is freed, once.
    if unsafe { CredReadW(whose(name).as_ptr(), PLAIN, 0, &mut c) } == 0 { said(if GetLastError() == ABSENT { Said::None } else { Said::Cannot }) } else {
        // SAFETY: as above; a secret without a byte has no place.
        unsafe { let c = &*c; came(name, if c.size == 0 { &[] } else { core::slice::from_raw_parts(c.blob, c.size as usize) }) }
        CredFree(c.cast())
    }
    news()
}
#[test]
fn windows_keeps_it() {
    use super::Secret;
    let mut s = Secret::open();
    s.forget("trial");
    s.ask("trial");
    assert_eq!((s.said(), s.take()), (Said::None, None));
    for what in [&b"\0one\xff"[..], &[7; super::MOST], b""] {
        s.keep("trial", what);
        assert_eq!(s.said(), Said::Done);
        s.ask("trial");
        assert_eq!((s.said(), s.take()), (Said::Here, Some(super::of("trial", what))));
    }
    s.forget("trial");
    s.ask("trial");
    assert_eq!((s.said(), s.take()), (Said::None, None), "it was to be forgotten");
}
