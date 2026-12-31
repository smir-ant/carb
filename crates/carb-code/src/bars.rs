//! Codes of bars: where the picture is striped they may lie, and which way the stripes go is seen at once. Many rows along them make
//! one line that is nearly without noise. Where the first and the last bar are is seen in it; and of all that can be written there
//! between them that is taken which looks most like what there is. So nobody has to say what is dark, or how wide a bar is.
use crate::{Code, Kind, first, grey::{At, Edge, Grey, Lines, Own, less, long, plus, root}};
use alloc::{string::String, vec::Vec};
use carb::Grow;
use carb_kernels::grey as k;

/// What can stand in one place, so many squares wide: a bit for each, dark ones are 1.
#[derive(Clone, Copy)] struct Field { all: &'static [u16], n: usize }
/// So many squares before the first bar and after the last one are light at least.
const FREE: usize = 3;
/// The digits of shops: ten as they stand in the first half, the same as they stand there in another way, and those of the second.
const DIGITS: [u16; 30] = {
    let one = [0x0D, 0x19, 0x13, 0x3D, 0x23, 0x31, 0x2F, 0x3B, 0x37, 0x0B];
    let (mut all, mut i) = ([0; 30], 0);
    while i < 10 {
        let other = !one[i] & 127;
        let (mut back, mut k) = (0, 0);
        while k < 7 { back = back << 1 | other >> k & 1; k += 1 }
        (all[i], all[i + 10], all[i + 20]) = (one[i], back, other);
        i += 1
    }
    all
};
/// Which of the first six are of the second kind says what the digit before them is.
const FIRST: [u8; 10] = [0, 0b1011, 0b1101, 0b1110, 0b10011, 0b11001, 0b11100, 0b10101, 0b10110, 0b11010];
/// The signs of Code 128, eleven squares each; the last ones: three ways to begin, and the end.
const SIGNS: [u16; 107] = {
    let packed: &[u8; 642] = b"212222222122222221121223121322131222122213122312132212221213221312231212112232122132122231113222123122123221223211221132221231213212223112312131311222321122321221312212322112322211212123212321232121111323131123131321112313132113132311211313231113231311112133112331132131113123113321133121313121211331231131213113213311213131311123311321331121312113312311332111314111221411431111111224111422121124121421141122141221112214112412122114122411142112142211241211221114413111241112134111111242121142121241114212124112124211411212421112421211212141214121412121111143111341131141114113114311411113411311113141114131311141411131211412211214211232233111";
    let (mut all, mut i) = ([0; 107], 0);
    while i < 642 { let mut k = b'0'; while k < packed[i] { all[i / 6] = all[i / 6] << 1 | (i as u16 + 1) % 2; k += 1 } i += 1 }
    all
};
pub(crate) const BEGINS: usize = 103;
const ENDS: usize = 106;

/// All that can stand in a line, and whether what is before and after it is dark. In a shop: three bars, digits of the first half (in
/// both ways, or in one), what is in the middle, digits of the second half, and three bars. Then: how Code 128 begins, a sign, the end.
const FIELDS: [(Field, bool, bool); 9] = [
    (Field { all: &[0b101], n: FREE + 3 }, false, false),
    (Field { all: DIGITS.split_at(20).0, n: 7 }, true, false),
    (Field { all: DIGITS.split_at(10).0, n: 7 }, true, false),
    (Field { all: &[0b01010], n: 5 }, true, true),
    (Field { all: DIGITS.split_at(20).1, n: 7 }, false, true),
    (Field { all: &[0b101000], n: FREE + 3 }, false, false),
    (Field { all: SIGNS.split_at(BEGINS).1.split_at(3).0, n: FREE + 11 }, false, true),
    (Field { all: SIGNS.split_at(BEGINS).0, n: 11 }, false, true),
    // the end has a bar of two more
    (Field { all: &[(SIGNS[ENDS] << 2 | 0b11) << FREE], n: 13 + FREE }, false, false),
];
fn n_of(field: &u8) -> usize { FIELDS.get(*field as usize).map_or(0, |f| f.0.n) }
/// What is after the last of `said`, for each kind of code: a shop's of 13 and of 8, and Code 128; there the end is anywhere.
fn next(kind: usize, i: usize) -> Option<u8> {
    let half = match kind { 0 => 6, 1 => 4, _ => return Some(if i == 0 { 6 } else { 7 }) };
    Some(if i == 0 { 0 } else if i <= half { 1 + kind as u8 } else if i == half + 1 { 3 } else if i < half * 2 + 2 { 4 } else if i == half * 2 + 2 { 5 } else { return None })
}
/// What each of a field's ways would look like. Off their middle, and all as much.
type Look = [f32; 16];
fn off(v: Look, n: usize) -> (Look, f32) {
    let mid = v.iter().sum::<f32>() / n as f32;
    let v: Look = core::array::from_fn(|i| if i < n { v.get(i).copied().unwrap_or(0.0) - mid } else { 0.0 });
    let l = root(v.iter().map(|v| v * v).sum::<f32>()).max(1e-3);
    (v.map(|v| v / l), l)
}
/// The looks of all fields for each blur: so many twentieths of each square are in each of those beside it. Made when it is needed.
#[derive(Default)] struct Looks([Vec<Vec<Look>>; 8]);
/// How much it is blurred: the same all over the picture, so the narrower a square the more. `None`: as most are.
type Soft = Option<f32>;
impl Looks { fn of(&mut self, soft: Soft, wide: f32, field: u8) -> &[Look] {
    let blur = soft.map_or(3, |s| (s / (wide * wide) * 20.0 + 0.5) as usize).clamp(1, 7);
    let Some(to) = self.0.get_mut(blur) else { return &[] };
    let blur = blur as f32 / 20.0;
    if to.is_empty() { *to = carb::gather(FIELDS.iter().map(|(f, before, after)| carb::gather(f.all.iter().map(|is| {
        let dark = |i: i32| if i < 0 { *before } else if i >= f.n as i32 { *after } else { is >> (f.n as i32 - 1 - i) & 1 != 0 } as u8 as f32;
        off(core::array::from_fn(|i| if i < f.n { let i = i as i32; dark(i) * (1.0 - 2.0 * blur) + (dark(i - 1) + dark(i + 1)) * blur } else { 0.0 }), f.n).0
    })))) }
    to.get(field as usize).map_or(&[], |l| l)
} }
/// Where a field ends, and how wide a square is where it begins and where it ends.
type Ends = [f32; 3];
/// Something read so far: where its last field ends, how wide a square is there, how much of what was there is explained, and the
/// step that led here.
#[derive(Clone, Copy)] struct Way { x: f32, wide: f32, sum: f32, step: usize }
/// Reads on from `x`, field by field: the next one begins where the last one ended, and its squares are nearly as wide. So it does
/// not matter how the sheet is tilted or bent, and nothing else has to be known before. What explains the most is followed, eight
/// ways at once: which one is right is seen only later.
fn follow(light: &[f32], kind: usize, looks: &mut Looks, soft: Soft, x: f32, wide: f32) -> Option<Vec<(usize, Ends)>> {
    let mut steps: Vec<(usize, usize, Ends)> = Vec::new();
    let (mut ways, mut done): (Vec<Way>, Option<(f32, usize)>) = (Vec::new(), None);
    let mut by = 0.6;
    // half a square more at its end each time
    while by < 1.6 { ways.add(Way { x: x - wide * by * FREE as f32, wide: wide * by, sum: 0.0, step: usize::MAX }); by *= 1.0 + 0.5 / (n_of(&next(kind, 0)?) - FREE) as f32; }
    for i in 0..64 {
        let Some(f) = next(kind, i) else { done = ways.first().map(|w| (w.sum, w.step)); break };
        let mut new: Vec<Way> = Vec::new();
        for w in &ways {
            // what comes next, and perhaps the end
            for f in [f, 8].into_iter().take(if kind == 2 && i > 2 { 2 } else { 1 }) {
                let n = n_of(&f);
                for k in if i == 0 { 0..=0 } else { -2..=2 } {
                    let wide = w.wide * (1.0 + k as f32 * 0.6 / n as f32);
                    let (v, _) = k::squares(light, w.x, [w.wide, wide], n);
                    let (best, said, _) = k::nearest(&v, looks.of(soft, (w.wide + wide) / 2.0, f));
                    let to = Way { x: w.x + (w.wide + wide) / 2.0 * n as f32, wide, sum: w.sum + best * best, step: steps.len() };
                    // even the worst that can be read is explained so far
                    let fit = to.sum / (i + 1) as f32;
                    if fit < 0.75 { continue }
                    let step = (w.step, said, [to.x, w.wide, wide]);
                    if f == 8 { if done.is_none_or(|d| d.0 < fit) { done = Some((fit, steps.len())); steps.add(step); } continue }
                    // two that are at the same place are one
                    let same = |o: &&mut Way| (o.x - to.x).abs() < 0.2 * wide.abs() && (o.wide - wide).abs() < 0.03 * wide.abs();
                    match new.iter_mut().find(same) { Some(o) if o.sum >= to.sum => continue, Some(o) => *o = to, _ => { new.add(to); } }
                    steps.add(step);
                }
            }
        }
        carb::order(&mut new, |w| (w.sum * -65536.0) as i32);
        new.truncate(8);
        ways = new;
        if ways.is_empty() { break }
    }
    let (mut all, mut at) = (Vec::new(), done?.1);
    while let Some((before, said, ends)) = steps.get(at) { all.add((*said, *ends)); at = *before; }
    carb::reverse(&mut all);
    Some(all)
}
/// The same places once more, with another blur: how much is explained, what is said, and how sure the least sure of it is: so many
/// times the noise is less than what makes it more likely than the next. The noise is as in the worst field.
fn says(light: &[f32], kind: usize, looks: &mut Looks, soft: Soft, read: &[(usize, Ends)], said: &mut Vec<usize>) -> (f32, f32) {
    let (mut sum, mut all, mut least, mut worst) = (0.0, 1e-3, f32::MAX, 1.0f32);
    said.clear();
    for (i, (_, [to, a, b])) in read.iter().enumerate() {
        let Some(f) = (if kind == 2 && i + 1 == read.len() { Some(8) } else { next(kind, i) }) else { break };
        let (n, looks) = (n_of(&f), looks.of(soft, (a + b) / 2.0, f));
        let (v, l) = k::squares(light, to - (a + b) / 2.0 * n as f32, [*a, *b], n);
        let (best, i, next) = k::nearest(&v, looks);
        (all, sum, worst) = (all + l, sum + l * best * best, worst.max(l * (1.0 - best * best) / n as f32));
        if looks.len() > 1 { least = least.min(l * (best * best - next * next)) }
        said.add(i);
    }
    (sum / all, least / worst)
}
fn parts(t: f32) -> [f32; 4] { [1.0, t, t * (1.0 - t), t * (1.0 - t) * (1.0 - 2.0 * t)] }
/// Where the fields end, all together: a sheet that is tilted and one that is bent are both seen so nearly right; and what is
/// written on it does not wander.
fn smooth(kind: usize, read: &mut [(usize, Ends)]) -> Option<()> {
    let ends = || (0..read.len()).scan(0.0, |x, i| { *x += n_of(&if kind == 2 && i + 1 == read.len() { 8 } else { next(kind, i)? }) as f32; Some(*x) });
    let many = ends().last()?;
    let mut sums = [[0.0f32; 5]; 4];
    let (_, [x, a, b]) = read.first()?;
    let from = x - (a + b) / 2.0 * ends().next()?;
    for (x, t) in read.iter().map(|r| r.1[0]).zip(ends()).chain([(from, 0.0)]) {
        let p = parts(t / many);
        for (row, v) in sums.iter_mut().zip(p) { for (to, o) in row.iter_mut().zip(p.iter().chain([&(x - from)])) { *to += v * o } }
    }
    for i in 0..4 {
        let row = *sums.get(i)?;
        let one = *row.get(i)?;
        if one.abs() < 1e-9 { return None }
        for (k, to) in sums.iter_mut().enumerate() { if k != i { let by = to.get(i)? / one; for (to, v) in to.iter_mut().zip(row) { *to -= by * v } } }
    }
    let lies: [f32; 4] = core::array::from_fn(|i| sums.get(i).and_then(|r| Some(r.get(4)? / r.get(i)?)).unwrap_or(0.0));
    let wide = |t: f32| { let p = [0.0, 1.0, 1.0 - 2.0 * t, 1.0 - 6.0 * t + 6.0 * t * t]; lies.iter().zip(p).map(|(l, p)| l * p).sum::<f32>() / many };
    let new: Vec<f32> = carb::gather(ends());
    let mut last = 0.0;
    for ((_, to), t) in read.iter_mut().zip(new) { let t = t / many; *to = [from + lies.iter().zip(parts(t)).map(|(l, p)| l * p).sum::<f32>(), wide(last), wide(t)]; last = t; }
    Some(())
}
/// The digits of shops, if they belong together.
fn ean(said: &[usize]) -> Option<String> {
    let half = said.len().checked_sub(3)? / 2;
    let digits = said.get(1..=half)?.iter().chain(said.get(half + 2..half * 2 + 2)?);
    let kinds = said.get(1..=half)?.iter().fold(0, |k, d| k << 1 | (d / 10) as u8);
    let first = FIRST.iter().position(|k| *k == kinds)?;
    let mut text = String::new();
    if half == 6 { text.add((b'0' + first as u8) as char); }
    let mut check = first;
    for (i, d) in digits.enumerate() { check += d % 10 * if i % 2 == 0 { 3 } else { 1 }; text.add((b'0' + (d % 10) as u8) as char); }
    (check % 10 == 0).then_some(text)
}
/// The signs of a Code 128, if the one before the last agrees with all others.
pub(crate) fn code128(said: &[usize]) -> Option<String> {
    let [begin, signs @ .., check, _] = said else { return None };
    if signs.is_empty() || signs.iter().zip(1..).fold(BEGINS + begin, |s, (v, i)| s + v * i) % 103 != *check { return None }
    let (mut text, mut set, mut once) = (String::new(), *begin, None);
    for v in signs.iter().copied() {
        let now = once.take().unwrap_or(set);
        match (now, v) {
            (2, 0..100) => { text.add((b'0' + (v / 10) as u8) as char); text.add((b'0' + (v % 10) as u8) as char); }
            (0, 64..96) => { text.add((v as u8 - 64) as char); }
            (0 | 1, 0..96) => { text.add((v as u8 + 32) as char); }
            (0 | 1, 98) => once = Some(1 - now),
            (0 | 2, 100) => set = 1,
            (1 | 2, 101) => set = 0,
            (0 | 1, 99) => set = 2,
            // between two fields for shops; the first one says only that there are such
            (_, 102) => if !text.is_empty() { text.add('\u{1d}'); },
            // words to the reader itself; but a letter of the upper half would be read as another one
            (0 | 1, 96 | 97) => {}
            _ => return None,
        }
    }
    (!text.is_empty()).then_some(text)
}

/// Where a picture is striped: it changes much there, and all one way. The middles of its squares of 16 points, how striped it is
/// around them, and which way it goes across the stripes.
fn stripes(g: &Grey) -> Vec<(f32, At, At)> {
    let (w, h) = (g.w as usize / 16, g.h as usize / 16);
    let mut all = carb::gather(core::iter::repeat_n([0; 3], w * h));
    for (y, to) in all.chunks_mut(w.max(1)).enumerate() { for i in (0..16).step_by(4) { let y = (y * 16 + i) as i32; if y > 0 && y + 1 < g.h { k::slopes(to, g.row(y - 1), g.row(y), g.row(y + 1)) } } }
    let mut to = Vec::new();
    let mut three: Vec<[i32; 3]> = Vec::new();
    for y in 0..h {
        three.clear();
        carb::fill(&mut three, core::iter::repeat_n([0; 3], w));
        for row in all.chunks(w.max(1)).take(y + 2).skip(y.saturating_sub(1)) { for (to, v) in three.iter_mut().zip(row) { for (to, v) in to.iter_mut().zip(v) { *to += v } } }
        for x in 0..w {
        let mut sum = [0.0f32; 3];
        for v in three.iter().take(x + 2).skip(x.saturating_sub(1)) { for (to, v) in sum.iter_mut().zip(v) { *to += *v as f32 } }
        let [along, across, both] = sum;
        // twice the angle: so what goes there and what comes back is the same
        let (p, q) = (along - across, both * 2.0);
        let l = root(p / 1024.0 * (p / 1024.0) + q / 1024.0 * (q / 1024.0)) * 1024.0;
        if l < 1.0 { continue }
        let way = [root((1.0 + p / l).max(0.0) / 2.0), root((1.0 - p / l).max(0.0) / 2.0) * if q < 0.0 { -1.0 } else { 1.0 }];
        to.add((l / (along + across) * l, [x as f32 * 16.0 + 8.0, y as f32 * 16.0 + 8.0], way));
    } }
    to
}
/// Where a code may begin, or end, and then it is read the other way: many edges close to each other, and more room beside them. How
/// wide a square is there, and whether the bars are the light ones.
fn begins(edges: &[Edge]) -> Vec<(At, bool)> {
    let mut all = Vec::new();
    for (i, e) in edges.iter().enumerate() {
        let gap = |a: Option<usize>, b: usize| a.and_then(|a| Some(edges.get(b)?.at - edges.get(a)?.at)).unwrap_or(f32::MAX);
        for (far, room, light) in [(edges.get(i + MANY), gap(i.checked_sub(1), i), e.light), (i.checked_sub(MANY).and_then(|i| edges.get(i)), gap(Some(i), i + 1), !e.light)] {
            let Some(far) = far else { continue };
            // a bar is as wide as four squares at most, and one is as wide as one and a half in the middle
            let wide = (far.at - e.at) / MANY as f32;
            if room > wide.abs() * 3.4 { all.add(([e.at, wide * 0.6], light)); }
        }
    }
    all
}
const MANY: usize = 16;
struct Hit { kind: Kind, text: String, at: [[i32; 2]; 2] }
/// Reads what lies across the stripes, along a strip as high as so many rows.
fn strip(g: &Grey, l: &mut Lines, looks: &mut Looks, mid: At, way: At, hits: &mut Vec<Hit>) {
    // from edge to edge of the picture
    let far = |to: f32| [0, 1].iter().filter_map(|i| { let (v, m, d) = (if *i == 0 { g.w } else { g.h } as f32, *mid.get(*i)?, *way.get(*i)? * to); if d > 1e-3 { Some((v - m) / d) } else if d < -1e-3 { Some(m / -d) } else { None } }).fold(f32::MAX, f32::min).max(0.0);
    let (back, on) = (far(-1.0), far(1.0));
    let n = (back + on) as usize;
    let from = plus(mid, way, -back);
    let (mut sums, mut line): (Vec<u16>, _) = (carb::gather(core::iter::repeat_n(0, n)), carb::bytes(n));
    for i in 0..ROWS {
        g.line(&mut line, plus(from, [-way[1], way[0]], i as f32 - ROWS as f32 / 2.0), way);
        for (s, v) in sums.iter_mut().zip(&line) { *s += *v as u16 }
    }
    for (v, s) in line.iter_mut().zip(&sums) { *v = (*s / ROWS) as u8 }
    let light = [false, true].map(|turned| {
        let mut sum = 0.0;
        carb::gather(core::iter::once(0.0).chain(sums.iter().map(|s| { let v = *s as f32 / ROWS as f32; sum += if turned { 255.0 - v } else { v }; sum })))
    });
    let was = hits.len();
    // narrow bars are seen apart only when the line is made sharp
    for sharp in [0, 3] { if hits.len() == was { for ([x, wide], turned) in begins(l.of(&line, sharp)) {
        // light bars on dark are the same with all turned
        let line = if turned { &light[1] } else { &light[0] };
        let mut best: Option<(f32, Hit)> = None;
        for kind in 0..3 {
            let Some((fit, said, end)) = whole(line, kind, looks, x, wide) else { continue };
            if best.as_ref().is_some_and(|b| b.0 >= fit) { continue }
            let (kind, text) = if kind < 2 { (Kind::Ean, ean(&said)) } else { (Kind::Code128, code128(&said)) };
            if let Some(text) = text { best = Some((fit, Hit { kind, text, at: [x, end].map(|v| plus(from, way, v).map(|v| v as i32)) })) }
        }
        // a strip that lies half upon another has seen the same bars: that is the same word, and no second one
        if let Some((_, hit)) = best && let [[x, y], _] = hit.at && hits.iter().all(|o| { let [[a, b], _] = o.at; (a - x) * (a - x) + (b - y) * (b - y) >= APART * APART }) { hits.add(hit) }
    } } }
}
/// What is written from `x` on, if it is sure; how much is explained, and where its last bar ends.
fn whole(light: &[f32], kind: usize, looks: &mut Looks, x: f32, wide: f32) -> Option<(f32, Vec<usize>, f32)> {
    let (mut best, mut soft): (Option<(f32, f32, Vec<(usize, Ends)>)>, _) = (None, None);
    let mut said = Vec::new();
    // how much it is blurred is seen when it is known where it lies; and then that is seen better
    for _ in 0..2 {
        let Some(mut read) = follow(light, kind, looks, soft, x, wide) else { break };
        smooth(kind, &mut read)?;
        let mean = read.iter().map(|r| r.1[1]).sum::<f32>() / read.len() as f32;
        let (mut fit, mut sure) = (0.0, 0.0);
        for i in 1..8 {
            let now = Some(i as f32 / 20.0 * mean * mean);
            let is = says(light, kind, looks, now, &read, &mut said);
            if is.0 > fit { (fit, sure, soft) = (is.0, is.1, now) }
        }
        if best.as_ref().is_some_and(|b| b.1 >= sure) { break }
        says(light, kind, looks, soft, &read, &mut said);
        for (to, said) in read.iter_mut().zip(&said) { to.0 = *said }
        best = Some((fit, sure, read));
        if fit < 0.8 { break }
    }
    let (fit, _, read) = best.filter(|b| b.1 > SURE)?;
    let [end, _, wide] = read.last()?.1;
    Some((fit, carb::gather(read.iter().map(|r| r.0)), end - wide * FREE as f32))
}
/// `says` is believed from so much on: one in fifty of the digits that are so little sure is wrong, and then the sum of all is too.
const SURE: f32 = 8.0;
/// So many rows of points become one line.
const ROWS: u16 = 12;
/// Two strips see different rows if so much lies between them: they touch, and each end is a whole point.
const APART: i32 = ROWS as i32 - 3;
pub fn codes(g: &Grey, turn: Option<u32>) -> Vec<Code> {
    let (mut hits, mut l, mut looks): (Vec<Hit>, _, _) = (Vec::new(), Lines::default(), Looks::default());
    let half = Own::half(g);
    for (s, by) in [(Some(*g), 1), (half.grey(), 2)] {
        if turn.is_some_and(|t| t % 2 + 1 != by) { continue }
        let Some(s) = s else { continue };
        let mut all = stripes(&s);
        for _ in 0..if turn.is_some() { 4 } else { 16 } {
            let Some((_, mid, way)) = first(&mut all, |s| -s.0) else { break };
            // what lies in the same strip would be the same once more
            all.retain(|(_, at, _)| { let [x, y] = less(*at, mid); (x * way[1] - y * way[0]).abs() > 24.0 });
            let mid = mid.map(|v| v * by as f32);
            let was = hits.len();
            // those beside it have to say the same: a camera needs not look at them where there is nothing
            for i in [0.0, -1.0, 1.0] { if i == 0.0 || turn.is_none() || hits.len() > was { strip(g, &mut l, &mut looks, plus(mid, [-way[1], way[0]], i * ROWS as f32), way, &mut hits) } }
            // all around what has been read there would be the same too
            for h in hits.iter().skip(was) { let [a, b] = h.at.map(|p| p.map(|v| v as f32)); let (c, r) = (plus(a, less(b, a), 0.5), long(less(b, a)) / 2.0); all.retain(|(_, at, _)| long(less(at.map(|v| v * by as f32), c)) > r) }
        }
    }
    let mut all: Vec<Code> = Vec::new();
    for h in &hits {
        if all.iter().any(|c| c.kind == h.kind && c.text == h.text) { continue }
        // another strip has to say the same
        let mut same = hits.iter().filter(|o| o.kind == h.kind && o.text == h.text);
        let (Some(a), Some(b)) = (same.next(), same.next_back()) else { continue };
        all.add(Code { kind: h.kind, text: carb::own(&h.text), at: [a.at[0], a.at[1], b.at[1], b.at[0]] });
    }
    all
}
#[cfg(test)] pub fn sign(i: usize) -> std::string::String {
    let (mut s, mut n) = (std::string::String::new(), 1);
    for k in (0..11).rev() { if k > 0 && (SIGNS[i] >> k ^ SIGNS[i] >> (k - 1)) & 1 == 0 { n += 1 } else { s.push((b'0' + n) as char); n = 1 } }
    s
}
