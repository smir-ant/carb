//! JPEG of 8 bits, sequential or progressive. Such a file tells in waves how a colour changes within a block of 8 by 8
//! points: wave 0 is its evenness, the rest go from slow to fast.
use super::{code::Code, fit::Fit, number, wave};
use alloc::vec::Vec;
use carb::Grow;

/// Where the waves stand in a block, `y << 3 | x`, in the order of the file.
const ORDER: [u8; 64] = [
    0, 1, 8, 16, 9, 2, 3, 10, 17, 24, 32, 25, 18, 11, 4, 5, 12, 19, 26, 33, 40, 48, 41, 34, 27, 20, 13, 6, 7, 14, 21, 28,
    35, 42, 49, 56, 57, 50, 43, 36, 29, 22, 15, 23, 30, 37, 44, 51, 58, 59, 52, 45, 38, 31, 39, 46, 53, 60, 61, 54, 47, 55, 62, 63,
];

pub fn read(file: &[u8], most: [u64; 2]) -> Option<([u32; 2], Vec<u32>)> {
    let mut j = Jpeg::open(file)?;
    let mut fit = Fit::new(j.size.map(|v| v as u32), j.turn, most, 8, file.len())?;
    j.shrink(&mut fit)?;
    let mut shown = false;
    while !shown && let Some((mark, inside)) = j.next() { if mark == 0xda { shown = j.scan(inside, &mut fit)? } }
    if !shown { for band in 0..j.units[1] { if !j.show(band, band, &mut fit) { break } } }
    fit.end()
}

/// `a * b / of`, rounded up.
fn share(a: usize, b: usize, of: usize) -> usize { (a * b).wrapping_add(of).wrapping_sub(1).checked_div(of).unwrap_or(0) }

struct Jpeg<'a> {
    file: &'a [u8],
    size: [usize; 2],
    turn: u8,
    /// The file calls itself a JFIF; what Adobe says of its colours.
    jfif: bool,
    adobe: Option<u8>,
    progressive: bool,
    /// The file can be read on from after every so many units, whatever has happened before. 0: it cannot.
    every: usize,
    scales: [[u16; 64]; 4],
    /// Four for evenness, four for the other waves.
    codes: [Code; 8],
    parts: Vec<Part>,
    /// Blocks in a unit, of the finest part; units in the picture. Across and down, as everywhere here.
    most: [usize; 2],
    units: [usize; 2],
    /// So many blocks may still be gone over. A picture is told in ten scans or so, each of some of its colours; a file of
    /// thousands is made to take time, and is shown as far as it was read.
    left: usize,
    /// So many points are made of the eight of a block; the picture is then this large, and this row of it is next.
    n: usize,
    small: [usize; 2],
    y: usize,
    row: Vec<u32>,
    /// A row of a part that is not there.
    none: Vec<u8>,
}
/// One of the colours.
struct Part {
    name: u8,
    /// Its blocks in a unit; in a row of units; and in the picture, without those that only fill up the units.
    many: [usize; 2],
    wide: usize,
    told: [usize; 2],
    table: usize,
    scale: [u16; 64],
    /// Its codes in the scan that is being read. `None`: it is not in this one.
    codes: Option<u8>,
    /// So many points are made of a block: more than `n` if the part is coarser, for then nothing need be guessed.
    n: [usize; 2],
    /// Where each wave is kept; past the end, if it is too fast to be seen in so few points.
    place: [u8; 64],
    /// The blocks of the whole picture, or of one row of units if they can be shown at once. A bit of `known` for every
    /// wave that has been named: a progressive file goes on from there.
    blocks: Blocks,
    /// The points of the last two rows of units: between two points lies something of both. How many are of the picture.
    points: Vec<u8>,
    size: [usize; 2],
    /// From a point of the picture to the next, `ONE` or less; and the row of the picture, if it is less.
    step: [usize; 2],
    line: Vec<u8>,
}
const ONE: usize = 1 << 16;
struct Blocks { size: usize, known: Vec<u64>, waves: Vec<i16> }
impl Blocks {
    fn at(&mut self, i: usize) -> Option<(&mut u64, &mut [i16])> { Some((self.known.get_mut(i)?, self.waves.get_mut(i * self.size..)?.get_mut(..self.size)?)) }
}

impl<'a> Jpeg<'a> {
    /// Up to where the size is told.
    fn open(file: &'a [u8]) -> Option<Jpeg<'a>> {
        let file = file.strip_prefix(&[0xff, 0xd8])?;
        let mut j = Jpeg {
            file, size: [0; 2], turn: 1, jfif: false, adobe: None, progressive: false, every: 0, scales: [[0; 64]; 4], codes: [Code::NONE; 8],
            parts: Vec::new(), most: [1; 2], units: [0; 2], left: 0, n: 8, small: [0; 2], y: 0, row: Vec::new(), none: Vec::new(),
        };
        while j.parts.is_empty() { j.next()?; }
        Some(j)
    }
    /// The next piece, with its mark; what it says is taken in. `None`: the end, or a kind of file that is not read here.
    fn next(&mut self) -> Option<(u8, &'a [u8])> {
        let (mark, inside) = loop {
            let (first, rest) = self.file.split_first()?;
            self.file = rest;
            match rest {
                // marks without anything inside, or no mark at all
                [0 | 1 | 0xd0..=0xd8 | 0xff, ..] => {}
                [mark, long @ ..] if *first == 0xff => {
                    let n = number(long, 0, 2)?;
                    self.file = long.get(n..).unwrap_or(&[]);
                    break (*mark, long.get(..n).unwrap_or(long).get(2..)?);
                }
                _ => {}
            }
        };
        match mark {
            0xc0..=0xc2 => self.frame(mark, inside)?,
            0xc4 => self.codes(inside)?,
            0xc3..=0xcf | 0xd9 => return None,
            0xdb => self.scales(inside)?,
            0xdd => self.every = number(inside, 0, 2)?,
            0xe0 => self.jfif |= inside.starts_with(b"JFIF\0"),
            0xe1 => self.turn = turn(inside).unwrap_or(self.turn),
            0xee if inside.starts_with(b"Adobe") => self.adobe = inside.get(11).copied(),
            _ => {}
        }
        Some((mark, inside))
    }
    fn scales(&mut self, mut inside: &[u8]) -> Option<()> {
        while let Some((kind, rest)) = inside.split_first() {
            let n = 1 + (kind >> 4 & 1) as usize;
            let scale = &mut self.scales[(kind & 3) as usize];
            for (i, s) in scale.iter_mut().enumerate() { *s = number(rest, i * n, n)? as u16 }
            inside = rest.get(64 * n..)?;
        }
        Some(())
    }
    fn codes(&mut self, mut inside: &[u8]) -> Option<()> {
        while let Some((kind, rest)) = inside.split_first() {
            let (many, rest) = rest.split_at_checked(16)?;
            let all = many.iter().map(|n| *n as usize).sum();
            let lengths = (1u32..).zip(many).flat_map(|(len, n)| (0..*n).map(move |_| len));
            self.codes[(kind >> 2 & 4 | kind & 3) as usize] = Code::new(&mut lengths.zip(rest.get(..all)?.iter().map(|s| *s as u16)));
            inside = rest.get(all..)?;
        }
        Some(())
    }
    fn frame(&mut self, mark: u8, inside: &[u8]) -> Option<()> {
        let ([8, h, k, w, v, count @ (1 | 3 | 4)], rest) = inside.split_first_chunk()? else { return None };
        if !self.parts.is_empty() { return None }
        self.progressive = mark == 0xc2;
        self.size = [u16::from_be_bytes([*w, *v]) as usize, u16::from_be_bytes([*h, *k]) as usize];
        for [name, many, table] in rest.as_chunks().0.iter().take(*count as usize) {
            // the only part is told block by block, whatever it says
            let many = if *count == 1 { [1; 2] } else { [(many >> 4) as usize, (many & 15) as usize] };
            let [w, h] = many;
            if !matches!((w, h), (1..=4, 1..=4)) { return None }
            self.most = [w.max(self.most[0]), h.max(self.most[1])];
            self.parts.add(Part {
                name: *name, many, wide: 0, told: [0; 2], table: *table as usize, scale: [0; 64], codes: None, n: [8; 2], place: ORDER,
                blocks: Blocks { size: 0, known: Vec::new(), waves: Vec::new() }, points: Vec::new(), size: [0; 2], step: [ONE; 2], line: Vec::new(),
            });
        }
        for (units, (size, most)) in self.units.iter_mut().zip(self.size.iter().zip(&self.most)) { *units = share(*size, 1, 8 * most) }
        (self.parts.len() == *count as usize && self.units.iter().all(|n| *n > 0)).then_some(())
    }
    /// Makes ready for a picture as small as it is wanted, or up to twice as large: what is left is for `fit`.
    fn shrink(&mut self, fit: &mut Fit) -> Option<()> {
        self.n = 1;
        while ((self.size[0] * self.n) as u64) < fit.to[0] * 8 || ((self.size[1] * self.n) as u64) < fit.to[1] * 8 { self.n *= 2 }
        self.small = [share(self.size[0], self.n, 8), share(self.size[1], self.n, 8)];
        (self.row, self.none) = (fit.zeros(self.small[0])?, fit.zeros(self.small[0])?);
        self.none.fill(128);
        for p in &mut self.parts {
            let along = |size: usize, many: usize, most: usize| {
                let mut n = self.n;
                while n < 8 && many * n * 2 <= most * self.n { n *= 2 }
                (n, share(size, many, most * 8), share(size, many * n, most * 8), share(ONE, many * n, most * self.n))
            };
            let (across, down) = (along(self.size[0], p.many[0], self.most[0]), along(self.size[1], p.many[1], self.most[1]));
            (p.n, p.told, p.size, p.step) = ([across.0, down.0], [across.1, down.1], [across.2, down.2], [across.3, down.3]);
            let [w, h] = p.n;
            for (place, at) in p.place.iter_mut().zip(&ORDER) {
                let (x, y) = (*at as usize & 7, *at as usize >> 3);
                *place = if x < w && y < h { (x * h + y) as u8 } else { 64 };
            }
            p.wide = self.units[0] * p.many[0];
            p.points = fit.zeros(p.wide * w * p.many[1] * h * 2)?;
            p.line = fit.zeros(self.small[0])?;
            self.left += 16 * p.told[0] * p.told[1];
        }
        // of a small one all is read, however it is told
        self.left += 1 << 22;
        Some(())
    }
    /// `true`: that was all, and the picture is shown. `None`: it takes too much.
    fn scan(&mut self, inside: &[u8], fit: &mut Fit) -> Option<bool> {
        let Some((names, [first, end, how, ..])) = inside.split_first().and_then(|(many, rest)| rest.split_at_checked(*many as usize * 2)) else { return Some(false) };
        // a plain file tells everything at once, whatever it says
        let (first, end, how) = if self.progressive { (*first, *end, *how) } else { (0, 63, 0) };
        let (mut count, mut each, mut alone) = (0, 0, self.units);
        for p in &mut self.parts {
            p.codes = names.as_chunks().0.iter().find(|[name, _]| *name == p.name).map(|[_, codes]| *codes);
            if p.codes.is_none() { continue }
            (count, each, alone) = (count + 1, each + p.many[0] * p.many[1], p.told);
            if first == 0 { for (scale, at) in self.scales.get(p.table)?.iter().zip(&p.place) { if let Some(o) = p.scale.get_mut(*at as usize) { *o = *scale } } }
        }
        let at_once = !self.progressive && count == self.parts.len();
        for p in &mut self.parts {
            let (count, size) = (p.wide * p.many[1] * if at_once { 1 } else { self.units[1] }, p.n[0] * p.n[1]);
            if p.blocks.size == 0 { p.blocks = Blocks { size, known: fit.zeros(count)?, waves: fit.zeros(count * size)? } }
        }
        let mut scan = Scan { bits: Bits { file: self.file, hold: 0, n: 0, over: false }, first: first as u32, end: end.min(63) as u32, again: how >> 4 > 0, low: how as u32 & 15, run: 0 };
        // a part told alone is told block by block, without those that only fill up the units
        let ([across, down], each) = if count == 1 { (alone, 1) } else { (self.units, each) };
        let Some(left) = self.left.checked_sub(across * down * each.max(1)) else { self.file = &[]; return Some(false) };
        self.left = left;
        let (mut left, mut last) = (self.every, [0; 4]);
        for y in 0..down {
            for x in 0..across {
                if self.every > 0 && left == 0 {
                    scan.bits.again();
                    (scan.run, left, last) = (0, self.every, [0; 4]);
                }
                left = left.wrapping_sub(1);
                if scan.bits.end() { break }
                for (p, last) in self.parts.iter_mut().zip(&mut last) {
                    let Some(codes) = p.codes else { continue };
                    let (even, rest) = (&self.codes[codes as usize >> 4 & 3], &self.codes[codes as usize & 3 | 4]);
                    let (w, h) = if count == 1 { (1, 1) } else { (p.many[0], p.many[1]) };
                    for j in 0..h { for i in 0..w {
                        let at = (if at_once { j } else { y * h + j }) * p.wide + x * w + i;
                        if let Some((known, waves)) = p.blocks.at(at) { scan.block(even, rest, &p.place, last, known, waves) }
                    } }
                }
            }
            if at_once && !self.show(y, 0, fit) { break }
        }
        self.file = scan.bits.file;
        Some(at_once)
    }
    /// Row `band` of the units, kept as row `at`, becomes points, and as many rows of the picture as can be made of them.
    /// `false`: nothing is known of it.
    fn show(&mut self, band: usize, at: usize, fit: &mut Fit) -> bool {
        let mut some = false;
        for p in &mut self.parts {
            let ([w, h], down) = (p.n, p.many[1]);
            for y in 0..down { for x in 0..p.wide {
                let Some((known, waves)) = p.blocks.at((at * down + y) * p.wide + x) else { return false };
                some |= *known > 0;
                let to = (((band & 1) * down + y) * h * p.wide + x) * w;
                wave::points(waves, &p.scale, p.n, p.points.get_mut(to..).unwrap_or(&mut []).chunks_mut((p.wide * w).max(1)));
                *known = 0;
                waves.fill(0);
            } }
        }
        while some && self.y < self.small[1] && self.parts.iter().all(|p| p.between(self.y).1 < (band + 1) * p.many[1] * p.n[1]) {
            for p in &mut self.parts { p.stretch(self.y) }
            let colour = self.colour();
            let line = |i: usize| self.parts.get(i).map_or(&*self.none, |p| if p.step == [ONE; 2] { p.points(self.y) } else { &p.line }).iter();
            let (a, b, c, d) = (line(0), line(1), line(2), line(3));
            for (o, (((a, b), c), d)) in self.row.iter_mut().zip(a.zip(b).zip(c).zip(d)) { *o = colour(*a as i32, *b as i32, *c as i32, *d as i32) }
            fit.row(&self.row, 8usize.checked_div(self.n).unwrap_or(1) as u64);
            self.y += 1;
        }
        some
    }
    /// What the numbers of a point mean.
    fn colour(&self) -> impl Fn(i32, i32, i32, i32) -> u32 + use<> {
        // brightness and two differences, or the colours themselves
        let (ink, bright) = match (self.parts.len(), self.adobe) {
            (4, adobe) => (true, adobe.is_some_and(|kind| kind != 0)),
            (3, Some(kind)) if !self.jfif => (false, kind != 0),
            (3, None) if !self.jfif => (false, !self.parts.iter().map(|p| &p.name).eq(b"RGB")),
            _ => (false, true),
        };
        move |a, b, c, d| {
            let (mut r, mut g, mut b) = if bright {
                let (y, b, c) = ((a << 16) + (1 << 15), b - 128, c - 128);
                (byte(y + 91881 * c), byte(y - 22554 * b - 46802 * c), byte(y + 116130 * b))
            } else { (a, b, c) };
            if ink {
                // ink is written as the light it leaves, but its brightness and differences are of the ink itself
                let with = |v: i32| { let light = if bright { 255 - v } else { v }; (light * d + 127) / 255 };
                (r, g, b) = (with(r), with(g), with(b));
            }
            u32::from_le_bytes([r as u8, g as u8, b as u8, 255])
        }
    }
}
fn byte(v: i32) -> i32 { (v >> 16).clamp(0, 255) }
impl Part {
    /// Row `y` of the picture lies between two rows of the part: which, and how much of the second is in it, of 256.
    fn between(&self, y: usize) -> (usize, usize, u32) {
        let last = self.size[1].saturating_sub(1);
        let at = (y * self.step[1] + self.step[1] / 2).saturating_sub(ONE / 2);
        let (a, more) = (at >> 16, at >> 8 & 255);
        (a.min(last), (a + (more > 0) as usize).min(last), more as u32)
    }
    /// A row of its points; two rows of units are kept.
    fn points(&self, y: usize) -> &[u8] {
        let wide = self.wide * self.n[0];
        y.checked_rem(self.many[1] * self.n[1] * 2).and_then(|y| self.points.get(y * wide..)).unwrap_or(&[])
    }
    /// Row `y` of the picture. A point is made of the four around it: the nearer, the more.
    fn stretch(&mut self, y: usize) {
        if self.step == [ONE; 2] { return }
        let mut line = core::mem::take(&mut self.line);
        let (a, b, down) = self.between(y);
        let mut points = self.points(a).iter().zip(self.points(b)).take(self.size[0]).map(|(a, b)| *a as u32 * (256 - down) + *b as u32 * down);
        let mut right = points.next().unwrap_or(0);
        let (mut left, mut at) = (right, (ONE + self.step[0]) / 2);
        for o in &mut line {
            if at >= ONE { (left, right, at) = (right, points.next().unwrap_or(right), at - ONE) }
            let across = at as u32 >> 8;
            *o = ((left * (256 - across) + right * across + (1 << 15)) >> 16) as u8;
            at += self.step[0];
        }
        drop(points);
        self.line = line;
    }
}

/// What a scan tells of every block: the waves from `first` to `end`, all but the lowest `low` bits of them; `again`: one
/// bit more of what is known already.
struct Scan<'a> {
    bits: Bits<'a>,
    first: u32,
    end: u32,
    again: bool,
    low: u32,
    /// For so many blocks there is nothing new.
    run: u32,
}
impl Scan<'_> {
    fn block(&mut self, even: &Code, rest: &Code, place: &[u8; 64], last: &mut i32, known: &mut u64, waves: &mut [i16]) {
        if self.first == 0 && let Some(wave) = waves.first_mut() {
            if self.again { *wave |= (self.bits.take(1) << self.low) as i16 } else {
                let n = self.bits.sign(even);
                *last = last.wrapping_add(self.bits.value(n & 15));
                *wave = (*last << self.low) as i16;
            }
            *known |= 1;
        }
        let mut k = self.first.max(1);
        while k <= self.end {
            // over how many unknown ones, and what comes then
            let (mut over, new) = if self.run > 0 { (64, 0) } else {
                let sign = self.bits.sign(rest);
                match (sign >> 4 & 15, sign & 15) {
                    (15, 0) => (15, 0),
                    (n, 0) => { self.run = (1 << n) + self.bits.take(n); (64, 0) }
                    (over, n) => (over, self.bits.value(n) << self.low),
                }
            };
            // the known ones on the way get their next bit
            while k <= self.end {
                let free = (*known >> k).trailing_zeros();
                if free > over { k += over; break }
                (k, over) = (k + free, over - free);
                if k <= self.end && self.bits.take(1) == 1 && let Some(wave) = waves.get_mut(place[k as usize & 63] as usize) { *wave = wave.wrapping_add((wave.signum() as i32 * (1 << self.low)) as i16) }
                k += 1;
            }
            if new != 0 && k <= self.end {
                *known |= 1 << k;
                if let Some(wave) = waves.get_mut(place[k as usize & 63] as usize) { *wave = new as i16 }
            }
            k += 1;
        }
        self.run = self.run.saturating_sub(1);
    }
}
struct Bits<'a> {
    file: &'a [u8],
    /// Taken from the file and not used yet: the bits, the next one highest, and how many.
    hold: u64,
    n: u32,
    /// There was no more, or it made no sense: everything is 0 until the file can be read on from.
    over: bool,
}
impl Bits<'_> {
    fn fill(&mut self) {
        while self.n <= 56 {
            let (b, rest) = match self.file { [0xff, 0, rest @ ..] => (0xff, rest), [0xff, ..] | [] => return, [b, rest @ ..] => (*b, rest) };
            self.file = rest;
            self.hold |= (b as u64) << (56 - self.n);
            self.n += 8;
        }
    }
    /// At most 16 bits.
    fn take(&mut self, n: u32) -> u32 {
        if self.n < n { self.fill() }
        if self.n < n { self.give_up() }
        if self.over { return 0 }
        let v = self.hold >> 1 >> (63 - n);
        self.hold <<= n;
        self.n -= n;
        v as u32
    }
    /// A number of `n` bits; it has no others smaller than that, so those that begin with 0 are the negative ones.
    fn value(&mut self, n: u32) -> i32 {
        let v = self.take(n) as i32;
        if v < 1 << n >> 1 && !self.over { v - (1 << n) + 1 } else { v }
    }
    fn sign(&mut self, code: &Code) -> u32 {
        if self.n < 16 { self.fill() }
        let (sign, n) = code.find((self.hold >> 48) as u16);
        if n == 0 { self.give_up() }
        self.take(n);
        if self.over { 0 } else { sign }
    }
    /// On to the next mark.
    fn give_up(&mut self) {
        (self.over, self.hold, self.n) = (true, 0, 0);
        while !matches!(self.file, [] | [0xff, 1..=0xfe, ..]) { self.file = self.file.get(1..).unwrap_or(&[]) }
    }
    /// From the next place that can be read on from, if it is there.
    fn again(&mut self) {
        self.give_up();
        if let [0xff, 0xd0..=0xd7, rest @ ..] = self.file { (self.file, self.over) = (rest, false) }
    }
    fn end(&mut self) -> bool {
        if self.n == 0 { self.fill() }
        self.n == 0 && !matches!(self.file, [0xff, 0xd0..=0xd7, ..])
    }
}

/// How the camera was held, 1 to 8, by the notes it leaves (EXIF).
fn turn(inside: &[u8]) -> Option<u8> {
    let notes = inside.strip_prefix(b"Exif\0\0")?;
    let number = |at: usize, n: usize| Some(if notes.starts_with(b"M") { number(notes, at, n)? } else { notes.get(at..)?.get(..n)?.iter().rev().fold(0, |v, b| v << 8 | *b as usize) });
    let list = number(4, 4)?;
    let mut names = (0..number(list, 2)?).map_while(|i| { let at = list.wrapping_add(2 + i * 12); Some((at, number(at, 2)?)) });
    number(names.find(|(_, name)| *name == 0x112)?.0.wrapping_add(8), 2).filter(|n| matches!(n, 1..=8)).map(|n| n as u8)
}
