//! GeoClue, the service that knows the place on GNOME, on Xfce and on every other desktop of Debian: by the networks around, a
//! phone or a receiver on the same network, the address on the net. The person decides by a switch of the desktop, and a
//! program outside of a box is not asked about. It is spoken to directly: the portal does it no other way, only in its own
//! name, and is not there on every desktop.
use super::{MAY, May, OFF, found, is};
use alloc::string::String;
use carb::Grow;
use carb_linux::{app, bus::{Bus, Get, Line, Put}, news, start, wall};
#[cfg(test)] use carb_linux::wait;

const GEO: &str = "org.freedesktop.GeoClue2";
const CLIENT: &str = "org.freedesktop.GeoClue2.Client";
const VALUES: &str = "org.freedesktop.DBus.Properties";
static LINE: Line = Line::new();
pub fn open() { is(May::YES) }
pub fn look() {}
/// There is no question, only the switch.
pub fn ask() { if MAY.last() == OFF { start("gnome-control-center", &["privacy"], None, None); } }
/// The service forgets us when the line ends.
pub fn work(on: bool) -> bool {
    assert!(!cfg!(test), "a test wants to know where we are");
    if !on { LINE.cut(); return false }
    LINE.open(Bus::system(), |b| { seek(b); }, || { is(May::CANNOT); news() }) || { is(May::CANNOT); false }
}
/// As long as the line is there, and somebody to ask.
fn seek(mut b: Bus) -> Option<()> {
    let who = b.call([GEO, "/org/freedesktop/GeoClue2/Manager", "org.freedesktop.GeoClue2.Manager", "GetClient"], "", Put::default());
    let (mut client, mut begins) = (String::new(), 0);
    loop {
        // perhaps it is switched on by now
        let off = MAY.last() == OFF && begins == 0;
        if !b.waits(if off { 3000 } else { -1 })? { begins = begin(&mut b, &client); continue }
        let (mut known, mut moved, mut gone) = (false, String::new(), false);
        gone |= !b.hear(|mut m| match m.answers {
            0 if m.member == "LocationUpdated" => { m.body.s(); moved = carb::own(m.body.s()); }
            0 => {}
            n if n == who => if m.failed { gone = true } else { client.add(m.body.s()); known = true },
            n if n == begins => { begins = 0; is(if m.failed { OFF } else { May::YES }); news() }
            // the rest are answers to `GetAll`, or say nothing
            _ => if !m.failed && place(m.body) { news() },
        });
        if gone { return None }
        if known {
            b.listen("type='signal',sender='org.freedesktop.GeoClue2',interface='org.freedesktop.GeoClue2.Client'");
            let mut name = Put::default();
            name.s(CLIENT).s("DesktopId").g("s").s(app()[1]);
            b.call([GEO, &client, VALUES, "Set"], "ssv", name);
            // as exactly as it can: 8
            let mut fine = Put::default();
            fine.s(CLIENT).s("RequestedAccuracyLevel").g("u").u(8);
            b.call([GEO, &client, VALUES, "Set"], "ssv", fine);
            begins = begin(&mut b, &client);
        }
        if !moved.is_empty() { let mut of = Put::default(); of.s("org.freedesktop.GeoClue2.Location"); b.call([GEO, &moved, VALUES, "GetAll"], "s", of); }
    }
}
fn begin(b: &mut Bus, client: &str) -> u32 { b.call([GEO, client, CLIENT, "Start"], "", Put::default()) }
/// All that is known of a place, each with its name. `false`: this is something else.
fn place(mut g: Get<'_>) -> bool {
    let (mut lat, mut lon, mut near, mut when) = (f64::NAN, f64::NAN, f64::NAN, 0);
    g.u();
    loop {
        g.one();
        match (g.s(), g.g()) {
            (name, "d") => { let v = f64::from_bits(g.t()); match name { "Latitude" => lat = v, "Longitude" => lon = v, "Accuracy" => near = v, _ => {} } }
            (_, "s") => { g.s(); }
            (_, "(tt)") => { g.one(); when = g.t(); g.t(); }
            _ => break,
        }
    }
    // the clock of a satellite may be ahead of ours
    let now = wall() / 1000;
    found(lat, lon, near, if when == 0 { now } else { when.min(now) } as u32);
    !lat.is_nan()
}
/// The letters are understood: whatever the service of this machine answers, it is no complaint about how we speak.
#[test]
fn the_service_understands_us() {
    let Some(mut b) = Bus::system() else { return };
    let who = b.call([GEO, "/org/freedesktop/GeoClue2/Manager", "org.freedesktop.GeoClue2.Manager", "GetClient"], "", Put::default());
    let (mut client, mut asked, mut begins, mut left) = (String::new(), [0; 3], 0, 60);
    while left > 0 {
        assert!(b.send(), "the bus has hung up: a letter of ours is broken");
        left -= 1;
        if wait(&[(b.sock(), false)], 500) == 0 { continue }
        let mut known = false;
        assert!(b.hear(|mut m| {
            let why = if m.failed { m.body.s() } else { "" };
            if m.answers == who { if m.failed { std::println!("there is no such service here: {why}"); left = 0 } else { client.add(m.body.s()); known = true } }
            else if m.answers != 0 && asked.contains(&m.answers) { assert!(!m.failed, "{why}") }
            else if m.answers != 0 && m.answers == begins { std::println!("the person lets us: {}, {why}", !m.failed); assert!(!m.failed || !why.contains("nvalid")); left = 0 }
        }), "the bus has hung up: a letter of ours is broken");
        if known {
            let (mut name, mut fine, mut all) = (Put::default(), Put::default(), Put::default());
            name.s(CLIENT).s("DesktopId").g("s").s("a.b.carb");
            fine.s(CLIENT).s("RequestedAccuracyLevel").g("u").u(8);
            all.s(CLIENT);
            asked = [b.call([GEO, &client, VALUES, "Set"], "ssv", name), b.call([GEO, &client, VALUES, "Set"], "ssv", fine), b.call([GEO, &client, VALUES, "GetAll"], "s", all)];
            begins = begin(&mut b, &client);
        }
    }
}
