//! What the kernel and the system have written down, and two services that every desktop of Debian has: UPower knows the
//! battery, NetworkManager what the network costs.
use super::{Net, known, on, power, speaks};
use alloc::{boxed::Box, string::String};
use carb::Grow;
use carb_linux::{aside, bus::{Bus, Put}, env, file, news, now, path, utf8, wait};
use core::sync::atomic::{AtomicBool, AtomicU32, Ordering::Relaxed};

fn read(path: &str) -> String { utf8(&file(path.as_bytes()).unwrap_or_default()) }
pub fn open() {}
pub fn machine() {
    let os = [read("/etc/os-release"), read("/usr/lib/os-release")];
    let os = os.iter().find(|s| !s.is_empty()).map_or("", |s| s);
    let (name, version) = (word(os, "NAME"), word(os, "VERSION_ID"));
    let memory = read("/proc/meminfo").lines().find_map(|l| l.strip_prefix("MemTotal:")?.trim().strip_suffix(" kB")?.parse::<u64>().ok()).unwrap_or(0) * 1024;
    known([&read("/sys/class/dmi/id/sys_vendor"), &read("/sys/class/dmi/id/product_name"), if name.is_empty() { "Linux" } else { &name }, &version], many(&read("/sys/devices/system/cpu/online")), memory);
}
pub fn language() {
    // the first is a list of the person's own; without another country or language nobody sets it
    for v in [c"LANGUAGE", c"LC_ALL", c"LC_MESSAGES", c"LANG"] {
        let s = env(v).and_then(|v| v.to_str().ok()).unwrap_or("").split(':').next().unwrap_or("");
        if !super::tag(s).is_empty() { return speaks(s) }
    }
}
/// `NAME="Debian GNU/Linux"`: as a shell would read it.
fn word(all: &str, name: &str) -> String {
    let mut s = String::new();
    let v = all.lines().find_map(|l| l.strip_prefix(name)?.strip_prefix('=')).unwrap_or("").trim();
    for c in v.trim_matches(['"', '\'']).chars() { if c != '\\' { s.add(c); } }
    s
}
/// Of `0-3,6`: five.
fn many(s: &str) -> u32 {
    s.trim().split(',').filter_map(|r| { let (a, b) = r.split_once('-').unwrap_or((r, r)); Some(b.parse::<u32>().ok()?.checked_sub(a.parse().ok()?)?.saturating_add(1)) }).fold(0, u32::saturating_add)
}
pub fn look() { super::room(path("").and_then(|p| carb_linux::room(&p))); nets(); hear() }
/// As the service has said it last: 1 and 3 the person pays by the amount, or perhaps; 2 and 4 not, or perhaps not.
static COSTS: AtomicU32 = AtomicU32::new(0);
fn nets() { on(if !goes_out() { Net::No } else { match COSTS.load(Relaxed) { 1 | 3 => Net::Counted, 2 | 4 => Net::Free, _ => Net::Yes } }) }
/// There is a way to everywhere, whoever has made it.
fn goes_out() -> bool {
    read("/proc/net/route").lines().any(|l| { let mut w = l.split_ascii_whitespace(); w.nth(1) == Some("00000000") && w.nth(5) == Some("00000000") })
        || read("/proc/net/ipv6_route").lines().any(|l| { let mut w = l.split_ascii_whitespace(); w.next().is_some_and(|to| to.bytes().all(|b| b == b'0')) && w.next() == Some("00") && w.last().is_some_and(|d| d != "lo") })
}
const POWER: &str = "org.freedesktop.UPower";
const NETS: &str = "org.freedesktop.NetworkManager";
/// Whom to ask, about which thing, and by which name: there is a battery, how full it is, the machine lives on it, what the
/// network costs.
const ASKED: [[&str; 4]; 4] = [
    [POWER, "/org/freedesktop/UPower/devices/DisplayDevice", "org.freedesktop.UPower.Device", "IsPresent"], [POWER, "/org/freedesktop/UPower/devices/DisplayDevice", "org.freedesktop.UPower.Device", "Percentage"],
    [POWER, "/org/freedesktop/UPower", POWER, "OnBattery"], [NETS, "/org/freedesktop/NetworkManager", NETS, "Metered"],
];
fn ask(b: &mut Bus) -> [u32; 4] { ASKED.map(|[who, path, about, name]| { let mut p = Put::default(); p.s(about).s(name); b.call([who, path, "org.freedesktop.DBus.Properties", "Get"], "ss", p) }) }
/// If not all of them answer within a moment, what was known until now stands. One at a time.
fn hear() {
    static BUSY: AtomicBool = AtomicBool::new(false);
    if BUSY.swap(true, Relaxed) { return }
    aside(Box::new(|| {
        if let Some(mut b) = Bus::system() {
            let (mut asked, mut is, until) = (ask(&mut b), [None; 4], now().wrapping_add(4000));
            while asked != [0; 4] && let left @ 1.. = until.wrapping_sub(now()) as i32 && b.send() && wait(&[(b.sock(), false)], left) != 0 && b.hear(|mut m| {
                let Some((a, to)) = asked.iter_mut().zip(&mut is).find(|(a, _)| m.answers != 0 && **a == m.answers) else { return };
                *a = 0;
                if !m.failed { *to = match m.body.g() { "d" => Some((f64::from_bits(m.body.t()) + 0.5) as u32), "b" | "u" => Some(m.body.u()), _ => None } }
            }) {}
            if asked == [0; 4] {
                let [there, full, alone, costs] = is;
                power(full.filter(|_| there == Some(1)).map(|p| (p, alone == Some(0))));
                COSTS.store(costs.unwrap_or(0), Relaxed);
                nets();
            }
        }
        BUSY.store(false, Relaxed);
        news()
    }))
}
/// The real services understand the letters: whatever they answer, it is no complaint about how we speak.
#[test]
fn the_services_understand_us() {
    let Some(mut b) = Bus::system() else { return };
    let (asked, mut left) = (ask(&mut b), 60);
    let mut open = asked;
    while left > 0 && open != [0; 4] {
        assert!(b.send(), "the bus has hung up: a letter of ours is broken");
        left -= 1;
        if wait(&[(b.sock(), false)], 500) == 0 { continue }
        assert!(b.hear(|mut m| {
            let Some(i) = asked.iter().position(|a| *a == m.answers) else { return };
            open[i] = 0;
            if !m.failed { let kind = m.body.g(); assert_eq!(kind, ["b", "d", "b", "u"][i], "{:?}", ASKED[i]); return }
            let why = m.body.s();
            std::println!("there is no such service here: {:?}: {why}", ASKED[i]);
            // there may be no such service, but one that is there knows these names
            assert!(!why.contains("No such property") && !why.contains("does not exist") && !why.contains("nvalid"), "{:?}: {why}", ASKED[i]);
        }), "the bus has hung up: a letter of ours is broken");
    }
}
#[test]
fn this_machine_says_what_it_is() {
    let _one = super::tests::ONE.lock().unwrap_or_else(|e| e.into_inner());
    let m = super::About { live: true }.machine();
    assert!(!m.system.is_empty() && m.cores > 0 && m.memory > 64, "{m:?}");
}
#[test]
fn what_is_written_down_is_read() {
    let os = "PRETTY_NAME=\"Debian GNU/Linux 13 (trixie)\"\nNAME=\"Debian GNU/Linux\"\nVERSION_ID=\"13\"\nID=debian\nODD='it\\'s'\n";
    for (n, v) in [("NAME", "Debian GNU/Linux"), ("VERSION_ID", "13"), ("ID", "debian"), ("ODD", "it's"), ("VERSION", ""), ("NAM", "")] { assert_eq!(word(os, n), v, "{n}") }
    for (s, n) in [("0-3,6\n", 5), ("0\n", 1), ("0-11", 12), ("", 0), ("3-1", 0), ("0-4294967295,1", u32::MAX), ("x-y,2", 1)] { assert_eq!(many(s), n, "{s}") }
}
