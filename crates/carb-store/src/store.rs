//! The engine: every row in memory, a list of what is still to be written, and lists kept in order.
use crate::{List, wire::{self, Fact, Facts, Frame, Val}, xxh::xxh64};
use alloc::vec::Vec;
use carb::{Grow, Job, gather, order, put_in, take_out};

/// Why what the person does now will not be there next time. The screen must say so.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Trouble {
    /// The last writing failed (no room, most likely). The store tries again by itself, with everything it has.
    Write,
    /// The file is there and cannot be read. It is left as it is.
    Read,
    /// A newer version of the app wrote the file. It is left as it is.
    Newer,
}
/// The table of the store itself. Row 0, tag 1: the number of this device. It stays on the device.
const OWN: u8 = 0;
const DEVICE: u8 = 1;
/// The file may be twice as long as it was when nothing in it was old, and this much more; then it is written anew.
const SLACK: usize = 1 << 16;
/// Damage takes one frame, not the store.
const FRAME: usize = 1 << 14;
/// Two words of a key, then the row.
type Entry = [u64; 3];

/// A row: all that is known of it.
struct Line { table: u8, row: u64, cells: Vec<u8> }
impl Line { fn fact(&self) -> Fact<'_> { Fact { table: self.table, row: self.row, cells: &self.cells } } }

/// Everything the app keeps. It reads and writes here at once; the shell carries the bytes to the disk elsewhere, and
/// what one update has changed gets there as a whole or not at all.
pub struct Store {
    kept: &'static [List], clock: fn() -> u64, /** by the time they were born, whatever their table: a new one comes to the end */ rows: Vec<Line>, lists: Vec<Vec<Entry>>,
    /** facts the shell has not taken yet */ out: Vec<u8>,
    /** the greatest stamp seen, without the device */ tick: u64, device: u64,
    /** bytes in the file */ file: usize, /** and when nothing in it was old */ least: usize,
    /** the file must be written anew */ whole: bool, /** the shell writes */ busy: bool, trouble: Option<Trouble>, /** when it began, in milliseconds */ since: u64,
}
impl Store {
    /// `saved`: the file, empty if there is none yet, `None` if it cannot be read. `clock`: milliseconds since 1970.
    pub fn open(kept: &'static [List], saved: Option<&[u8]>, clock: fn() -> u64) -> Store {
        let mut s = Store { kept, clock, rows: Vec::new(), lists: Vec::new(), out: Vec::new(), tick: 0, device: 0, file: 0, least: 0,
            whole: false, busy: false, trouble: saved.is_none().then_some(Trouble::Read), since: 0 };
        let b = saved.unwrap_or(&[]);
        s.whole = !s.read(b) || b.is_empty();
        s.file = b.len();
        s.least = s.rows.iter().map(|r| said(r.fact()).len() + 11).sum();
        for l in kept {
            let mut all = gather(s.facts(l.table).filter_map(|f| entry(l, f)));
            order(&mut all, |e| *e);
            s.lists.add(all);
        }
        match s.fact(OWN, 0).map(|f| f.cell(DEVICE)) {
            Some(Val::Int(n)) => s.device = n & 4095,
            _ => { s.device = xxh64(&clock().to_le_bytes(), 0) & 4095; { let n = s.device; s.cell(OWN, 0, DEVICE, Val::Int(n)) } }
        }
        s
    }
    /// Takes over every frame that is whole; `false`: something was not.
    fn read(&mut self, mut b: &[u8]) -> bool {
        // a file made for it has a frame of all the rest at every step: the sum of one is counted over and over only so long
        let (mut clean, mut left) = (true, b.len().saturating_mul(16));
        while !b.is_empty() {
            match wire::frame(b, &mut left) {
                Some((Frame::Facts(f), rest)) => { for f in Facts(f) { self.apply(f); } b = rest }
                Some((Frame::Newer, rest)) => { self.trouble = Some(Trouble::Newer); b = rest }
                // an end that never got to the disk, or damage: on from the next place that is a frame
                None => { clean = false; b = b.get(1..).unwrap_or(&[]) }
            }
        }
        clean
    }
    /// The one way into memory, for the app, the file and other devices. `false`: it was known.
    fn apply(&mut self, f: Fact<'_>) -> bool {
        self.tick = f.iter().fold(self.tick, |t, c| t.max(c.stamp >> 12));
        let at = self.find(f.table, f.row);
        let old = Fact { cells: at.ok().and_then(|i| self.rows.get(i)).map_or(&[], |r| &r.cells), ..f };
        let mut cells = Vec::new();
        if !wire::merge(f.row, old.cells, f.cells, &mut cells) { return false }
        for (l, v) in self.kept.iter().zip(&mut self.lists).filter(|l| l.0.table == f.table) {
            let (was, is) = (entry(l, old), entry(l, Fact { cells: &cells, ..f }));
            if was == is { continue }
            if let Some(i) = was.and_then(|e| v.binary_search(&e).ok()) { take_out(v, i) }
            if let Some(e) = is && let Err(i) = v.binary_search(&e) { put_in(v, i, e) }
        }
        match at { Ok(i) => if let Some(r) = self.rows.get_mut(i) { r.cells = cells }, Err(i) => put_in(&mut self.rows, i, Line { table: f.table, row: f.row, cells }) }
        true
    }

    // ---- what the app writes, see `table` for the words it uses ----------------------------------------------------------
    /// Greater than every stamp seen, whatever the clock of the device says: even one past the year 2109 leaves room to count.
    pub(crate) fn stamp(&mut self) -> u64 {
        self.tick = (self.tick + 1).max((self.clock)().min((1 << 42) - (1 << 32)) << 10);
        self.tick << 12 | self.device
    }
    /// What the app says, and the disk is to know.
    pub(crate) fn says(&mut self, f: Fact<'_>) { if self.apply(f) { wire::put_fact(&mut self.out, f) } }
    pub(crate) fn cell(&mut self, table: u8, row: u64, tag: u8, v: Val<'_>) {
        if self.fact(table, row).map_or(Val::Null, |f| f.cell(tag)) == v { return }
        let (stamp, mut cells) = (self.stamp(), Vec::new());
        wire::put_cell(&mut cells, row, tag, stamp, v);
        self.says(Fact { table, row, cells: &cells })
    }
    /// Every cell again under a new stamp: the file, or another device, may know only that the row is gone.
    pub(crate) fn revive(&mut self, table: u8, row: u64) -> bool {
        let (stamp, mut cells) = (self.stamp(), Vec::new());
        let Some(f) = self.fact(table, row).filter(|f| f.dead() && f.iter().nth(1).is_some()) else { return false };
        for c in f.iter() { wire::put_cell(&mut cells, row, c.tag, stamp, if c.tag == wire::DEAD { Val::Null } else { c.val }) }
        self.says(Fact { table, row, cells: &cells });
        true
    }

    // ---- what the app reads ------------------------------------------------------------------------------------------------
    fn find(&self, table: u8, row: u64) -> Result<usize, usize> { self.rows.binary_search_by_key(&(row, table), |r| (r.row, r.table)) }
    pub(crate) fn fact(&self, table: u8, row: u64) -> Option<Fact<'_>> { self.rows.get(self.find(table, row).ok()?).map(Line::fact) }
    /// All rows of a table as they are, the deleted ones too.
    pub fn facts(&self, table: u8) -> impl Iterator<Item = Fact<'_>> { self.rows.iter().filter(move |r| r.table == table).map(Line::fact) }
    pub(crate) fn list(&self, at: usize) -> &[Entry] { self.lists.get(at).map_or(&[], |v| v) }
    /// The screen asks this and says it; `carb_laws::keeps` looks whether it does.
    pub fn trouble(&self) -> Option<Trouble> { self.trouble }
    /// Milliseconds since 1970, by the clock of the machine.
    pub fn now(&self) -> u64 { (self.clock)() }

    // ---- the shell's side ----------------------------------------------------------------------------------------------------
    /// What is to be written now. One at a time: the next is given out after `saved`, and it has all that came meanwhile.
    pub fn job(&mut self) -> Option<Job> {
        match self.trouble {
            _ if self.busy || !self.whole && self.out.is_empty() => return None,
            Some(Trouble::Read | Trouble::Newer) => return None,
            // the difference is huge when the clock was set back, and that is right
            Some(Trouble::Write) if (self.clock)().wrapping_sub(self.since) < 1000 => return None,
            _ => {}
        }
        let whole = self.whole || self.file + self.out.len() > 2 * self.least + SLACK;
        let mut bytes = Vec::new();
        let done = if whole { self.everything(&mut bytes) } else { let at = wire::open(&mut bytes); bytes.add(&self.out[..]); wire::close(&mut bytes, at) };
        if !done { (self.whole, self.trouble, self.since) = (true, Some(Trouble::Write), (self.clock)()); return None }
        if whole { self.lets_go() }
        self.grows(whole, bytes.len());
        self.out.clear();
        (self.whole, self.busy) = (false, true);
        Some(Job { whole, bytes })
    }
    /// What the file no longer has of deleted rows, but the last of them: that one the person may still want back.
    fn lets_go(&mut self) {
        let when = |r: &Line| r.fact().iter().next().filter(|_| r.fact().dead()).map(|c| c.stamp);
        let last = self.rows.iter().filter_map(when).max();
        for r in &mut self.rows { if when(r).is_some_and(|w| Some(w) != last) { r.cells = carb::gather(said(r.fact()).iter().copied()) } }
    }
    fn grows(&mut self, whole: bool, by: usize) { if whole { (self.file, self.least) = (by, by) } else { self.file += by } }
    fn everything(&self, to: &mut Vec<u8>) -> bool {
        let mut rows = self.rows.iter();
        loop {
            let head = wire::open(to);
            while to.len() - head < FRAME && let Some(r) = rows.next() { wire::put_fact(to, Fact { cells: said(r.fact()), ..r.fact() }) }
            if !wire::close(to, head) { return false }
            if rows.len() == 0 { return true }
        }
    }
    /// How the last job ended. After a failure nobody knows what the file holds, so everything is written anew.
    pub fn saved(&mut self, ok: bool) {
        self.busy = false;
        if ok { self.trouble = None } else { (self.trouble, self.whole, self.since) = (Some(Trouble::Write), true, (self.clock)()) }
    }
    /// Another window of the same app has written `job`.
    pub fn heard(&mut self, job: &Job) {
        self.read(&job.bytes);
        self.grows(job.whole, job.bytes.len())
    }
}
/// What the file says of a row. Of a deleted one only that it is: another device may still send an older cell of it.
fn said(f: Fact<'_>) -> &[u8] { f.iter().next().filter(|_| f.dead()).map_or(f.cells, |c| c.raw) }
fn entry(l: &List, f: Fact<'_>) -> Option<Entry> {
    if f.dead() { return None }
    let [a, b] = (l.key)(f)?;
    Some([a, b, f.row])
}
