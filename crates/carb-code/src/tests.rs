use super::*;
use plan::{Blocks, Is};
use std::{format, println, string::ToString, vec, vec::Vec};

/// The signs and what guards them, out of the example that the standard itself gives: 01234567 as a code of version 1-M.
#[test] fn the_example_of_the_standard() {
    let data = [0x10, 0x20, 0x0c, 0x56, 0x61, 0x80, 0xec, 0x11, 0xec, 0x11, 0xec, 0x11, 0xec, 0x11, 0xec, 0x11];
    assert_eq!(plan::guard(&data, 10), [0xa5, 0x24, 0xd4, 0xc1, 0xed, 0x36, 0xc7, 0x87, 0x2c, 0x55]);
    assert_eq!(words::read(&data, 1).as_deref(), Some("01234567"));
    // another one that many books have: HELLO WORLD
    let data = [32, 91, 11, 120, 209, 114, 220, 77, 67, 64, 236, 17, 236, 17, 236, 17];
    assert_eq!(plan::guard(&data, 10), [196, 35, 39, 119, 235, 215, 231, 226, 93, 23]);
    assert_eq!(words::read(&data, 1).as_deref(), Some("HELLO WORLD"));
    assert_eq!([plan::how(1 << 3), plan::how(0), plan::which(7)], [0b111011111000100, 0b101010000010010, 0b000111110010010100]);
}
/// How much a code holds, as the standard lists it, and where its small eyes are.
#[test] fn codes_of_every_size_are_laid_out_as_in_the_standard() {
    const L: [usize; 40] = [19, 34, 55, 80, 108, 136, 156, 194, 232, 274, 324, 370, 428, 461, 523, 589, 647, 721, 795, 861, 932, 1006, 1094, 1174, 1276, 1370, 1468, 1531, 1631, 1735, 1843, 1955, 2071, 2191, 2306, 2434, 2566, 2702, 2812, 2956];
    for v in 1..=40 {
        let all = [0, 1, 2, 3].map(|l| Blocks::of(v, l).unwrap());
        assert_eq!(all[1].data(), L[v as usize - 1], "{v}");
        assert!(all[1].data() > all[0].data() && all[0].data() > all[3].data() && all[3].data() > all[2].data(), "{v}");
        // every bit has its square, and at most seven are left over
        assert!((0..8).contains(&(plan::path(v).count() as i32 - all[0].all as i32 * 8)), "{v}");
        for b in all { let mut seen: Vec<Vec<bool>> = (0..b.many).map(|i| vec![false; b.long(i) + b.guard]).collect(); for (i, k) in b.order() { assert!(!core::mem::replace(&mut seen[i][k], true)) } assert!(seen.iter().flatten().all(|s| *s) && seen.iter().map(Vec::len).sum::<usize>() == b.all, "{v}") }
    }
    let eyes = |v: i32| (0..plan::across(v)).filter(|x| plan::is(v, *x, *x) == Is::Fixed(true) && plan::is(v, x - 1, *x) == Is::Fixed(false) && plan::is(v, *x - 2, *x) == Is::Fixed(true) && plan::is(v, *x + 1, *x) == Is::Fixed(false)).collect::<Vec<_>>();
    assert_eq!([eyes(2), eyes(7), eyes(14), eyes(32), eyes(36), eyes(40)], [vec![18], vec![22, 38], vec![26, 46, 66], vec![34, 60, 86, 112, 138], vec![24, 50, 76, 102, 128, 154], vec![30, 58, 86, 114, 142, 170]]);
}
#[test] fn what_is_damaged_is_mended() {
    let mut r = Dice(7);
    for (n, guard) in [(16, 10), (19, 7), (122, 30), (13, 28), (9, 17)] {
        // of what is no code nothing is made
        for _ in 0..3000 { let mut b: Vec<u8> = (0..n + guard).map(|_| r.to(256) as u8).collect(); let sure: Vec<f32> = b.iter().map(|_| r.to(100) as f32).collect(); assert!(!plan::mend(&mut b, &sure, guard), "{n} {guard}"); }
        let mut b: Vec<u8> = (0..n).map(|_| r.to(256) as u8).collect();
        b.extend(plan::guard(&b, guard));
        for wrong in 0..=guard {
            let mut hurt = b.clone();
            for i in 0..wrong { let at = (i * 7 + r.to(3) as usize) % hurt.len(); hurt[at] ^= 1 + r.to(255) as u8 }
            let real = hurt.iter().zip(&b).filter(|(a, b)| a != b).count();
            // where it is known which are not sure, twice as many are mended; four are left to see whether it is right
            let sure: Vec<f32> = hurt.iter().zip(&b).map(|(a, b)| if a == b { 1.0 } else { 0.1 }).collect();
            let (mut known, alike) = (hurt.clone(), vec![1.0; hurt.len()]);
            assert!(real > guard - 4 || plan::mend(&mut known, &sure, guard) && known == b, "{n} {guard} {real}, known");
            let ok = plan::mend(&mut hurt, &alike, guard);
            assert!(if ok { hurt == b } else { real > if guard < 13 { guard / 2 - 1 } else { guard / 2 } }, "{n} {guard} {real}");
        }
    }
}

struct Dice(u32);
impl Dice { fn to(&mut self, n: u32) -> u32 { self.0 = self.0.wrapping_mul(1664525).wrapping_add(1013904223); (self.0 >> 8) % n } }
/// A sheet with something on it before a camera, whose picture is `w` by `h`: its middle, its size, turned by so many degrees, its right
/// side farther away, all of it left for right as in a mirror; blurred over so many points, unevenly lit, with noise; and how light the
/// ink and the paper are.
#[derive(Clone, Copy)] struct Shot { w: i32, h: i32, mid: [f32; 2], size: [f32; 2], degrees: f32, tilt: f32, mirror: bool, blur: f32, noise: i32, shade: bool, tones: [f32; 2], seed: u32 }
fn shot(sheet: &Drawing, s: &Shot) -> Drawing {
    let (sin, cos) = (s.degrees.to_radians().sin(), s.degrees.to_radians().cos());
    // a point of the sheet, from -0.5 to 0.5, is seen at `x / (1 + tilt * (x + 0.5))`; this is the way back
    let at = |[x, y]: [f32; 2]| {
        let (x, y) = (if s.mirror { s.w as f32 - x } else { x } - s.mid[0], y - s.mid[1]);
        let (x, y) = ((x * cos + y * sin) / s.size[0], (y * cos - x * sin) / s.size[1]);
        let u = x * (1.0 + s.tilt / 2.0) / (1.0 - s.tilt * x);
        [u + 0.5, y * (1.0 + s.tilt * (u + 0.5)) + 0.5]
    };
    let grey = |x: i32, y: i32| { let v = (sheet.px()[(y * sheet.w() + x) as usize] & 255) as f32 / 255.0; s.tones[0] + v * (s.tones[1] - s.tones[0]) };
    let mut dice = Dice(s.seed);
    let mut px = Vec::new();
    for y in 0..s.h { for x in 0..s.w {
        let mut sum = 0.0;
        for i in 0..16 {
            let (dx, dy) = ((i % 4) as f32 / 4.0 - 0.375, (i / 4) as f32 / 4.0 - 0.375);
            let [u, v] = at([x as f32 + 0.5 + dx * s.blur, y as f32 + 0.5 + dy * s.blur]);
            sum += if (0.0..1.0).contains(&u) && (0.0..1.0).contains(&v) { grey((u * sheet.w() as f32) as i32, (v * sheet.h() as f32) as i32) } else { 120.0 };
        }
        let lit = if s.shade { 0.45 + 0.55 * (x as f32 / s.w as f32) } else { 1.0 };
        let v = ((sum / 16.0 * lit) as i32 + dice.to(s.noise as u32 * 2 + 1) as i32 - s.noise).clamp(0, 255) as u8;
        px.push(u32::from_le_bytes([v, v, v, 255]));
    } }
    Drawing::solid(s.w, px)
}
fn says(all: &[Code]) -> Vec<String> { all.iter().map(|c| c.text.clone()).collect() }

/// Made by somebody else: Android 16 has drawn them on its page that shares a Wi-Fi network, with a library that half of the
/// world uses. Its own reader has taken a code of ours in the same way.
/// Drawn by Android 16, one for each way in which the data is turned over; it draws them as in a mirror.
#[test] fn the_codes_of_others_are_read() {
    for (what, rows) in [
        ("WIFI:S:Дом у реки;T:WPA;P:пароль с буквами;H:false;;", "1fde8ff7f 1053da041 175b2345d 17519515d 175713d5d 10461cf41 1fd55557f 1d5a500 ad726bdf 1e1f29b97 10d296b89 1da2a62ae 156494d5b 1188e8e72 c663622c 9a0e6ece 8e471746 11b8a4884 13d16f977 1e11131f1 18e1647c6 1f0eff8f8 1e67e4ae2 1cb1f130c 1779b83fb 1688714 1fc44a552 105f3931c 1744e3ff1 17594d4c6 174d8e877 10559f14b 1fc848c32"),
        ("WIFI:S:Kanji 点茗;T:WPA;P:点茗点茗点茗;H:false;;", "1fd7fef7f 105998141 174af785d 175c0345d 17570e25d 10456dd41 1fd55557f 1b1300 106e3c89b 14b589154 1349bfc1a 1f801b76c 974b4b4b 1d9127fc9 1eff6409b 1b1bb7f37 2ce36ddf c2d8b569 1a7ec53da f089065c 1851359ad 15a8cbbfc afeef77e d87927c7 15d81b1f5 9eb11e 1fd14195c 104f47710 174d207f3 174e51385 174d8e8cb 10445838c 1fd5feb84"),
        ("WIFI:S:26;T:WPA;P:00205894;H:false;;", "1fd6857f 1053ca41 1754f95d 174bb45d 1757555d 10527d41 1fd5557f 1f5100 478fdf7 16a47ab6 f783218 a1adada 1c61e1e1 16a4a4a4 1f787878 d920320 1fc38f9f 9b3b637 85f9e5c 1b822169 174445f5 15391f 1fd75552 10439713 174253ff 174f9fbb 175c9080 104fcd7b 1fc7475d"),
        ("WIFI:S:net;T:WPA;P:Z%q/Z%q/Z%q/Z%q/Z%q/Z%q/Z%q/Z%q/Z%;H:false;;", "1fd1a757f 105708541 175aacb5d 1741b455d 174bcab5d 105188f41 1fd55557f 374200 19f1819a7 91bfe6b0 f783034c 15a525252 1c61e1e1e 1f089b5b5 3fff0787 61fec6de dfc5834 f0498449 5ef2d2f2 121de6dde 9cb4b0b4 f0498449 5ef2d2f2 121de6db9 9cb4b1f7 17edd19 1fd5b5b56 105cac71b 1755125f6 174607fac 174908844 105f032ac 1fdc7476d"),
        ("WIFI:S:21;T:WPA;P:00166299;H:false;;", "1fd7947f 1054c941 1751565d 175c0c5d 1747535d 10456f41 1fd5557f dba00 1755958f e07aaf0 1eff758c 994e239 1b7d9026 189c472a 349bf64 15318d18 e4493ee 3bd0ed4 b438f9b 119ac2e7 ff583f9 16b717 1fc04953 104daf13 175e23fa 17577c35 175d579c 104c4343 1fd05b2c"),
        ("WIFI:S:45;T:WPA;P:00356355;H:false;;", "1fd6e97f 1058c941 1749ee5d 1748145d 175aea5d 1051a341 1fd5557f 44b00 1eca88b3 1a283973 1c4b31dd 6961616 10ed2d2d 5979797 13f4b4b4 11ecfec cf0bcac cb77afb f77290 8b1125a 174889f9 9f513 1fc46751 105f5b1d 174e9ff1 175cac80 17505c48 105301b7 1fd4746e"),
        ("WIFI:S:net;T:WPA;P:vE3ufxzbe2ahwhxc_ekvmrFe_Emdc;H:false;;", "1fd9bcf7f 105b16941 17496985d 174ec935d 174d15c5d 10550c941 1fd55557f 1ebe300 34bb97e3 14b51ba88 17dbae9ad 1e0603174 974b4b4b 11a1e4f0a 17dbf6409 1b2edfcdf 6dc493ee 81811d99 148ad4f6 11239ea8f f60cf5cb 1784c0cc1 1f5a3b8b7 538acbc9 ee6503ff 3bc91a 1fc9c4751 104cac71b 1759639f7 175256bfd 1743a22ee 104b526cd 1fc005b1c"),
        ("WIFI:S:net;T:WPA;P:dffBnxu-r-;H:false;;", "1fd1857f 1055d841 1746b05d 17586d5d 1748ed5d 10423441 1fd5557f 1fa900 de96acb b0a9224 19e347c2 3fe489 3de1e1e 12d803 1ced4ea3 1fb20139 75d6e11 5a1fad7 17ccb2d3 6a68049 4ed8dff 35313 1fdfe75c 105b3111 175525fd 174b0dc9 175ed9ac 105fcd5b 1fc3d534"),
    ] {
        let rows: Vec<u64> = rows.split(' ').map(|r| u64::from_str_radix(r, 16).unwrap()).collect();
        let n = rows.len();
        let sheet = Drawing::solid(((n + 8) * 4) as i32, (0..(n + 8) * (n + 8) * 16).map(|i| { let (x, y) = (i % ((n + 8) * 4) / 4, i / ((n + 8) * 4) / 4); let dark = y.checked_sub(4).and_then(|y| rows.get(y)).is_some_and(|r| x >= 4 && x < n + 4 && r >> (n + 3 - x) & 1 != 0); if dark { 0xff00_0000 } else { !0 } }).collect());
        assert_eq!(says(&read(&sheet)), [what]);
    }
}
#[test] fn a_code_that_is_made_is_read() {
    for text in ["1", "Привет, мир", "https://example.com/a?b=c&d=1", &"0123456789".repeat(20), &"Ж".repeat(700), &"x".repeat(2331)] {
        let d = qr(text).expect(text);
        let found = read(&d);
        assert_eq!(says(&found), [text.to_string()], "{} letters, {} wide", text.len(), d.w());
        // from edge to edge, inside of the white
        let n = d.w();
        for (p, q) in found[0].at.iter().zip([[32, 32], [n - 32, 32], [n - 32, n - 32], [32, n - 32]]) { assert!((p[0] - q[0]).abs() < 6 && (p[1] - q[1]).abs() < 6, "{:?}", found[0].at) }
    }
    // one that says nothing is none: nothing but light, or dark, would be such a one
    assert!(qr(&"x".repeat(2332)).is_none() && read(&qr("").unwrap()).is_empty());
}
#[test] fn a_code_is_read_as_a_camera_sees_it() {
    let texts = ["https://example.com", "WIFI:T:WPA;S:Дом;P:12345678;;", &"Довольно длинная строка о том, что здесь написано. ".repeat(4)];
    let (mut n, mut bad) = (0, vec![]);
    for (i, text) in texts.iter().enumerate() {
        let sheet = qr(text).unwrap();
        for degrees in [0.0, 7.0, 30.0, 45.0, 90.0, 133.0, 180.0, 271.0] { for tilt in [0.0, 0.3] { for (blur, noise) in [(1.0, 0), (3.0, 12)] { for tones in [[30.0, 234.0], [235.0, 31.0], [110.0, 140.0]] {
            // all of it is in the picture, however it is turned
            let k = [1, 1, 2][i];
            let d = shot(&sheet, &Shot { w: 640 * k, h: 480 * k, mid: [320.0 * k as f32, 240.0 * k as f32], size: [320.0 * k as f32; 2], degrees, tilt, mirror: n % 3 == 0, blur, noise: if tones[0] == 110.0 { noise / 2 } else { noise }, shade: n % 2 == 0, tones, seed: 1 });
            n += 1;
            if says(&read(&d)) != [text.to_string()] { bad.push(format!("{i} {degrees} {tilt} {blur} {tones:?}")) }
        } } } }
    }
    println!("{} of {n} are not read: {bad:?}", bad.len());
    assert!(bad.is_empty());
}
/// What people really hold before a camera: seen badly, each in its own way.
#[test] fn a_code_is_read_when_it_is_seen_badly() {
    let sheet = qr("https://example.com/a?b=c&d=1").unwrap();
    let good = Shot { w: 640, h: 480, mid: [320.0, 240.0], size: [270.0; 2], degrees: 8.0, tilt: 0.1, mirror: false, blur: 1.0, noise: 3, shade: false, tones: [40.0, 210.0], seed: 1 };
    let all = [
        ("pale", Shot { tones: [140.0, 155.0], ..good }), ("in the dark", Shot { tones: [14.0, 40.0], noise: 7, ..good }), ("blurred", Shot { blur: 14.0, ..good }), ("light on dark, pale, blurred", Shot { tones: [140.0, 100.0], blur: 10.0, ..good }),
        ("noise", Shot { noise: 90, ..good }), ("small", Shot { size: [78.0; 2], blur: 1.0, ..good }), ("aslant", Shot { tilt: 0.9, degrees: 33.0, ..good }),
    ];
    let bad: Vec<_> = all.iter().filter(|(_, s)| says(&read(&shot(&sheet, s))) != ["https://example.com/a?b=c&d=1"]).map(|(name, _)| name).collect();
    assert!(bad.is_empty(), "{bad:?}");
}
/// What the camera has seen is kept in one place, and there each test wants its own.
static ONE: std::sync::Mutex<()> = std::sync::Mutex::new(());
/// Digits as bars, by the rules of the shops.
fn bars_of(kind: Kind, text: &str) -> Drawing {
    let digit = |c: char| c as usize - 48;
    let mut w: Vec<u32> = vec![];
    let mut put = |s: &str| w.extend(s.bytes().map(|b| (b - 48) as u32));
    const L: [&str; 10] = ["3211", "2221", "2122", "1411", "1132", "1231", "1114", "1312", "1213", "3112"];
    match kind {
        Kind::Ean => {
            let d: Vec<usize> = text.chars().map(digit).collect();
            let (first, d) = if d.len() == 13 { (Some(d[0]), &d[1..]) } else { (None, &d[..]) };
            let how = first.map_or("LLLL", |f| ["LLLLLL", "LLGLGG", "LLGGLG", "LLGGGL", "LGLLGG", "LGGLLG", "LGGGLL", "LGLGLG", "LGLGGL", "LGGLGL"][f]);
            put("111");
            for (d, h) in d.iter().zip(how.chars()) { if h == 'L' { put(L[*d]) } else { put(&L[*d].chars().rev().collect::<String>()) } }
            put("11111");
            for d in &d[how.len()..] { put(L[*d]) }
            put("111");
        }
        // the set B, as it stands in the tables: a few signs of it
        _ => {
            let of = |v: usize| -> &str { match v { 104 => "211214", 33 => "111323", 34 => "131123", 35 => "131321", 16 => "123122", 17 => "123221", 18 => "223211", 13 => "122132", 99 => "113141", 12 => "112232", 34.. => "", _ => "" } };
            let mut all = vec![104]; all.extend(text.bytes().map(|b| b as usize - 32));
            for v in &all { assert!(!of(*v).is_empty()); put(of(*v)) }
            let check = all.iter().enumerate().map(|(i, v)| i.max(1) * v).sum::<usize>() % 103;
            // the sign that guards the rest may be any: from the table that is tried
            put(&bars::sign(check));
            put("2331112");
        }
    }
    let n: u32 = w.iter().sum::<u32>() + 22;
    let mut row: Vec<u32> = vec![!0; 44];
    for (i, k) in w.iter().enumerate() { row.extend(vec![if i % 2 == 0 { 0xff00_0000 } else { !0 }; *k as usize * 4]) }
    row.extend(vec![!0; 44]);
    assert_eq!(row.len(), n as usize * 4);
    Drawing::solid(row.len() as i32, (0..row.len() / 2).flat_map(|_| row.clone()).collect())
}
#[test] fn the_signs_of_bars_are_those_of_the_tables() {
    let all: Vec<Vec<u32>> = (0..107).map(|i| bars::sign(i).bytes().map(|b| (b - 48) as u32).collect()).collect();
    for (i, s) in all.iter().enumerate() {
        assert!(s.iter().sum::<u32>() == 11 && s.iter().step_by(2).sum::<u32>() % 2 == 0 && s.iter().all(|v| (1..5).contains(v)), "{i}");
        assert!(all.iter().filter(|o| *o == s).count() == 1, "{i} is there twice");
    }
}
#[test] fn bars_are_read_as_a_camera_sees_them() {
    let (mut n, mut bad) = (0, vec![]);
    for (kind, text) in [(Kind::Ean, "4006381333931"), (Kind::Ean, "5901234123457"), (Kind::Ean, "0036000291452"), (Kind::Ean, "9780201379624"), (Kind::Ean, "96385074"), (Kind::Code128, "AB1C-201A")] {
        let sheet = bars_of(kind, text);
        for degrees in [0.0, 12.0, 45.0, 80.0, 90.0, 170.0, 180.0, 225.0] { for (blur, noise) in [(1.0, 0), (3.0, 10)] { for tilt in [0.0, 0.2] {
            let d = shot(&sheet, &Shot { w: 800, h: 600, mid: [400.0, 300.0], size: [420.0, 210.0], degrees, tilt, mirror: n % 3 == 0, blur, noise, shade: n % 2 == 0, tones: [30.0, 234.0], seed: 1 });
            n += 1;
            let found = read(&d);
            if says(&found) != [text] || found[0].kind != kind { bad.push(format!("{text} {degrees} {blur} {tilt}: {:?}", says(&found))) }
        } } }
    }
    println!("{} of {n} are not read: {bad:?}", bad.len());
    assert!(bad.is_empty());
}
/// What one line says may be a chance: a second one, beside it, has to say the same. A code as thin as one line has no second.
#[test] fn what_one_line_says_is_not_believed() {
    let whole = bars_of(Kind::Ean, "4006381333931");
    let w = whole.w() as usize;
    let thin = |from: usize, high: usize| says(&read(&Drawing::solid(w as i32, (0..240).flat_map(|y| if (from..from + high).contains(&y) { whole.px()[..w].to_vec() } else { vec![!0; w] }).collect())));
    for from in 96..128 { assert!(thin(from, 3).is_empty(), "{from}"); assert_eq!(thin(from, 40), ["4006381333931"], "{from}") }
}
#[test] fn nothing_is_read_where_nothing_is() {
    let mut dice = Dice(5);
    for how in 0..40 {
        let px = (0..640 * 480).map(|i| { let (x, y) = (i % 640, i / 640); let v = match how % 4 { 0 => dice.to(256), 1 => if dice.to(2) == 0 { 20 } else { 230 }, 2 => if (x / (3 + how) + y / 9) % 2 == 0 { 10 } else { 240 }, _ => ((x * how + y * 7) % 256) as u32 }; v << 16 | v << 8 | v | 0xff00_0000 }).collect();
        assert!(read(&Drawing::solid(640, px)).is_empty(), "{how}");
    }
    assert!(read(&Drawing::solid(1, vec![])).is_empty() && read(&Drawing::solid(3, vec![!0; 9])).is_empty());
}
/// All that a Code 128 can say, by the numbers of the tables: begun with A (0), B (1) or C (2).
#[test] fn bars_say_all_that_they_can() {
    let says = |begin: usize, signs: &[usize]| {
        let check = (bars::BEGINS + begin + signs.iter().zip(1..).map(|(v, i)| v * i).sum::<usize>()) % 103;
        bars::code128(&[&[begin], signs, &[check, 106]].concat())
    };
    assert_eq!(says(2, &[12, 34, 0, 99]).as_deref(), Some("12340099"), "two digits in one sign");
    assert_eq!(says(0, &[33, 64, 73, 95]).as_deref(), Some("A\0\t\u{1f}"), "the signs of a teleprinter");
    assert_eq!(says(0, &[33, 98, 65, 33]).as_deref(), Some("AaA"), "one letter of the other set");
    assert_eq!(says(1, &[65, 98, 73, 65]).as_deref(), Some("a\ta"), "one sign of the other set");
    assert_eq!(says(1, &[33, 99, 12, 100, 65, 101, 73, 99, 7, 101, 33]).as_deref(), Some("A12a\t07A"), "from set to set");
    assert_eq!(says(2, &[102, 1, 100, 33, 102, 34]).as_deref(), Some("01A\u{1d}B"), "two fields for shops");
    assert_eq!(says(1, &[96, 33, 97]).as_deref(), Some("A"), "a word to the reader");
    assert_eq!((says(1, &[100, 73]), says(0, &[101, 33]), says(2, &[102]), says(1, &[])), (None, None, None, None), "a letter that would be another one, or nothing at all");
    assert_eq!(bars::code128(&[1, 33, 33, 106]), None, "it does not agree with its check");
}
/// The kinds of a square code that hardly anybody makes: words of one of several, for shops, in signs of Japan, in the letters of another list.
#[test] fn squares_say_all_that_they_can() {
    let says = |all: &[(u32, usize)]| {
        let mut bits: Vec<bool> = all.iter().flat_map(|(v, n)| (0..*n).rev().map(move |i| v >> i & 1 != 0)).collect();
        bits.resize(bits.len().next_multiple_of(8) + 8, false);
        words::read(&bits.chunks(8).map(|c| c.iter().fold(0, |b, on| b << 1 | *on as u8)).collect::<Vec<_>>(), 1)
    };
    let [a, z, percent, one] = [10, 35, 38, 1];
    let (letters, odd) = ((2, 4), |k: u32| (k, 6));
    let bytes = |b: &[u8]| [vec![(4, 4), (b.len() as u32, 8)], b.iter().map(|b| (*b as u32, 8)).collect()].concat();
    assert_eq!(says(&[(3, 4), (0x1234, 16), letters, (1, 9), odd(a)]).as_deref(), Some("A"), "one of several");
    assert_eq!(says(&[letters, (3, 9), (a * 45 + percent, 11), odd(z)]).as_deref(), Some("A%Z"));
    assert_eq!(says(&[(5, 4), letters, (3, 9), (a * 45 + percent, 11), odd(z)]).as_deref(), Some("A\u{1d}Z"), "two fields for shops");
    assert_eq!(says(&[(9, 4), (37, 8), letters, (4, 9), (one * 45 + percent, 11), (percent * 45 + z, 11)]).as_deref(), Some("1%Z"), "one that is meant");
    assert_eq!(says(&[(8, 4), (2, 8), (77, 13), (78, 13), letters, (1, 9), odd(a)]).as_deref(), Some("\u{fffd}\u{fffd}A"), "signs of Japan");
    for (list, n) in [(22, 8), (0x8000 | 22, 16), (0xc0_0000 | 22, 24)] { assert_eq!(says(&[&[(7, 4), (list, n)], &bytes(b"\xcf\xf0")[..]].concat()).as_deref(), Some("Пр"), "the letters of list 22, said in {n} bits"); }
    assert_eq!((says(&[(6, 4), (0, 8)]), says(&[(5, 4)]), says(&[(8, 4), (200, 8)])), (None, None, None), "no such kind, nothing said, less than it says");
}
#[test] fn bytes_are_letters() {
    let some = |b: &[u8], how: &[u8]| { let mut bits: Vec<bool> = plan::bits(how); bits.extend([false, true, false, false]); bits.extend(plan::bits(&[b.len() as u8])); bits.extend(plan::bits(b)); bits.extend([false; 8]); let all: Vec<u8> = bits.chunks(8).map(|c| c.iter().enumerate().fold(0, |v, (i, b)| v | (*b as u8) << (7 - i))).collect(); words::read(&all, 1) };
    assert_eq!(some("Счёт №5".as_bytes(), &[]).as_deref(), Some("Счёт №5"));
    assert_eq!(some(b"ST00011|Name=\xcf\xf0\xe8\xe2\xe5\xf2\xb8", &[]).as_deref(), Some("ST00011|Name=Приветё"));
    assert_eq!(some(b"ST00013|\xf0\xd2\xc9\xd7\xc5\xd4\xa3", &[]).as_deref(), Some("ST00013|Приветё"));
    assert_eq!(some(b"caf\xe9", &[]).as_deref(), Some("café"));
}
/// As a camera brings it: something lies at the end of each row.
fn see(d: &Drawing) -> bool {
    let (own, w) = (grey::Own::new(d), d.w() as usize);
    let g = own.grey().unwrap();
    let mut px: Vec<u8> = (0..d.h()).flat_map(|y| [g.row(y), &[0, 255, 0]].concat()).collect();
    px.truncate(px.len() - 3);
    super::see(&px, w + 3, [w, d.h() as usize])
}
/// Every part of the work is done once.
fn looks(d: &Drawing) -> bool { see(d) | see(d) }
/// Once for each code, however long it is there; and again when it comes back.
#[test] fn a_camera_says_it_once() {
    let _one = ONE.lock();
    let (a, b, none) = (qr("one").unwrap(), qr("two").unwrap(), Drawing::solid(64, vec![!0; 4096]));
    let mut said = vec![];
    for d in [&a, &a, &a, &b, &b, &a, &none, &a] { let new = looks(d); said.push(take().map(|c| c.text)); assert_eq!(new, said.last().unwrap().is_some()) }
    let some = |s: &str| Some(s.to_string());
    assert_eq!(said, [some("one"), None, None, some("two"), None, None, None, None], "it was there a moment ago");
    for _ in 0..12 { looks(&none); }
    looks(&a);
    assert_eq!(take().map(|c| c.text), some("one"));
}
/// A parcel has a code of squares and one of bars, and which of them is found in a picture changes all the time.
#[test] fn each_of_two_is_said_once() {
    let _one = ONE.lock();
    for _ in 0..13 { looks(&Drawing::solid(64, vec![!0; 4096])); }
    let (a, b) = (qr("one").unwrap(), bars_of(Kind::Ean, "4006381333931"));
    let mut said = vec![];
    for i in 0..40 { see(if i % 3 == 0 { &a } else { &b }); said.extend(take().map(|c| c.text)) }
    said.sort();
    assert_eq!(said, ["4006381333931", "one"]);
}
#[test] fn how_long_it_takes() {
    let _one = ONE.lock();
    let d = shot(&qr(&"Довольно длинная строка о том, что здесь написано. ".repeat(4)).unwrap(), &Shot { w: 1280, h: 960, mid: [640.0, 480.0], size: [500.0; 2], degrees: 20.0, tilt: 0.1, mirror: false, blur: 2.0, noise: 8, shade: true, tones: [30.0, 234.0], seed: 1 });
    let noise = Drawing::solid(1280, { let mut r = Dice(3); (0..1280 * 960).map(|_| if r.to(2) == 0 { 0xff00_0000 } else { !0 }).collect() });
    for (name, d) in [("a code", &d), ("noise", &noise)] { let from = std::time::Instant::now(); for _ in 0..8 { see(d); } println!("{name}: {:?} for a picture of a camera", from.elapsed() / 8); }
    take();
}
