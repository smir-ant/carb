//! The keyboard, as the desktop describes it: what stands on every key in each of the languages the person has, and which keys
//! change that. All of it is read, so every layout works, and none is known here.
use crate::names::Names;
use alloc::{string::String, vec::Vec};
use carb::{Grow, Hold, Key};

/// The languages a key can have.
const GROUPS: usize = 4;
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub enum Sign { #[default] None, Letter(char), Key(Key), /** goes onto the letter after it, or begins a longer word for one */ Mark(char) }
/// How held keys choose among the signs of a key: only these count, and what of them is held leads to which.
#[derive(Default)] struct Kind { of: u32, to: Vec<(u32, u8)> }
/// One language of a key: its kind, and where its signs are.
#[derive(Clone, Copy, Default)] struct Group { kind: u16, from: u16, n: u16 }
#[derive(Clone, Copy, Default)] struct Cap { groups: [Group; GROUPS], n: u8 }
#[derive(Default)]
pub struct Keys { kinds: Vec<Kind>, signs: Vec<Sign>, caps: Vec<Cap>, held: u32, group: u32, /** what is begun: a mark, and what came after it */ begun: Vec<Sign> }
const SHIFT: u32 = 1;
const CTRL: u32 = 4;
const ALT: u32 = 8;
const SUPER: u32 = 64;
/// By which names the keys that change others go.
const HELD: [(&str, u32); 17] = [("Shift", SHIFT), ("Lock", 2), ("Control", CTRL), ("Mod1", ALT), ("Mod2", 16), ("Mod3", 32), ("Mod4", SUPER), ("Mod5", 128), ("NumLock", 16), ("Alt", ALT), ("Meta", ALT), ("Super", SUPER), ("Hyper", SUPER), ("LevelThree", 128), ("LevelFive", 32), ("AltGr", 128), ("none", 0)];
fn held(words: &str) -> u32 { words.split('+').map(|w| HELD.iter().find(|h| h.0 == w.trim()).map_or(1 << 31, |h| h.1)).fold(0, |a, b| a | b) }
/// What a key came to.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Typed { Nothing, Text(String), Stroke(Key, Hold) }

/// The words of the text: a name or a number, `<AB01>`, `"a string"`, or a sign of its own.
struct Words<'a>(&'a str);
impl<'a> Iterator for Words<'a> {
    type Item = &'a str;
    fn next(&mut self) -> Option<&'a str> {
        loop {
            let s = self.0.trim_start();
            let c = s.chars().next()?;
            let word = |c: char| c.is_ascii_alphanumeric() || matches!(c, '_' | '+' | '-' | '.');
            if s.starts_with("//") || c == '#' { self.0 = s.split_once('\n').map_or("", |p| p.1); continue }
            let ends = |c: char| s.get(1..).and_then(|r| r.find(c)).map_or(s.len(), |i| i + 2);
            let n = match c { '<' => ends('>'), '"' => ends('"'), c if word(c) => s.find(|c| !word(c)).unwrap_or(s.len()), c => c.len_utf8() };
            let (w, rest) = s.split_at_checked(n)?;
            self.0 = rest;
            return Some(w)
        }
    }
}
impl Words<'_> {
    /// Over the next pair of brackets, with all that is in them.
    fn over(&mut self) { let mut deep = 0; for w in self.by_ref() { match w { "{" => deep += 1, "}" => { deep -= 1; if deep == 0 { return } } _ => {} } } }
}
/// Are these two one letter, small and large? Their names say it: `Cyrillic_a`, `Cyrillic_A`; without names they are
/// neighbours, in the scripts that have two sizes. What is right for every layout there is, is right.
fn cased(a: (&str, Sign), b: (&str, Sign)) -> bool {
    let (Sign::Letter(x), Sign::Letter(y)) = (a.1, b.1) else { return false };
    let named = |n: &str| n.len() > 1 && !n.starts_with('U') && !n.starts_with("0x");
    if named(a.0) && named(b.0) { return a.0 > b.0 && a.0.eq_ignore_ascii_case(b.0) }
    let (x, y) = (x as u32, y as u32);
    match x {
        0x61..=0x7a | 0xdf..=0xf6 | 0xf8..=0xff => matches!(y, 0x41..=0x5a | 0xc0..=0xd6 | 0xd8..=0xde),
        // the small ones that came from phonetics have their large ones among the Latin letters
        0x250..0x2b0 => matches!(y, 0x180..0x250 | 0x2c60..0x2c80 | 0xa720..0xa800),
        0x100..0x300 | 0x370..0x590 | 0x1e00..0x2000 | 0x2c00..0x2d00 | 0xa640..0xa800 | 0x1_0400..0x1_0600 | 0x1_0c80..0x1_0d00 => matches!(x.wrapping_sub(y), 1 | 32 | 39 | 40 | 48 | 64 | 79 | 80),
        _ => false,
    }
}
/// The names of keys and of kinds, while the text is read.
#[derive(Default)] struct Known<'a> { codes: Vec<(&'a str, usize)>, kinds: Vec<&'a str> }
impl<'a> Known<'a> {
    fn kind(&self, name: &str) -> Option<u16> { self.kinds.iter().position(|k| *k == name).map(|i| i as u16) }
    /// A key of which nobody has said what kind it is: its signs tell.
    fn of(&self, words: &[(&str, Sign)]) -> u16 {
        let pad = words.iter().take(2).any(|w| w.0.starts_with("KP_"));
        let cased = |i| words.get(i).zip(words.get(i + 1)).is_some_and(|(a, b)| cased(*a, *b));
        self.kind(match (words.len(), cased(0)) {
            (..2, _) => "ONE_LEVEL",
            (2, true) => "ALPHABETIC", (2, _) if pad => "KEYPAD", (2, _) => "TWO_LEVEL",
            (_, true) if cased(2) => "FOUR_LEVEL_ALPHABETIC", (_, true) => "FOUR_LEVEL_SEMIALPHABETIC", _ if pad => "FOUR_LEVEL_KEYPAD", _ => "FOUR_LEVEL",
        }).unwrap_or(0)
    }
}
impl Keys {
    /// `None`: there is nothing to read in the text.
    pub fn read(text: &str) -> Option<Keys> {
        let (mut k, mut known, mut w, names) = (Keys::empty(), Known::default(), Words(text), Names::new());
        while let Some(word) = w.next() {
            match word {
                "xkb_keycodes" => { let mut last = [""; 3]; for word in w.by_ref() {
                    if word == "}" { break }
                    // `<AB01> = 52;` and `alias <LatZ> = <AB01>;`
                    if let [name, "=", what] = last && word == ";" && name.starts_with('<') {
                        let code = what.parse().ok().or_else(|| known.codes.iter().find(|c| c.0 == what).map(|c| c.1));
                        if let Some(code) = code { known.codes.add((name, code)); }
                    }
                    last = [last[1], last[2], word];
                } }
                "xkb_compat" | "xkb_compatibility" => w.over(),
                // `type "TWO_LEVEL" { modifiers= Shift; map[Shift]= 2; … };`
                "type" => {
                    let (Some(name), mut kind, mut last) = (w.next(), Kind::default(), [""; 5]) else { break };
                    while let Some(word) = w.next() && word != "}" {
                        match last {
                            [.., "modifiers", "="] => kind.of = held(word),
                            ["map", "[", of, "]", "="] => { let to = word.strip_prefix("Level").unwrap_or(word).parse::<u8>().unwrap_or(1); kind.to.add((held(of), to.saturating_sub(1))); }
                            _ => {}
                        }
                        last = [last[1], last[2], last[3], last[4], word];
                    }
                    known.kinds.add(name.trim_matches('"'));
                    k.kinds.add(kind);
                }
                "key" => {
                    let code = w.next().and_then(|name| known.codes.iter().find(|c| c.0 == name)).map_or(usize::MAX, |c| c.1);
                    let cap = k.cap(&mut w, &known, &names);
                    if let Some(c) = k.caps.get_mut(code) { *c = cap }
                }
                _ => {}
            }
        }
        k.caps.iter().any(|c| c.n > 0).then_some(k)
    }
    fn empty() -> Keys { let mut k = Keys::default(); carb::fill(&mut k.caps, (0..256).map(|_| Cap::default())); k }
    /// `{ type= "ALPHABETIC", symbols[Group1]= [ q, Q ], actions[Group1]= [ … ] };`, also without the words before the lists.
    fn cap(&mut self, w: &mut Words<'_>, known: &Known<'_>, names: &Names) -> Cap {
        let (mut cap, mut last, mut what, mut group, mut deep, mut kinds) = (Cap::default(), "", "", None, 0, [None; GROUPS]);
        while let Some(word) = w.next() {
            match word {
                "{" => deep += 1,
                "}" => { deep -= 1; if deep == 0 { break } }
                "actions" | "symbols" | "type" | "virtualMods" | "vmods" | "repeat" => (what, group) = (word, None),
                "," | ";" => what = "",
                // after a word it is the number of a language
                "[" if last.starts_with(|c: char| c.is_ascii_alphabetic()) => for word in w.by_ref() { if word == "]" { break } group = word.strip_prefix("Group").unwrap_or(word).parse::<usize>().ok().map(|g| g.saturating_sub(1)) },
                "[" => {
                    let (mut words, mut one, mut inner) = (Vec::<(&str, Sign)>::new(), "", 0);
                    for word in w.by_ref() { match word {
                        "]" => break,
                        "," if inner == 0 => { words.add((one, sign(names, one))); one = "" }
                        // several signs of one level at once: none we could take
                        "{" | "(" => { inner += 1; one = "" }
                        "}" | ")" => inner -= 1,
                        word => if inner == 0 { one = word },
                    } }
                    words.add((one, sign(names, one)));
                    if what == "actions" { continue }
                    let g = Group { kind: known.of(&words), from: self.signs.len() as u16, n: words.len() as u16 };
                    for (_, s) in words { self.signs.add(s); }
                    let at = group.unwrap_or(cap.n as usize);
                    if let Some(to) = cap.groups.get_mut(at) { *to = g; cap.n = cap.n.max(at as u8 + 1) }
                }
                word => if what == "type" && word.starts_with('"') {
                    let kind = known.kind(word.trim_matches('"'));
                    match group { Some(g) => if let Some(k) = kinds.get_mut(g) { *k = kind }, None => kinds = [kind; GROUPS] }
                },
            }
            last = if word == "]" || word == "=" { "" } else { word };
        }
        for (g, k) in cap.groups.iter_mut().zip(kinds) { if let Some(k) = k { g.kind = k } }
        cap
    }
    /// What X11 says: the kinds, as their keys that count and what leads to which level; and of every key from the first on the
    /// kind of each of its languages, how many signs one has, and their numbers.
    pub fn told(first: usize, kinds: impl Iterator<Item = (u32, Vec<(u32, u8)>)>, caps: impl Iterator<Item = ([u8; GROUPS], usize, usize, Vec<u32>)>) -> Keys {
        let (mut k, names) = (Keys::empty(), Names::new());
        for (of, to) in kinds { k.kinds.add(Kind { of, to }); }
        for (code, (kinds, groups, wide, signs)) in (first..).zip(caps) {
            let from = k.signs.len();
            for n in signs { k.signs.add(numbered(&names, n)); }
            let Some(c) = k.caps.get_mut(code) else { continue };
            c.n = groups.min(GROUPS) as u8;
            for (i, (g, kind)) in c.groups.iter_mut().zip(kinds).enumerate().take(groups) { *g = Group { kind: kind as u16, from: (from + i * wide) as u16, n: wide as u16 } }
        }
        k
    }
    /// Which keys that change others are held or locked, and the language.
    pub fn hold(&mut self, held: u32, group: u32) { (self.held, self.group) = (held, group) }
    pub fn state(&self) -> (u32, u32) { (self.held, self.group) }
    pub fn holds(&self) -> Hold { Hold { shift: self.held & SHIFT != 0, ctrl: self.held & CTRL != 0 } }
    fn sign(&self, code: u32, group: u32) -> Sign {
        let Some(c) = self.caps.get(code as usize) else { return Sign::None };
        let Some(g) = group.checked_rem(c.n as u32).and_then(|g| c.groups.get(g as usize)) else { return Sign::None };
        let level = self.kinds.get(g.kind as usize).map_or(0, |k| k.to.iter().find(|t| t.0 == self.held & k.of).map_or(0, |t| t.1)) as u16;
        if level < g.n { self.signs.get((g.from + level) as usize).copied().unwrap_or_default() } else { Sign::None }
    }
    /// A key went down, or repeats.
    pub fn types(&mut self, code: u32) -> Typed {
        let h = self.holds();
        if self.held & (ALT | SUPER) != 0 { return Typed::Nothing }
        let sign = self.sign(code, self.group);
        // letters are for an app that has a use for them; else none is known here, nor by which names a layout calls them
        if carb::KEYS && h.ctrl && !matches!(sign, Sign::Key(_)) {
            // a command is the same key in every language: the first one of them that has a Latin letter there says which
            let latin = |s: Sign| if let Sign::Letter(c) = s { Some(c.to_ascii_lowercase()).filter(char::is_ascii_lowercase) } else { None };
            return latin(sign).or_else(|| (0..GROUPS as u32).find_map(|g| latin(self.sign(code, g)))).or_else(|| here(code)).and_then(carb::letter).map_or(Typed::Nothing, |k| Typed::Stroke(k, h))
        }
        match sign {
            Sign::None => Typed::Nothing,
            Sign::Letter(_) | Sign::Mark(_) if !carb::KEYS => Typed::Nothing,
            // what is begun is given up by the key that takes back
            Sign::Key(k) => if core::mem::take(&mut self.begun).is_empty() || !matches!(k, Key::Erase | Key::Back) { Typed::Stroke(k, h) } else { Typed::Nothing },
            Sign::Letter(c) if self.begun.is_empty() => text(c),
            Sign::Letter(_) | Sign::Mark(_) => {
                self.begun.add(sign);
                if self.begun.len() == 1 { return Typed::Nothing }
                match crate::marks::one(&self.begun) { Ok(Some(t)) => { self.begun.clear(); Typed::Text(t) } Ok(None) => Typed::Nothing, Err(()) => crate::marks::plain(&core::mem::take(&mut self.begun)).map_or(Typed::Nothing, Typed::Text) }
            }
        }
    }
}
fn text(c: char) -> Typed { let mut s = String::new(); s.add(c); Typed::Text(s) }
/// The letters of a keyboard that has no Latin at all, by where they are.
fn here(code: u32) -> Option<char> {
    let (from, row) = match code { 24..=33 => (24, "qwertyuiop"), 38..=46 => (38, "asdfghjkl"), 52..=58 => (52, "zxcvbnm"), _ => return None };
    row.as_bytes().get(code as usize - from).map(|b| *b as char)
}
/// What is no letter: the name without the `KP_` of the keys on the right, and the number X11 has for it.
const STROKES: [(&str, u32, Sign); 15] = [("BackSpace", 0xff08, Sign::Key(Key::Erase)), ("Delete", 0xffff, Sign::Key(Key::Delete)), ("Delete", 0xff9f, Sign::Key(Key::Delete)), ("Return", 0xff0d, Sign::Key(Key::Enter)), ("Enter", 0xff8d, Sign::Key(Key::Enter)), ("Escape", 0xff1b, Sign::Key(Key::Back)),
    ("Home", 0xff50, Sign::Key(Key::Home)), ("Left", 0xff51, Sign::Key(Key::Left)), ("Up", 0xff52, Sign::Key(Key::Up)), ("Right", 0xff53, Sign::Key(Key::Right)), ("Down", 0xff54, Sign::Key(Key::Down)), ("Prior", 0xff55, Sign::Key(Key::PageUp)), ("Next", 0xff56, Sign::Key(Key::PageDown)), ("End", 0xff57, Sign::Key(Key::End)), ("NoSymbol", 0, Sign::None)];
/// Those of the keys on the right that write: from 0xffaa on.
const PAD: [(&str, char); 7] = [("Multiply", '*'), ("Add", '+'), ("Separator", ','), ("Subtract", '-'), ("Decimal", '.'), ("Divide", '/'), ("Equal", '=')];
fn is(c: char) -> Sign { if matches!(c, '\u{300}'..='\u{36f}' | '\u{e000}'..='\u{f8ff}') { Sign::Mark(c) } else { Sign::Letter(c) } }
/// A sign by its name.
pub fn sign(names: &Names, name: &str) -> Sign {
    let pad = name.strip_prefix("KP_");
    if let Some(s) = STROKES.iter().find(|s| s.0 == pad.unwrap_or(name)) { return s.2 }
    if let Some(p) = pad && let Some(s) = PAD.iter().find(|s| s.0 == p) { return Sign::Letter(s.1) }
    // the letters that only go onto others have names of the plain kind too
    let c = names.letter(pad.unwrap_or(name));
    c.map_or(Sign::None, |c| if name.starts_with("dead_") || name == "Multi_key" { is(c) } else { Sign::Letter(c) })
}
/// And by the number X11 has for it.
fn numbered(names: &Names, n: u32) -> Sign {
    // the arrows on the right are those in the middle, 0x45 lower
    if let Some(s) = STROKES.iter().find(|s| s.1 == n || (0xff95..=0xff9c).contains(&n) && s.1 + 0x45 == n) { return s.2 }
    match n {
        0xffbd => Sign::Letter('='),
        0xffb0..=0xffb9 => char::from_digit(n & 15, 10).map_or(Sign::None, Sign::Letter),
        0xffaa..=0xffaf => PAD.get(n as usize - 0xffaa).map_or(Sign::None, |p| Sign::Letter(p.1)),
        n => names.numbered(n).map_or(Sign::None, |c| if n >> 8 == 0xfe || n == 0xff20 { is(c) } else { Sign::Letter(c) }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{env, fs, string::ToString};
    /// Every layout there is, against the library all programs of a desktop read theirs with: what each key writes, plain and
    /// with the keys that change it. `scratch` of the check holds what the library says.
    #[test]
    fn every_layout_writes_what_the_library_says() {
        let Ok(dir) = env::var("CARB_LAYOUTS") else { return };
        let (names, mut wrong, mut n) = (Names::new(), Vec::new(), 0);
        for f in fs::read_dir(dir).unwrap().map(|f| f.unwrap().path()).filter(|f| f.extension().is_some_and(|e| e == "map")) {
            let all = fs::read_to_string(&f).unwrap();
            let (text, says) = all.split_once("\n====\n").unwrap();
            let mut k = Keys::read(text).unwrap();
            for l in says.lines() {
                let [held, code, name, letter] = l.split(' ').collect::<Vec<_>>()[..] else { continue };
                k.hold(held.parse().unwrap(), 0);
                let (is, letter) = (k.sign(code.parse().unwrap(), 0), u32::from_str_radix(letter, 16).unwrap_or(0));
                // several signs at once, or none
                let want = if l.ends_with('-') { Sign::None } else if letter >= 32 && letter != 127 { Sign::Letter(char::from_u32(letter).unwrap()) } else { sign(&names, name) };
                n += 1;
                // with `Caps Lock`; the library has learned only of late that these have two sizes
                if matches!(is, Sign::Letter('İ' | '\u{10570}'..='\u{105bf}')) && matches!(held, "2" | "3") || name == "Iabovedot" { continue }
                // braille has no `Num Lock`, so nobody can have it on
                if held == "16" && f.to_string_lossy().contains("brai-") { continue }
                if is != want { wrong.push(std::format!("{} {l}: {is:?}", f.file_stem().unwrap().to_string_lossy())); }
            }
        }
        std::println!("{n} signs");
        assert!(wrong.is_empty(), "{} of {n}\n{}", wrong.len(), wrong.iter().take(60).map(|s| s.to_string()).collect::<Vec<_>>().join("\n"));
    }
}
