//! Letters that take several keys: a mark and the letter under it, or a word of signs after the key for that. The desktop keeps
//! a list of them for all its programs; what the person has added to it counts too. It is read only when one is begun.
use crate::{keys::{Sign, sign}, names::Names, sys};
use alloc::{string::String, vec::Vec};
use carb::Grow;

const PLACE: &str = "/usr/share/X11/locale/";
/// The letters of what is begun. `Ok(None)`: more keys may follow; `Err`: nobody knows this.
pub fn one(begun: &[Sign]) -> Result<Option<String>, ()> {
    // `pt_BR.utf8` and `pt_BR.UTF-8@x` are one
    let lang = [c"LC_ALL", c"LC_CTYPE", c"LANG"].iter().find_map(|v| sys::env(v)).and_then(|l| l.to_str().ok()).unwrap_or("").split(['.', '@']).next().unwrap_or("");
    let names = Names::new();
    let mut found = Err(());
    // the list of all, that of the language, that of the person: the last one that knows it is right
    for i in 0..3 {
        let mut p = Vec::new();
        match i {
            0 => { for s in [PLACE, "en_US.UTF-8/Compose"] { p.add(s.as_bytes()); } }
            1 => { if lang == "en_US" || lang.is_empty() || lang.contains('/') { continue } for s in [PLACE, lang, ".UTF-8/Compose"] { p.add(s.as_bytes()); } }
            _ => { let Some(h) = sys::env(c"HOME") else { continue }; p.add(h.to_bytes()); p.add(b"/.XCompose".as_slice()); }
        }
        if let Some(all) = sys::file(&p) && let r @ Ok(_) = within(&all, begun, &names) { found = r }
    }
    found
}
/// In one list: `<dead_acute> <e> : "é" eacute`.
fn within(all: &[u8], begun: &[Sign], names: &Names) -> Result<Option<String>, ()> {
    let (mut found, mut more) = (None, false);
    // the first name is the same in many lines: it is looked up once
    let mut first: Option<(&[u8], bool)> = None;
    for line in all.split(|b| *b == b'\n') {
        if line.first() != Some(&b'<') { continue }
        let Some(end) = line.iter().position(|b| *b == b':') else { continue };
        let (keys, text) = line.split_at_checked(end).unwrap_or((line, &[]));
        let mut words = keys.split(|b| *b == b'>').filter_map(|w| w.trim_ascii_start().strip_prefix(b"<"));
        let mut want = begun.iter();
        let same = |w: &[u8], s: &Sign| core::str::from_utf8(w).is_ok_and(|w| sign(names, w) == *s);
        let (Some(w), Some(s)) = (words.next(), want.next()) else { continue };
        let ok = match first { Some((name, ok)) if name == w => ok, _ => { let ok = same(w, s); first = Some((w, ok)); ok } };
        if !ok || !want.all(|s| words.next().is_some_and(|w| same(w, s))) { continue }
        if words.next().is_some() { more = true } else { found = quoted(text) }
    }
    if found.is_some() { Ok(found) } else if more { Ok(None) } else { Err(()) }
}
/// What stands between the quotes; `\"` and `\\` are the signs themselves.
fn quoted(b: &[u8]) -> Option<String> {
    let from = b.iter().position(|b| *b == b'"')? + 1;
    let (mut s, mut cut) = (String::new(), false);
    for c in core::str::from_utf8(b.get(from..)?).ok()?.chars() { match c { '"' if !cut => return Some(s), '\\' if !cut => cut = true, c => { s.add(c); cut = false } } }
    None
}
/// Without the list: the letter with the mark behind it, as Unicode has it for any letter; or the last letter alone.
pub fn plain(begun: &[Sign]) -> Option<String> {
    let mut s = String::new();
    match begun {
        [Sign::Mark(m @ ..'\u{370}'), Sign::Letter(c)] => { s.add(*c); s.add(*m); }
        [.., Sign::Letter(c)] => { s.add(*c); }
        _ => return None,
    }
    Some(s)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_word_of_signs_becomes_letters() {
        let names = Names::new();
        let list = "# a line of words\n<dead_acute> <e> : \"é\" eacute\n<Multi_key> <less> <3> : \"♥\" U2665\n<Multi_key> <a> <b> : \"\\\"\\\\\" x\n<dead_acute> <e> : \"ё\" # the last one is right\n<broken\n<x> : no quotes\n".as_bytes();
        let of = |w: &[&str]| within(list, &w.iter().map(|w| sign(&names, w)).collect::<Vec<_>>(), &names);
        assert_eq!(of(&["dead_acute", "e"]), Ok(Some("ё".into())));
        assert_eq!([of(&["dead_acute"]), of(&["Multi_key", "less"])], [Ok(None), Ok(None)]);
        assert_eq!(of(&["Multi_key", "less", "3"]), Ok(Some("♥".into())));
        assert_eq!(of(&["Multi_key", "a", "b"]), Ok(Some("\"\\".into())));
        assert_eq!([of(&["dead_acute", "x"]), of(&["q"]), of(&["x"])], [Err(()), Err(()), Err(())]);
        assert_eq!([plain(&[Sign::Mark('\u{301}'), Sign::Letter('я')]), plain(&[Sign::Mark('\u{301}')])], [Some("я\u{301}".into()), None]);
    }
}
