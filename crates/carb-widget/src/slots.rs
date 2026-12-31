//! Android has a widget's places for a finger ready, one over the other, and a picture only says what each of them means. Here
//! it is found out which of them gets what.
use carb::Rect;

/// List, row and node, as `Aside` calls it.
pub type Name = [u32; 3];
/// A place that means nothing: no node is called so.
pub const NONE: Name = [0; 3];
/// Nothing has a number like that.
pub const NOWHERE: usize = usize::MAX;
/// What answers a finger: where, its name, whether it wants the window; how many lie one over the other above it, and the number of the
/// place it gets.
#[derive(Clone, Copy)]
pub struct Seen { pub r: Rect, pub name: Name, pub opens: bool, pub over: usize, pub at: usize }
impl Seen { fn meets(&self, r: Rect) -> bool { !self.r.meet(r).is_empty() } }

/// So many places a strip gets with so much in it. Most have a few: room for these twice, for what was there and for what comes.
pub fn most(n: usize) -> usize { if n > 4 { 32 } else { 8 } }

/// `all`: what is in the picture, in the order in which it is painted, all of it `NOWHERE` yet. `was`: what each place meant before.
///
/// What is painted over something gets a higher place than that: else a button in a row does what the row does. What was in the
/// picture before keeps its own, and what is new gets one that meant nothing: so a finger that lies there while the picture changes
/// does what it has touched. When there is no room for that, the first counts and the second does not. And where there is more than
/// there are places nothing answers, not even what lies below it: there a finger means the widget itself.
pub fn slots(all: &mut [Seen], was: &[Name]) {
    let most = was.len();
    let mut rest = &mut *all;
    while let [below @ .., me] = rest {
        for o in below.iter_mut() { if o.meets(me.r) { o.over = o.over.max(me.over + 1) } }
        rest = below;
    }
    for turn in 0..3 {
        for n in 0..all.len() {
            let Some(&me) = all.get(n) else { break };
            if me.at != NOWHERE { continue }
            // the lowest quarter is for what has something over it. Where it begins to look comes of the name: the app may have been
            // ended since, and know nothing of the picture before
            let low = most / 4;
            let (from, many) = if me.over > 0 { (0, low) } else { (low, most - low) };
            let begin = me.name[1].wrapping_mul(5).wrapping_add(me.name[2]) as usize;
            for k in 0..many + most {
                let i = if k < many { from + (begin + k) % many } else { k - many };
                let meant = was.get(i).copied().unwrap_or(NONE);
                if (turn == 0 && meant != me.name) || (turn == 1 && meant != NONE) || i + me.over >= most { continue }
                if all.iter().enumerate().any(|(m, o)| o.at == i || o.at != NOWHERE && o.meets(me.r) && (o.at < i) != (m < n)) { continue }
                if let Some(me) = all.get_mut(n) { me.at = i }
                break
            }
        }
    }
    if all.iter().all(|o| o.at != NOWHERE) { return }
    // there is no room for anything better: one after the other, as they are painted
    let mut rest = &mut *all;
    while let [below @ .., me] = rest {
        let n = below.len();
        if n < most && me.at != most { me.at = n } else {
            me.at = NOWHERE;
            for o in below.iter_mut() { if o.meets(me.r) { o.at = most } }
        }
        rest = below;
    }
}

#[cfg(test)]
mod tests {
    extern crate alloc;
    use super::*;
    use alloc::vec::Vec;
    /// Numbers that look like chance, the same every time.
    struct Chance(u64);
    impl Chance { fn upto(&mut self, n: u32) -> u32 { self.0 = self.0.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407); ((self.0 >> 33) as u32) % n } }

    /// Rows of the widget `one`, some of them with buttons, some of these with others in them, and now and then something over all of it.
    fn picture(c: &mut Chance, one: u32, from: u32, rows: u32) -> Vec<Seen> {
        let seen = |r, name| Seen { r, name, opens: name[2] % 2 == 0, over: 0, at: NOWHERE };
        let (mut all, node, sky) = (Vec::new(), 7 + one % 40, c.upto(5) == 0);
        for row in from..from + rows {
            // a row is as it was, wherever it has come to
            let c = &mut Chance((one * 1000 + row) as u64);
            c.upto(1);
            let (y, taps, buttons) = ((row - from) as i32 * 40, c.upto(4) > 0, c.upto(12));
            if taps { all.push(seen(Rect::new(0, y, 400, 40), [1, row, node])); }
            for b in 0..buttons {
                let x = b as i32 * 33;
                all.push(seen(Rect::new(x, y + 4, 32, 32), [1, row, node + 2 + b * 3]));
                if c.upto(9) == 0 { all.push(seen(Rect::new(x + 8, y + 12, 8, 8), [1, row, node + 3 + b * 3])); }
            }
        }
        if sky { all.push(seen(Rect::new(300, 10, 90, 90), [0, 0, 200])); }
        all
    }
    /// What a finger there does: the highest place counts.
    fn answers(all: &[Seen], x: i32, y: i32) -> Option<(Name, bool)> { all.iter().filter(|p| p.at != NOWHERE && p.meets(Rect::new(x, y, 1, 1))).max_by_key(|p| p.at).map(|p| (p.name, p.opens)) }
    /// The picture is there, and each place means what it says.
    fn put(all: &mut [Seen], was: &mut Vec<Name>, most: usize) {
        was.resize(most, NONE);
        slots(all, was);
        was.fill(NONE);
        for p in all { if p.at != NOWHERE { was[p.at] = p.name } }
    }
    #[test] fn a_button_in_a_row_does_its_own() {
        let mut c = Chance(1);
        let mut tried = [0; 3];
        for (k, many) in [8, 32, 64].into_iter().enumerate() {
            for one in 0..300 {
                let (mut was, mut from, mut full, mut had) = (Vec::new(), 0, false, [0; 2]);
                for _ in 0..6 {
                    from += c.upto(3);
                    let rows = 1 + c.upto(many as u32 / 8);
                    let mut all = picture(&mut c, one, from, rows);
                    if many != 64 && most(all.len()) != many { continue }
                    let most = many;
                    let before = was.clone();
                    put(&mut all, &mut was, most);
                    for (x, y) in (0..80).flat_map(|x| (0..rows as i32 * 8).map(move |y| (x * 5, y * 5 + 2))) {
                        let above = all.iter().filter(|p| p.meets(Rect::new(x, y, 1, 1))).map(|p| (p.name, p.opens)).next_back();
                        let is = answers(&all, x, y);
                        assert!(is == above || is.is_none() && all.len() > most, "at {x}, {y} a finger does {is:?} and not {above:?}, of {} in {most}", all.len());
                    }
                    let mut used: Vec<_> = all.iter().map(|p| p.at).filter(|at| *at != NOWHERE).collect();
                    used.sort();
                    assert!(used.windows(2).all(|w| w[0] != w[1]), "one place means two things");
                    // a finger that lies there: with room and to spare for both pictures, below and above, no place that meant something means another
                    // thing at once
                    let low = all.iter().filter(|p| p.over > 0).count();
                    let have = [low, all.len() - low];
                    full |= had[0] + low > most / 4 || had[1] + have[1] > most / 2;
                    had = have;
                    if !full { tried[k] += !before.is_empty() as u32; for (b, n) in before.iter().zip(&was) { assert!(*b == NONE || *n == NONE || b == n, "the place of {b:?} means {n:?} at once") } }
                }
            }
        }
        assert!(tried.iter().all(|n| *n > 30), "a finger that lies there was tried {tried:?} times");
    }
    /// The app was ended and begins anew: with the same picture every place means the same, though nobody remembers it.
    #[test] fn who_remembers_nothing_says_the_same() {
        let mut c = Chance(2);
        for one in 0..200 {
            let (mut first, mut again) = (picture(&mut c, one, 3, 2), Vec::new());
            let (mut a, mut b) = (first.clone(), first.clone());
            put(&mut first, &mut Vec::new(), 32);
            put(&mut a, &mut again, 32);
            put(&mut b, &mut again, 32);
            for (f, o) in first.iter().zip(a.iter().zip(&b)) { assert_eq!((f.at, f.at), (o.0.at, o.1.at)) }
        }
    }
}
