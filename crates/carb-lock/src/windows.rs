//! Windows Hello: a face, a finger or a code. The system says at once if none of them is set up.
use carb_windows::{Hwnd, news, objects, rt::{self, Answer, Id, Object, Text}, window};
use super::{CANNOT, NO, Relaxed, SAID, WAITS, YES};
objects! {
    // `RequestVerificationForWindowAsync`: a program with a window of its own says over which window to ask
    Asks(0x39e050c3, 0x4e74, 0x441a, [0x8d, 0xc0, 0xb8, 0x11, 0x04, 0xdf, 0x94, 0x9c]) { 6 ask(w: Hwnd, why: &Text, kind: &'static Id) -> Asked; }
    Asked(0xfd596ffd, 0x2318, 0x558f, [0x9d, 0xbe, 0xd2, 0x1d, 0xf4, 0x37, 0x64, 0xa5]) { 6 then(a: &'static Answer); }
}
/// It was the owner; there is nothing to ask by, nobody has set it up, or it is forbidden; the person did not.
static ANSWER: Answer = Answer::new(Id(0x0cffc6c9, 0x4c2b, 0x5cd4, [0xb3, 0x8c, 0x7b, 0x8d, 0xf3, 0xff, 0x5a, 0xfb]), |n| { SAID.store(match n { 0 => YES, 1..=3 => CANNOT, _ => NO }, Relaxed); news() });
pub fn open() { rt::begin() }
pub fn ask(why: &str) -> u32 {
    let asked = rt::factory::<Asks>("Windows.Security.Credentials.UI.UserConsentVerifier").and_then(|a| a.ask(window(), &Text::new(why), &Asked::ID)).and_then(|o| o.then(&ANSWER));
    if asked.is_none() { CANNOT } else { WAITS }
}
/// The same way without a question on the screen: whether there is something to ask by.
#[test]
fn the_system_answers_on_its_own_thread() {
    extern crate std;
    use core::sync::atomic::AtomicI32;
    objects! {
        Can(0xaf4f3f91, 0x564c, 0x4ddc, [0xb8, 0xb5, 0x97, 0x34, 0x47, 0x62, 0x7c, 0x65]) { 6 can() -> CanBe; }
        CanBe(0xddd384f3, 0xd818, 0x5d83, [0xab, 0x4b, 0x32, 0x11, 0x9c, 0x28, 0x58, 0x7c]) { 6 then(a: &'static Answer); }
    }
    static CAME: AtomicI32 = AtomicI32::new(-2);
    static A: Answer = Answer::new(Id(0x28988174, 0xace2, 0x5c15, [0xa0, 0xdf, 0x58, 0x0a, 0x26, 0xd9, 0x42, 0x94]), |n| CAME.store(n, Relaxed));
    rt::begin();
    rt::factory::<Can>("Windows.Security.Credentials.UI.UserConsentVerifier").and_then(|c| c.can()).and_then(|o| o.then(&A)).expect("the system takes the question");
    for _ in 0..500 { if CAME.load(Relaxed) != -2 { break } std::thread::sleep(std::time::Duration::from_millis(10)) }
    assert!((0..=4).contains(&CAME.load(Relaxed)), "{}", CAME.load(Relaxed));
}
