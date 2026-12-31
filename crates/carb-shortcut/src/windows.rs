//! The list that comes with a right press on the program in the bar, or in the menu of the start. Windows keeps one for each
//! program by the place of its file, so it is told anew at each start: the file may lie elsewhere now. Pressed, a shortcut starts
//! the program with a word (`*2`), and that hands it to the one that runs.
#![allow(unsafe_code)]
use crate::{Shortcut, Shortcuts};
use alloc::{string::String, vec::Vec};
use carb::{Grow, Out, whole};
use carb_windows::{Path, WORD, exe, objects, once, on_a_screen, opened_with, rt::{self, At, Id, Object}, turn};
pub const IS: bool = true;

objects! {
    List(0x6332debf, 0x87b5, 0x4670, [0x90, 0xc0, 0x5e, 0x57, 0xb4, 0x08, 0xa4, 0x9e]) { 3 whose(app: Option<&Path>); 4 begins(least: At<u32>, id: &'static Id) -> Several; 7 ours(all: &Several); 8 is(); 10 goes(app: Option<&Path>); }
    Several(0x92ca9dcd, 0x5622, 0x4bba, [0xa8, 0x05, 0x5e, 0x9f, 0x54, 0x1b, 0xd8, 0xc9]) { 3 count() -> u32; }
    Many(0x5632b1a4, 0xe38a, 0x400a, [0x92, 0x8a, 0xd4, 0xcd, 0x63, 0x23, 0x02, 0x95]) { 5 add(o: &Link); }
    Link(0x000214f9, 0, 0, [0xc0, 0, 0, 0, 0, 0, 0, 0x46]) { 11 with(words: &Path); 17 icon(file: &Path, nth: u32); 20 file(path: &Path); }
    Notes(0x886d8eeb, 0x8cf2, 0x4446, [0x8d, 0x02, 0xcd, 0xba, 0x1d, 0xbd, 0xcf, 0x99]) { 6 set(key: &'static Key, to: &Said); 7 keep(); }
}
static LIST: Id = Id(0x77f10cf0, 0x3db5, 0x4966, [0xb5, 0x20, 0xb7, 0xc5, 0x4f, 0xd3, 0x5e, 0xd6]);
static MANY: Id = Id(0x2d3468c1, 0x36a7, 0x43b6, [0xac, 0x24, 0xd3, 0xf0, 0x2f, 0xd9, 0x60, 0x7a]);
static LINK: Id = Id(0x00021401, 0, 0, [0xc0, 0, 0, 0, 0, 0, 0, 0x46]);
#[repr(C)] pub struct Key(Id, u32);
static TITLE: Key = Key(Id(0xf29f85e0, 0x4ff9, 0x1068, [0xab, 0x91, 0x08, 0x00, 0x2b, 0x27, 0xb3, 0xd9]), 2);
/// A value of any kind; ours is a string (31), and whoever is given it takes a copy.
#[repr(C)] pub struct Said { kind: u16, no: [u16; 3], text: *const u16, more: usize }
// SAFETY: the system has a pointer in the place of each.
unsafe impl rt::Put for &'static Key { type Raw = *const Key; fn put(self) -> *const Key { self } }
unsafe impl rt::Put for &Said { type Raw = *const Said; fn put(self) -> *const Said { self } }

pub fn opened() -> Option<u32> { opened_with(WORD) }
/// Whoever cannot look at a screen has no bar.
pub fn open(all: &'static Shortcuts, language: usize) { if on_a_screen() { turn(move || { tell(all, language, None); }); } }
/// `whose`: `None` is this program, by the place of its file.
fn tell(all: &Shortcuts, language: usize, whose: Option<&Path>) -> Option<()> {
    let list = rt::create::<List>(&LIST)?;
    if all.all.is_empty() { return list.goes(whose) }
    if whose.is_some() { list.whose(whose)? }
    list.begins(At(&mut 0), &Several::ID)?;
    let (many, exe, mark) = (rt::create::<Many>(&MANY)?, Path::of(&exe()), all.mark(language));
    for s in all.all {
        let (l, mut word, mut file) = (rt::create::<Link>(&LINK)?, String::new(), String::new());
        Out(&mut word).str(&(WORD as char).encode_utf8(&mut [0; 4])).num(s.id);
        Out(&mut file).num(s.id).str(".ico");
        l.file(&exe)?;
        l.with(&Path::of(&word))?;
        // without a picture it is still a shortcut
        if let Some(p) = once("shortcut", mark, &file, || ico(all, s)) { l.icon(&Path::of(&p), 0); }
        let (notes, name) = (rt::to::<Notes>(&l)?, Path::of(s.name(language)));
        notes.set(&TITLE, &Said { kind: 31, no: [0; 3], text: name.at(), more: 0 })?;
        notes.keep()?;
        many.add(&l)?;
    }
    list.ours(&rt::to(&many)?)?;
    list.is()
}
/// The sizes of the bar on a screen of 100, 125, 150, 200 and 300 hundredths.
const SIDES: [u8; 5] = [16, 20, 24, 32, 48];
/// An icon as Windows keeps it: for each size where it lies in the file, then its points from below, blue first, and a bit for
/// each that says nothing where the points have a fourth byte.
fn ico(all: &Shortcuts, s: &Shortcut) -> Vec<u8> {
    let (mut b, mut px): (Vec<u8>, Vec<u8>) = (Vec::new(), Vec::new());
    b.add([0u8, 0, 1, 0, SIDES.len() as u8, 0].as_slice());
    for side in SIDES {
        let (d, n, at) = (all.picture(s, side as i32, 100), side as usize, 6 + 16 * SIDES.len() + px.len());
        let none = n * n.div_ceil(32) * 4;
        b.add([side, side, 0, 0, 1, 0, 32, 0].as_slice());
        for n in [40 + n * n * 4 + none, at] { b.add((n as u32).to_le_bytes().as_slice()); }
        for v in [40, side as u32, side as u32 * 2, 1 | 32 << 16, 0, 0, 0, 0, 0, 0] { px.add(v.to_le_bytes().as_slice()); }
        for y in (0..n).rev() { for p in d.px().iter().skip(y * n).take(n) { let [r, g, b, a] = whole(*p).to_le_bytes(); px.add([b, g, r, a].as_slice()); } }
        carb::fill(&mut px, core::iter::repeat_n(0, none));
    }
    b.add(px.as_slice());
    b
}

#[cfg(test)]
mod tests {
    extern crate std;
    use super::*;
    use crate::tests::{ALL, NONE};
    use std::{fs, path::PathBuf, vec::Vec};
    fn lists() -> PathBuf { PathBuf::from(std::env::var_os("APPDATA").expect("a person")).join("Microsoft/Windows/Recent/CustomDestinations") }
    /// Those of the system that say this.
    fn with(says: &str) -> Vec<Vec<u8>> {
        let says: Vec<u8> = says.encode_utf16().flat_map(u16::to_le_bytes).collect();
        fs::read_dir(lists()).expect("Windows has a place for them").flatten().filter_map(|f| fs::read(f.path()).ok()).filter(|b| b.windows(says.len()).any(|w| w == says)).collect()
    }
    /// A program that nobody has gets a list, and loses it.
    #[test]
    fn windows_keeps_them() {
        rt::begin();
        let whose = Path::of("carb.trial.shortcut");
        let clean = || tell(&NONE, 0, Some(&whose));
        clean();
        assert!(with("Проба ярлыка").is_empty());
        let told = tell(&ALL, 0, Some(&whose));
        let has = with("Проба ярлыка");
        clean();
        assert_eq!((told, has.len()), (Some(()), 1));
        for word in ["*7", "*2147483647", "Второй"] { let w: Vec<u8> = word.encode_utf16().flat_map(u16::to_le_bytes).collect(); assert!(has[0].windows(w.len()).any(|b| b == w), "{word}") }
        assert!(with("Проба ярлыка").is_empty(), "it stays for ever");
    }
    #[test]
    fn an_icon_says_where_its_pictures_are() {
        let b = ico(&ALL, &ALL.all[0]);
        for (i, side) in SIDES.into_iter().enumerate() {
            let e = &b[6 + 16 * i..][..16];
            let n = |i: usize| u32::from_le_bytes([e[i], e[i + 1], e[i + 2], e[i + 3]]) as usize;
            let (of, side) = (&b[n(12)..][..n(8)], side as usize);
            assert_eq!((e[0] as usize, of[0], of[4] as usize, of[8] as usize, of[14]), (side, 40, side, side * 2, 32));
            // the corner is seen through, the middle is the white sign on red, and next to it is the red
            let at = |x: usize, y: usize| &of[40 + ((side - 1 - y) * side + x) * 4..][..4];
            assert_eq!([at(0, 0), at(side / 2, side / 2), at(side / 2, 1)], [&[0; 4], &[255; 4], &[0, 0, 200, 255]]);
            assert_eq!(of.len(), 40 + side * side * 4 + side * side.div_ceil(32) * 4);
        }
    }
}
