use super::{*, ndef::{BEGINS, read, write}};
use std::{format, string::ToString, sync::Mutex, vec};
/// The statics are one for the whole program, and tests run side by side.
static ONE: Mutex<()> = Mutex::new(());
fn text(s: &str) -> Note { Note::Text(s.to_string()) }
fn address(s: &str) -> Note { Note::Address(s.to_string()) }

/// By hand after the text of the standard, not by `write`.
#[test] fn tags_as_others_write_them() {
    let hello = b"\xd1\x01\x10T\x02enHello, World!";
    assert_eq!(read(hello), [text("Hello, World!")]);
    assert_eq!(read(b"\xd1\x01\x0cU\x01example.org"), [address("http://www.example.org")]);
    // two records, the second with a name and a length of four bytes
    assert_eq!(read(b"\x91\x01\x05U\x04a.io\x49\x01\x00\x00\x00\x05\x02Tid\x02ruHi"), [address("https://a.io"), text("Hi")]);
    // letters of two bytes, and half a letter at the end
    assert_eq!(read(b"\xd1\x01\x07T\x82ru\x04\x14\x04\x30"), [text("Да")]);
    assert_eq!(read(b"\xd1\x01\x09T\x82ru\xff\xfe\x14\x04\x30\x04"), [text("Да")], "the small byte first");
    assert_eq!(read(b"\xd1\x01\x06T\x82ru\x04\x14\x04"), [text("Д")]);
    // an address with its title and an icon nobody asked for
    let inside = b"\x91\x01\x05U\x04a.io\x11\x01\x05T\x02enHi\x52\x09\x01image/gif*";
    let mut poster = vec![0xd1, 2, inside.len() as u8];
    poster.extend(b"Sp");
    poster.extend(inside);
    assert_eq!(read(&poster), [address("https://a.io"), text("Hi")]);
    assert_eq!(read(b"\xb1\x01\x03T\x02en\x36\x00\x02He\x56\x00\x03llo"), [text("Hello")], "in pieces, and only the first says what it is");
    // the kind is itself the address
    assert_eq!(read(b"\xd3\x0c\x00https://a.io"), [address("https://a.io")]);
    // empty, of a foreign kind, of a beginning that nobody has agreed on, and not of letters
    assert_eq!(read(b"\xd0\x00\x00"), []);
    assert_eq!(read(b"\x92\x0a\x02text/plainHi\x54\x01\x01xy"), []);
    assert_eq!(read(b"\xd1\x01\x05U\x24a.io"), [address("a.io")]);
    assert_eq!(read(b"\xd1\x01\x05T\x00a\xffbc"), [text("a\u{fffd}bc")]);
    assert_eq!(read(b"\xd1\x02\x0dSp\xd1\x02\x08Sp\xd1\x01\x04U\x04a.b"), [], "a poster in a poster is not opened");
}
#[test] fn every_beginning_of_an_address() {
    for (i, b) in BEGINS.iter().enumerate() {
        let s = format!("{b}x/й?a=1");
        let (n, all) = (address(&s), write(&address(&s)));
        assert_eq!(read(&all), [n], "{s}");
        assert_eq!(all[4] as usize, i, "{s} is written as short as it can be");
        let mut by_hand = vec![0xd1, 1, 9, b'U', i as u8];
        by_hand.extend("x/й?a=1".bytes());
        assert_eq!(read(&by_hand), [address(&s)], "{i}");
    }
    assert_eq!(write(&address("https://www.a.io")), b"\xd1\x01\x05U\x02a.io");
    assert_eq!(write(&text("Hi")), b"\xd1\x01\x06T\x03undHi");
}
#[test] fn what_is_written_is_read() {
    for n in [1, 2, 250, 251, 252, 253, 254, 255, 256, 257, 5000, 70_000] {
        for s in ["ж".repeat(n), "a".repeat(n)] { for n in [text(&s), address(&s)] { assert!(read(&write(&n)) == [n], "a note of {} bytes is another one when it is read", s.len()) } }
    }
}
/// Cut short, with bytes turned into others, and made of nothing but chance: it ends, and there is no more than there was.
#[test] fn any_byte_may_be_a_lie() {
    let mut seed = 0x9e37_79b9u32;
    let mut next = || { seed ^= seed << 13; seed ^= seed >> 17; seed ^= seed << 5; seed };
    let good = [write(&text("Поднесите метку к телефону")), write(&address("https://example.org/a?b=c")), b"\xd1\x02\x15Sp\x91\x01\x05U\x04a.io\x51\x01\x09T\x82ru\x04\x14\x04\x30\x04\x30".to_vec(), b"\xb1\x01\x03T\x02en\x36\x00\x02He\x56\x00\x03llo".to_vec(), write(&text(&"long ".repeat(80)))];
    let fits = |b: &[u8], all: &[Note]| { let n: usize = all.iter().map(|n| { let (Note::Text(s) | Note::Address(s)) = n; s.len() }).sum(); assert!(n <= b.len() * 27, "{} bytes from {}", n, b.len()) };
    for g in &good {
        assert!(!read(g).is_empty());
        for n in 0..g.len() { fits(g, &read(&g[..n])) }
        for _ in 0..20_000 {
            let mut b = g.clone();
            for _ in 0..next() % 4 + 1 { let i = next() as usize % b.len(); b[i] = next() as u8 }
            fits(&b, &read(&b));
        }
    }
    for _ in 0..50_000 { let b: Vec<u8> = (0..next() % 60).map(|_| next() as u8).collect(); fits(&b, &read(&b)) }
}
#[test] fn it_looks_only_while_it_may() {
    let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
    let n = Nfc { live: true, ..Nfc::default() };
    carb::seen(true);
    for (is, said, works) in [(May::NOTHING, Said::Nothing, false), (May::YES, Said::Waits, true), (May::NO, Said::No, false), (OFF, Said::No, true), (May::CANNOT, Said::Cannot, false)] {
        MAY.is(is);
        carb::look(0, || assert_eq!((n.said(), n.can()), (said, is != May::CANNOT)));
        assert_eq!(MAY.works(), works, "{said:?}");
    }
    carb::seen(false);
}
#[test] fn a_tag_is_said_once() {
    let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
    let mut n = Nfc { live: true, ..Nfc::default() };
    for (code, wrote) in [(0, None), (1, Some(true)), (2, Some(false))] {
        came(Kind::Card, vec![1, 2], vec![text("a")], 0);
        came(Kind::Key, vec![3, 4], vec![text("b")], code);
        assert_eq!(n.held(), Some(Tag { kind: Kind::Key, id: vec![3, 4], says: vec![text("b")], wrote }), "the newest");
        assert_eq!(n.held(), None, "and only once");
    }
}
/// The bytes are those that the makers print for their chips.
#[test] fn a_thing_is_known_by_what_it_answers() {
    for (n, is) in [(0x00, Kind::Sticker), (0x08, Kind::Key), (0x09, Kind::Key), (0x18, Kind::Key), (0x20, Kind::Card), (0x28, Kind::Card), (0x38, Kind::Card), (0x04, Kind::Unknown),
        (256, Kind::Unknown), (288, Kind::Card), (512, Kind::Felica), (1024, Kind::Far)] {
        assert_eq!(kind(n), is, "{n:#x} is taken for something else");
        assert_eq!(takes(is), is != Kind::Key, "a note goes over the key of a door");
    }
}
#[test] fn in_the_laws_a_tag_comes_when_it_is_asked_for() {
    let mut n = Nfc::default();
    assert!(n.can() && n.said() == Said::Nothing && n.held().is_none());
    n.ask();
    assert_eq!((n.said(), n.held().map(|t| t.wrote), n.held()), (Said::Waits, Some(None), None));
    n.write(Some(address("https://a.io")));
    assert_eq!(n.held().map(|t| (t.says, t.wrote)), Some((vec![address("https://a.io")], Some(true))));
    n.write(None);
    assert_eq!(n.held(), None);
}
/// A machine without it says so, and does nothing.
#[cfg(not(any(target_os = "android", target_arch = "wasm32")))]
#[test] fn a_computer_has_nothing_to_hold_a_tag_to() {
    let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
    let mut n = Nfc::open();
    n.ask();
    n.write(Some(text("a")));
    assert_eq!((n.can(), n.said(), n.held()), (false, Said::Cannot, None));
}
