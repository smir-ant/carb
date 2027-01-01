//! `file:///home/a%20b`: an address in which every byte may be written as a number.
use alloc::vec::Vec;
use carb::Grow;
/// Where it leads on this machine.
pub fn path(address: &str) -> Option<Vec<u8>> {
    let s = address.trim_ascii().strip_prefix("file://")?;
    let s = s.strip_prefix("localhost").unwrap_or(s).as_bytes();
    if s.first() != Some(&b'/') { return None }
    let (mut p, mut at) = (Vec::new(), s.iter().copied());
    while let Some(c) = at.next() {
        let hex = |c: Option<u8>| (c? as char).to_digit(16);
        let c = if c == b'%' { (hex(at.next())? << 4 | hex(at.next())?) as u8 } else { c };
        if c == 0 { return None }
        p.add(c);
    }
    Some(p)
}
#[test]
fn an_address_is_a_path_in_disguise() {
    for (from, to) in [("file:///a/b.txt", Some("/a/b.txt")), ("file:///home/me/%D0%BF%20%25.txt\r\n", Some("/home/me/п %.txt")), ("file://localhost/a", Some("/a")),
        ("file://other/a", None), ("https://a/b", None), ("file:///a%00b", None), ("file:///a%4", None), ("file:///a%zz", None), ("file://", None), ("", None)] { assert_eq!(path(from).as_deref(), to.map(str::as_bytes), "of {from}") }
}
