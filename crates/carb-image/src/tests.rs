//! `tests/png` has every kind of PNG there is, `tests/jpeg` the kinds of JPEG: `TRUTH.how-it-is-told.jpg`. What is in them was
//! said by another decoder, that of Windows (WIC): `tests/truth`. For the many ways to tell the same picture it saw the same.
use crate::{Images, fit, own, png, png_of, whole};
use carb::Drawing;
use std::{sync::Arc, thread, time::{Duration, Instant}};

const ALL: (u32, u32) = (u32::MAX, u32::MAX);
const PHOTO: &[u8] = include_bytes!("../tests/jpeg/420.plain.jpg");
type Seen = (u32, u32, Vec<u32>);
fn read(file: &[u8], most: (u32, u32)) -> Option<Seen> { own::read(file, [most.0, most.1].map(|v| v.max(1) as u64)).map(|([w, h], px)| (w, h, px)) }

/// All of them are in the program: it is tried on Linux too, in a machine that has nothing but it.
macro_rules! files { ($name:ident, $dir:literal, $end:literal, $($n:literal)*) => { const $name: &[(&str, &[u8])] = &[$((concat!($dir, "/", $n, $end), include_bytes!(concat!("../tests/", $dir, "/", $n, $end)))),*]; } }
files! { PNG, "png", ".png",
    "grey-1-laced" "grey-1" "grey-16-laced" "grey-16" "grey-2-laced" "grey-2" "grey-4-laced" "grey-4" "grey-8-far"
    "grey-8-laced" "grey-8" "grey-alpha-16-laced" "grey-alpha-16" "grey-alpha-8-laced" "grey-alpha-8" "palette-1-laced"
    "palette-1" "palette-2-laced" "palette-2" "palette-4-laced" "palette-4" "palette-8-laced" "palette-8" "rgb-16-laced"
    "rgb-16" "rgb-8-laced" "rgb-8" "rgba-16-laced" "rgba-16" "rgba-8-laced" "rgba-8" }
files! { JPEG, "jpeg", ".jpg",
    "420.apart" "420.plain" "420.progressive-restarts" "420.progressive" "420.restarts" "420.table16" "422.plain" "440.plain"
    "444.plain" "cmyk.adobe" "coarse.plain" "grey.plain" "grey.progressive" "ink.plain" "mixed.plain" "rgb.adobe" "rgb.names"
    "slopes.13-progressive" "slopes.31" "slopes.32-21" "slopes.410" "slopes.411" "slopes.444" "windows.plain" "ycck.adobe" }
files! { TRUTH, "truth", ".png",
    "420" "422" "440" "444" "cmyk" "coarse" "grey" "ink" "mixed" "rgb" "slopes" "windows" "ycck" }
fn file(name: &str) -> &'static [u8] { [PNG, JPEG, TRUTH].concat().into_iter().find(|f| f.0 == name).unwrap_or_else(|| panic!("no {name}")).1 }
/// Their names without the folder.
fn samples(of: &'static [(&str, &[u8])]) -> impl Iterator<Item = (&'static str, &'static [u8])> { of.iter().map(|(name, b)| (name.split_once('/').unwrap().1, *b)) }
fn both() -> impl Iterator<Item = (&'static str, &'static [u8])> { samples(PNG).chain(samples(JPEG)) }
/// The bytes of a point. The colour of one that cannot be seen may be any.
fn bytes(p: &u32) -> [u8; 4] { if p >> 24 > 0 { p.to_le_bytes() } else { [0; 4] } }
/// How far apart two pictures are, in one colour of one point: in the mean, and at most.
fn apart(a: &[u32], b: &[u32]) -> (f64, u32) {
    assert_eq!(a.len(), b.len());
    let each = || a.iter().zip(b).flat_map(|(a, b)| { let (a, b) = (bytes(a), bytes(b)); (0..4).map(move |i| a[i].abs_diff(b[i]) as u32) });
    (each().sum::<u32>() as f64 / (a.len() * 3) as f64, each().max().unwrap())
}
/// Numbers that look like chance, the same every time.
fn chance(mut x: u64) -> impl FnMut(usize) -> usize { move |n| { x ^= x << 13; x ^= x >> 7; x ^= x << 17; (x >> 20) as usize % n } }

#[test]
fn every_png_is_what_windows_sees() {
    let truth = include_str!("../tests/truth/png.txt");
    assert_eq!(truth.lines().count(), PNG.len());
    for line in truth.lines() {
        let [name, w, h, sum] = line.split(' ').collect::<Vec<_>>()[..] else { panic!("{line}") };
        let file = file(&format!("png/{name}.png"));
        let (a, b, points) = read(&file, ALL).unwrap();
        assert_eq!((a, b), (w.parse().unwrap(), h.parse().unwrap()), "{name}");
        assert_eq!(format!("{:016x}", points.iter().flat_map(bytes).fold(0xcbf2_9ce4_8422_2325u64, |s, v| (s ^ v as u64).wrapping_mul(0x100_0000_01b3))), sum, "{name}");
    }
}
#[test]
fn every_jpeg_is_what_windows_sees() {
    for (name, file) in samples(JPEG) {
        let of = name.split('.').next().unwrap();
        let (w, h, truth) = read(&self::file(&format!("truth/{of}.png")), ALL).unwrap();
        let (a, b, points) = read(&file, ALL).unwrap();
        assert_eq!((a, b), (w, h), "{name}");
        let (mean, most) = apart(&points, &truth);
        // slopes are told more or less coarsely; of the others, these have every colour at every point
        let (mean_may, most_may) = match of { "slopes" => (1.5, 11), "444" | "rgb" | "grey" | "cmyk" | "ink" => (0.005, 2), _ => (0.2, 3) };
        assert!(mean < mean_may && most <= most_may, "{name}: {mean:.3}, at most {most}");
    }
}
/// The mean of what a point covers, counted plainly.
fn average((w, h, points): &Seen, across: u32, down: u32) -> Vec<u32> {
    let [w, h, across, down] = [*w, *h, across, down].map(u64::from);
    // how much of point `i` of `n` lies in point `j` of `m`
    let share = |i: u64, n: u64, j: u64, m: u64| ((i + 1) * m).min((j + 1) * n) - (i * m).max(j * n);
    let mut out = vec![];
    for y in 0..down { for x in 0..across {
        let mut sum = [0; 4];
        for v in y * h / down..((y + 1) * h).div_ceil(down) { for u in x * w / across..((x + 1) * w).div_ceil(across) {
            let [r, g, b, o] = points[(v * w + u) as usize].to_le_bytes().map(u64::from);
            for (s, c) in sum.iter_mut().zip([r * o, g * o, b * o, o]) { *s += c * share(v, h, y, down) * share(u, w, x, across) }
        } }
        let [r, g, b, o] = sum;
        out.push(u32::from_le_bytes([(r, o), (g, o), (b, o), (o, w * h)].map(|(v, of)| (v + of / 2).checked_div(of).unwrap_or(0) as u8)));
    } }
    out
}
#[test]
fn a_smaller_one_is_the_mean_of_the_whole() {
    for (name, file) in both() {
        let whole = read(&file, ALL).unwrap();
        let (w, h) = (whole.0, whole.1);
        for most in [(w, h - 1), (w - 1, 5000), (24, 24), (9, 2000), (400, 7), (5, 5), (1, 1), (0, 0)] {
            let (a, b, points) = read(&file, most).unwrap();
            let most = (most.0.max(1), most.1.max(1));
            assert!(a <= most.0 && b <= most.1 && (a == most.0 || b == most.1 || (a, b) == (w, h)), "{name}: {a}x{b} for {most:?}");
            // as wide for its height as the whole, to the nearest point
            assert!((a as f64 - b as f64 * w as f64 / h as f64).abs() <= 0.5 * (w as f64 / h as f64).max(1.0) + 1.0, "{name}: {a}x{b} of {w}x{h}");
            let (mean, far) = apart(&points, &average(&whole, a, b));
            // a JPEG is made smaller before it is made: its waves are cut off, which is not quite a mean
            assert!(if name.ends_with("png") { far == 0 } else { mean < 2.5 }, "{name} as {a}x{b}: {mean:.3}, at most {far}");
        }
    }
}
/// The notes of a camera, in both orders of bytes.
fn held(file: &[u8], how: u8, big: bool) -> Vec<u8> {
    let two = |v: u16| if big { v.to_be_bytes() } else { v.to_le_bytes() };
    let four = |v: u32| if big { v.to_be_bytes() } else { v.to_le_bytes() };
    let mut notes = b"Exif\0\0".to_vec();
    notes.extend(if big { b"MM" } else { b"II" });
    for b in [&two(42)[..], &four(10), &[7, 7], &two(2), &two(0x10f), &two(2), &four(3), b"me\0\0", &two(0x112), &two(3), &four(1), &two(how as u16), &[0; 6]] { notes.extend(b) }
    let mut out = file[..2].to_vec();
    out.extend([0xff, 0xe1, 0, notes.len() as u8 + 2]);
    out.extend(notes);
    out.extend(&file[2..]);
    out
}
#[test]
fn a_photo_is_shown_as_the_camera_was_held() {
    // what the first row of the file is to the eye, and what its first column is: the table of EXIF
    let sides = ["top left", "top right", "bottom right", "bottom left", "left top", "right top", "right bottom", "left bottom"];
    for name in ["420.plain", "420.progressive", "grey.plain"] { for most in [ALL, (20, 20)] {
        let file = file(&format!("jpeg/{name}.jpg"));
        let (w, h, points) = read(&file, most).unwrap();
        for (how, side) in (1..).zip(sides) { for big in [false, true] {
            let file = held(&file, how, big);
            let (a, b, turned) = read(&file, most).unwrap();
            assert_eq!((a, b), if how < 5 { (w, h) } else { (h, w) });
            for y in 0..h { for x in 0..w {
                let (row, column) = side.split_once(' ').unwrap();
                let mut at = (0, 0);
                for (side, far) in [(row, y), (column, x)] { match side { "top" => at.1 = far, "bottom" => at.1 = b - 1 - far, "left" => at.0 = far, _ => at.0 = a - 1 - far } }
                assert_eq!(turned[(at.1 * a + at.0) as usize], points[(y * w + x) as usize], "{name}, held {how}, {x} {y}");
            } }
        } }
    } }
    let plain = PHOTO;
    for how in [0, 9, 255] { assert_eq!(read(&held(&plain, how, true), ALL), read(&plain, ALL), "there is no such way to hold it: {how}") }
}
#[test]
fn a_file_cut_off_shows_what_there_is() {
    for (name, file) in both() {
        let (w, h, whole) = read(&file, ALL).unwrap();
        let mut most = 0;
        for n in 0..file.len() {
            let Some((a, b, points)) = read(&file[..n], ALL) else { assert_eq!(most, 0, "{name}: less than nothing after {n} bytes"); continue };
            assert_eq!((a, b, points.len()), (w, h, whole.len()), "{name}");
            if name.ends_with("png") {
                let (c, d, small) = read(&file[..n], (9, 9)).unwrap();
                assert_eq!(apart(&small, &average(&(a, b, points.clone()), c, d)), (0.0, 0), "{name}: {c}x{d} after {n} bytes");
            }
            // these come from the top to the bottom; the others all over, better and better
            if ["laced", "progressive", "apart"].iter().any(|w| name.contains(w)) { most = 1; continue }
            // what can be seen in the whole and not here, begins with a row and goes on to the end
            let there = |y: u32| { let row = (y * w) as usize..((y + 1) * w) as usize; points[row.clone()].iter().zip(&whole[row]).any(|(a, _)| *a != 0) };
            let rows = (0..h).rev().find(|y| there(*y)).map_or(0, |y| y + 1);
            assert!(rows >= most, "{name}: {rows} rows after {n} bytes, {most} before");
            most = rows;
            // the last units may be cut in the middle, and the row above them is made of them too
            let sure = if name.ends_with("png") { rows } else { rows.saturating_sub(17) } * w;
            assert_eq!(points[..sure as usize], whole[..sure as usize], "{name}: other rows after {n} bytes");
        }
        assert!(most > 0, "{name}: nothing before the last byte");
    }
}
#[test]
fn damage_ends_where_the_file_can_be_read_on_from() {
    // which scans are damaged, one at a time, up to the first restart, and where it may be seen: in two units and what they
    // lend their neighbours; in three blocks of brightness; in three blocks of a colour, twice as large
    let all = [("420.restarts", &[0][..], (33, 17)), ("420.progressive-restarts", &[1, 4, 7, 11], (24, 8)), ("420.progressive-restarts", &[2, 3, 5, 6, 8, 9, 12, 13], (37, 17))];
    for (name, scan, (right, low)) in all.into_iter().flat_map(|(name, scans, seen)| scans.iter().map(move |s| (name, *s, seen))) {
        let file = file(&format!("jpeg/{name}.jpg"));
        let (w, _, whole) = read(&file, ALL).unwrap();
        let begins = file.windows(2).enumerate().filter(|(_, b)| *b == [0xff, 0xda]).nth(scan).unwrap().0;
        let begins = begins + 2 + file[begins + 3] as usize;
        let ends = begins + file[begins..].windows(2).position(|b| b == [0xff, 0xd0]).unwrap();
        for at in begins..ends { for byte in 0..255 {
            if file[at - 1] == 0xff || file[at] == 0xff { continue }
            let mut bad = file.to_vec();
            bad[at] = byte;
            for (i, (p, was)) in (0..).zip(read(&bad, ALL).unwrap().2.iter().zip(&whole)) { assert!(p == was || i % w < right && i / w < low, "{name}: {byte} at {at} is seen at {} {}", i % w, i / w) }
        } }
    }
}
#[test]
fn a_damaged_file_does_no_harm() {
    let mut next = chance(0x5eed_0f1c_7a3b_9d21);
    for (name, file) in both() {
        for round in 0..200 {
            let mut bad = file.to_vec();
            for _ in 0..1 + next(6) { let i = next(bad.len()); bad[i] = match next(4) { 0 => 0xff, 1 => 0, _ => next(256) as u8 } }
            if round % 5 == 0 { bad.truncate(next(file.len())) }
            let most = [ALL, (20, 20), (3, 70_000), (1000, 1)][round % 4];
            let begun = Instant::now();
            if let Some((w, h, points)) = read(&bad, most) {
                assert_eq!(points.len(), w as usize * h as usize, "{name}");
                assert!(w <= most.0 && h <= most.1, "{name}: {w}x{h}");
            }
            assert!(begun.elapsed().as_secs() < 20, "{name}: {:?}", begun.elapsed());
        }
    }
}
/// A thread has 128 KB of stack on Linux, and nobody asks for more.
#[test]
fn a_small_stack_is_enough() {
    let all = thread::Builder::new().stack_size(96 << 10).spawn(|| both().filter(|(_, file)| read(file, ALL).is_some() && read(file, (9, 9)).is_some()).count()).unwrap();
    assert_eq!(all.join().unwrap(), PNG.len() + JPEG.len());
}
#[test]
fn what_is_not_read_is_said_to_be_no_picture() {
    let plain = PHOTO;
    let frame = plain.windows(2).position(|b| b == [0xff, 0xc0]).unwrap();
    // lossless, by differences, arithmetic; of 12 bits; of two colours; cut five times across
    for (at, byte) in [(1, 0xc3), (1, 0xc5), (1, 0xc9), (1, 0xca), (4, 12), (9, 2), (11, 0x51)] {
        let mut other = plain.to_vec();
        other[frame + at] = byte;
        assert!(read(&other, ALL).is_none(), "{byte:#x} at {at}");
    }
}
#[test]
fn a_header_that_lies_costs_nothing() {
    let head = |mark: u8, w: u16, h: u16| { let mut b = vec![0xff, 0xd8, 0xff, mark, 0, 17, 8]; b.extend(h.to_be_bytes()); b.extend(w.to_be_bytes()); b.extend([3, 1, 0x22, 0, 2, 0x11, 0, 3, 0x11, 0]); b };
    let scan = [0xff, 0xda, 0, 12, 3, 1, 0, 2, 0, 3, 0, 0, 0, 0];
    let mut png = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR\x7f\xff\xff\xff\x7f\xff\xff\xff\x08\x06\0\0\0\0\0\0\0".to_vec();
    png.extend(b"\0\0\0\x01IDAT\x78");
    let begun = Instant::now();
    for most in [ALL, (1000, 1000)] {
        for mark in [0xc0, 0xc2] {
            let mut file = head(mark, 65535, 65535);
            assert!(read(&file, most).is_none());
            file.extend(scan);
            assert!(read(&file, most).is_none());
        }
        assert!(read(&png, most).is_none());
    }
    // 75 bytes say of a million blocks that there is nothing new, again and again: of one code, 0, and 14 bits of a number
    let mut file = head(0xc2, 8000, 8000);
    file.extend([0xff, 0xc4, 0, 20, 0x10, 1]);
    file.extend([0; 15]);
    file.push(0xe0);
    let nothing: Vec<u8> = (0..75).map(|i| (i * 8..i * 8 + 8).fold(0, |v, bit| v << 1 | (bit % 15 % 2) as u8)).collect();
    for _ in 0..5000 { file.extend([0xff, 0xda, 0, 8, 1, 1, 0, 1, 63, 0]); file.extend(&nothing) }
    read(&file, (1000, 1000));
    assert!(begun.elapsed().as_secs() < 20, "{:?}", begun.elapsed());
    for other in [&b""[..], b"\xff", b"\xff\xd8", b"\x89PNG\r\n\x1a\n", b"GIF89a", b"BM"] { assert_eq!(read(other, ALL), None) }
}
/// A PNG with these `rows`, each byte of them 0, packed as tightly as with the plainest of codes: 258 bytes in 13 bits.
fn empty(w: u32, h: u32, deep: u8, colour: u8, laced: u8, bytes: usize) -> Vec<u8> {
    let mut b = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR".to_vec();
    for n in [w, h] { b.extend(n.to_be_bytes()) }
    b.extend([deep, colour, 0, 0, laced, 0, 0, 0, 0]);
    // a block that is the last one, of the plain code; a zero; then "258 times the last byte"
    let again = [1, 1, 0, 0, 0, 1, 0, 1, 0, 0, 0, 0, 0];
    let bits: Vec<u8> = [1, 1, 0, 0, 0, 1, 1, 0, 0, 0, 0].into_iter().chain((0..bytes / 258 + 1).flat_map(|_| again)).chain([0; 7]).collect();
    let packed: Vec<u8> = [0x78, 0x01].into_iter().chain(bits.chunks(8).map(|c| c.iter().rev().fold(0, |v, bit| v << 1 | bit))).collect();
    b.extend((packed.len() as u32).to_be_bytes());
    b.extend(b"IDAT");
    b.extend(packed);
    b
}
/// What a picture may take of a machine does not depend on what its file says.
#[test]
fn no_file_takes_long_or_much() {
    let sheet = |n: usize| empty(8 * 1024, n as u32, 1, 0, 0, n * 1025);
    assert!(read(&sheet(2000), (99, 99)).is_some_and(|p| (p.0, p.1) == (99, 24)), "a sheet from a scanner is a picture");
    // 32 000 by 32 000 points in a file of 800 KB; 16 000 by 16 000 in 400 bytes, with one row of them there; a row of 60 million points, in parts
    assert!(read(&empty(32_000, 32_000, 1, 0, 0, 32_000 * 4001), (99, 99)).is_none(), "more points than any camera has");
    assert!(read(&empty(16_000, 16_000, 8, 2, 0, 48_001), (99, 99)).is_none(), "a file of 400 bytes has no 256 million points");
    assert!(read(&empty(60_000_000, 1, 8, 6, 1, 30_000_001), (99, 99)).is_none(), "one picture takes all the memory there is");
    // the most points there may be, told a thousand times: that there is nothing new
    let (mut b, side) = (vec![0xff, 0xd8, 0xff, 0xdb, 0, 67, 0], 16_376u16);
    b.extend([1; 64]);
    b.extend([0xff, 0xc2, 0, 11, 8]);
    for n in [side, side] { b.extend(n.to_be_bytes()) }
    b.extend([1, 1, 0x11, 0]);
    for (kind, sign) in [(0, 0), (0x10, 0xe0)] { b.extend([0xff, 0xc4, 0, 20, kind, 1]); b.extend([0; 15]); b.push(sign) }
    for _ in 0..1000 { b.extend([0xff, 0xda, 0, 8, 1, 1, 0, 1, 63, 0]); b.extend([0; 1500]) }
    // a computer with much else to do takes longer for all of them: then for a plain sheet as well
    let plain = Instant::now();
    read(&sheet(2000), (99, 99));
    let most = (plain.elapsed() * 40).max(Duration::from_secs(20));
    let mut none = b.get(..b.len() - 1000 * 1510).expect("the head").to_vec();
    // a scan of no part is paid for like any other: after forty of them there is nothing left for one that shows something
    for (n, seen) in [(0, true), (4, true), (40, false)] {
        let mut few = none.clone();
        let size = few.windows(2).position(|b| b == side.to_be_bytes()).expect("its size");
        few[size..size + 4].copy_from_slice(&[16, 0, 16, 0]);
        for _ in 0..n { few.extend([0xff, 0xda, 0, 6, 0, 1, 63, 0, 0]) }
        few.extend([0xff, 0xda, 0, 8, 1, 1, 0, 0, 0, 0]);
        few.extend([0; 40_000]);
        assert_eq!(read(&few, (99, 99)).is_some(), seen, "a scan of no part costs nothing: {n} of them");
    }
    for _ in 0..14_000 { none.extend([0xff, 0xda, 0, 6, 0, 1, 63, 0, 0]) }
    for (name, file) in [("many scans", b), ("scans of no part", none), ("many points", sheet(32_000))] {
        // and if the others have come just then, it has another try
        let mut took = most;
        for _ in 0..2 {
            if took < most { break }
            let begun = Instant::now();
            assert_eq!(read(&file, (99, 99)).is_some(), name == "many points");
            took = begun.elapsed();
        }
        assert!(took < most, "{name}: a picture is read for {took:?}, and that is more than {most:?}");
    }
}

// from here on: pictures as an app has them

#[cfg(windows)] const GIF: &[u8] = b"GIF89a\x02\0\x01\0\x80\0\0\xff\0\0\0\0\xff!\xff\x0bNETSCAPE2.0\x03\x01\0\0\0!\xf9\x04\0\x0a\0\0\0,\0\0\0\0\x02\0\x01\0\0\x02\x02\x44\x0a\0!\xf9\x04\0\x0a\0\0\0,\0\0\0\0\x02\0\x01\0\0\x02\x02\x0c\x0a\0;";
/// Asks for all of these at once; the answers in the order of the questions.
fn seen(all: &[(&[u8], (i32, i32))]) -> Vec<Option<Drawing>> {
    let (mut images, begun) = (Images::open(), Instant::now());
    let asked: Vec<u32> = all.iter().map(|(file, most)| images.read(file.to_vec(), *most)).collect();
    let mut came: Vec<Option<Option<Drawing>>> = asked.iter().map(|_| None).collect();
    while came.iter().any(Option::is_none) {
        match images.take() {
            Some((n, p)) => { let i = asked.iter().position(|v| *v == n).unwrap(); assert!(came[i].replace(p).is_none(), "said twice") }
            None => { assert!(begun.elapsed().as_secs() < 60, "no answer comes"); thread::sleep(Duration::from_millis(1)) }
        }
    }
    assert!(images.take().is_none());
    came.into_iter().flatten().collect()
}
#[test]
fn what_was_begun_comes_with_its_number() {
    let whole = read(PHOTO, ALL).unwrap();
    let small = read(PHOTO, (20, 20)).unwrap();
    let all: Vec<(&[u8], (i32, i32))> = (0..60).map(|i| match i % 3 { 0 => (PHOTO, (i32::MAX, i32::MAX)), 1 => (&b"this is no picture"[..], (9, 9)), _ => (PHOTO, (20, 20)) }).collect();
    for (i, p) in seen(&all).iter().enumerate() {
        let want = match i % 3 { 0 => &whole, 1 => { assert!(p.is_none()); continue } _ => &small };
        let p = p.as_ref().unwrap();
        assert_eq!((p.w() as u32, p.h() as u32), (want.0, want.1));
        assert!(apart(p.px(), &want.2).0 < 6.0);
    }
}
#[test]
fn nobody_takes_it_and_nothing_is_left() {
    let mut images = Images::open();
    for _ in 0..20 { images.read(PHOTO.to_vec(), (30, 30)); }
    let answers: Vec<_> = images.begun.iter().map(|(_, to)| Arc::downgrade(to)).collect();
    drop(images);
    let begun = Instant::now();
    while answers.iter().any(|a| a.strong_count() > 0) { assert!(begun.elapsed().as_secs() < 60, "an answer is kept that nobody can take"); thread::sleep(Duration::from_millis(1)) }
}
#[test]
fn without_a_system_a_picture_comes_at_once() {
    let mut images = Images::default();
    let asked = [images.read(vec![], (400, 400)), images.read(vec![], (10, 400)), images.read(vec![], (0, -5))];
    let mut came: Vec<_> = std::iter::from_fn(|| images.take()).map(|(n, p)| { let p = p.unwrap(); (n, p.w(), p.h()) }).collect();
    came.sort();
    assert_eq!(came, [(asked[0], 64, 48), (asked[1], 10, 8), (asked[2], 1, 1)]);
}
#[test]
fn it_is_as_large_as_it_may_be() {
    // the other side to the nearest point, half of one up, and never less than one
    for (size, most, is) in [([4000, 3000], [400, 400], [400, 300]), ([3000, 4000], [400, 400], [300, 400]), ([100, 50], [400, 400], [100, 50]), ([1000, 3], [100, 100], [100, 1]), ([8, 3], [4, 9], [4, 2]), ([8, 5], [4, 9], [4, 3]), ([9, 9], [1, 1], [1, 1]), ([u32::MAX, u32::MAX], [1 << 31, 1 << 31], [1 << 31, 1 << 31])] { assert_eq!(fit(size, most), Some(is), "{size:?} in {most:?}") }
    for size in [[0, 5], [5, 0]] { assert_eq!(fit(size, [9, 9]), None) }
}
#[test]
fn a_file_of_a_picture_is_the_picture() {
    let mut next = chance(0x1dea_5eed_cafe_f00d);
    let mut all: Vec<Seen> = both().map(|(_, file)| read(file, ALL).unwrap()).collect();
    let (few, more) = ([0xFFF8_F5F4u32, 0xFF1A_1615, 0x8040_2010], [0x0f0f_0f0f, 0x3f3f_3f3f]);
    all.push((1, 1, vec![0xFF12_3456]));
    all.push((1, 700, (0..700).map(|_| 0xFF00_0000 | next(1 << 24) as u32).collect()));
    all.push((700, 1, vec![few[2]; 700]));
    // nothing comes twice; everything does; what comes again is as far away as can be said, and farther
    all.push((400, 300, (0..120_000).map(|_| next(1 << 32) as u32).collect()));
    all.push((600, 400, vec![few[0]; 240_000]));
    all.push((300, 300, (0..90_000).map(|_| few[next(3)] ^ more[next(2)] & 0x0f0f).collect()));
    // signs that come so differently often that one would get more than 15 bits
    all.push((1000, 80, (0..80_000).map(|_| 0xFF00_0000 | (next(1 << 24) as u32 | 1).trailing_zeros().wrapping_mul(0x0a_0601)).collect()));
    for far in [32_767, 32_768, 32_769, 40_000] { let part: Vec<u32> = (0..far / 4).map(|_| next(1 << 32) as u32).collect(); all.push((far as u32 / 4 - 1, 3, part.iter().cycle().take((far / 4 - 1) * 3).copied().collect())) }
    for (w, h, px) in &all {
        let file = png_of(*w as i32, px);
        let (a, b, again) = read(&file, ALL).unwrap();
        assert_eq!((a, b), (*w, *h));
        assert!(again == *px, "{w}x{h}: other points");
        #[cfg(windows)] { let p = seen(&[(&file, (i32::MAX, i32::MAX))]).remove(0).unwrap(); assert!(p.px() == Drawing::read(*w as i32, px.clone()).px(), "{w}x{h}: Windows sees other points") }
    }
    assert_eq!(png_of(5, &[1, 2, 3]), []);
}
#[test]
fn what_is_only_partly_there_keeps_its_colour() {
    let all: Vec<u32> = (0..=255u32).flat_map(|a| (0..=a).map(move |c| a << 24 | c << 16 | (a - c) << 8 | c / 2)).collect();
    let d = Drawing::read(all.len() as i32, all.iter().map(|p| whole(*p)).collect());
    assert!(d.px() == all, "made anew from its file it is another one");
    let (_, _, points) = read(&png(&d), ALL).unwrap();
    assert!(Drawing::read(d.w(), points).px() == all);
}
#[test]
fn a_page_is_no_megabyte() {
    // cards with rows of letters, whose edges are soft: 360 by 640 units, three points each
    let mut next = chance(0xca2d_0000_1111_2222);
    let letters: Vec<Vec<u32>> = (0..30).map(|_| { let dark: Vec<u32> = (0..6 * 9).map(|_| [21, 21, 110, 255, 255, 255][next(6)]).collect(); (0..24 * 36).map(|i| 0xFF00_0000 | 0x01_0101 * dark[i / 24 / 4 * 6 + i % 24 / 4]).collect() }).collect();
    let mut px = vec![0xFFF8_F5F4u32; 1080 * 1920];
    for card in 0..8 { for y in 0..200 { for x in 40..1040 { px[(card * 236 + 20 + y) * 1080 + x] = 0xFFFF_FFFF } }
        for line in 0..3 { for at in 0..30 + next(8) { let l = &letters[next(30)]; for (i, p) in l.iter().enumerate() { px[(card * 236 + 40 + line * 56 + i / 24) * 1080 + 70 + at * 24 + i % 24] = *p } } } }
    let n = png_of(1080, &px).len();
    assert!(n < 150_000, "{n} bytes for a page of {}", px.len() * 3);
}
/// What makes a file no picture, or only a part of one: each of these ends well on every system.
fn hostile() -> Vec<(&'static str, Vec<u8>)> {
    let png = file("png/rgb-8.png");
    let sized = |w: u32, h: u32| { let mut b = png.to_vec(); b[16..20].copy_from_slice(&w.to_be_bytes()); b[20..24].copy_from_slice(&h.to_be_bytes()); b };
    vec![("nothing", vec![]), ("a text", b"Dear diary, this is no picture.".to_vec()), ("no width", sized(0, 9)), ("no height", sized(9, 0)), ("as large as can be said", sized(0x7fff_ffff, 0x7fff_ffff)), ("very wide", sized(0x7fff_ffff, 1)), ("only a head", png[..40].to_vec())]
}
#[test]
fn what_no_file_should_be_ends_well() {
    let all = hostile();
    for ((name, _), p) in all.iter().zip(seen(&all.iter().map(|(_, file)| (&file[..], (300, 300))).collect::<Vec<_>>())) { assert!(p.is_none(), "{name}") }
}
#[cfg(windows)]
mod windows {
    use super::*;
    /// How far apart Windows and our own reader may be, in the mean.
    fn alike(name: &str, file: &[u8], most: (i32, i32), p: Option<&Drawing>, may: f64) {
        let p = p.unwrap_or_else(|| panic!("{name}: no picture"));
        let (w, h, points) = read(file, (most.0.max(1) as u32, most.1.max(1) as u32)).unwrap();
        assert_eq!((p.w() as u32, p.h() as u32), (w, h), "{name} in {most:?}");
        let (mean, far) = apart(p.px(), Drawing::read(w as i32, points).px());
        assert!(mean <= may, "{name} in {most:?}: {mean:.3} apart, at most {far}");
    }
    #[test]
    fn windows_sees_what_our_own_reader_sees() {
        let whole = (i32::MAX, i32::MAX);
        // one colour for a point and a half: Windows does not know that
        let all: Vec<_> = both().filter(|(name, _)| !name.starts_with("slopes.13") && !name.starts_with("slopes.32-21")).flat_map(|(name, file)| [whole, (20, 20), (9, 2000), (400, 7), (0, 0)].map(|most| (name, file, most))).collect();
        for ((name, file, most), p) in all.iter().zip(seen(&all.iter().map(|(_, file, most)| (&file[..], *most)).collect::<Vec<_>>())) {
            // it makes of inks what a printer would; and of every second point another mean, by its place
            let may = if ["cmyk", "ycck", "ink"].iter().any(|n| name.starts_with(n)) { 20.0 } else if name.ends_with("jpg") { 3.0 } else if *most == whole { 0.0 } else if name.starts_with("palette") { 23.0 } else { 3.0 };
            alike(name, file, *most, p.as_ref(), may);
        }
    }
    #[test]
    fn windows_shows_a_photo_as_the_camera_was_held() {
        let all: Vec<_> = (0..10).flat_map(|how| [(false, 100), (true, 20)].map(|(big, most)| (how, most, held(PHOTO, how, big)))).collect();
        for ((how, most, file), p) in all.iter().zip(seen(&all.iter().map(|(_, most, file)| (&file[..], (*most, *most))).collect::<Vec<_>>())) { alike(&format!("held {how}"), file, (*most, *most), p.as_ref(), 1.5) }
    }
    #[test]
    fn of_a_film_there_is_its_first_picture() { let p = seen(&[(GIF, (9, 9))]).remove(0).unwrap(); assert_eq!((p.w(), p.px()), (2, &[0xFF00_00FF, 0xFFFF_0000][..])) }
    #[test]
    fn of_a_file_cut_off_there_is_what_comes_before() {
        let mut next = chance(0xc07_0ff);
        let page = png_of(300, &(0..120_000).map(|i| 0xFF00_0000 | (i / 300 * 0x400 + next(9)) as u32).collect::<Vec<_>>());
        let whole = seen(&[(&page, (999, 999))]).remove(0).unwrap();
        let parts: Vec<_> = (1..20).map(|i| (&page[..page.len() * i / 20], (999, 999))).collect();
        for (i, p) in (1..).zip(seen(&parts)) {
            let p = p.unwrap();
            let rows = p.px().chunks(300).zip(whole.px().chunks(300)).take_while(|(a, b)| a == b).count();
            assert!(rows.abs_diff(i * 20) < 5, "{rows} rows of {i} parts of 20");
        }
    }
    /// Of a PNG that ends too soon Windows says that all of it is there; of a TIFF, at which row it ends.
    #[test]
    fn where_windows_stops_the_picture_stops_too() {
        const SIDE: u32 = 60;
        let tags = [(256, 1, SIDE), (257, 1, SIDE), (258, 1, 8), (259, 1, 1), (262, 1, 1), (273, SIDE, 122), (277, 1, 1), (278, 1, 1), (279, SIDE, 122 + SIDE * 4)];
        let mut file = b"II*\0\x08\0\0\0\x09\0".to_vec();
        for (tag, n, v) in tags { file.extend([tag as u8, 1, 4, 0]); for v in [n, v] { file.extend(v.to_le_bytes()) } }
        file.extend([0; 4]);
        for y in 0..SIDE { file.extend((122 + SIDE * 8 + y * SIDE).to_le_bytes()) }
        for _ in 0..SIDE { file.extend(SIDE.to_le_bytes()) }
        let head = file.len();
        file.extend((0..SIDE * SIDE).map(|i| 9 + (i % 200) as u8));
        let whole = seen(&[(&file, (99, 99))]).remove(0).unwrap();
        assert_eq!(whole.px()[..3], [0xFF09_0909, 0xFF0A_0A0A, 0xFF0B_0B0B]);
        for rows in [1, 20, 59] {
            let part = seen(&[(&file[..head + rows * SIDE as usize + 7], (99, 99))]).remove(0).unwrap();
            let n = rows * SIDE as usize;
            assert!(part.px()[..n] == whole.px()[..n] && part.px()[n + SIDE as usize..].iter().all(|p| *p == 0), "{rows} rows");
        }
    }
}
