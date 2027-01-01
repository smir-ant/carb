//! WASAPI: the microphone that the person has chosen, together with all others that hear it.
#![allow(unsafe_code)]
use super::{MAY, May, RATE, hears};
use carb_sound::wasapi::{Line, before_others};
pub use carb_windows::Runs;
use carb_windows::{news, objects, on_a_screen, rt::{self, Id, Object}};
objects! {
    // the client again: what it gives depends on the name one asks by
    ByCapture(0x1cb9ad4c, 0xdbfa, 0x4c32, [0xb1, 0x78, 0xc2, 0xf5, 0x68, 0xa7, 0x03, 0xb2]) { 14 capture(id: &'static Id) -> Capture; }
    Capture(0xc8adbd64, 0xe71e, 0x48a0, [0xa4, 0xde, 0x18, 0x5c, 0x39, 0x5c, 0xd3, 0x17]) { 3 take(at: i64, n: i64, how: i64, place: i64, when: i64); 4 give(n: u32); 5 next() -> u32; }
}
#[link(name = "kernel32", kind = "raw-dylib")] unsafe extern "system" { safe fn Sleep(ms: u32); }
/// Where nobody can look at a screen nobody listens.
pub fn open() { rt::begin(); if !on_a_screen() { MAY.is(May::CANNOT) } }
pub fn look() { rt::stands(&MAY, "microphone") }
pub fn ask() { rt::wanted(&MAY, "microphone") }
pub fn work(on: bool) -> bool {
    assert!(!cfg!(test), "a test wants the real microphone");
    on && on_a_screen() && super::RUNS.go(rt::thread)
}
pub fn rests() { news(); Sleep(1000) }
/// Until nobody wants to hear any more, or the person has chosen another one. `None`: there is none, or it is gone.
pub fn listens() -> Option<()> {
    before_others(|| {
        let line = Line::new(1, 1, RATE)?;
        let from = rt::to::<ByCapture>(&line.client)?.capture(&Capture::ID)?;
        line.client.start()?;
        let mut looked = 0;
        while MAY.works() {
            if !line.waits() { return None }
            while from.next()? > 0 {
                let (mut at, mut n, mut how) = (0i64, 0u32, 0u32);
                from.take(&raw mut at as i64, &raw mut n as i64, &raw mut how as i64, 0, 0)?;
                // 2: the device says nothing, and what lies there is anything
                if how & 2 != 0 { hears(&carb::bytes(n as usize * 2)); }
                // SAFETY: `n` frames of two bytes, ours until they are given back.
                else { hears(unsafe { core::slice::from_raw_parts(at as *const u8, n as usize * 2) }); }
                from.give(n)?;
                looked += n;
            }
            if looked > RATE { looked = 0; if !line.is_first() { break } }
        }
        Some(())
    })
}
