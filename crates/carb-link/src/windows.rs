use crate::heard;
use alloc::string::String;
use carb::{one, utf16};
use carb_windows::{Ear, answers, ear, app, exe, line, news, other, register};
static EAR: Ear = Ear::new(|_, m, _, b| { if let Some([_, line]) = other(m, b) { said(&line); news() } None });
/// Said anew each time, for the file may lie elsewhere now.
pub fn open(scheme: &'static str) {
    said(line());
    ear(&EAR);
    let key = |more: &str| one(&["Software\\Classes\\", scheme, more]);
    register(&key(""), "", &one(&["URL:", app()[0]]));
    register(&key("\\DefaultIcon"), "", &one(&["\"", &exe(), "\""]));
    answers(scheme);
}
fn said(line: &[u16]) { if let Some(a) = address(line) { heard(&a) } }
/// A command line, with the file of the program at its beginning: an address stands behind that, alone and in quotes.
fn address(line: &[u16]) -> Option<String> {
    let s = utf16(&mut line.iter().copied().take_while(|c| *c != 0));
    let rest = match s.strip_prefix('"') { Some(s) => s.split_once('"'), None => s.split_once(' ') };
    Some(one(&[rest?.1.trim().trim_matches('"')]))
}

#[cfg(test)]
mod tests {
    use super::*;
    use carb_windows::{Apart, registered, wide};
    /// In a place of its own: no address of this computer opens the test.
    #[test]
    fn windows_knows_whose_the_addresses_are() {
        let _apart = Apart::new("link").expect("a place of its own");
        open("polygon");
        let at = |key: &str, name: &str| registered(&one(&["Software\\Classes\\polygon", key]), name);
        assert_eq!(at("", "URL Protocol"), Some(wide("")), "without that it is no address for Windows");
        assert_eq!(at("\\shell\\open\\command", ""), Some(wide(&one(&["\"", &exe(), "\" \"%1\""]))));
    }
    #[test]
    fn an_address_stands_behind_the_program_in_its_line() {
        for (line, is) in [("\"C:\\a b\\app.exe\" \"polygon:one two\"", Some("one two")), ("C:\\app.exe polygon:x", Some("x")), ("\"C:\\app.exe\" *1", None), ("\"C:\\polygon:x\\app.exe\"", None), ("\"C:\\app.exe", None), ("", None)] {
            assert_eq!(address(&wide(line)).as_deref().and_then(|a| crate::behind("polygon", a)), is, "the address in the line is not the one that was opened: {line}");
        }
    }
}
