//! Windows reads pictures with its own part for that (WIC), on a thread of its pool: every kind it knows, also those a
//! person has added.
#![allow(unsafe_code)]
use crate::{Job, turn, whole, zeros};
use alloc::boxed::Box;
use carb_windows::{news, objects, rt::{self, At, Id, Ptr}};
use core::ptr::null_mut;

/// What a note of a picture says; here only a number of two bytes (kind 18) is of interest.
#[repr(C, align(8))] #[derive(Default)] struct Said { kind: u16, rest: [u16; 3], v: u16, more: [u16; 7] }
objects! {
    Maker(0xec5ec8a9, 0xc395, 0x4314, [0x9c, 0x77, 0x54, 0xd7, 0xa9, 0x35, 0xff, 0x70]) { 4 open(s: &Stream, whose: At<Id>, how: u32) -> File; 10 format() -> Format; 11 scale() -> Scale; 14 stream() -> Stream; }
    Stream(0x135ff860, 0x22b7, 0x4ddf, [0xb0, 0xf6, 0x21, 0x8f, 0x4f, 0x29, 0x9a, 0x43]) { 16 of(b: At<u8>, n: u32); }
    File(0x9edde9e7, 0x8dee, 0x47ea, [0x99, 0xdf, 0xe6, 0xfa, 0xf2, 0xed, 0x44, 0xbf]) { 13 frame(i: u32) -> Frame; }
    Frame(0x3b16811b, 0x6a43, 0x4ec9, [0xa8, 0x13, 0x3d, 0x93, 0x0c, 0x13, 0xb9, 0x40]) { 3 size(w: At<u32>, h: At<u32>); 8 notes() -> Notes; }
    Notes(0x30989668, 0xe1c9, 0x4597, [0xb3, 0x95, 0x45, 0x8e, 0xed, 0xb8, 0x08, 0xdf]) { 5 get(name: At<u16>, to: At<Said>); }
    Format(0x00000301, 0xa8f2, 0x4877, [0xba, 0x0a, 0xfd, 0x2b, 0x66, 0x45, 0xfb, 0x94]) { 8 of(s: &Frame, to: &'static Id, rough: u32, colours: At<u8>, clear: At<u8>, kind: u32); }
    Scale(0x00000302, 0xa8f2, 0x4877, [0xba, 0x0a, 0xfd, 0x2b, 0x66, 0x45, 0xfb, 0x94]) { 7 rows(part: At<[i32; 4]>, row: u32, n: u32, to: At<u32>); 8 of(s: &Format, w: u32, h: u32, how: u32); }
}
static WIC: Id = Id(0xcacaf262, 0x9370, 0x4615, [0xa1, 0x3b, 0x9f, 0x55, 0x39, 0xda, 0x4c, 0x0a]);
/// Bytes B, G, R, A, premultiplied: only so may points be mixed. What makes them smaller gives others back in this order too.
static POINTS: Id = Id(0x6fddc324, 0x4e03, 0x4bfe, [0xb1, 0x85, 0x3d, 0x77, 0x76, 0x8d, 0xc9, 0x10]);
/// Every point the mean of what it covers ("Fant").
const MEAN: u32 = 3;
#[link(name = "kernel32", kind = "raw-dylib")] unsafe extern "system" { fn TrySubmitThreadpoolCallback(f: unsafe extern "system" fn(Ptr, Ptr), with: Ptr, how: Ptr) -> i32; }

/// From now on every thread of the pool may use objects.
pub fn open() { rt::pool() }
pub fn read(job: Job) {
    unsafe extern "system" fn go(_: Ptr, job: Ptr) {
        // SAFETY: the box that was made below; it is given to one thread, once.
        let mut job = unsafe { Box::from_raw(job.cast::<Job>()) };
        let ok = points(&mut job).is_some();
        job.is(ok);
        news();
    }
    let job = Box::into_raw(Box::new(job)).cast();
    // SAFETY: as above; if the pool takes nothing, here and now.
    unsafe { if TrySubmitThreadpoolCallback(go, job, null_mut()) == 0 { go(null_mut(), job) } }
}
/// `None`: it is no picture, or nothing of it can be read.
fn points(job: &mut Job) -> Option<()> {
    let all = rt::create::<Maker>(&WIC)?;
    // the file is read where it lies: the job outlives every object here
    let s = all.stream()?;
    s.of(At(job.file.as_mut_ptr()), job.file.len().try_into().ok()?)?;
    let frame = all.open(&s, At(null_mut()), 0)?.frame(0)?;
    let ([mut w, mut h], mut held) = ([0; 2], Said::default());
    frame.size(At(&mut w), At(&mut h))?;
    let name: [u16; 25] = core::array::from_fn(|i| b"System.Photo.Orientation\0"[i] as u16);
    if let Some(notes) = frame.notes() { notes.get(At(name.as_ptr().cast_mut()), At(&mut held)); }
    let held = if held.kind == 18 && held.v < 9 { held.v as u8 } else { 1 };
    [w, h] = turn::seen([w, h], held);
    if !job.fit(w, h) { return None }
    let [w, h] = turn::seen(job.size, held);
    let (format, scale) = (all.format()?, all.scale()?);
    format.of(&frame, &POINTS, 0, At(null_mut()), At(null_mut()), 0)?;
    scale.of(&format, w, h, MEAN)?;
    let mut row = zeros(w as usize)?;
    // row by row: of a file cut off there is what comes before the end
    for y in 0..h {
        let read = scale.rows(At(&mut [0, y as i32, w as i32, 1]), w * 4, w * 4, At(row.as_mut_ptr()));
        if read.is_none() { return (y > 0).then_some(()) }
        for p in &mut row { *p = whole(p.swap_bytes().rotate_right(8)) }
        turn::lay(&mut job.px, [w, h], held, y, &row);
    }
    Some(())
}
