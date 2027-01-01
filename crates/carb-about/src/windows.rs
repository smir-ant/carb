use super::{Net, known, on, power, speaks};
pub fn open() {}
pub fn machine() {
    let (maker, model) = (says("SystemManufacturer"), says("SystemProductName"));
    // the name in the registry still says 10 on 11
    let build = carb_windows::known("SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion", "CurrentBuildNumber").parse::<u32>().unwrap_or(0);
    let (cores, memory) = carb_windows::size();
    known([&maker, &model, "Windows", match build { 22_000.. => "11", 10_240.. => "10", _ => "" }], cores, memory);
}
pub fn language() { speaks(&carb_windows::language()) }
fn says(name: &str) -> alloc::string::String { carb_windows::known("HARDWARE\\DESCRIPTION\\System\\BIOS", name) }
pub fn look() {
    power(carb_windows::power());
    super::room(carb_windows::room());
    on(net(carb_windows::net()));
}
fn net(is: Option<[u32; 3]>) -> Net {
    match is { Some([1 | 2, ..]) => Net::No, Some([_, cost, abroad]) if matches!(cost, 2 | 3) || abroad != 0 => Net::Counted, Some([3 | 4, 1, _]) => Net::Free, _ => Net::Yes }
}
/// The same from another side of the system: exact, but it takes a third of a second each time.
#[test]
fn this_machine_says_what_it_is() {
    use carb_windows::{objects, rt::{self, Text}};
    objects! {
        Wishes(0x01bf4326, 0xed37, 0x4e96, [0xb0, 0xe9, 0xc1, 0x34, 0x0d, 0x1e, 0xa1, 0x58]) { 9 languages() -> Texts; }
        Texts(0x2f13c006, 0xa03a, 0x5f69, [0xb0, 0x90, 0x75, 0xa4, 0x3e, 0x33, 0x42, 0x3e]) { 6 at(i: u32) -> Text; }
        Nets(0x5074f851, 0x950d, 0x4165, [0x9c, 0x15, 0x36, 0x56, 0x19, 0x48, 0x1e, 0xea]) { 7 out() -> Line; }
        Line(0x71ba143c, 0x598e, 0x49d0, [0x84, 0xeb, 0x8f, 0xeb, 0xae, 0xdc, 0xc1, 0x95]) { 7 reaches() -> u32; 9 cost() -> Cost; }
        Cost(0xbad7d829, 0x3416, 0x4b10, [0xa2, 0x02, 0xba, 0xc0, 0xb0, 0x75, 0xbd, 0xae]) { 6 kind() -> u32; }
    }
    let _one = super::tests::ONE.lock().unwrap_or_else(|e| e.into_inner());
    rt::begin();
    language();
    let a = super::About { live: true };
    let m = a.machine();
    assert!(m.system == "Windows" && matches!(m.version, "10" | "11") && m.cores > 0 && m.memory > 512, "{m:?}");
    let first = rt::factory::<Wishes>("Windows.System.UserProfile.GlobalizationPreferences").and_then(|w| w.languages()).and_then(|l| l.at(0)).expect("the languages").string();
    assert_eq!(a.language().split('-').next(), first.split('-').next(), "the language");
    let line = rt::factory::<Nets>("Windows.Networking.Connectivity.NetworkInformation").expect("the networks").out();
    let there = match line.map(|l| (l.reaches(), l.cost().and_then(|c| c.kind()))) { Some((Some(2 | 3), Some(1))) => Net::Free, Some((Some(2 | 3), Some(2 | 3))) => Net::Counted, Some((Some(2 | 3), _)) => Net::Yes, _ => Net::No };
    assert_eq!(net(carb_windows::net()), there, "the network");
    look();
    assert!(a.battery().is_none_or(|b| b.percent <= 100));
}
#[test]
fn what_a_network_costs() {
    for (is, n) in [([1, 0, 0], Net::No), ([2, 1, 0], Net::No), ([3, 1, 0], Net::Free), ([4, 1, 0], Net::Free), ([3, 0, 0], Net::Yes), ([3, 2, 0], Net::Counted), ([3, 3, 0], Net::Counted), ([3, 1, 1], Net::Counted), ([0, 0, 0], Net::Yes), ([5, 0, 0], Net::Yes)] { assert_eq!(net(Some(is)), n, "{is:?}") }
}
