//! A text while it is written: the letters, the cursor, what is selected, what the keyboard still composes and what can be
//! taken back; and where its lines begin. Every change, whoever makes it, is one act: these letters instead of those.
use crate::{Face, Grow, own};
use alloc::{string::String, vec::Vec};

/// A key that writes. The letters themselves are `Char`; the rest is what stands on every keyboard.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Key { /** with the word `keys`, or `write` */ #[cfg(feature = "keys")] Char(char), Erase, Delete, Enter, Back, Left, Right, Up, Down, Home, End, PageUp, PageDown }
/// A letter from the shell of a system; `None`: this app has no use for any.
#[cfg_attr(not(feature = "keys"), expect(unused_variables, reason = "whatever it is"))]
pub fn letter(c: char) -> Option<Key> { #[cfg(feature = "keys")] return Some(Key::Char(c)); #[cfg(not(feature = "keys"))] None }
/// The keys held down with it. `ctrl`: what the system uses for commands (`Cmd` on a Mac).
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub struct Hold { pub shift: bool, pub ctrl: bool }

/// Where a cursor can be sent.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Go { Back, On, WordBack, WordOn, /** so many lines down, or up */ Lines(i32), Pages(i32), Home, End, Top, Bottom }
/// What can be asked of a text.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Act { Cut, Copy, Paste, All, Undo, Redo }
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Do { Put(char), Go(Go), Erase(Go), Act(Act) }
/// What a key does to a text: one table for all systems. `None`: it is not about the text.
pub(crate) fn does(k: Key, h: Hold) -> Option<Do> {
    Some(match (k, h.ctrl) {
        #[cfg(feature = "keys")]
        (Key::Char(c), true) => Do::Act(match c { 'a' => Act::All, 'c' => Act::Copy, 'x' => Act::Cut, 'v' => Act::Paste, 'y' => Act::Redo, 'z' => if h.shift { Act::Redo } else { Act::Undo }, _ => return None }),
        #[cfg(feature = "keys")]
        (Key::Char(c), false) => Do::Put(c),
        (Key::Enter, _) => Do::Put('\n'),
        (Key::Erase, w) => Do::Erase(if w { Go::WordBack } else { Go::Back }),
        (Key::Delete, w) => Do::Erase(if w { Go::WordOn } else { Go::On }),
        (Key::Left, w) => Do::Go(if w { Go::WordBack } else { Go::Back }),
        (Key::Right, w) => Do::Go(if w { Go::WordOn } else { Go::On }),
        (Key::Home, w) => Do::Go(if w { Go::Top } else { Go::Home }),
        (Key::End, w) => Do::Go(if w { Go::Bottom } else { Go::End }),
        (Key::Up, _) => Do::Go(Go::Lines(-1)),
        (Key::Down, _) => Do::Go(Go::Lines(1)),
        (Key::PageUp, _) => Do::Go(Go::Pages(-1)),
        (Key::PageDown, _) => Do::Go(Go::Pages(1)),
        (Key::Back, _) => return None,
    })
}

// ---- signs ----------------------------------------------------------------------------------------------------------------
/// Belongs to the letter before it: marks over and under letters, the variants and skins of emoji, the letters of flags.
const fn joins(c: char) -> bool {
    matches!(c, '\u{300}'..='\u{36f}' | '\u{483}'..='\u{489}' | '\u{1ab0}'..='\u{1aff}' | '\u{1dc0}'..='\u{1dff}' | '\u{200d}' | '\u{20d0}'..='\u{20ff}'
        | '\u{fe00}'..='\u{fe0f}' | '\u{fe20}'..='\u{fe2f}' | '\u{1f3fb}'..='\u{1f3ff}' | '\u{e0020}'..='\u{e01ef}')
}
const fn half_flag(c: char) -> bool { matches!(c, '\u{1f1e6}'..='\u{1f1ff}') }
/// May a cursor stand at byte `i`? What a person sees as one sign is one: a letter with its accent, a family of emoji.
pub(crate) fn between(t: &str, i: usize) -> bool {
    let (Some(a), Some(b)) = (t.get(..i), t.get(i..)) else { return false };
    let (Some(p), Some(c)) = (a.chars().next_back(), b.chars().next()) else { return true };
    if joins(c) || p == '\u{200d}' { return false }
    // flags are pairs, counted from where the row of them begins
    !half_flag(c) || a.chars().rev().take_while(|c| half_flag(*c)).count() % 2 == 0
}
/// The next place at or after `i`, and the last one at or before it.
fn up(t: &str, mut i: usize) -> usize { while i < t.len() && !between(t, i) { i += 1 } i.min(t.len()) }
pub(crate) fn down(t: &str, mut i: usize) -> usize { i = i.min(t.len()); while i > 0 && !between(t, i) { i -= 1 } i }
pub(crate) fn next(t: &str, i: usize) -> usize { up(t, i + 1) }
pub(crate) fn prev(t: &str, i: usize) -> usize { down(t, i.saturating_sub(1)) }

/// Is part of a word. No table of Unicode for that: whatever is neither empty space nor punctuation is.
const fn wordy(c: char) -> bool {
    !matches!(c, '\0'..='/' | ':'..='@' | '['..='^' | '`' | '{'..='\u{a9}' | '\u{ab}'..='\u{b4}' | '\u{b6}'..='\u{b9}' | '\u{bb}'..='\u{bf}' | '\u{2000}'..='\u{200c}' | '\u{200e}'..='\u{206f}' | '\u{2e00}'..='\u{2e7f}' | '\u{3000}'..='\u{3003}' | '\u{3008}'..='\u{3020}')
}
/// As far as signs of this kind go on from `i`, back or on.
fn run(t: &str, i: usize, back: bool, is: fn(char) -> bool) -> usize {
    let Some((a, b)) = t.split_at_checked(i) else { return i };
    if back { up(t, a.char_indices().rev().take_while(|(j, c)| is(*c) || !between(t, *j)).last().map_or(i, |(j, _)| j)) }
    else { b.char_indices().find(|(j, c)| !is(*c) && between(t, i + j)).map_or(t.len(), |(j, _)| i + j) }
}
/// The word at `i`, and a finger at the end of one means it too; between two of them the one sign that is there.
pub(crate) fn word(t: &str, i: usize) -> (usize, usize) {
    let i = down(t, i);
    let (a, b) = (run(t, i, true, wordy), run(t, i, false, wordy));
    if a < b { (a, b) } else if i < t.len() { (i, next(t, i)) } else { (prev(t, i), i) }
}
/// The paragraph at `i`.
pub(crate) fn para(t: &str, i: usize) -> (usize, usize) { let (i, same) = (down(t, i), |c| c != '\n'); (run(t, i, true, same), run(t, i, false, same)) }
/// Systems count in halves of UTF-16.
pub(crate) fn units(t: &str) -> usize { t.bytes().map(|b| (b as i8 >= -64) as usize + (b >= 0xf0) as usize).sum() }
/// The byte where unit `n` begins; past the end: the end.
pub(crate) fn byte(t: &str, n: usize) -> usize {
    let mut at = 0;
    for (i, c) in t.char_indices() { if at >= n { return i } at += c.len_utf16() }
    t.len()
}

// ---- the text ---------------------------------------------------------------------------------------------------------------
/// A text as it was, and the two ends of what was selected in it.
type Was = (String, usize, usize);
/// More than this many bytes to go back to are forgotten as a whole.
const KEPT: usize = 1 << 23;
/// A line: its number, where it begins and ends, where the next one begins. After a line break there is always one more.
#[derive(Clone, Copy)]
pub(crate) struct Line { pub n: usize, pub a: usize, pub b: usize, pub next: usize, pub last: bool }
/// Which letters, and how large.
pub(crate) type Font = (Option<&'static Face>, i32);
impl Line {
    /// The last place of the cursor in it. Where a word too long for a line was cut, the place behind is in the next one.
    pub fn end(&self, t: &str) -> usize { if self.b == self.next && !self.last { prev(t, self.b).max(self.a) } else { self.b } }
}
#[derive(Default)]
pub(crate) struct Edit {
    text: String,
    /// Where every line begins, with these letters and in this width (1/64 px). Kept, because a long text is asked for them
    /// many times in a frame.
    rows: Vec<usize>, pub font: Font, wide: i32,
    /// Where the selection began, and its other end, which is the cursor. Both stand between two letters.
    from: usize, at: usize,
    /// What the keyboard may still change, from and to.
    comp: (usize, usize),
    /// What can be gone back to, and what was gone back from. Whole texts: whatever the app makes of a change, there is
    /// nothing that could fall apart with it.
    past: Vec<Was>, back: Vec<Was>,
    /// The last change was one sign, written (`true`) or erased, and ended here: the next one may belong to it.
    run: Option<(bool, usize)>,
    /// The app has not heard of it.
    new: bool,
}
/// Without what a system may bring along and no line can show.
fn clean(t: &str) -> String {
    let (mut s, mut last) = (String::new(), ' ');
    for c in t.chars() { match c { '\n' if last == '\r' => {} '\r' | '\n' => { s.add('\n'); } c => { s.add(if c.is_control() { ' ' } else { c }); } } last = c }
    s
}
impl Edit {
    /// Somebody begins to write, or is through with it: the cursor stands at the end, and there is nothing to go back to.
    pub fn begin(&mut self) {
        let end = self.text.len();
        (self.from, self.at, self.comp, self.run, self.new) = (end, end, (0, 0), None, false);
        self.past.clear();
        self.back.clear()
    }
    pub fn text(&self) -> &str { &self.text }
    /// The room its lines have.
    pub fn fit(&mut self, font: Font, w: i32) {
        let (wide, face) = (w.max(1) * 64, |f: Font| f.0.map(|f| f as *const Face));
        if (self.font.1, self.wide, face(self.font)) != (font.1, wide, face(font)) { (self.font, self.wide) = (font, wide); self.flow(0) }
    }
    /// How far it is from `a` to `b`, in a line.
    pub fn wide(&self, a: usize, b: usize) -> i32 { self.font.0.zip(self.text.get(a..b)).map_or(0, |(f, t)| f.width(t, self.font.1)) }
    /// The text is another one from `at` on. That may take a word to the line before, and changes none above that.
    fn flow(&mut self, at: usize) {
        let (Some(face), px) = self.font else { return };
        self.rows.truncate(self.rows.partition_point(|a| *a <= at).saturating_sub(1));
        let mut a = self.rows.pop().unwrap_or(0);
        loop {
            self.rows.add(a);
            let (end, next, _) = face.first_line(self.text.get(a..).unwrap_or(""), px, self.wide);
            a += next;
            if end == next && a >= self.text.len() { break }
        }
    }
    pub fn rows(&self) -> usize { self.rows.len() }
    pub fn line(&self, n: usize) -> Line {
        let (a, end) = (self.rows.get(n).copied().unwrap_or(0), self.text.len());
        let Some(next) = self.rows.get(n + 1).copied() else { return Line { n, a, b: end, next: end, last: true } };
        // the space or the break it ends with is in none of the two
        let b = next - matches!(self.text.as_bytes().get(next.wrapping_sub(1)), Some(b' ' | b'\n')) as usize;
        Line { n, a, b, next, last: false }
    }
    pub fn line_of(&self, at: usize) -> Line { self.line(self.rows.partition_point(|a| *a <= at).saturating_sub(1)) }
    pub fn at(&self) -> usize { self.at }
    pub fn from(&self) -> usize { self.from }
    pub fn comp(&self) -> (usize, usize) { self.comp }
    /// What is selected, from and to.
    pub fn picked(&self) -> (usize, usize) { (self.from.min(self.at), self.from.max(self.at)) }
    /// Said once.
    pub fn changed(&mut self) -> bool { core::mem::take(&mut self.new) }
    pub fn words(&self) -> &str { let (a, b) = self.picked(); self.text.get(a..b).unwrap_or("") }
    fn now(&self) -> Was { (own(&self.text), self.from, self.at) }
    /// The one way a text changes, letter by letter; `false`: nothing was changed.
    fn swap(&mut self, a: usize, b: usize, is: &str) -> bool {
        let (Some(head), Some(tail)) = (self.text.get(..a), self.text.get(b..)) else { return false };
        let mut t = String::new();
        for part in [head, is, tail] { t.add(part) }
        self.text = t;
        self.flow(a);
        let moved = |p: usize| if p <= a { p } else if p >= b { p - b + a + is.len() } else { a + is.len() };
        (self.from, self.at, self.comp) = (up(&self.text, moved(self.from)), up(&self.text, moved(self.at)), (0, 0));
        self.run = self.run.map(|(puts, end)| (puts, moved(end)));
        true
    }
    /// Changes the text and remembers what it was. Signs written one after another are gone back from at once, up to the
    /// beginning of the word, and so are those erased.
    fn change(&mut self, a: usize, b: usize, is: &str) {
        let was = self.text.get(a..b).unwrap_or("");
        if was == is { return }
        let (puts, run) = (was.is_empty(), (was.is_empty() || is.is_empty()) && [was, is].iter().all(|t| next(t, 0) == t.len()));
        let new_word = puts && is.starts_with(|c| !wordy(c)) && self.text.get(..a).is_some_and(|t| t.ends_with(wordy));
        let goes_on = run && !new_word && self.run.is_some_and(|(p, end)| p == puts && (b == end || a == end));
        let now = if goes_on { None } else { Some(self.now()) };
        if !self.swap(a, b, is) { return }
        (self.new, self.run) = (true, run.then_some((puts, a + is.len())));
        self.back.clear();
        if let Some(now) = now {
            if self.past.iter().map(|p| p.0.len()).sum::<usize>() > KEPT { self.past.clear() }
            self.past.add(now);
        }
    }
    /// The cursor stands here, after what was written; even inside of a sign: the rest of it may be still to come.
    fn stand(&mut self, i: usize) { (self.from, self.at) = (i, i) }
    /// These letters instead of what is selected; the cursor stands after them.
    pub fn put(&mut self, t: &str) {
        let (clean, (a, b)) = (clean(t), self.picked());
        self.change(a, b, &clean);
        self.stand(a + clean.len());
    }
    /// The app has this text now, and nobody wrote that here: another device, or the app itself. The cursor stays at its
    /// letter. What could be gone back to was another text.
    pub fn be(&mut self, t: &str) { if self.amend(t) { self.past.clear(); self.back.clear() } }
    /// What the app made of what it was just told: that is gone back from together.
    pub fn amend(&mut self, t: &str) -> bool {
        let Some((a, b, is)) = self.other(t) else { return false };
        let ok = self.swap(a, b, is);
        // it did not take it
        if self.past.last().is_some_and(|p| p.0 == self.text) { self.past.pop(); self.run = None }
        ok
    }
    /// Where the text differs from `t`, and what `t` has there: from, to, instead.
    fn other<'t>(&self, t: &'t str) -> Option<(usize, usize, &'t str)> {
        let have = self.text.as_str();
        if have == t { return None }
        let head: usize = have.chars().zip(t.chars()).take_while(|(a, b)| a == b).map(|(c, _)| c.len_utf8()).sum();
        let (x, y) = (have.get(head..).unwrap_or(""), t.get(head..).unwrap_or(""));
        let tail: usize = x.chars().rev().zip(y.chars().rev()).take_while(|(a, b)| a == b).map(|(c, _)| c.len_utf8()).sum();
        Some((head, have.len() - tail, y.get(..y.len() - tail)?))
    }
    pub fn pick(&mut self, from: usize, at: usize) { (self.from, self.at, self.run) = (down(&self.text, from), down(&self.text, at), None); }
    /// As the system's keyboard has it, in its units. It may stand inside of what is one sign to a person, and may be wrong
    /// about where the text ends.
    pub fn told(&mut self, t: &str, [from, at, a, b]: [usize; 4]) {
        if let Some((a, b, is)) = self.other(&clean(t)) { self.change(a, b, is) }
        // of what Windows puts at the end of a line only one is left, and it has counted both
        let gone = |n| t.get(..byte(t, n)).map_or(0, |t| t.bytes().zip(t.bytes().skip(1)).filter(|two| *two == (b'\r', b'\n')).count());
        let [from, at, a, b] = [from, at, a, b].map(|n| byte(&self.text, n - gone(n)));
        (self.from, self.at, self.comp) = (from, at, (a.min(b), a.max(b)));
    }
    /// In units, as `told` takes them.
    pub fn tells(&self) -> [usize; 4] { [self.from, self.at, self.comp.0, self.comp.1].map(|i| self.text.get(..i).map_or(0, units)) }
    /// Where `g` leads from the cursor; the lines of a screen are not known here.
    pub fn to(&self, g: Go) -> usize {
        let (t, i) = (self.text.as_str(), self.at);
        match g {
            Go::Back => prev(t, i),
            Go::On => next(t, i),
            Go::WordBack => run(t, run(t, i, true, |c| !wordy(c)), true, wordy),
            Go::WordOn => run(t, run(t, i, false, wordy), false, |c| !wordy(c)),
            Go::Top => 0,
            Go::Bottom => t.len(),
            Go::Home | Go::End | Go::Lines(_) | Go::Pages(_) => i,
        }
    }
    /// Erases what is selected, or else up to `to`.
    pub fn erase(&mut self, to: usize) {
        let (a, b) = if self.from != self.at { self.picked() } else { (self.at.min(to), self.at.max(to)) };
        if a < b { self.change(a, b, ""); self.stand(a) }
    }
    /// Goes back to what it was before the last change, or forward again.
    pub fn step(&mut self, back: bool) {
        let now = self.now();
        let (from, to) = if back { (&mut self.past, &mut self.back) } else { (&mut self.back, &mut self.past) };
        let Some((t, a, b)) = from.pop() else { return };
        to.add(now);
        (self.text, self.from, self.at, self.comp, self.run, self.new) = (t, a, b, (0, 0), None, true);
        self.flow(0)
    }
}
#[test] fn a_run_goes_from_sign_to_sign() {
    let slow = |t: &str, mut i: usize, back: bool, is: fn(char) -> bool| loop {
        let to = if back { prev(t, i) } else { next(t, i) };
        if to == i || !t[i.min(to)..].starts_with(is) { return i }
        i = to
    };
    for n in 0..8usize.pow(6) {
        let t: String = (0..6).map(|d| ['a', ' ', '\n', '\u{301}', '\u{200d}', '\u{1f1e6}', '\u{1f3fb}', '\u{e000}'][n >> (3 * d) & 7]).filter(|c| *c != '\u{e000}').collect();
        for i in (0..=t.len()).filter(|i| between(&t, *i)) { for back in [false, true] { for is in [wordy as fn(char) -> bool, |c| c != '\n'] {
            assert_eq!(run(&t, i, back, is), slow(&t, i, back, is), "{t:?} from {i}, back: {back}")
        } } }
    }
}
