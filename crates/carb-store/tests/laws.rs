//! What must hold for whatever an app keeps. No file is stored here: random histories are played, and every way they can
//! be cut short is tried.
//! 1. Killed or without power at any step, the store opens with what was last acknowledged, or with the job that was cut.
//! 2. After a failed writing nothing is lost: the store says so and writes everything anew by itself.
//! 3. Damage takes the frames it hit and no other. Nothing that was never written appears.
//! 4. Devices that know the same facts show the same, whatever came first, late or twice, and however wrong their clocks.
//! 5. A list is what one would get by asking every row.
//! 6. A file that cannot be read, or is of a newer version, stays as it is.
//! 7. The file does not grow with the number of changes, and no file takes long to read.
//! 8. One job at a time goes from thread to thread, and how it ended is said once.
use carb::Job;
use carb_store::{Files, Id, Keep, Slot, Store, Text, Trouble, wire::{Cells, Val}, work};
use std::{cell::Cell, collections::{BTreeMap, BTreeSet}};

carb_store::keep! { Kept;
    table Task, NewTask = 1 { title: Text = 1, day: u32 = 2, time: Option<u16> = 3, done: bool = 4 }
    table Note, NewNote = 2 { text: Text = 1, of: Id<Task> = 2, sum: i64 = 3 }
    single Settings = 3 { dark: Option<bool> = 1, size: u32 = 2 }
    list ALL: Task = |t| Some([t.get(Task::day).into(), t.get(Task::time).map_or(0, |m| m as u64 + 1)]);
    list OPEN: Task = |t| (!t.get(Task::done)).then(|| [t.get(Task::day).into(), 0]);
}
thread_local! { static NOW: Cell<u64> = const { Cell::new(1_800_000_000_000) } }
fn now() -> u64 { NOW.get() }
fn open(b: &[u8]) -> Store { Store::open(Kept::LISTS, Some(b), now) }
struct Rng(u64);
impl Rng {
    fn new(seed: u64) -> Rng { Rng(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1) }
    fn below(&mut self, n: usize) -> usize { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; ((self.0 >> 11) % n.max(1) as u64) as usize }
}
type Known = BTreeMap<(u8, u64), Vec<(u8, u64, String)>>;
/// Every cell with its stamp; of a deleted row only that it is deleted, as in the file.
fn known(s: &Store) -> Known {
    (0..4).flat_map(|t| s.facts(t)).map(|f| {
        let dead = f.dead();
        ((f.table, f.row), Cells { row: f.row, rest: f.cells }.filter(|c| !dead || c.tag == 0).map(|c| (c.tag, c.stamp, format!("{:?}", c.val))).collect())
    }).collect()
}
fn ids(s: &Store, table: u8) -> Vec<u64> { s.facts(table).map(|f| f.row).collect() }
/// What a person might do in one go.
fn update(s: &mut Store, r: &mut Rng) {
    for _ in 0..1 + r.below(3) {
        NOW.set(NOW.get() + r.below(3) as u64);
        let (tasks, notes) = (ids(s, 1), ids(s, 2));
        let task = Id::<Task>::new(*tasks.get(r.below(tasks.len())).unwrap_or(&5));
        let words = "купить хлеб, ".repeat(r.below(6));
        match r.below(12) {
            0..=2 => { s.add(NewTask { title: &words, day: r.below(9) as u32, time: (r.below(2) == 0).then(|| r.below(1440) as u16), done: r.below(3) == 0 }); }
            3 => { s.add(NewNote { text: &words.repeat(r.below(30)), of: task, sum: -(r.below(500) as i64) }); }
            4 => { s.put(task, Task::done, r.below(2) == 0); }
            5 => { s.put(task, Task::day, r.below(9) as u32); }
            6 => { s.put(task, Task::title, &words); }
            7 => { s.delete(task); }
            8 => { s.restore(task); }
            9 => { if let Some(n) = notes.get(r.below(notes.len())) { s.put(Id::<Note>::new(*n), Note::text, &words); } }
            10 => s.set(Settings::dark, [None, Some(true), Some(false)][r.below(3)]),
            _ => s.set(Settings::size, r.below(40) as u32),
        }
    }
}

/// A disk with files as a system has them: what was written is seen at once, and is on the disk only after `sync`, sector
/// by sector and in any order; a name likewise. Call number `cut` does not come back.
#[derive(Clone, Default)]
struct Disk { main: usize, old_main: usize, files: Vec<File>, spare: bool, calls: usize, cut: Option<usize>, part: usize }
#[derive(Clone, Default)]
struct File { seen: Vec<u8>, sure: Vec<u8> }
impl Disk {
    fn new() -> Disk { Disk { files: vec![File::default()], cut: None, ..Disk::default() } }
    fn ends(&mut self) -> bool { self.calls += 1; self.cut == Some(self.calls) }
    fn at(&mut self) -> &mut File { let i = if self.spare { self.files.len() - 1 } else { self.main }; &mut self.files[i] }
    /// What is read after the process was killed.
    fn killed(&self) -> Vec<u8> { self.files[self.main].seen.clone() }
    /// What is read after the power was gone.
    fn dark(&self, r: &mut Rng) -> Vec<u8> {
        let f = &self.files[if r.below(2) == 0 { self.main } else { self.old_main }];
        let mut b = f.sure.clone();
        b.resize(f.sure.len() + r.below(f.seen.len() - f.sure.len() + 1), 0);
        if r.below(3) == 0 { b.resize(f.seen.len(), 0) }
        // a sector is there, or is not yet; one that already held something sure keeps it
        for at in (0..b.len()).step_by(512) {
            if r.below(3) == 0 { continue }
            let to = (at + 512).min(b.len());
            b[at..to].copy_from_slice(&f.seen[at..to]);
        }
        b
    }
}
impl Files for Disk {
    fn open(&mut self, spare: bool) -> bool {
        if self.ends() { return false }
        self.spare = spare;
        if spare { self.files.push(File::default()) }
        true
    }
    fn write(&mut self, b: &[u8]) -> bool {
        let n = if self.ends() { self.part % (b.len() + 1) } else { b.len() };
        self.at().seen.extend_from_slice(&b[..n]);
        n == b.len()
    }
    fn sync(&mut self) -> bool { if self.ends() { return false } let f = self.at(); f.sure = f.seen.clone(); true }
    fn rename(&mut self) -> bool { if self.ends() { return false } self.main = self.files.len() - 1; self.spare = false; true }
    fn sync_names(&mut self) -> bool { if self.ends() { return false } self.old_main = self.main; true }
}
fn on_all(seeds: u64, f: impl Fn(u64) -> usize + Sync) -> usize {
    let (n, f) = (std::thread::available_parallelism().map_or(4, |n| n.get()) as u64, &f);
    std::thread::scope(|s| (0..n).map(|t| s.spawn(move || (1..=seeds).filter(|i| i % n == t).map(f).sum::<usize>())).collect::<Vec<_>>().into_iter().map(|t| t.join().expect("a law is broken")).sum())
}

#[test]
fn whatever_ends_it_nothing_acknowledged_is_lost() {
    let opened = on_all(64, |seed| {
        let mut r = Rng::new(seed);
        let (mut s, mut disk, mut n) = (open(&[]), Disk::new(), 0);
        let mut sure = Known::new();
        for step in 0..40 {
            update(&mut s, &mut r);
            let Some(j) = s.job() else { continue };
            let all = known(&s);
            for cut in 1..=6 {
                let mut d = Disk { cut: Some(cut), calls: 0, part: r.below(1 << 20), ..disk.clone() };
                let whole = work(&mut d, &j);
                let lost: Vec<Vec<u8>> = std::iter::once(d.killed()).chain((0..6).map(|_| d.dark(&mut r))).collect();
                for b in lost {
                    n += 1;
                    let mut again = open(&b);
                    // an empty disk gets a number for the device; that is not something the person did
                    let have = known(&again);
                    let nothing = sure.is_empty() && have.keys().eq([&(0, 0)]);
                    let ok = have == all || !whole && (have == sure || nothing);
                    assert!(ok, "store law 1: seed {seed} step {step} cut at call {cut} (all of it written: {whole})");
                    // and on from there
                    update(&mut again, &mut r);
                    let mut d = Disk::new();
                    d.files[0] = File { seen: b.clone(), sure: b };
                    while let Some(j) = again.job() { assert!(work(&mut d, &j)); again.saved(true) }
                    assert!(known(&open(&d.killed())) == known(&again), "store law 1: seed {seed} step {step}: what came after the cut is lost");
                }
            }
            assert!(work(&mut disk, &j));
            s.saved(true);
            sure = all;
        }
        n
    });
    println!("{opened} ends");
    assert!(opened > 50_000);
}
#[test]
fn a_failed_writing_heals() {
    let failed = on_all(200, |seed| {
        let mut r = Rng::new(seed);
        let (mut s, mut disk, mut n) = (open(&[]), Disk::new(), 0);
        for _ in 0..60 {
            update(&mut s, &mut r);
            NOW.set(NOW.get() + 700);
            (disk.calls, disk.cut, disk.part) = (0, (r.below(3) == 0).then(|| 1 + r.below(5)), r.below(1 << 20));
            let Some(j) = s.job() else { continue };
            let ok = work(&mut disk, &j);
            s.saved(ok);
            assert_eq!(s.trouble().is_none(), ok, "store law 2: the store must say it");
            assert!(ok || s.job().is_none(), "store law 2: no storm of attempts");
            n += !ok as usize;
        }
        disk.cut = None;
        NOW.set(NOW.get() + 2000);
        while let Some(j) = s.job() { s.saved(work(&mut disk, &j)) }
        assert!(s.trouble().is_none() && known(&open(&disk.killed())) == known(&s), "store law 2: seed {seed}");
        n
    });
    assert!(failed > 1000, "store law 2 had no case: {failed}");
}
/// The frames of `file` that are in `b` as they were.
fn whole_frames(file: &[u8], b: &[u8]) -> Vec<u8> {
    let (mut left, mut spared) = (file, Vec::new());
    while let Some((_, rest)) = carb_store::wire::frame(left, &mut usize::MAX.clone()) {
        let at = file.len() - left.len()..file.len() - rest.len();
        if b.get(at.clone()) == Some(&file[at.clone()]) { spared.extend_from_slice(&file[at]) }
        left = rest;
    }
    spared
}
#[test]
fn damage_takes_what_it_hit() {
    let hurt = on_all(100, |seed| {
        let mut r = Rng::new(seed);
        let (mut s, mut file, mut ever, mut n) = (open(&[]), Vec::new(), BTreeSet::new(), 0);
        for _ in 0..60 {
            update(&mut s, &mut r);
            for f in (0..4).flat_map(|t| s.facts(t)) { for c in (Cells { row: f.row, rest: f.cells }) { ever.insert((f.table, f.row, c.tag, c.stamp, format!("{:?}", c.val))); } }
            if let Some(j) = s.job() { if j.whole { file.clear() } file.extend_from_slice(&j.bytes); s.saved(true) }
        }
        let all = known(&s);
        for _ in 0..40 {
            let mut b = file.clone();
            // every eighth time the head of a frame, where a wrong bit would mean most
            let at = if r.below(8) == 0 { r.below(16) } else { r.below(b.len()) };
            match r.below(3) { 0 => b[at] ^= 1 << r.below(8), 1 => { let to = (at + 512).min(b.len()); b[at..to].fill(0) } _ => { b.truncate(at); } }
            let mut s = open(&b);
            for ((table, row), cells) in known(&s) {
                if table == 0 { continue }
                for (tag, stamp, val) in cells { assert!(ever.contains(&(table, row, tag, stamp, val)), "store law 3: a value nobody wrote, seed {seed}") }
            }
            let mut spared = known(&open(&whole_frames(&file, &b)));
            spared.remove(&(0, 0));
            assert!(known(&s).iter().filter(|(k, _)| k.0 != 0).eq(spared.iter()), "store law 3: damage has taken more than it hit, seed {seed}");
            assert!(s.trouble().is_none(), "store law 3: damage is taken for something else, seed {seed}");
            n += (known(&s) != all) as usize;
            let j = s.job();
            assert!(b == file || b.is_empty() || j.as_ref().is_none_or(|j| j.whole), "store law 3: a damaged file is written anew");
            if let Some(j) = j { assert!(known(&open(&j.bytes)) == known(&s)) }
        }
        n
    });
    assert!(hurt > 1000, "store law 3 had no case: {hurt}");
}
#[test]
fn devices_agree() {
    on_all(200, |seed| {
        let mut r = Rng::new(seed);
        let mut all: Vec<Store> = Vec::new();
        for i in 0..3 { NOW.set(1_800_000_000_000 + i * 977); all.push(open(&[])) }
        // the third one says 2001, the second a day ahead
        let mut clocks = [1_800_000_000_000, 1_800_086_400_000, 1_000_000_000_000];
        // or all of them have the very same time, and only they themselves can tell what comes from whom
        if seed % 2 == 0 { clocks = [clocks[0]; 3] }
        let mut sent: Vec<Job> = Vec::new();
        for _ in 0..90 {
            let i = r.below(3);
            NOW.set(clocks[i] + sent.len() as u64 / 3);
            update(&mut all[i], &mut r);
            if let Some(j) = all[i].job() { all[i].saved(true); sent.push(j) }
            if let Some(j) = sent.get(r.below(sent.len())) { all[r.below(3)].heard(j) }
        }
        let mut order: Vec<usize> = (0..sent.len()).chain(0..sent.len() / 3).collect();
        for s in &mut all {
            for i in (1..order.len()).rev() { order.swap(i, r.below(i + 1)) }
            for i in &order { s.heard(&sent[*i]) }
        }
        let known: Vec<Known> = all.iter().map(|s| { let mut k = known(s); k.remove(&(0, 0)); k }).collect();
        assert!(known[0] == known[1] && known[1] == known[2], "store law 4: seed {seed}");
        1
    });
}
/// They agree on less than all if what is new on two of them has one name.
#[test]
fn what_two_devices_make_at_once_is_two() {
    let [mut a, mut b] = [0, 977].map(|t| { NOW.set(1_800_000_000_000 + t); open(&[]) });
    NOW.set(1_900_000_000_000);
    let [x, y] = [(&mut a, "a"), (&mut b, "b")].map(|(s, title)| { s.add(NewTask { title, day: 1, time: None, done: false }); s.job().unwrap() });
    a.heard(&y);
    b.heard(&x);
    for s in [&a, &b] {
        let mut has: Vec<_> = ids(s, 1).into_iter().filter_map(|i| s.get(Id::<Task>::new(i))).map(|t| t.get(Task::title)).collect();
        has.sort();
        assert_eq!(has, ["a", "b"], "store law 4: two devices have made something at once");
    }
}
#[test]
fn a_list_is_what_the_rows_say() {
    let seen = on_all(100, |seed| {
        let mut r = Rng::new(seed);
        let (mut s, mut n) = (open(&[]), 0);
        for _ in 0..80 {
            update(&mut s, &mut r);
            if r.below(9) == 0 { let mut b = Vec::new(); while let Some(j) = s.job() { if j.whole { b.clear() } b.extend(j.bytes); s.saved(true) } if r.below(2) == 0 && !b.is_empty() { let o = open(&b); if known(&o) == known(&s) { s = o } } }
            for (l, every) in [(ALL, true), (OPEN, false)] {
                let mut want: Vec<_> = ids(&s, 1).into_iter().filter_map(|i| s.get(Id::<Task>::new(i))).filter(|t| every || !t.get(Task::done))
                    .map(|t| (t.get(Task::day), if every { t.get(Task::time).map_or(0, |m| m + 1) } else { 0 }, t.id().raw())).collect();
                want.sort();
                let have: Vec<u64> = (0..s.count(l)).filter_map(|i| s.nth(l, i)).map(Id::raw).collect();
                assert_eq!(have, want.iter().map(|w| w.2).collect::<Vec<_>>(), "store law 5: seed {seed}");
                n += have.len();
            }
        }
        n
    });
    assert!(seen > 1000);
}
#[test]
fn what_is_not_ours_to_write_stays() {
    let mut s = open(&[]);
    s.add(NewTask { title: "a", day: 1, time: None, done: false });
    let file = s.job().expect("a new file").bytes;
    // of version 2, with whatever inside and the right sum
    let mut newer = b"crb2\x05\0\0\0".to_vec();
    newer.extend(carb_store::wire::sum(b"other", b'2').to_le_bytes());
    newer.extend(b"other");
    for (b, why) in [(None, Trouble::Read), (Some(&newer[..]), Trouble::Newer), (Some(&[&file[..], &newer].concat()[..]), Trouble::Newer)] {
        let mut s = Store::open(Kept::LISTS, b, now);
        s.add(NewTask { title: "b", day: 1, time: None, done: false });
        NOW.set(NOW.get() + 5000);
        assert!(s.job().is_none() && s.trouble() == Some(why), "store law 6");
    }
}
#[test]
fn the_file_stays_small() {
    // the app runs on, or is ended and opened anew after so many changes
    for lives in [u32::MAX, 3000, 50] {
        let mut s = open(&[]);
        let id = s.add(NewTask { title: "a", day: 1, time: None, done: false });
        let (mut file, mut most) = (Vec::new(), 0);
        for i in 0..20_000 {
            NOW.set(NOW.get() + 1000);
            s.put(id, Task::day, i);
            while let Some(j) = s.job() { if j.whole { file.clear() } file.extend_from_slice(&j.bytes); s.saved(true) }
            most = most.max(file.len());
            if i % lives == lives - 1 { s = open(&file) }
        }
        assert!(most < 70_000 && s.get(id).is_some_and(|t| t.get(Task::day) == 19_999), "store law 7: opened anew after {lives} changes, the file grows to {most} B");
        assert!(matches!(s.facts(1).next().map(|f| f.cell(2)), Some(Val::Int(19_999))));
    }
}
/// A number of every kind comes back from the disk as it was, and the small ones that are most are short there.
#[test]
fn a_number_comes_back() {
    let mut s = open(&[]);
    let of = s.add(NewTask { title: "", day: u32::MAX, time: Some(u16::MAX), done: true });
    let all = [0, 1, -1, 63, -64, 64, i64::MAX, i64::MIN, i64::MIN + 1];
    let ids = all.map(|sum| s.add(NewNote { text: "", of, sum }));
    let j = s.job().expect("something to write");
    let s = open(&j.bytes);
    assert_eq!(ids.map(|id| s.get(id).map(|n| n.get(Note::sum))), all.map(Some));
    assert_eq!(s.get(of).map(|t| (t.get(Task::day), t.get(Task::time), t.get(Task::done))), Some((u32::MAX, Some(u16::MAX), true)));
}
/// What was deleted is gone from the memory too, and the last of it can be had back.
#[test]
fn what_is_deleted_is_let_go() {
    let mut s = open(&[]);
    let words = "купить хлеб, ".repeat(40);
    let holds = |s: &Store| s.facts(1).map(|f| f.cells.len()).sum::<usize>();
    for i in 0..1_000 {
        NOW.set(NOW.get() + 1000);
        let id = s.add(NewTask { title: &words, day: 1, time: None, done: false });
        assert!(s.delete(id));
        while s.job().is_some() { s.saved(true) }
        assert!(holds(&s) < 200_000, "store law 7: {} B in memory after {i} are deleted", holds(&s));
        if i % 100 == 0 { assert!(s.restore(id) && s.get(id).is_some_and(|t| t.get(Task::title) == words) && s.delete(id), "the last one comes back") }
    }
}
/// Many rows of one table after many of another, as years of use or something brought from elsewhere leave them.
#[test]
fn many_rows_take_no_long() {
    // as fast as the machine is, and as busy: beside as many rows of one table alone
    let takes = |notes: i64| {
        let (mut s, of, from) = (open(&[]), Id::new(1), std::time::Instant::now());
        for i in 0..60_000 {
            NOW.set(NOW.get() + 1);
            if i < notes { s.add(NewNote { text: "a", of, sum: 1 }); } else { s.add(NewTask { title: "a", day: i as _, time: None, done: false }); }
        }
        let mut b = Vec::new();
        while let Some(j) = s.job() { b.extend(j.bytes); s.saved(true) }
        let s = open(&b);
        assert_eq!((s.facts(1).count() as i64, s.facts(2).count() as i64), (60_000 - notes, notes));
        from.elapsed()
    };
    let least = |notes| (0..3).map(|_| takes(notes)).min().unwrap();
    let (one, two) = (least(0), least(30_000));
    assert!(two < one * 8, "store law 7: 60 000 rows of two tables take {two:?}, and of one {one:?}");
}
#[test]
fn no_file_takes_long() {
    // at every step the head of a frame that has all the rest inside
    let mut b = Vec::new();
    while b.len() < 1 << 22 { b.extend(b"crb1"); b.extend(((1u32 << 22) - b.len() as u32).saturating_sub(1 << 10).to_le_bytes()); }
    let from = std::time::Instant::now();
    let s = open(&b);
    assert!(from.elapsed().as_secs() < 10, "store law 7: a file of 4 MB is read for {:?}", from.elapsed());
    assert!(ids(&s, 1).is_empty() && s.trouble().is_none());
}
#[test]
fn a_clock_may_say_anything() {
    let was = NOW.get();
    for year in [1 << 42, (1 << 52) + 5, u64::MAX] {
        NOW.set(year);
        let mut s = open(&[]);
        let id = s.add(NewTask { title: "a", day: 0, time: None, done: false });
        for i in 1..3000 { s.put(id, Task::day, i); assert_eq!(s.get(id).map(|t| t.get(Task::day)), Some(i), "store law 4: a change is lost, the clock says {year}") }
    }
    NOW.set(was);
}
/// The battery was empty and the phone believes that it is 1970, or the person has set the clock back: whoever comes to the file later has
/// the last word all the same.
#[test]
fn the_last_word_wins_though_the_clock_goes_back() {
    let was = NOW.get();
    let mut s = open(&[]);
    let id = s.add(NewTask { title: "a", day: 0, time: None, done: false });
    let mut file = Vec::new();
    for (i, back) in [0, 1000, 86_400_000, was - 5, was].into_iter().enumerate() {
        NOW.set(was - back);
        let day = i as u32 + 1;
        s.put(id, Task::day, day);
        while let Some(j) = s.job() { if j.whole { file.clear() } file.extend_from_slice(&j.bytes); s.saved(true) }
        s = open(&file);
        assert_eq!(s.get(id).map(|t| t.get(Task::day)), Some(day), "store law 4: the clock was set back by {back} ms, and what was changed then is lost");
    }
    NOW.set(was);
}
#[test]
fn one_job_at_a_time_goes_to_another_thread() {
    static SLOT: Slot<&str> = Slot::new();
    struct Count<'a>(&'a mut Vec<u8>);
    impl Files for Count<'_> {
        fn open(&mut self, _: bool) -> bool { true }
        fn write(&mut self, b: &[u8]) -> bool { self.0.extend_from_slice(b); b[0] % 5 != 0 }
        fn sync(&mut self) -> bool { true }
        fn rename(&mut self) -> bool { true }
        fn sync_names(&mut self) -> bool { true }
    }
    let job = |n: u8| Job { whole: false, bytes: vec![n] };
    assert!(!SLOT.offer(job(1)) && SLOT.place().is_none(), "store law 8: nobody has said where");
    SLOT.at("here");
    SLOT.at("there");
    assert!(SLOT.place() == Some(&"here") && SLOT.offer(job(1)) && !SLOT.offer(job(2)) && SLOT.ended().is_none(), "store law 8: the second job came before the first one's end");
    assert!(SLOT.save(Count(&mut Vec::new())) && !SLOT.free() && !SLOT.offer(job(2)), "store law 8: the end of the first job is lost");
    assert!(SLOT.ended() == Some(true) && SLOT.ended().is_none() && SLOT.free(), "store law 8: said twice");
    std::thread::scope(|s| {
        // two that do the work, as when the window is left in the middle of it
        let does = || s.spawn(|| { let mut got = Vec::new(); while !got.contains(&255) && SLOT.place() == Some(&"here") { SLOT.save(Count(&mut got)); if QUIT.load(std::sync::atomic::Ordering::Relaxed) { break } } got });
        static QUIT: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
        let two = [does(), does()];
        for n in 1..=250u8 {
            assert!(SLOT.offer(job(n)));
            let ok = loop { if let Some(ok) = SLOT.ended() { break ok } std::thread::yield_now() };
            assert_eq!(ok, n % 5 != 0, "store law 8: the end of another job");
        }
        QUIT.store(true, std::sync::atomic::Ordering::Relaxed);
        let mut got: Vec<u8> = two.into_iter().flat_map(|t| t.join().expect("a thread")).collect();
        got.sort();
        assert_eq!(got, (1..=250).collect::<Vec<u8>>(), "store law 8: a job was lost or done twice");
    });
}
#[test]
fn a_number_is_given_once() {
    use carb_store::each_once;
    let (a, b, c) = ((1, 1, "A", "x", ""), (1, 2, "A", "y", ""), (2, 1, "B", "x", ""));
    // whatever came first: an app that kept one thing may come to keep a list of others
    for good in [&[a, b, c][..], &[c, a, b], &[b, a], &[]] { assert!(each_once(Vec::leak(good.to_vec())), "{good:?}") }
    let (twice, two, nought, much) = ((1, 1, "A", "z", ""), (1, 3, "B", "z", ""), (0, 1, "A", "x", ""), (1, 64, "A", "x", ""));
    for bad in [&[a, twice][..], &[a, c, two], &[a, (1, 2, "AB", "y", "")], &[nought], &[much]] { assert!(!each_once(Vec::leak(bad.to_vec())), "{bad:?}") }
}
