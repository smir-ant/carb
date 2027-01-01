//! Takes the outlines of the letters an app uses out of its TrueType files, unchanged, and packs them into Rust tables.
//! `fonts/` of the app: any TrueType files, named in its `Cargo.toml`, and `set.txt`: the letters a person can type.
//! Those of the app's own words are taken besides, in all its languages, whether they are there or not.
//! carb has no font of its own, so whose font it is and on what terms is known where the font is: in the app.
use crate::{beside, files, text, toml::{self, Entry, Table, Value}};
use carb::letters::{Bits, CHANCES, EVEN, read as walk};
use std::{collections::{BTreeMap, HashMap, VecDeque}, fmt::Write, fs, path::Path};

struct Font { d: Vec<u8>, t: BTreeMap<[u8; 4], usize>, wide: bool, upem: u16, asc: i16, desc: i16, widths: usize, map: BTreeMap<u32, u16> }
type Point = (i32, i32, bool);
pub type Outline = Vec<Vec<Point>>;
impl Font {
    fn u8(&self, o: usize) -> Option<u8> { self.d.get(o).copied() }
    fn u16(&self, o: usize) -> Option<u16> { Some(u16::from_be_bytes(self.d.get(o..o + 2)?.try_into().ok()?)) }
    fn i16(&self, o: usize) -> Option<i16> { self.u16(o).map(|v| v as i16) }
    fn u32(&self, o: usize) -> Option<u32> { Some(u32::from_be_bytes(self.d.get(o..o + 4)?.try_into().ok()?)) }
    fn open(d: Vec<u8>) -> Option<Font> {
        let mut f = Font { d, t: BTreeMap::new(), wide: false, upem: 0, asc: 0, desc: 0, widths: 0, map: BTreeMap::new() };
        for i in 0..f.u16(4)? as usize { let o = 12 + i * 16; f.t.insert(f.d.get(o..o + 4)?.try_into().ok()?, f.u32(o + 8)? as usize); }
        let (head, hhea) = (*f.t.get(b"head")?, *f.t.get(b"hhea")?);
        (f.upem, f.wide) = (f.u16(head + 18)?, f.u16(head + 50)? != 0);
        (f.asc, f.desc, f.widths) = (f.i16(hhea + 4)?, -f.i16(hhea + 6)?, f.u16(hhea + 34)? as usize);
        let c = *f.t.get(b"cmap")?;
        for i in 0..f.u16(c + 2)? as usize {
            let o = c + f.u32(c + 8 + i * 8)? as usize;
            if f.u16(o)? != 4 { continue }
            let n = f.u16(o + 6)? as usize / 2;
            for j in 0..n {
                let (end, start, delta, at) = (f.u16(o + 14 + j * 2)?, f.u16(o + 16 + n * 2 + j * 2)?, f.u16(o + 16 + n * 4 + j * 2)?, o + 16 + n * 6 + j * 2);
                let range = f.u16(at)? as usize;
                for ch in start..=end.min(0xfffe) {
                    let g = if range == 0 { ch.wrapping_add(delta) } else { match f.u16(at + range + (ch.wrapping_sub(start)) as usize * 2)? { 0 => 0, g => g.wrapping_add(delta) } };
                    if g != 0 { f.map.entry(ch as u32).or_insert(g); }
                }
            }
        }
        Some(f)
    }
    fn width(&self, g: u16) -> Option<u16> { self.u16(self.t.get(b"hmtx")? + (g as usize).min(self.widths - 1) * 4) }
    fn outline(&self, g: u16) -> Option<Outline> {
        let (l, g) = (*self.t.get(b"loca")?, g as usize);
        let (a, b) = if self.wide { (self.u32(l + g * 4)? as usize, self.u32(l + g * 4 + 4)? as usize) } else { (self.u16(l + g * 2)? as usize * 2, self.u16(l + g * 2 + 2)? as usize * 2) };
        if a == b { return Some(Vec::new()) }
        let o = self.t.get(b"glyf")? + a;
        let mut p = o + 10;
        let Ok(n) = usize::try_from(self.i16(o)?) else { return self.parts(p) };
        let ends = (0..n).map(|i| self.u16(p + i * 2).map(usize::from)).collect::<Option<Vec<_>>>()?;
        p += n * 2;
        p += 2 + self.u16(p)? as usize;
        let count = ends.last().map_or(0, |e| e + 1);
        let mut flags = Vec::new();
        while flags.len() < count {
            let f = self.u8(p)?;
            p += 1;
            flags.push(f);
            if f & 8 != 0 { for _ in 0..self.u8(p)? { flags.push(f) } p += 1 }
        }
        let mut axis = |short: u8, same: u8| {
            let mut v = 0;
            flags.iter().map(|f| {
                if f & short != 0 { let d = self.u8(p)? as i32; v += if f & same != 0 { d } else { -d }; p += 1 } else if f & same == 0 { v += self.i16(p)? as i32; p += 2 }
                Some(v)
            }).collect::<Option<Vec<i32>>>()
        };
        let (xs, ys) = (axis(2, 16)?, axis(4, 32)?);
        let mut from = 0;
        ends.iter().map(|e| { let c = (from..=*e).map(|i| Some((*xs.get(i)?, *ys.get(i)?, flags.get(i)? & 1 != 0))).collect(); from = e + 1; c }).collect()
    }
    /// A letter made of other letters: `й` is `и` and a breve.
    fn parts(&self, mut p: usize) -> Option<Outline> {
        let mut out = Vec::new();
        loop {
            let (f, g) = (self.u16(p)?, self.u16(p + 2)?);
            p += 4;
            let (dx, dy) = if f & 1 != 0 { (self.i16(p)? as i32, self.i16(p + 2)? as i32) } else { (self.u8(p)? as i8 as i32, self.u8(p + 1)? as i8 as i32) };
            p += if f & 1 != 0 { 4 } else { 2 };
            let at = |i: usize| self.i16(p + i * 2).map(|v| v as i64);
            let one = 1 << 14;
            let (m, n) = if f & 8 != 0 { ([at(0)?, 0, 0, at(0)?], 2) } else if f & 64 != 0 { ([at(0)?, 0, 0, at(1)?], 4) } else if f & 128 != 0 { ([at(0)?, at(1)?, at(2)?, at(3)?], 8) } else { ([one, 0, 0, one], 0) };
            p += n;
            let turn = |a: i64, x: i32, b: i64, y: i32| ((a * x as i64 + b * y as i64 + one / 2) >> 14) as i32;
            for c in self.outline(g)? { out.push(c.into_iter().map(|(x, y, on)| (turn(m[0], x, m[2], y) + dx, turn(m[1], x, m[3], y) + dy, on)).collect()) }
            if f & 32 == 0 { return Some(out) }
        }
    }
}
/// What carb writes by itself: a text that is cut, numbers, and all that is chosen in one line.
pub const CARB: &str = "…,-0123456789";
/// `A-z` a range, anything else the letters themselves; words are separated by spaces, `#` starts a remark.
fn letters(set: &str) -> Vec<char> {
    let mut all: Vec<char> = CARB.chars().chain([' ', '\u{a0}']).collect();
    for w in set.lines().filter(|l| !l.starts_with('#')).flat_map(str::split_whitespace) {
        let c: Vec<char> = w.chars().collect();
        if let [a, '-', b] = c[..] { all.extend(a..=b) } else { all.extend(c) }
    }
    all.sort();
    all.dedup();
    all
}
/// What comes along with a text from elsewhere and is no letter: spaces of other widths, and signs that say which way a text goes or where a word
/// may be divided. Nobody is to see those; for some of them a font has a drawing all the same.
const BROUGHT: [std::ops::RangeInclusive<char>; 6] = ['\u{ad}'..='\u{ad}', '\u{2002}'..='\u{200f}', '\u{202a}'..='\u{202f}', '\u{2060}'..='\u{2069}', '\u{fe0e}'..='\u{fe0f}', '\u{feff}'..='\u{feff}'];
/// A name from a Mac has `й` in two signs, `и` and what stands over it: who has one of these letters has that sign as well.
const OVER: [(char, &str); 11] = [
    ('\u{300}', "àèìòùÀÈÌÒÙ"), ('\u{301}', "áéíóúýćńśźÁÉÍÓÚÝĆŃŚŹ"), ('\u{302}', "âêîôûÂÊÎÔÛ"), ('\u{303}', "ãñõÃÑÕ"), ('\u{306}', "йўăğЙЎĂĞ"), ('\u{308}', "ёїäëïöüÿЁЇÄËÏÖÜ"),
    ('\u{30a}', "åůÅŮ"), ('\u{30b}', "őűŐŰ"), ('\u{30c}', "čďěňřšťžČĎĚŇŘŠŤŽ"), ('\u{327}', "çşÇŞ"), ('\u{328}', "ąęįųĄĘĮŲ"),
];
fn brought(c: char) -> bool { BROUGHT.iter().any(|r| r.contains(&c)) }
/// The letters in the app's own text. A remark beside code counts too: a letter too many costs a few bytes, one too few is
/// an empty box on the screen of a phone that no law has seen.
fn own(rust: &str) -> impl Iterator<Item = char> { rust.lines().filter(|l| !l.trim_start().starts_with("//")).flat_map(str::chars).filter(|c| !c.is_control()) }
/// Every contour begins on the curve. Where on it does not change the shape. Between two points beside the curve the font
/// means one on it, half-way: a contour of such points only gets that one, a whole number if any is.
fn begun(o: Outline) -> Outline {
    o.into_iter().filter(|c| !c.is_empty()).map(|mut c| {
        let half: Vec<_> = c.iter().zip(c.iter().cycle().skip(1)).map(|(a, b)| (a.0 + b.0, a.1 + b.1)).collect();
        let i = half.iter().position(|m| (m.0 | m.1) & 1 == 0).unwrap_or(0);
        if !c.iter().any(|p| p.2) { c.insert(i + 1, (half[i].0 >> 1, half[i].1 >> 1, true)) }
        c
    }).collect()
}
/// `c` from its point `i` on.
fn from(c: &[Point], i: usize) -> Vec<Point> { [&c[i..], &c[..i]].concat() }
/// The same points in both weights, if they are: where the second one has to begin for that.
fn pair(a: &[Point], b: &[Point]) -> Option<Vec<[Point; 2]>> {
    let ways = (0..b.len()).filter(|_| a.len() == b.len()).map(|i| -> Vec<[Point; 2]> { a.iter().copied().zip(from(b, i)).map(|(a, b)| [a, b]).collect() });
    ways.filter(|w| w.iter().all(|[a, b]| a.2 == b.2)).min_by_key(|w| w.iter().map(|[a, b]| ((a.0 - b.0).abs() + (a.1 - b.1).abs()) as i64).sum::<i64>())
}
/// What `carb::letters::read` is to be told about a letter, bit by bit. It then says what each was guessed by.
#[derive(Default)]
struct Said { next: VecDeque<bool>, all: Vec<(usize, bool)> }
impl Bits for Said { fn bit(&mut self, guess: usize) -> bool { let b = self.next.pop_front().expect("the writer and the reader of letters go the same way"); self.all.push((guess, b)); b } }
impl Said {
    fn digits(&mut self, v: usize, n: u32) { self.next.extend((0..n).rev().map(|i| v >> i & 1 == 1)) }
    fn number(&mut self, v: u32) { let n = (v + 1).ilog2(); self.next.extend((0..n).map(|_| true)); self.next.push_back(false); self.digits(v as usize + 1, n) }
    fn letter(both: &[Outline; 2]) -> Said {
        let mut s = Said::default();
        let (mut at, mut seen) = ([[0; 2]; 2], [Vec::<[i32; 2]>::new(), Vec::new()]);
        for i in 0..both[0].len().max(both[1].len()) {
            let one = [0, 1].map(|w| both[w].get(i));
            if let [Some(a), Some(b)] = one && let Some(c) = pair(a, b) { s.contour(1, &c, &mut at, &mut seen); continue }
            for (w, c) in one.into_iter().enumerate() { if let Some(c) = c { s.contour(w + 2, &c.iter().map(|p| [*p, *p]).collect::<Vec<_>>(), &mut at, &mut seen) } }
        }
        s.digits(0, 2);
        walk(&mut s, 0, &mut |_| {});
        assert!(s.next.is_empty(), "the writer and the reader of letters go the same way");
        s
    }
    fn contour(&mut self, of: usize, c: &[[Point; 2]], at: &mut [[i32; 2]; 2], seen: &mut [Vec<[i32; 2]>; 2]) {
        self.digits(of, 2);
        let place = |p: &[Point; 2]| [[p[0].0, p[1].0], [p[0].1, p[1].1]];
        // the way home from the last point is not said, so it is best the longest one along an axis
        let home = |i: usize| { let (p, q) = (&c[(i + c.len() - 1) % c.len()], &c[i]); let (a, b) = (place(p), place(q)); (p[0].2 && (a[0] == b[0] || a[1] == b[1]), p[0].2) };
        let first = (0..c.len()).rev().filter(|i| c[*i][0].2).max_by_key(|i| home(*i)).unwrap_or(0);
        for (n, p) in c[first..].iter().chain(&c[..first]).enumerate() {
            let to = place(p);
            let same = if n == 0 { 3 } else if to[1] == at[1] { 1 } else if to[0] == at[0] { 2 } else { 3 };
            if n > 0 { self.digits(same + 3 * p[0].2 as usize, 3) }
            for a in 0..2 {
                if same + a == 2 { continue }
                let last = seen[a].iter().rev().take(32).position(|v| *v == to[a]);
                self.number(last.map_or(0, |r| r as u32 + 1));
                if last.is_none() {
                    let [d, e] = [to[a][0] - at[a][0], to[a][1] - at[a][1]];
                    self.number(d.unsigned_abs());
                    if d != 0 { self.next.push_back(d < 0) }
                    if of == 1 { self.number(((e - d) << 1 ^ (e - d) >> 31) as u32) }
                    seen[a].push(to[a]);
                }
                at[a] = to[a];
            }
        }
        self.digits(0, 3);
    }
}
/// The bits as one number: each takes the part of what is left that its chance gives it. As short as it can be, whatever
/// follows it.
fn number(bits: &[(usize, bool)], chances: &[u8]) -> Vec<u8> {
    let (mut out, mut at, mut size) = (vec![0u8], 0u64, u32::MAX);
    fn put(out: &mut Vec<u8>, at: u64) { if at >> 32 != 0 { for b in out.iter_mut().rev() { *b = b.wrapping_add(1); if *b != 0 { break } } } out.push((at >> 24) as u8) }
    for (guess, is) in bits {
        let yes = (size >> 8) * chances.get(*guess).copied().unwrap_or(128) as u32;
        if *is { size = yes } else { (at, size) = (at + yes as u64, size - yes) }
        while size < 1 << 24 { put(&mut out, at); (at, size) = ((at & 0xff_ffff) << 8, size << 8) }
    }
    let short = |n: u32| { let rest = (1u64 << (32 - 8 * n)) - 1; let v = (at + rest) & !rest; (v + rest < at + size as u64).then_some(v) };
    let (n, mut v) = (0..=4).find_map(|n| short(n).map(|v| (n, v))).unwrap_or((4, at));
    for _ in 0..n { put(&mut out, v); v = (v & 0xff_ffff) << 8 }
    out.split_off(1)
}
/// Letters in their order: how wide and how drawn in both weights.
pub type Letter = (char, [u16; 2], [Outline; 2]);
/// `None`: they are more than a font can have, 65 535.
pub fn pack(all: &[Letter]) -> Option<&'static carb::Font> { u16::try_from(all.len()).ok()?; (0..usize::BITS).find_map(|n| in_steps(all, 1 << n)) }
/// `None`: with so short a step the number of a place would be too large.
fn in_steps(all: &[Letter], step: usize) -> Option<&'static carb::Font> {
    let said: Vec<Said> = all.iter().map(|l| Said::letter(&l.2)).collect();
    // what a chance is there for is seen by the letters themselves; a drawing that is there twice counts once
    let mut have: HashMap<&[Outline; 2], usize> = HashMap::new();
    let mut seen = vec![[0u32; 2]; CHANCES];
    for (l, s) in all.iter().zip(&said) { if have.insert(&l.2, 0).is_none() { for (g, b) in &s.all { if *g != EVEN { seen[*g][*b as usize] += 1 } } } }
    // in steps of eight, and only where it saves more than it takes itself
    let chances = seen.iter().map(|[no, yes]| {
        let p = (yes * 256 + 128) / (no + yes + 1) / 8 * 8 + 4;
        let takes = |n: &u32, p: u32| *n as f64 * -(p as f64 / 256.0).log2();
        if takes(yes, p) + takes(no, 256 - p) + 6.0 < (no + yes) as f64 { p as u8 } else { 128 }
    }).collect::<Vec<u8>>().leak();
    let (mut spans, mut letters, mut shapes) = (Vec::new(), Vec::new(), Vec::new());
    have.clear();
    for (i, ((c, wide, both), s)) in all.iter().zip(&said).enumerate() {
        if i == 0 || all[i - 1].0 as u32 + 1 != *c as u32 { spans.push((*c as u32, i as u16)) }
        // `А` and `A` are one drawing
        let at = *have.entry(both).or_insert_with(|| { let at = shapes.len().next_multiple_of(step); shapes.resize(at, 0); shapes.extend(number(&s.all, chances)); at });
        letters.push((*wide, u16::try_from(at / step).ok()?));
    }
    Some(Box::leak(Box::new(carb::Font { spans: spans.leak(), letters: letters.leak(), step, chances, shapes: shapes.leak() })))
}
/// Is every letter that is read back the one of the font, point for point?
pub fn same(font: &'static carb::Font, all: &[Letter]) -> Result<(), char> {
    for (c, wide, both) in all { for w in 0..2 {
        let (mut got, mut now) = (Vec::new(), Vec::new());
        let read = carb::Face { font, weight: w, upem: 1, asc: 0, desc: 0 }.outline(*c, &mut |p| if let Some(p) = p { now.push(p) } else { got.push(std::mem::take(&mut now)) });
        let is = |(a, b): (&Vec<Point>, &Vec<Point>)| (0..b.len()).any(|i| *a == from(b, i));
        if read != Some(wide[w as usize] as i32) || got.len() != both[w as usize].len() || !got.iter().zip(&both[w as usize]).all(is) { return Err(*c) }
    } }
    Ok(())
}
/// Rust for the fonts that `[package.metadata.carb]` names (`carb`), out of all of the app's `Cargo.toml`. `words`: what its languages write.
pub fn bake(app: &Path, carb: &[Entry], cargo: &Table, words: &str, seen: &mut dyn FnMut(&Path)) -> Result<String, String> {
    let dir = app.join("fonts");
    // where nothing is typed, the app's own words are all there is
    let typed = dir.join("set.txt");
    if dir.is_dir() { seen(&dir) }
    let mut set = letters(&if typed.exists() { text(&typed)? } else { String::new() });
    if typed.exists() {
        set.extend(BROUGHT.into_iter().flatten());
        let over: Vec<char> = OVER.iter().filter(|(_, all)| set.iter().any(|c| all.contains(*c))).map(|o| o.0).collect();
        set.extend(over)
    }
    set.extend(words.chars().filter(|c| !c.is_control()));
    let mut code = vec![app.to_owned()];
    beside(app, cargo, &mut code)?;
    for c in code {
        seen(&c.join("src"));
        // a picture may lie beside them
        for f in files(&c.join("src"))? { if f.extension().is_some_and(|e| e == "rs") { set.extend(own(&text(&f)?)) } }
    }
    set.sort();
    set.dedup();
    let mut out = String::new();
    let fonts = toml::table(carb, &["fonts"]);
    // two weights of one font have much in common, so they lie together
    for (n, two) in fonts.chunks(2).enumerate() {
        let mut all: Vec<Letter> = set.iter().map(|c| (*c, [0; 2], [Outline::new(), Outline::new()])).collect();
        for (w, Entry { key: name, value, line }) in two.iter().enumerate() {
            let Value::Text(file) = value else { return Err(format!("Cargo.toml:{line}: fonts = {{ {name} = \"a file in `fonts/`\" }}")) };
            let file = dir.join(file);
            seen(&file);
            let bad = |what: String| format!("{}: {what}", file.display());
            let f = Font::open(fs::read(&file).map_err(|e| bad(e.to_string()))?).ok_or_else(|| bad("not a TrueType font that is read here".into()))?;
            for (ch, wide, both) in &mut all {
                if brought(*ch) && !ch.is_whitespace() { continue }
                let g = *f.map.get(&if brought(*ch) { 32 } else { *ch as u32 }).ok_or_else(|| bad(format!("no letter {ch:?}, and the app writes it")))?;
                let (Some(o), Some(is)) = (f.outline(g), f.width(g)) else { return Err(bad(format!("letter {ch:?} is damaged"))) };
                (wide[w], both[w]) = (is, begun(o));
            }
            let _ = writeln!(out, "pub static {name}: ::carb::Face = ::carb::Face {{ font: &FONT{n}, weight: {w}, upem: {}, asc: {}, desc: {} }};", f.upem, f.asc, f.desc);
        }
        let t = pack(&all).ok_or_else(|| format!("{}: too many letters", dir.display()))?;
        let _ = writeln!(out, "static FONT{n}: ::carb::Font = ::carb::Font {{ spans: &{:?}, letters: &{:?}, step: {}, chances: &{:?}, shapes: &{:?} }};", t.spans, t.letters, t.step, t.chances, t.shapes);
        same(t, &all).map_err(|c| format!("{c:?} is not read back as it is in the font"))?;
    }
    Ok(out)
}
#[test]
fn sets() {
    assert_eq!(letters("# a-z\na-c ё\nxy").into_iter().filter(|c| !CARB.contains(*c)).collect::<String>(), " abcxy\u{a0}ё");
    assert_eq!(own("// ж\n  /// ж\n\"м²\", // я").filter(|c| !c.is_ascii()).collect::<String>(), "м²я");
}
#[test]
fn a_contour_of_points_beside_the_curve_begins_on_it() {
    let o = |c: &[Point]| begun(vec![c.to_vec()])[0].clone();
    // between the first two no whole number lies half-way
    assert_eq!(o(&[(0, 1, false), (4, 4, false), (8, 0, false)]), [(0, 1, false), (4, 4, false), (6, 2, true), (8, 0, false)]);
    let on = [(0, 1, false), (4, 4, true), (8, 0, false)];
    assert_eq!(o(&on), on);
}
/// Any letters at all: contours without a point on the curve, points on each other, weights that are alike and that have
/// nothing in common, the largest numbers a font can have.
#[test]
fn every_letter_comes_back() {
    let mut n = 7u64;
    let mut any = |most: i32| { n = n.wrapping_mul(0x5851_f42d_4c95_7f2d).wrapping_add(9); ((n >> 33) % most as u64) as i32 };
    for round in 0..300 {
        let far = [40, 2000, 32_767][round % 3];
        let all: Vec<Letter> = (0..1 + any(40) as u32).map(|i| {
            let light: Outline = (0..any(4)).map(|_| { let on = any(4); (0..1 + any(9)).map(|_| (any(far) * 2 - far, any(far) * 2 - far, any(4) < on)).collect() }).collect();
            let bold = match any(3) { 0 => light.clone(), 1 => light.iter().map(|c| { let mut c = from(c, any(c.len() as i32) as usize); for p in &mut c { if p.0 < far { p.0 += any(9) } } c }).collect(), _ => (0..any(3)).map(|_| vec![(any(far), any(far), any(2) > 0); 1 + any(3) as usize]).collect() };
            (char::from_u32(0x410 + i * (1 + round as u32 % 2)).unwrap(), [any(9000) as u16, any(9000) as u16], [begun(light), begun(bold)])
        }).collect();
        // a font of many languages has a longer step
        for step in [1, 8] { assert_eq!(same(in_steps(&all, step).unwrap(), &all), Ok(()), "round {round}, steps of {step}") }
    }
    let one = |x| vec![('a', [5, 6], [vec![vec![(0, 0, true), (x, 0, true), (9, 9, false)]], Vec::new()])];
    assert_eq!((same(pack(&one(3)).unwrap(), &one(3)), same(pack(&one(3)).unwrap(), &one(4))), (Ok(()), Err('a')));
}
