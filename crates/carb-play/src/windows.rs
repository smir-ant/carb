//! The player of Windows. The keys of a keyboard and of headphones steer it by themselves, and the panel of the sound shows what plays.
#![allow(unsafe_code)]
use super::{AT, EYE, WHICH, FILM, IS, LONG, Relaxed, Said, is, sees};
use alloc::{borrow::Cow, string::String, vec::Vec};
use carb::{Drawing, Grow, Last};
use carb_windows::{Mine, find, news, objects, rt::{self, Event, Got, Id, Object, Ptr, Stream, Text}};
use core::{mem::transmute, ptr::null_mut};

objects! {
    Player(0x381a83cb, 0x6fff, 0x499b, [0x8d, 0x64, 0x28, 0x85, 0xdf, 0xc1, 0x24, 0x9e]) {
        19 mute(on: u32); 25 opened(e: &'static Event<Player>) -> i64; 29 failed(e: &'static Event<Failed>) -> i64; 45 play(); 46 rest();
    }
    Source(0xbd4f8897, 0x1423, 0x4c3e, [0x82, 0xc5, 0x0f, 0xb1, 0xaf, 0x94, 0xf7, 0x15]) { 9 stream(s: &Stream); }
    Keys(0x3c841218, 0x2123, 0x4fc5, [0x90, 0x82, 0x2f, 0x88, 0x3f, 0x77, 0xbd, 0xf5]) { 6 keys() -> Panel; }
    Panel(0x99fa3ff4, 0x1742, 0x42a6, [0x90, 0x2e, 0x08, 0x7d, 0x41, 0xf9, 0x65, 0xec]) { 8 shows() -> Shows; }
    Shows(0x8abbc53e, 0xfa55, 0x4ecf, [0xad, 0x8e, 0xc9, 0x84, 0xe5, 0xdd, 0x15, 0x50]) { 7 kind(n: u32); 12 music() -> Music; 17 now(); }
    Music(0x6bbf0c59, 0xd0a0, 0x4d26, [0x92, 0xa0, 0xf9, 0x78, 0xe1, 0xd1, 0x8e, 0x7b]) { 6 is() -> Text; 7 title(t: &Text); }
    More(0xee0660da, 0x031b, 0x4feb, [0xbd, 0x9b, 0x92, 0xe0, 0xa0, 0xa8, 0xd2, 0x99]) { 24 session() -> Session; }
    Session(0xc32b683d, 0x0407, 0x41ba, [0x89, 0x46, 0x8b, 0x34, 0x5a, 0x5a, 0x54, 0x35]) {
        6 turned(e: &'static Event<Session>) -> i64; 10 sought(e: &'static Event<Session>) -> i64; 27 long() -> i64; 28 at() -> i64; 29 to(at: i64); 30 state() -> u32; 38 high() -> u32; 39 wide() -> u32;
    }
    Films(0xcfe537fd, 0xf86a, 0x4446, [0xbf, 0x4d, 0xc8, 0xe7, 0x92, 0xb7, 0xb4, 0xb3]) { 6 came(e: &'static Event<Player>) -> i64; 9 serves(on: u32); 10 copy(to: &Place); }
    Failed(0x2744e9b9, 0xa7e3, 0x4f16, [0xba, 0xc4, 0x79, 0x14, 0xeb, 0xc0, 0x83, 0x01]) {}
    Place(0x0bf4a146, 0x13c1, 0x4694, [0xbe, 0xe3, 0x7a, 0xbf, 0x15, 0xea, 0xf5, 0x86]) {}
    Device(0xdb6f6ddb, 0xac77, 0x4e88, [0x82, 0x53, 0x81, 0x9d, 0xf9, 0xbb, 0xf1, 0x40]) { 5 texture(what: i64, with: i64) -> Texture; }
    Work(0xc0bfa96c, 0xe089, 0x44fb, [0x8e, 0xaf, 0x26, 0xf8, 0x79, 0x61, 0x90, 0xda]) { 14 map(t: &Texture, part: u32, how: u32, wait: u32, to: i64); }
    Texture(0x6f15aaf2, 0xd208, 0x4e89, [0x9a, 0xb4, 0x48, 0x95, 0x35, 0xd3, 0x4f, 0x9c]) {}
    Dxgi(0xcafcb56c, 0x6ac3, 0x4889, [0xbf, 0x47, 0x9e, 0x23, 0xbb, 0xd2, 0x60, 0xec]) {}
}
static NOW: Mine<Option<Player>> = Mine::new();
static NAME: Last<String> = Last::new();
static OPENED: Event<Player> = Event::new(PLAYER, |p| { named(p); says(p); news() });
static TURNED: Event<Session> = Event::new(Id(0x7c70_f38d, 0x2aa1, 0x5522, [0xa6, 0xd6, 0x34, 0xb5, 0x2b, 0x98, 0x8a, 0xe7]), |s| { stands(s); news(); });
static FAILED: Event<Failed> = Event::new(Id(0x362c_45a7, 0x3a0a, 0x5e27, [0x99, 0xce, 0xcf, 0xf6, 0xd1, 0xb7, 0x70, 0xe1]), |_| { is(Said::Cannot as u32, 0, 0); news() });
static CAME: Event<Player> = Event::new(PLAYER, |p| { shot(p); });
/// Who hears of a player, with nothing more to say.
const PLAYER: Id = Id(0xf1a6_a51e, 0xd078, 0x5c40, [0xba, 0x3f, 0x34, 0x88, 0x70, 0xba, 0x5c, 0x87]);
/// Ten millionths of a second in a thousandth.
const MS: i64 = 10_000;

pub fn open() { rt::begin(); NOW.set(None) }
fn new() -> Option<Player> {
    let p = rt::make::<Player>("Windows.Media.Playback.MediaPlayer")?;
    #[cfg(test)] p.mute(1)?;
    p.opened(&OPENED)?;
    let s = session(&p)?;
    s.turned(&TURNED)?;
    s.sought(&TURNED)?;
    p.failed(&FAILED)?;
    // the pictures come to us, and we show them
    let f = rt::to::<Films>(&p)?;
    f.came(&CAME)?;
    f.serves(1)?;
    Some(p)
}
fn session(p: &Player) -> Option<Session> { rt::to::<More>(p)?.session() }
pub fn put(file: Cow<'static, [u8]>, name: &str) {
    let went = NOW.with(|now| {
        if now.is_none() { *now = new() }
        let p = now.as_ref()?;
        p.rest();
        let mut s = String::new();
        s.add(name);
        NAME.put(s);
        rt::to::<Source>(p)?.stream(&rt::stream(&file)?)
    }).flatten();
    // some editions of Windows are sold without a player
    if went.is_none() { is(Said::Cannot as u32, 0, 0) }
}
/// The panel of the sound says it by its name. Only once it is open: what was said before that the player takes back.
fn named(p: &Player) -> Option<()> {
    let shows = rt::to::<Keys>(p)?.keys()?.shows()?;
    // music, or the panel does not say what it is
    shows.kind(1)?;
    NAME.with(|n| shows.music()?.title(&Text::new(n.as_ref()?)))?;
    shows.now()
}
fn with(f: impl FnOnce(&Player)) { NOW.with(|p| if let Some(p) = p { f(p) }); }
pub fn go(on: bool) {
    with(|p| {
        if !on { p.rest(); return }
        // it does not begin anew by itself
        says(p);
        if AT.load(Relaxed) >= LONG.load(Relaxed) && let Some(s) = session(p) { s.to(0); }
        p.play();
    })
}
pub fn to(ms: u32) { with(|p| { session(p).and_then(|s| s.to(ms as i64 * MS)); }) }
pub fn look() { with(says) }
fn says(p: &Player) { if let Some(s) = session(p) { stands(&s) } }
fn stands(s: &Session) {
    let said = match s.state() { Some(1) => Said::Begins, Some(2 | 3) => Said::Plays, Some(4) => Said::Rests, _ => return };
    // one that was refused stays so
    if IS.load(Relaxed) == Said::Cannot as u32 { return }
    is(said as u32, (s.at().unwrap_or(0) / MS) as u32, (s.long().unwrap_or(0) / MS) as u32)
}
/// Whoever begins to look sees what is there already.
pub fn eye(on: bool) { if on { with(|p| { shot(p); }) } }

/// Where the player draws, and where we can read that.
struct Art { size: [u32; 2], work: Work, to: Place, on: Texture, reads: Texture }
// SAFETY: one thread at a time has it.
unsafe impl Send for Art {}
static ART: Last<Art> = Last::new();
#[repr(C)] struct Kind { size: [u32; 2], /** one picture, as it is */ mips: u32, all: u32, /** red, green, blue, as a picture has them */ form: u32, fine: [u32; 2], use_: u32, bind: u32, reads: u32, more: u32 }
#[repr(C)] struct Seen { at: *const u8, row: u32, all: u32 }
/// More points than this no window of ours needs.
const MOST: u32 = 1280;
fn art(size: [u32; 2]) -> Option<Art> {
    let (d, work) = rt::graphics::<Device, Work>()?;
    let made = |use_, bind, reads| { let k = Kind { size, mips: 1, all: 1, form: 28, fine: [1, 0], use_, bind, reads, more: 0 }; d.texture(&raw const k as i64, 0) };
    let (on, reads) = (made(0, 0x28, 0)?, made(3, 0, 0x2_0000)?);
    let mut p = null_mut();
    // SAFETY: the function is of this type, and what it gives is an object that has the name of a place to draw.
    let to = unsafe {
        let over: unsafe extern "system" fn(Ptr, *mut Ptr) -> i32 = transmute(find("d3d11.dll", c"CreateDirect3D11SurfaceFromDXGISurface")?);
        over(rt::to::<Dxgi>(&on)?.obj().raw(), &mut p);
        rt::to::<Place>(&rt::Any::got(p)?)?
    };
    Some(Art { size, work, to, on, reads })
}
/// What the film shows now goes to the window, if somebody looks. On a thread of the player, or on ours.
fn shot(p: &Player) -> Option<()> {
    let of = WHICH.load(Relaxed);
    let s = session(p)?;
    let [w, h] = [s.wide()?, s.high()?];
    if w == 0 || h == 0 { return None }
    FILM.store(of, Relaxed);
    if !EYE.works() { return None }
    let size = if w > MOST { [MOST, (h * MOST / w).max(1)] } else { [w, h] };
    let a = match ART.take() { Some(a) if a.size == size => a, _ => art(size)? };
    rt::to::<Films>(p)?.copy(&a.to)?;
    let mut px = Vec::new();
    // SAFETY: both functions are of this type and say nothing; what was mapped is ours to read, row by row, until it is given back.
    unsafe {
        let o = a.work.obj();
        o.at::<unsafe extern "system" fn(Ptr, Ptr, Ptr)>(47)(o.raw(), a.reads.obj().raw(), a.on.obj().raw());
        let mut m = Seen { at: core::ptr::null(), row: 0, all: 0 };
        a.work.map(&a.reads, 0, 1, 0, &raw mut m as i64)?;
        for y in 0..size[1] as usize { for p in core::slice::from_raw_parts(m.at.add(y * m.row as usize).cast::<u32>(), size[0] as usize) { px.add(*p | 0xFF00_0000) } }
        o.at::<unsafe extern "system" fn(Ptr, Ptr, u32)>(15)(o.raw(), a.reads.obj().raw(), 0);
    }
    ART.put(a);
    sees(of, Drawing::solid(size[0] as i32, px));
    news();
    Some(())
}
/// The player of this computer, and nobody hears it: it is mute.
#[cfg(test)]
mod tests {
    use super::*;
    use crate::Player as Ours;
    use std::{println, thread::sleep, time::{Duration, Instant}, vec};
    fn until(what: &str, mut f: impl FnMut() -> bool) { let t = Instant::now(); while !f() { assert!(t.elapsed().as_secs() < 20, "{what}: {} at {:?}", IS.load(Relaxed), [&crate::AT, &crate::LONG].map(|n| n.load(Relaxed))); pump(); sleep(Duration::from_millis(5)) } }
    #[link(name = "user32", kind = "raw-dylib")] unsafe extern "system" { fn PeekMessageW(m: *mut [u64; 6], w: Ptr, from: u32, to: u32, take: u32) -> i32; fn DispatchMessageW(m: *const [u64; 6]) -> isize; }
    /// What the thread of the window does all the time.
    fn pump() { let mut m = [0; 6]; unsafe { while PeekMessageW(&mut m, null_mut(), 0, 0, 1) != 0 { DispatchMessageW(&m); } } }
    #[test]
    fn it_plays_rests_goes_elsewhere_and_ends() {
        let mut p = Ours::open();
        // two seconds of a hum
        let mut wav = [&b"RIFF"[..], &(32036u32).to_le_bytes(), b"WAVEfmt ", &16u32.to_le_bytes(), &[1, 0, 1, 0], &8000u32.to_le_bytes(), &16000u32.to_le_bytes(), &[2, 0, 16, 0], b"data", &32000u32.to_le_bytes()].concat();
        wav.extend((0..16000).flat_map(|i| (if i / 40 % 2 == 0 { 900i16 } else { -900 }).to_le_bytes()));
        p.put(wav, "hum");
        if p.said() == Said::Cannot { return println!("this Windows has no player") }
        until("it is ready", || { p.at(); look(); p.said() == Said::Rests });
        assert!((1990..2010).contains(&p.at()[1]), "{:?}", p.at());
        p.go(true);
        until("it goes on", || p.said() == Said::Plays && p.at()[0] > 200);
        p.go(false);
        until("it rests", || p.said() == Said::Rests);
        let was = p.at()[0];
        sleep(Duration::from_millis(200));
        look();
        assert!(p.at()[0] - was < 50 && was < 1500, "it rests, and goes from {was} to {}", p.at()[0]);
        p.to(1700);
        p.go(true);
        until("it is elsewhere, and goes on", || p.said() == Said::Plays && p.at()[0] >= 1700);
        until("it ends", || p.said() == Said::Rests);
        p.go(true);
        until("it begins anew", || p.said() == Said::Plays && (100..900).contains(&p.at()[0]));
        // the panel of the sound says it by its name
        let title = NOW.with(|p| p.as_ref().and_then(|p| rt::to::<Keys>(p)?.keys()?.shows()?.music()?.is())).flatten().expect("its name");
        assert_eq!(title.string(), "hum");
        // a film: sky, a ball that is thrown over a field; it is seen while it rests, and goes on when it plays
        carb::seen(true);
        carb::look(0, || p.see().is_some());
        p.put(&include_bytes!("../../../examples/polygon/film.mp4")[..], "a ball");
        let sees = |p: &mut Ours| { p.news(); p.see().map(|d| ([d.w(), d.h()], [d.px()[0], d.px()[130 * 240 + 5]], d.px().to_vec())) };
        until("its first picture", || sees(&mut p).is_some());
        let near = |a: u32, b: [u8; 3]| a >> 24 == 255 && a.to_le_bytes().iter().zip(b).all(|(a, b)| a.abs_diff(b) < 12);
        let (size, [sky, field], first) = sees(&mut p).unwrap();
        assert!(size == [240, 136] && near(sky, [150, 200, 245]) && near(field, [70, 125, 95]), "{size:?} {sky:x} {field:x}");
        p.go(true);
        until("the ball flies", || p.said() == Said::Plays && sees(&mut p).is_some_and(|s| s.2 != first));
        // whoever has looked goes away
        go(false);
        until("nobody looks, and it rests", || p.said() == Said::Rests);
        p.put(vec![7; 5000], "nothing of the kind");
        until("such a file is refused", || p.said() == Said::Cannot);
    }
}
