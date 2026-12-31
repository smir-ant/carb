//! A name of a file, for every system.
use crate::Grow;
use alloc::string::String;
/// A name without what some system has no place for in one, and without what would show it as another: line ends, letters
/// nobody sees, signs that turn the others around.
#[doc(hidden)] pub fn named(s: &str) -> String {
    // with the path to it, no more than the 260 Windows takes
    const LONG: usize = 140;
    let mut all = String::new();
    for c in s.chars() {
        match c {
            '\u{200b}' | '\u{200e}' | '\u{200f}' | '\u{2028}'..='\u{202e}' | '\u{2060}'..='\u{2069}' | '\u{feff}' => {}
            '/' | '\\' | '<' | '>' | ':' | '"' | '|' | '?' | '*' => { all.add('_'); }
            c if c.is_control() => { all.add('_'); }
            c => { all.add(c); }
        }
    }
    let all = all.trim_start().trim_end_matches([' ', '.']);
    // a long one loses letters of its middle: how it ends says what it is
    let (stem, end) = all.rfind(['.']).and_then(|i| all.split_at_checked(i)).filter(|(_, e)| e.len() < 16).unwrap_or((all, ""));
    let mut out = String::new();
    for c in stem.chars() { if out.len() + c.len_utf8() + end.len() > LONG { break } out.add(c); }
    out.add(end);
    if out.is_empty() { out.add("file"); }
    out
}
#[test]
fn a_name_is_never_a_path_and_never_a_trick() {
    for (from, to) in [
        ("plan.txt", "plan.txt"), ("План на год.txt", "План на год.txt"), ("План 1/2", "План 1_2"), ("../a", ".._a"), ("C:\\b.txt", "C__b.txt"),
        ("..", "file"), (".", "file"), ("", "file"), ("   ", "file"), ("name. . ", "name"), (".bashrc", ".bashrc"),
        ("a\r\nb\0c.txt", "a__b_c.txt"), ("a:b*c?.txt", "a_b_c_.txt"),
        // shown, it would read as `photoexe.jpg`
        ("photo\u{202e}gpj.exe", "photogpj.exe"), ("\u{feff}a\u{200b}.txt", "a.txt"), ("👩\u{200d}👧.png", "👩\u{200d}👧.png"),
    ] { assert_eq!(named(from), to, "of {from:?}") }
    let long = named(&("щ".repeat(300) + ".tar"));
    assert!(long.len() <= 140 && long.starts_with("щщщ") && long.ends_with("щ.tar"), "a long name keeps its ending: {long}");
    assert!(named(&(String::from("a.") + &"b".repeat(300))).len() <= 140, "what is so long is no ending");
    // whatever its length: all of it as long as it has room, and then as much as there is room for
    for n in 100..180 {
        let (is, whole) = (named(&("b".repeat(n) + ".tar")), n + 4);
        assert_eq!((is.len(), is.ends_with("b.tar")), (whole.min(140), true), "of {whole} signs");
    }
    for n in 10..20 {
        let is = named(&("b".repeat(200) + "." + &"c".repeat(n - 1)));
        assert_eq!((is.len(), is.ends_with('c')), (140, n < 16), "an ending of {n} signs");
    }
}
