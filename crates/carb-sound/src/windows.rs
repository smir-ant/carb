//! WASAPI: the mixer that all programs share. To open it takes a twentieth of a second, and three tenths after a long rest,
//! to start what is open a few milliseconds: so it is opened with the app, away from the window, and stands still until
//! something sounds. There is a thread only while there is work for it, and never a second one: that is what `RUNS` says.
#![allow(unsafe_code)]
use crate::{RUNS, asks, leaves, mix::Mix, over, wasapi::{Line, before_others}};
use carb::Last;
use carb_windows::{objects, rt::{self, Id, Object}};
use core::sync::atomic::Ordering::SeqCst;

objects! {
    // the client again: what it gives depends on the name one asks by
    ByRender(0x1cb9ad4c, 0xdbfa, 0x4c32, [0xb1, 0x78, 0xc2, 0xf5, 0x68, 0xa7, 0x03, 0xb2]) { 14 render(id: &'static Id) -> Render; }
    Render(0xf294acfc, 0x3146, 0x4483, [0xa7, 0xbf, 0xad, 0xdc, 0xa7, 0xc2, 0x60, 0xe2]) { 3 take(n: u32) -> i64; 4 give(n: u32, flags: u32); }
}
#[link(name = "kernel32", kind = "raw-dylib")] unsafe extern "system" { safe fn Sleep(ms: u32); }
/// Let go of in this order.
struct Open { render: Render, line: Line }
// SAFETY: an object that may be called on any thread.
unsafe impl Send for Open {}
static READY: Last<Open> = Last::new();

pub fn open() {
    // objects outlive the thread that made them
    rt::pool();
    if !RUNS.swap(true, SeqCst) && !start() { RUNS.store(false, SeqCst) }
}
/// `false`: the system has no thread for us.
pub fn start() -> bool { rt::thread(|| before_others(work)) }
fn work() {
    let mut mix = Mix::new(0);
    loop {
        // the person may have chosen another one while nothing sounded
        let mut open = READY.take().filter(|o| o.line.is_first()).or_else(Open::new);
        if asks() {
            // it was pulled out: there will be another one in a moment, and the sound goes on there
            for _ in 0..20 { if open.as_ref().is_some_and(|o| o.sounds(&mut mix).is_some()) { break } open = Open::new(); if open.is_none() { Sleep(100) } }
            if open.is_none() { return over() }
        }
        if let Some(o) = open { READY.put(o) }
        if leaves() { return }
    }
}
impl Open {
    /// Our own two sides at the rate of the device; the system puts them on as many as there are.
    fn new() -> Option<Open> {
        let line = Line::new(0, 2, 0)?;
        #[cfg(test)] tests::hush(&line.client);
        Some(Open { render: rt::to::<ByRender>(&line.client)?.render(&Render::ID)?, line })
    }
    /// Until there is nothing more to hear; `None`: the device is gone, or the person has chosen another one.
    fn sounds(&self, mix: &mut Mix) -> Option<()> {
        mix.rate = self.line.rate;
        let mut looked = 0;
        self.fill(mix)?;
        self.line.client.start()?;
        while !mix.rests() {
            if !self.line.waits() { return None }
            looked += self.fill(mix)?;
            if looked > self.line.rate { looked = 0; if !self.line.is_first() { return None } }
        }
        self.line.client.stop()?;
        self.line.client.reset()
    }
    fn fill(&self, mix: &mut Mix) -> Option<u32> {
        let n = self.line.room - self.line.client.waits()?.min(self.line.room);
        if n == 0 { return Some(0) }
        // SAFETY: room for `n` frames of four bytes, ours until it is given back.
        let to = unsafe { core::slice::from_raw_parts_mut(self.render.take(n)? as *mut [i16; 2], n as usize) };
        for f in to { *f = mix.next() }
        self.render.give(n, 0)?;
        Some(n)
    }
}
/// On the real device of this computer, if it has one, and nobody hears it: the session is mute by its own switch.
#[cfg(test)]
mod tests {
    extern crate std;
    use super::*;
    use crate::{Note, Sound, Wave, ask, tests::alone, wasapi::Client};
    use std::{println, sync::atomic::{AtomicBool, AtomicU32}, thread, time::{Duration, Instant}};
    objects! {
        // the client again: what it gives depends on the name one asks by
        ByVolume(0x1cb9ad4c, 0xdbfa, 0x4c32, [0xb1, 0x78, 0xc2, 0xf5, 0x68, 0xa7, 0x03, 0xb2]) { 14 volume(id: &'static Id) -> Volume; }
        ByClock(0x1cb9ad4c, 0xdbfa, 0x4c32, [0xb1, 0x78, 0xc2, 0xf5, 0x68, 0xa7, 0x03, 0xb2]) { 14 clock(id: &'static Id) -> Clock; }
        Volume(0x87ce5498, 0x68d6, 0x44e5, [0x92, 0x15, 0x6d, 0xa4, 0x7e, 0xf8, 0x83, 0xd8]) { 5 mute(on: u32, why: i64); 6 is_mute() -> u32; }
        Clock(0xcd63314f, 0x3fba, 0x4a1b, [0x81, 0x2c, 0xef, 0x96, 0x35, 0x87, 0x28, 0xe7]) { 3 a_second() -> i64; 4 at(to: i64, when: i64); }
    }
    static OPENED: AtomicU32 = AtomicU32::new(0);
    pub fn hush(c: &Client) {
        let v = carb_windows::rt::to::<ByVolume>(c).and_then(|c| c.volume(&Volume::ID)).expect("the volume of the session");
        v.mute(1, 0).expect("mute");
        assert_eq!(v.is_mute(), Some(1));
        OPENED.fetch_add(1, SeqCst);
    }
    static LONG: Wave = Wave::notes(&[Note { hz: 440, ms: 1500 }]);
    #[test]
    fn a_device_plays_and_rests() {
        static SHORT: Wave = Wave::notes(&[Note { hz: 440, ms: 300 }]);
        let _alone = alone();
        let until = |what: &str, f: &dyn Fn() -> bool| { let t = Instant::now(); while !f() { assert!(t.elapsed().as_secs() < 20, "{what}"); thread::sleep(Duration::from_micros(100)) } t.elapsed().as_secs_f64() * 1e3 };
        let mut s = Sound::open();
        let ready = until("it opens", &|| !RUNS.load(SeqCst));
        if READY.with(|r| r.is_none()) { return println!("this computer has no sound") }
        let was = OPENED.load(SeqCst);
        for _ in 0..2 {
            s.play(&SHORT);
            let taken = until("somebody takes it", &|| !asks());
            let over = until("it ends", &|| !RUNS.load(SeqCst));
            println!("ready in {ready:.1} ms, taken in {taken:.2} ms, over in {over:.0} ms");
            assert!((1200.0..5000.0).contains(&over), "300 ms of sound and a second of rest took {over} ms");
        }
        assert_eq!((OPENED.load(SeqCst), READY.with(|r| r.as_ref().map(|o| o.line.client.waits()))), (was, Some(Some(0))), "the same one, and it stands still");
        // the person chooses another device
        READY.with(|r| if let Some(o) = r { o.line.name.clear() });
        s.play(&SHORT);
        until("it ends on the other one", &|| !RUNS.load(SeqCst));
        assert_eq!(OPENED.load(SeqCst), was + 1);
    }
    #[test]
    fn it_goes_on_evenly_and_on_another_device() {
        let _alone = alone();
        rt::pool();
        let Some(mut o) = Open::new() else { return println!("this computer has no sound") };
        let clock = carb_windows::rt::to::<ByClock>(&o.line.client).and_then(|c| c.clock(&Clock::ID)).expect("its clock");
        // in milliseconds: how much was heard, and when that was
        let at = || { let mut v = [0i64; 2]; let p = &raw mut v as i64; clock.at(p, p + 8).expect("where it is"); let v = core::hint::black_box(v); (v[0] as f64 / clock.a_second().expect("its speed") as f64 * 1e3, v[1] as f64 / 1e4) };
        struct Free<T>(T);
        unsafe impl<T> Sync for Free<T> {}
        let (at, done, mut mix) = (&Free(at), &AtomicBool::new(false), Mix::new(0));
        o.line.name.clear();
        ask(&LONG);
        let from = Instant::now();
        thread::scope(|s| {
            let all = s.spawn(move || {
                let at = at;
                let mut all = std::vec::Vec::new();
                while !done.load(SeqCst) {
                    let v = (at.0)();
                    if v.0 > 0.0 { if all.is_empty() { println!("it sounds after {:.1} ms", from.elapsed().as_secs_f64() * 1e3) } all.push(v) }
                    thread::sleep(Duration::from_millis(5));
                }
                all
            });
            let seen = before_others(|| o.sounds(&mut mix)).is_none();
            done.store(true, SeqCst);
            assert!(seen, "it sees that this is not the one");
            let all = all.join().expect("the watcher");
            let (a, b) = (all[0], all[all.len() - 1]);
            println!("{:.1} ms were heard in {:.1} ms", b.0 - a.0, b.1 - a.1);
            // a PC that is busy with everything may lose a moment, and the watcher may come late
            assert!(b.0 - a.0 > 300.0 && ((b.0 - a.0) - (b.1 - a.1)).abs() < 100.0, "a gap: {a:?} {b:?}");
        });
        assert!(!mix.rests(), "half of the note is still to come");
        Open::new().and_then(|o| o.sounds(&mut mix)).expect("and comes on the new one");
        assert!(mix.rests());
    }
}
