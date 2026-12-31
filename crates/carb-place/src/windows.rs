//! The location service of Windows: networks around, a receiver of satellites where there is one, or the address on the net.
//! It has two switches of the person: one for the machine, one for programs like this one.
use super::{BLIND, MAY, May, OFF, is};
use carb_windows::{Mine, SECOND, news, objects, rt::{self, Answer, Event, Id}, visit};
objects! {
    Asks(0x9a8e7571, 0x2df5, 0x4591, [0x9f, 0x87, 0xeb, 0x5f, 0xd8, 0x94, 0xe9, 0xb7]) { 6 ask() -> Asked; }
    Asked(0xde2b24d0, 0xb726, 0x57b1, [0xa7, 0xc5, 0xe5, 0xa1, 0x39, 0x32, 0xb7, 0xde]) { 6 then(a: &'static Answer); }
    Finds(0xa9c3bf62, 0x4524, 0x4989, [0x8a, 0xa9, 0xde, 0x01, 0x9d, 0x2e, 0x55, 0x1f]) { 7 fine(yes: u32); 11 each(ms: u32); 12 state() -> u32; 15 hear(e: &'static Event<Found>) -> i64; 16 leave(which: i64); }
    Found(0x37859ce5, 0x9d1e, 0x46c5, [0xbf, 0x3b, 0x6a, 0xd8, 0xca, 0xc1, 0xa0, 0x93]) { 6 at() -> At; }
    At(0xc18d0454, 0x7d41, 0x4ff7, [0xa9, 0x57, 0x9d, 0xff, 0xb4, 0xef, 0x7f, 0x5b]) { 6 at() -> Point; }
    Point(0xee21a3aa, 0x976a, 0x4c70, [0x80, 0x3d, 0x08, 0x3e, 0xa5, 0x5b, 0xcb, 0xc4]) { 6 lat() -> f64; 7 lon() -> f64; 9 near() -> f64; 13 when() -> i64; }
}
const FINDS: &str = "Windows.Devices.Geolocation.Geolocator";
/// What looks for the place, and the number under which it tells us.
static AT_WORK: Mine<Option<(Finds, i64)>> = Mine::new();
static TOLD: Event<Found> = Event::new(Id(0xdf3c_6164, 0x4e7b, 0x5e8e, [0x9a, 0x7e, 0x13, 0xda, 0x05, 0x9d, 0xec, 0x1e]), |f| {
    let Some(p) = f.at().and_then(|a| a.at()) else { return };
    // from 1601 to 1970
    if let (Some(lat), Some(lon), Some(near), Some(when)) = (p.lat(), p.lon(), p.near(), p.when()) { super::found(lat, lon, near, (when / SECOND - 11_644_473_600) as u32); news() }
});
/// The answer to the question: 1 yes, anything else no. It comes on another thread.
static ANSWER: Answer = Answer::new(Id(0xf352_4c93, 0xe5c7, 0x5b88, [0xbe, 0xdb, 0xd3, 0xe6, 0x37, 0xcf, 0xf2, 0x71]), |n| { is(if n == 1 { May::YES } else { May::NO }); news() });

pub fn open() { rt::begin(); AT_WORK.set(None) }
fn right() -> u32 { rt::right("location").unwrap_or(3) }
pub fn look() {
    is(match AT_WORK.with(|w| w.as_ref().and_then(|w| w.0.state())).flatten() {
        // what looks for the place is the only one who knows the switch of the machine
        Some(0 | 1 | 4) => May::YES,
        Some(2) => BLIND,
        Some(3) => OFF,
        Some(_) => May::CANNOT,
        None => match (right(), MAY.last()) { (4, May::NOTHING | May::ASKED | May::NO) => May::YES, (0 | 2, _) => May::NO, (1 | 3, May::YES | May::NO) => May::NOTHING, (_, is) => is },
    })
}
pub fn ask() {
    if matches!(MAY.last(), May::NO | OFF) { return visit("ms-settings:privacy-location".into()) }
    is(May::ASKED);
    if rt::factory::<Asks>(FINDS).and_then(|a| a.ask()).and_then(|o| o.then(&ANSWER)).is_none() { is(May::CANNOT) }
}
pub fn work(on: bool) -> bool {
    assert!(!cfg!(test), "a test wants to know where we are");
    if !on { AT_WORK.with(|w| if let Some((f, n)) = w.take() { f.leave(n); }); return false }
    let Some(f) = rt::make::<Finds>(FINDS) else { is(May::CANNOT); return false };
    f.fine(1);
    f.each(1000);
    let Some(n) = f.hear(&TOLD) else { is(May::NO); return false };
    AT_WORK.with(|w| *w = Some((f, n)));
    true
}
/// Only what asks nobody and tells nobody: that the system knows these objects, and says how its switches stand.
#[test]
fn the_system_knows_these_objects() {
    rt::begin();
    let a = rt::right("location").expect("how the switch stands");
    assert!(a <= 4, "{a}");
    assert!(rt::factory::<Asks>(FINDS).is_some(), "who asks");
    let f = rt::make::<Finds>(FINDS).expect("what looks for the place");
    assert!(f.fine(1).is_some() && f.each(1000).is_some());
    let s = f.state().expect("its state");
    assert!(s <= 5, "{s}");
}
