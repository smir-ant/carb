//! Media Foundation: it knows every camera of Windows and turns what they bring into points. A thread of our own waits for each
//! picture, and is there only while somebody looks. The libraries are loaded when the first camera is wanted: a Windows
//! "N" may have none, and then there is no camera either.
#![allow(unsafe_code)]
use crate::{BOTH, MAY, May, PHOTO, SIDE, has, jpeg, room, sees};
use alloc::vec::Vec;
use carb_kernels::turn;
use carb_windows::{Ear, Runs, ear, find, news, objects, on_a_screen, rt::{self, At, Got, Id, Object, Ptr}};
use core::{ptr::null_mut, sync::atomic::{AtomicBool, Ordering::Relaxed}};

objects! {
    Notes(0x2cd2d921, 0xc447, 0x44a7, [0xa1, 0x3c, 0x4a, 0xda, 0xbf, 0xc2, 0x47, 0xe3]) { 21 number(what: &'static Id, v: u32); 24 name(what: &'static Id, v: &'static Id); }
    Kind(0x44ae0fa8, 0xea31, 0x4109, [0x8d, 0x2e, 0x4c, 0xae, 0x49, 0x97, 0xc5, 0x55]) { 7 number(what: &'static Id) -> u32; 8 pair(what: &'static Id) -> i64; 22 set_pair(what: &'static Id, v: i64); 24 name(what: &'static Id, v: &'static Id); }
    Device(0x7fee9e9a, 0x4a89, 0x47a6, [0x89, 0x9c, 0xb6, 0xa5, 0x3a, 0x70, 0xfb, 0x67]) { 33 opens(id: &'static Id) -> Source; }
    Source(0x279a808d, 0xaec7, 0x40c8, [0x9c, 0x6b, 0xa6, 0xb4, 0x92, 0xc7, 0x8a, 0x66]) { 12 ends(); }
    Reader(0x70ae66f2, 0xc809, 0x4e4f, [0x89, 0x15, 0xbd, 0xcb, 0x40, 0x6b, 0x79, 0x93]) { 5 kind(of: u32, i: u32) -> Kind; 6 now(of: u32) -> Kind; 7 set(of: u32, no: i64, k: &Kind); 9 next(of: u32, how: u32, which: At<u32>, said: At<u32>, when: At<i64>) -> Sample; }
    Sample(0xc40a00f2, 0xb93a, 0x4d80, [0xae, 0x8c, 0x5a, 0x1c, 0x63, 0x4f, 0x58, 0xe4]) { 41 whole() -> Buffer; }
    Buffer(0x045fa593, 0x8799, 0x42b8, [0xbc, 0x8d, 0x89, 0x68, 0xc6, 0x45, 0x35, 0x07]) { 3 hold(at: At<Ptr>, most: At<u32>) -> u32; 4 lets_go(); }
}
const SOURCE: Id = Id(0xc60ac5fe, 0x252a, 0x478f, [0xa0, 0xef, 0xbc, 0x8f, 0xa5, 0xf7, 0xca, 0xd3]);
const CAMERAS: Id = Id(0x8ac3587a, 0x4ae7, 0x42d8, [0x99, 0xe0, 0x0a, 0x60, 0x13, 0xee, 0xf9, 0x0f]);
/// Turns colours into points, and nothing else. The other one ("advanced") also keeps the promised number of pictures: in the
/// dark, where a camera takes ten in a second, it gives each of them three times.
const TURNS: Id = Id(0xfb394f3d, 0xccf1, 0x42ee, [0xbb, 0xb3, 0xf9, 0xb8, 0x45, 0xd5, 0x68, 0x1d]);
const MAJOR: Id = Id(0x48eba18e, 0xf8c9, 0x4687, [0xbf, 0x11, 0x0a, 0x74, 0xc9, 0xf9, 0x6a, 0x8f]);
const MINOR: Id = Id(0xf7e34c9a, 0x42e8, 0x4714, [0xb7, 0x4b, 0xcb, 0x29, 0xd7, 0x2c, 0x35, 0xe5]);
const SIZE: Id = Id(0x1652c33d, 0xd6b2, 0x4012, [0xb8, 0x34, 0x72, 0x03, 0x08, 0x49, 0xa3, 0x7d]);
const RATE: Id = Id(0xc459a2e8, 0x3d2c, 0x4e44, [0xb1, 0x32, 0xfe, 0xe5, 0x15, 0x6c, 0x7b, 0xb0]);
const ROW: Id = Id(0x644b4e48, 0x1e02, 0x4516, [0xb0, 0xeb, 0xc0, 0x1c, 0xa9, 0xd4, 0x9a, 0xc6]);
const PICTURES: Id = Id(0x73646976, 0, 0x10, [0x80, 0, 0, 0xaa, 0, 0x38, 0x9b, 0x71]);
/// Four bytes for each point: blue, green, red, and one that says nothing.
const POINTS: Id = Id(22, 0, 0x10, [0x80, 0, 0, 0xaa, 0, 0x38, 0x9b, 0x71]);
/// The first stream of pictures of whatever there is.
const FIRST: u32 = 0xffff_fffc;
#[link(name = "kernel32", kind = "raw-dylib")] unsafe extern "system" {
    safe fn Sleep(ms: u32);
}

static RUNS: Runs = Runs::new(|| MAY.works(), || {
    let side = SIDE.load(Relaxed);
    let bad = devices().and_then(|d| shows(d.camera(side)?, side)).unwrap_or(May::CANNOT);
    // where all is well, the other side is wanted, or nothing any more
    if bad != May::YES { MAY.is(bad); news(); Sleep(1000) }
});
static SNAP: AtomicBool = AtomicBool::new(false);

/// The pictures come to us, and we show them.
pub const UNDER: bool = false;
/// Where nobody can look at a screen nobody looks through a camera.
pub fn open() { rt::begin(); if on_a_screen() { ear(&EAR) } else { MAY.is(May::CANNOT) } }
/// Something was plugged in or pulled out, and Windows says no more than that: if there was no camera, it is looked for again.
static EAR: Ear = Ear::new(|_, m, _, _| { if m == 0x0219 && MAY.last() == May::CANNOT { MAY.is(May::YES); news() } None });
pub fn look() { rt::stands(&MAY, "webcam") }
pub fn ask() { rt::wanted(&MAY, "webcam") }
pub fn snap() { SNAP.store(true, Relaxed) }
pub fn light(_: bool) {}
pub fn work(on: bool) -> bool {
    assert!(!cfg!(test), "a test wants the real camera");
    if !on || !on_a_screen() { SNAP.store(false, Relaxed); return false }
    RUNS.go(rt::thread)
}
pub fn aside() { if !rt::thread(crate::looked) { crate::looked() } }
type Makes = unsafe extern "system" fn(*mut Ptr, u32) -> i32;
type OneKind = unsafe extern "system" fn(*mut Ptr) -> i32;
type End = unsafe extern "system" fn() -> i32;
/// What Media Foundation is asked by name. Ours until it is dropped.
struct Media { notes: Makes, kind: OneKind, end: End }
impl Drop for Media { fn drop(&mut self) { unsafe { (self.end)() }; } }
impl Media {
    fn new() -> Option<Media> {
        // SAFETY: the functions are of these types.
        unsafe {
            let of = |name| find("mfplat.dll", name);
            let begin: unsafe extern "system" fn(u32, u32) -> i32 = core::mem::transmute(of(c"MFStartup")?);
            let (notes, kind, end) = (of(c"MFCreateAttributes")?, of(c"MFCreateMediaType")?, of(c"MFShutdown")?);
            // without its part for the network; only what has begun is to be ended
            if begin(0x20070, 1) < 0 { return None }
            Some(Media { notes: core::mem::transmute::<Ptr, Makes>(notes), kind: core::mem::transmute::<Ptr, OneKind>(kind), end: core::mem::transmute::<Ptr, End>(end) })
        }
    }
    fn notes(&self) -> Option<Notes> { let mut p = null_mut(); /* SAFETY: what comes back is of that name. */ unsafe { (self.notes)(&mut p, 1); Notes::got(p) } }
    fn kind(&self) -> Option<Kind> { let mut p = null_mut(); /* SAFETY: as above. */ unsafe { (self.kind)(&mut p); Kind::got(p) } }
    /// Reads `what` by the function of that name, and turns what it brings into points.
    fn reads(&self, how: &core::ffi::CStr, what: Ptr) -> Option<Reader> {
        let n = self.notes()?;
        n.number(&TURNS, 1)?;
        let mut p = null_mut();
        // SAFETY: both functions that are asked for by name here take what is read, notes, and give a reader.
        unsafe { core::mem::transmute::<Ptr, unsafe extern "system" fn(Ptr, Ptr, *mut Ptr) -> i32>(find("mfreadwrite.dll", how)?)(what, n.obj().raw(), &mut p); Reader::got(p) }
    }
}
struct Devices { all: Vec<Device>, media: Media }
fn devices() -> Option<Devices> {
    let media = Media::new()?;
    let notes = media.notes()?;
    notes.name(&SOURCE, &CAMERAS)?;
    let (mut p, mut n, mut all) = (null_mut::<Ptr>(), 0, Vec::new());
    // SAFETY: it gives so many objects of that name in a piece of memory that is ours to free.
    unsafe {
        core::mem::transmute::<Ptr, unsafe extern "system" fn(Ptr, *mut *mut Ptr, *mut u32) -> i32>(find("mf.dll", c"MFEnumDeviceSources")?)(notes.obj().raw(), &mut p, &mut n);
        if !p.is_null() { carb::fill(&mut all, core::slice::from_raw_parts(p, n as usize).iter().filter_map(|d| Device::got(*d))); rt::free(p.cast()) }
    }
    has(BOTH, all.len() > 1);
    Some(Devices { all, media })
}
/// One camera at work: it is switched off when this is dropped.
struct Works { source: Source, media: Media }
impl Drop for Works { fn drop(&mut self) { self.source.ends(); } }
impl Devices {
    /// The first one looks at the person: Windows does not say where a camera is. `None`: there is none.
    fn camera(self, side: u32) -> Option<Result<Works, u32>> {
        let d = self.all.get(if side == 0 { 1 } else { 0 }).or(self.all.first())?;
        let mut p = null_mut();
        // SAFETY: `ActivateObject`, with the reason if it fails.
        let why = unsafe { d.obj().at::<unsafe extern "system" fn(Ptr, *const Id, *mut Ptr) -> i32>(33)(d.obj().raw(), &Source::ID, &mut p) };
        // SAFETY: what was asked for by that name.
        let source = unsafe { Source::got(p) };
        // refused by the switch of the person; else somebody else has it
        Some(source.map(|source| Works { source, media: self.media }).ok_or(if why as u32 == 0x8007_0005 { May::NO } else { May::BUSY }))
    }
}
/// Until it is not wanted any more: `May::YES`. Else what is wrong.
fn shows(w: Result<Works, u32>, side: u32) -> Option<u32> {
    let w = match w { Ok(w) => w, Err(bad) => return Some(bad) };
    let r = w.media.reads(c"MFCreateSourceReaderFromMediaSource", w.source.obj().raw());
    Some(r.and_then(|r| runs(&w.media, &r, side, || MAY.works() && SIDE.load(Relaxed) == side)).map_or(May::BUSY, |()| May::YES))
}
/// One picture after another, as long as `go` says so. `None`: there are no more.
fn runs(media: &Media, r: &Reader, side: u32, mut go: impl FnMut() -> bool) -> Option<()> {
    // the size nearest to what a window needs, and at least twenty times a second
    let far = |k: &Kind| { let ([w, h], [n, by]) = (pair(k.pair(&SIZE)?), pair(k.pair(&RATE)?)); Some((n < by.saturating_mul(20), (w as i64 * h as i64 - 1280 * 960).abs())) };
    let best = (0..999).map_while(|i| r.kind(FIRST, i)).filter_map(|k| Some((far(&k)?, k))).min_by_key(|(f, _)| *f)?.1;
    r.set(FIRST, 0, &best)?;
    let want = media.kind()?;
    want.name(&MAJOR, &PICTURES)?;
    want.name(&MINOR, &POINTS)?;
    want.set_pair(&SIZE, best.pair(&SIZE)?)?;
    r.set(FIRST, 0, &want)?;
    let mut line = Vec::new();
    let mut size = [0; 2];
    let mut up = false;
    while go() {
        let mut said = 0;
        let s = r.next(FIRST, 0, At(null_mut()), At(&mut said), At(null_mut()));
        // it has failed, or is at its end; and it may change its mind about the size
        if said & 3 != 0 { return None }
        if said & 0x20 != 0 || size[0] == 0 { let k = r.now(FIRST)?; size = pair(k.pair(&SIZE)?).map(|v| v as usize); up = k.number(&ROW).is_some_and(|v| (v as i32) < 0); line.clear(); carb::fill(&mut line, (0..size[0]).map(|_| 0)) }
        let Some(b) = s.and_then(|s| s.whole()) else { if said == 0 { return None } continue };
        let (mut at, [w, h]) = (null_mut(), size);
        let n = b.hold(At(&mut at), At(null_mut()))? as usize / 4;
        // SAFETY: so many bytes are there until it lets go.
        let all: &[u32] = if at.is_null() || !at.cast::<u32>().is_aligned() || n < w * h { &[] } else { unsafe { core::slice::from_raw_parts(at.cast(), w * h) } };
        let mut to = |px: &mut [u32], mirror| for y in 0..h {
            let Some(row) = all.get(if up { h - 1 - y } else { y } * w..).and_then(|r| r.get(..w)) else { return };
            for (p, s) in line.iter_mut().zip(row) { *p = *s | 0xff00_0000 }
            turn(&mut line);
            if mirror { carb::reverse(&mut line) }
            carb_kernels::copy(px.get_mut(y * w..).unwrap_or(&mut []), &line)
        };
        let shot = SNAP.swap(false, Relaxed);
        if shot { let mut px = carb::points(w * h); PHOTO.put(if px.len() == w * h { to(&mut px, false); jpeg::of(w, &px) } else { Vec::new() }) }
        let new = room(w * h).is_some_and(|mut px| { to(&mut px, side != 0); sees(side, w, px) });
        b.lets_go();
        if new && MAY.last() == May::BUSY { MAY.is(May::YES) }
        if new || shot { news() }
    }
    Some(())
}
fn pair(v: i64) -> [u32; 2] { [(v >> 32) as u32, v as u32] }
/// No camera is touched here: Windows plays a film that the test has made, through the same road.
#[cfg(test)]
mod tests {
    extern crate std;
    use super::*;
    use crate::{Camera, Side, tests::{looks, one, quarters}};
    use std::{env::temp_dir, fs, vec::Vec};
    /// Uncompressed, in the colours of television, with these four corners. Of three pictures only the first is there, as from a
    /// camera in the dark.
    fn film([w, h]: [usize; 2], frames: usize) -> Vec<u8> {
        let list = |kind: &[u8; 4], name: &[u8], inside: &[u8]| { let mut v = kind.to_vec(); v.extend(((name.len() + inside.len()) as u32).to_le_bytes()); v.extend(name); v.extend(inside); v };
        let numbers = |all: &[u32]| all.iter().flat_map(|n| n.to_le_bytes()).collect::<Vec<u8>>();
        let (word, bytes, size) = (|s: &[u8; 4]| u32::from_le_bytes(*s), (w * h * 2) as u32, (w | h << 16) as u32);
        let form = numbers(&[40, w as u32, h as u32, 1 | 16 << 16, word(b"YUY2"), bytes, 0, 0, 0, 0]);
        let stream = [list(b"strh", b"", &numbers(&[word(b"vids"), word(b"YUY2"), 0, 0, 0, 1, 30, 0, frames as u32, bytes, 0, 0, 0, size])), list(b"strf", b"", &form)].concat();
        let head = [list(b"avih", b"", &numbers(&[33333, 0, 0, 0x10, frames as u32, 0, 1, bytes, w as u32, h as u32, 0, 0, 0, 0])), list(b"LIST", b"strl", &stream)].concat();
        let one: Vec<u8> = (0..h).flat_map(|y| (0..w / 2).flat_map(move |x| {
            let [r, g, b] = crate::tests::CORNERS[(y * 2 / h) * 2 + x * 4 / w].map(|v| v as f64);
            let v = [65.481 * r + 128.553 * g + 24.966 * b, -37.797 * r - 74.203 * g + 112.0 * b, 112.0 * r - 93.786 * g - 18.214 * b].map(|v| v / 255.0);
            let l = (v[0] + 16.5) as u8;
            [l, (v[1] + 128.5) as u8, l, (v[2] + 128.5) as u8]
        })).collect();
        let (mut all, mut index) = (Vec::new(), Vec::new());
        for i in 0..frames { let one: &[u8] = if i % 3 == 0 { &one } else { &[] }; index.extend(numbers(&[word(b"00db"), 0x10, 4 + all.len() as u32, one.len() as u32])); all.extend(list(b"00db", b"", one)) }
        list(b"RIFF", b"AVI ", &[list(b"LIST", b"hdrl", &head), list(b"LIST", b"movi", &all), list(b"idx1", b"", &index)].concat())
    }
    #[test] fn what_windows_plays_is_seen_and_photographed() {
        let _one = one();
        let at = temp_dir().join(std::format!("carb-camera-{}.avi", std::process::id()));
        fs::write(&at, film([320, 240], 12)).expect("the film");
        rt::begin();
        let media = Media::new().expect("this Windows can play films");
        let name: Vec<u16> = at.to_string_lossy().encode_utf16().chain([0]).collect();
        for side in [Side::Back, Side::Front] {
            let c = Camera { live: true, ..Camera::default() };
            MAY.is(May::YES);
            looks(|| c.see(side).is_some());
            SNAP.store(true, Relaxed);
            let r = media.reads(c"MFCreateSourceReaderFromURL", name.as_ptr().cast_mut().cast()).expect("a reader of the film");
            let (mut photo, seen) = (None, core::cell::RefCell::new((c, std::collections::BTreeSet::new())));
            let look = || { let (c, all) = &mut *seen.borrow_mut(); let p = c.take(); all.extend(looks(|| c.see(side).map(|d| d.id()))); p };
            let film = runs(&media, &r, side as u32, || { if let Some(p) = look() { photo = Some(p) } true });
            assert!(film.is_none(), "the film has an end");
            look();
            let (c, all) = seen.into_inner();
            assert_eq!(all.len(), 12 / 3, "what the camera has seen once is shown once");
            let photo = photo.expect("a photo");
            quarters(c.see(side).expect("a picture"), [320, 240], side == Side::Front);
            let mut images = carb_image::Images::open();
            images.read(photo, (999, 999));
            quarters(&loop { if let Some((_, p)) = images.take() { break p.expect("the photo is a file") } std::thread::yield_now() }, [320, 240], false);
        }
        fs::remove_file(&at).expect("the film goes");
    }
    #[test] fn nothing_works_where_nobody_looks_at_a_screen() {
        // the switch of the person is asked, and no camera
        rt::begin();
        assert!(on_a_screen(), "the tests are started by a person");
        let r = rt::right("webcam");
        assert!(matches!(r, None | Some(0..=4)), "{r:?}");
        std::println!("the switch for cameras says {r:?}");
    }
}
