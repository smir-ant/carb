//! The kernel itself, by the words that every driver of a camera understands (V4L2): no desktop and no library has to be there
//! for it. A camera that only a library can drive, as some of the newest laptops have, is none here.
//!
//! What it sends is either points as they are, or a JPEG for every picture: that is how the fine ones get through a cable
//! thirty times a second.
#![allow(unsafe_code)]
use crate::{BOTH, MAY, May, PHOTO, SIDE, has, jpeg, room, sees};
use alloc::{boxed::Box, vec::Vec};
use carb::{Grow, reverse};
use carb_kernels::yuyv;
use carb_linux::{Fd, Runs, Theirs, news, now, thread, wait};
use core::sync::atomic::{AtomicBool, Ordering::Relaxed};

const YUYV: u32 = u32::from_le_bytes(*b"YUYV");
const MJPG: u32 = u32::from_le_bytes(*b"MJPG");
/// So the kernel says that this person may not.
const REFUSED: [i32; 2] = [13, 1];
static RUNS: Runs = Runs::new(|| MAY.works(), || {
    let side = SIDE.load(Relaxed);
    if let Err(bad) = eye(side).and_then(|e| shows(&e, side, || MAY.works() && SIDE.load(Relaxed) == side)) {
        MAY.is(bad);
        news();
        let from = now();
        while MAY.works() && now().wrapping_sub(from) < 1000 { wait(&[], 50); }
    }
});
static SNAP: AtomicBool = AtomicBool::new(false);

/// The pictures come to us, and we show them.
pub const UNDER: bool = false;
/// Nobody asks here: who sits at the desktop may use its cameras, and whether that is so shows when one is opened.
pub fn open() { MAY.is(May::YES) }
pub fn look() {}
pub fn ask() { MAY.is(May::YES) }
pub fn snap() { SNAP.store(true, Relaxed) }
pub fn light(_: bool) {}
pub fn aside() { carb_linux::aside(Box::new(crate::looked)) }
pub fn work(on: bool) -> bool {
    assert!(!cfg!(test), "a test wants the real camera");
    if !on { SNAP.store(false, Relaxed) }
    on && RUNS.go(thread)
}
/// What a camera can send, how large, and how long one takes, in parts of a second.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Kind { form: u32, size: [u32; 2], every: [u32; 2] }
impl Kind {
    fn points(&self) -> u32 { let [w, h] = self.size; w.saturating_mul(h) }
    /// At least twenty in a second.
    fn is_quick(&self) -> bool { self.every[0].saturating_mul(20) <= self.every[1] }
}
/// One camera: where it is, and what it can.
struct Eye { path: Vec<u8>, kinds: Vec<Kind> }
impl Eye {
    /// The size nearest to what a window needs, and at least twenty times a second; points as they are where both can be.
    fn live(&self) -> Option<Kind> { self.kinds.iter().copied().min_by_key(|k| (!k.is_quick(), k.points().abs_diff(1280 * 960), k.form != YUYV)) }
    /// The largest, however slow; and rather the file that the camera makes itself.
    fn fine(&self) -> Option<Kind> { self.kinds.iter().copied().max_by_key(|k| (k.points(), k.form == MJPG)) }
}
/// Asks a camera, or tells it: `v` is a structure of the kernel, word by word, and its size is a part of the question.
fn does<const N: usize>(f: &Fd, n: u32, way: u32, v: &mut [u32; N]) -> Result<(), i32> {
    // SAFETY: with memory of its own (`MAPPED`) no structure used here holds an address.
    unsafe { f.does(b'V', n, way, v) }
}
const TELL: u32 = 1;
const HEAR: u32 = 2;
/// Pictures come in; and they lie in memory that the camera has, and we see.
const PICTURES: u32 = 1;
const MAPPED: u32 = 1;
/// The first one looks at the person: the kernel does not say where a camera is. A machine that has one shows that.
fn eye(side: u32) -> Result<Eye, u32> {
    let (mut all, mut refused) = (Vec::new(), false);
    for i in 0..64u8 {
        let mut path = Vec::new();
        path.add(b"/dev/video".as_slice());
        if i > 9 { path.add(b'0' + i / 10); }
        path.add(b'0' + i % 10);
        match Fd::device(&path) { Ok(f) => { let kinds = kinds(&f); if !kinds.is_empty() { all.add(Eye { path, kinds }); } } Err(why) => refused |= REFUSED.contains(&why) }
    }
    has(BOTH, all.len() > 1);
    all.truncate(if side == 0 { 2 } else { 1 });
    all.pop().ok_or(if refused { May::NO } else { May::CANNOT })
}
/// Nothing for what is no camera: one is there twice, and the second of them only counts pictures; and what receives television.
fn kinds(f: &Fd) -> Vec<Kind> {
    let (mut all, mut can) = (Vec::new(), [0; 26]);
    let _ = does(f, 0, HEAR, &mut can);
    // what this one can, if it says so; else what the device can as a whole
    let can = if can[21] >> 31 != 0 { can[22] } else { can[21] };
    if can & 1 == 0 || can & 1 << 16 != 0 || can & 1 << 26 == 0 { return all }
    for form in [YUYV, MJPG] {
        for i in 0..99 {
            let mut v = [0; 11];
            (v[0], v[1]) = (i, form);
            if does(f, 74, HEAR | TELL, &mut v).is_err() { break }
            // one size after another; or whatever is wanted, from here to there
            if v[2] == 1 { all.add(kind(f, form, [v[3], v[4]])); continue }
            let to = |want: u32, least: u32, most: u32| want.min(most).max(least);
            all.add(kind(f, form, [to(1280, v[3], v[4]), to(960, v[6], v[7])]));
            all.add(kind(f, form, [v[4], v[7]]));
            break
        }
    }
    all
}
/// With the pace that is nearest to thirty in a second. A camera that says nothing of it has that.
fn kind(f: &Fd, form: u32, size: [u32; 2]) -> Kind {
    let mut best = None;
    for i in 0..99 {
        let mut v = [0; 13];
        (v[0], v[1], v[2], v[3]) = (i, form, size[0], size[1]);
        if does(f, 75, HEAR | TELL, &mut v).is_err() { break }
        let far = |[n, by]: [u32; 2]| (by as u64 * 100).checked_div(n as u64).unwrap_or(0).abs_diff(3000);
        if best.is_none_or(|b| far([v[5], v[6]]) < far(b)) { best = Some([v[5], v[6]]) }
        if v[4] != 1 { break }
    }
    Kind { form, size, every: best.unwrap_or([1, 30]) }
}
/// One picture as it has come: its bytes, how large it is, and how far one row is from the next.
struct Came<'a> { form: u32, b: &'a [u8], size: [usize; 2], row: usize }
impl Came<'_> {
    /// Its points, as wide as it is. `None`: it is broken, which happens on the way through a cable.
    fn px(&self, mirror: bool, to: Option<Vec<u32>>) -> Option<Vec<u32>> {
        let [w, h] = self.size;
        if self.form == YUYV {
            let mut px = to?;
            for (to, from) in px.chunks_mut(w.max(1)).zip(self.b.chunks(self.row.max(1))) { yuyv(to, from); if mirror { reverse(to) } }
            return Some(px)
        }
        let (size, mut px) = carb_image::read(&jpeg::whole(self.b), [w as u64, h as u64])?;
        if w == 0 || size != [w as u32, h as u32] { return None }
        let mut rows = px.as_mut_slice();
        while let Some((row, more)) = core::mem::take(&mut rows).split_at_mut_checked(w) { if mirror { reverse(row) } for p in row { *p |= 0xff00_0000 } rows = more }
        Some(px)
    }
}
/// One picture after another, until `take` has enough; it is asked with `None` while there is none.
fn film(eye: &Eye, k: Kind, mut take: impl FnMut(Option<Came<'_>>) -> bool) -> Result<(), i32> {
    let f = Fd::device(&eye.path)?;
    let mut v = [0; 52];
    (v[0], v[2], v[3], v[4]) = (PICTURES, k.size[0], k.size[1], k.form);
    does(&f, 5, HEAR | TELL, &mut v)?;
    let (form, size, row) = (v[4], [v[2] as usize, v[3] as usize], v[6] as usize);
    if form != k.form { return Err(0) }
    let mut pace = [0; 51];
    (pace[0], pace[3], pace[4]) = (PICTURES, k.every[0], k.every[1]);
    // one that has a pace of its own keeps it
    let _ = does(&f, 22, HEAR | TELL, &mut pace);
    let mut many = [4, PICTURES, MAPPED, 0, 0];
    does(&f, 8, HEAR | TELL, &mut many)?;
    let (mut all, slot) = (Vec::new(), |i: u32| { let mut b = [0; 22]; (b[0], b[1], b[15]) = (i, PICTURES, MAPPED); b });
    for i in 0..many[0] {
        let mut b = slot(i);
        does(&f, 9, HEAR | TELL, &mut b)?;
        all.add(Theirs::of(&f, b[18] as usize, b[16] as i64).ok_or(0)?);
        does(&f, 15, HEAR | TELL, &mut slot(i))?;
    }
    does(&f, 18, TELL, &mut [PICTURES])?;
    let mut last = now();
    // all of it is let go of with `f`
    loop {
        if wait(&[(&f, false)], 200) == 0 { if now().wrapping_sub(last) > 5000 { return Err(0) }
            if !take(None) { return Ok(()) } continue }
        let mut b = slot(0);
        does(&f, 17, HEAR | TELL, &mut b)?;
        last = now();
        // one that says itself that it is broken is none
        let came = all.get(b[0] as usize).filter(|_| b[3] & 0x40 == 0).and_then(|m| m.bytes().get(..b[2] as usize)).map(|b| Came { form, b, size, row });
        if !take(came) { return Ok(()) }
        does(&f, 15, HEAR | TELL, &mut slot(b[0]))?;
    }
}
/// Until `goes` says no. A photo is taken with the finest that the camera has, and then the film goes on.
fn shows(eye: &Eye, side: u32, mut goes: impl FnMut() -> bool) -> Result<(), u32> {
    let why = |e: i32| if REFUSED.contains(&e) { May::NO } else { May::BUSY };
    let (live, mut fine) = (eye.live().ok_or(May::CANNOT)?, eye.fine().ok_or(May::CANNOT)?);
    loop {
        let mut snap = false;
        film(eye, live, |came| {
            if let Some(c) = came {
                let [w, h] = c.size;
                snap |= SNAP.swap(false, Relaxed);
                if snap && fine == live { snap = !photo(&c) }
                let px = c.px(side != 0, if c.form == YUYV { room(w * h) } else { None });
                if px.is_some_and(|px| sees(side, w, px)) { if MAY.last() == May::BUSY { MAY.is(May::YES) } news() }
            }
            goes() && !(snap && fine != live)
        }).map_err(why)?;
        if !snap || !goes() { return Ok(()) }
        // at first they are too dark or too light
        let (mut n, mut done) = (0, false);
        let ended = film(eye, fine, |came| { if let Some(c) = came { n += 1; done = n > 5 && photo(&c) } !done && goes() });
        news();
        // then as it is seen
        if ended.is_err() { fine = live; SNAP.store(true, Relaxed) }
    }
}
/// As others see the person. `false`: this one is broken.
fn photo(c: &Came<'_>) -> bool {
    let [w, h] = c.size;
    let mut px = Vec::new();
    if c.form == YUYV { px = carb::points(w * h); if px.len() != w * h { return false } }
    let Some(px) = c.px(false, Some(px)) else { return false };
    PHOTO.put(if c.form == MJPG { jpeg::whole(c.b) } else { jpeg::of(w, &px) });
    true
}
#[test] fn the_best_of_what_a_camera_has() {
    let k = |form, w, h, every| Kind { form, size: [w, h], every: [1, every] };
    // as most of them are: points only small or slowly
    let e = Eye { path: Vec::new(), kinds: Vec::from([k(YUYV, 640, 480, 30), k(YUYV, 1280, 720, 10), k(YUYV, 1920, 1080, 5), k(MJPG, 640, 480, 30), k(MJPG, 1280, 720, 30), k(MJPG, 1920, 1080, 30)]) };
    assert_eq!((e.live(), e.fine()), (Some(k(MJPG, 1280, 720, 30)), Some(k(MJPG, 1920, 1080, 30))));
    let e = Eye { path: Vec::new(), kinds: Vec::from([k(YUYV, 320, 240, 30), k(YUYV, 640, 480, 30), k(MJPG, 640, 480, 30)]) };
    assert_eq!((e.live(), e.fine()), (Some(k(YUYV, 640, 480, 30)), Some(k(MJPG, 640, 480, 30))));
}
/// The kernel has a camera that is not real (`vivid`): bars of colour from white to black.
#[cfg(test)] mod tests {
    use super::*;
    use crate::{Camera, Side, tests::{looks, one}};
    use carb::Drawing;
    use std::{println, vec};
    /// Low in the picture, where no word lies over them.
    fn bars(d: &Drawing, mirror: bool) {
        let (w, h) = (d.w() as usize, d.h() as usize);
        let mut seen: vec::Vec<[u8; 3]> = (0..8).map(|i| { let [r, g, b, _] = d.px()[h * 9 / 10 * w + w * (2 * i + 1) / 16].to_le_bytes(); [r, g, b] }).collect();
        if mirror { seen.reverse() }
        let (on, off) = (150..=225, 0..=40);
        for (i, c) in seen.iter().enumerate() {
            // white, yellow, cyan, green, magenta, red, blue, black
            let want = [[1, 1, 1], [1, 1, 0], [0, 1, 1], [0, 1, 0], [1, 0, 1], [1, 0, 0], [0, 0, 1], [0, 0, 0]][i];
            assert!(c.iter().zip(want).all(|(c, on_)| if on_ == 1 { on.contains(c) } else { off.contains(c) }), "bar {i} is {c:?}: {seen:?}");
        }
    }
    #[test] fn the_kernel_shows_its_bars() {
        let _one = one();
        let e = match eye(0) { Ok(e) => e, Err(_) => return println!("there is no such service here: camera") };
        // a computer that somebody works at has a real one: it stays as it is
        let mut can = [0; 26];
        let named = |f: Fd| { let _ = does(&f, 0, HEAR, &mut can); can[..2].iter().flat_map(|w: &u32| w.to_le_bytes()).take(5).eq(*b"vivid") };
        if !Fd::device(&e.path).is_ok_and(named) { return println!("there is no such service here: a camera that is not real") }
        println!("{} of {} kinds, live {:?}, fine {:?}", std::string::String::from_utf8_lossy(&e.path), e.kinds.len(), e.live(), e.fine());
        for side in [Side::Back, Side::Front] {
            let e = eye(side as u32).ok().expect("there was one just now");
            assert_eq!(e.path, if side == Side::Front { b"/dev/video0" } else { b"/dev/video1" }, "each side has its own");
            let mut c = Camera { live: true, ..Camera::default() };
            MAY.is(May::YES);
            looks(|| c.see(side).is_some());
            assert!(c.both(), "the guest has two");
            SNAP.store(true, Relaxed);
            let (from, mut photo, mut n) = (now(), None, 0);
            shows(&e, side as u32, || { if let Some(p) = c.take() { photo = Some(p) } n += looks(|| c.see(side).is_some()) as u32; (photo.is_none() || n < 9) && now().wrapping_sub(from) < 20_000 }).expect("it sees");
            bars(looks(|| c.see(side)).expect("a picture"), side == Side::Front);
            let (size, px) = carb_image::read(&photo.expect("a photo"), [9999, 9999]).expect("the photo is a file");
            assert_eq!(Some(size), e.fine().map(|k| k.size), "the photo is as fine as it can be");
            bars(&Drawing::solid(size[0] as i32, px), false);
            // one that somebody has is not to be had
            let f = Fd::device(&e.path).ok().expect("it opens");
            does(&f, 8, HEAR | TELL, &mut [4, PICTURES, MAPPED, 0, 0]).expect("we have it");
            assert_eq!(shows(&e, side as u32, || true).err(), Some(May::BUSY));
        }
    }
}
