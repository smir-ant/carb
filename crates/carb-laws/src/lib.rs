//! The laws. No picture is stored and no pixel is expected: a screen may be redesigned freely, the laws stay.
//! 1. A picture kept up piece by piece is the picture painted from nothing (here: in bands of 7 rows).
//! 2. Nothing changed = nothing is painted.
//! 3. Every movement ends, and neither where nor when depends on how many frames were shown.
//! 4. A press shows in the very next frame, by day and by night, on whatever colour.
//! 5. A finger is answered during any movement: what lit up under it sends its message when the finger leaves, however
//!    far the thing itself has moved meanwhile.
//! 6. A tap on what is being written asks for the keyboard, whether it is there or was sent away.
//! 7. In a window of 340 by 600 or more every text that has something to say has a place, one line and what is tapped
//!    say it whole, and nothing goes on past what holds it, with letters up to twice as large; also one that is there only seldom.
//! 11. After every key of writing the cursor is seen.
//! 13. When the finger is gone, nothing is carried any more.
//! And for an app that keeps something, `keeps`:
//! 8. Opened again, it shows what it showed.
//! 9. When something is not being kept, the screen says so.
//! 10. What a number on the disk means never changes.
//! A law that never had its case proves nothing, so `hold` counts the cases and the test asks for each of them.
use carb::{App, Clip, Env, Hold, Job, Key, Live, Rect, Role, Touch, Ui, Window};
use carb_store::{Keep, Keeps, Store, Trouble, wire};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};

pub mod look;
mod held;
pub use held::held;
/// Chance that can be repeated: of one seed it is always the same.
pub struct Rng(u64);
impl Rng {
    /// Begins with this seed.
    pub fn new(seed: u64) -> Rng { Rng(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1) }
    /// Any number from 0, less than `n`.
    pub fn below(&mut self, n: u64) -> u64 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; (self.0 >> 11) % n.max(1) }
}
/// How bright a point is for an eye, up to 255.
fn bright(p: u32) -> u32 { let [r, g, b, _] = p.to_le_bytes().map(u32::from); (2 * r + 5 * g + b) / 8 }
/// A row of a picture, for a look at it.
pub trait Lines { /** The points of one row. */ fn line(&self, y: i32) -> Vec<u32>; }
impl Lines for carb::Screen { fn line(&self, y: i32) -> Vec<u32> { self.part(Rect::new(0, y, self.w(), 1)) } }
struct Win<A: App> { w: Window<A>, screen: Vec<u32>, band: Vec<u32>, now: u32 }
impl<A: App> Win<A> {
    /// One refresh: the "system" keeps its own copy and takes only what the frame says it changed.
    fn frame(&mut self) -> (bool, bool) {
        let p = self.w.frame(self.now);
        let w = p.screen.w();
        self.screen.resize((w * p.screen.h()) as usize, 0xdead_beef);
        let r = p.changed;
        for y in r.y..r.bottom() { let at = (y * w + r.x) as usize; p.screen.row(y, r.x, &mut self.screen[at..at + r.w as usize]) }
        (p.again, !p.changed.is_empty())
    }
    /// Where the picture kept is not the one painted from nothing: the first place, and how many there are.
    fn differs(&mut self) -> Option<((i32, i32), usize)> {
        let e = self.w.env();
        let (mut first, mut n) = (None, 0);
        self.w.forget();
        for y in (0..e.h).step_by(7) {
            let band = Rect::new(0, y, e.w, 7.min(e.h - y));
            self.band.clear();
            self.band.resize((band.w * band.h) as usize, 0xdead_beef);
            self.w.repaint(&mut self.band, band);
            let there = &self.screen[(y * e.w) as usize..][..self.band.len()];
            if there != self.band { for (i, _) in there.iter().zip(&self.band).enumerate().filter(|(_, (a, b))| a != b) { n += 1; first = first.or(Some((i as i32 % e.w, y + i as i32 / e.w))) } }
        }
        first.map(|at| (at, n))
    }
    /// Something is pressed here, and the finger taken away: how many points of it, of how many, have clearly another colour then. `None`: nothing lights up.
    fn presses(&mut self, x: i32, y: i32) -> Option<(usize, usize)> {
        let (what, was, w) = (self.w.answers(x, y).0, self.screen.clone(), self.w.env().w);
        self.w.touch(Touch::Down, 0, x, y, self.now);
        self.frame();
        let lit = self.w.lights();
        let (mut n, mut of) = (0, 0);
        if lit { for y in (y - 200..y + 200).step_by(4) { for x in (2..w).step_by(4) { if self.w.answers(x, y).0 == what && let at = (y * w + x) as usize && let (Some(a), Some(b)) = (was.get(at), self.screen.get(at)) {
            of += 1;
            n += (bright(*a).abs_diff(bright(*b)) >= 10) as usize
        } } } }
        self.w.touch(Touch::Cancel, 0, x, y, self.now);
        self.now += 600;
        self.settle(16);
        lit.then_some((n, of))
    }
    fn settle(&mut self, step: u32) {
        let from = self.now;
        while self.frame().0 && !self.w.only_turns() { self.now = self.now.wrapping_add(step); assert!(self.now.wrapping_sub(from) < 10_000, "law 3: still moving after 10 s") }
    }
}
/// A finger, a key, a window: the same steps can be played twice.
#[derive(Clone, Copy, Debug)]
enum Do { Touch(Touch, i32, i32), /** another finger, while the first one may be down */ Second(Touch, i32, i32), Mouse(Option<(i32, i32)>), Wheel(i32, i32, (i32, i32), bool), Key(Key, Hold), /** what the keyboard of a system says: a change of the text and where its cursor is */ Told(u64), Paste(char), Size(Env), Poke(u64), Wait(u32) }
fn act<A: App>(w: &mut Window<A>, d: Do, now: u32, poke: fn(&mut A, &mut Rng)) {
    match d {
        Do::Touch(t, x, y) => w.touch(t, 0, x, y, now),
        Do::Second(t, x, y) => w.touch(t, 1, x, y, now),
        Do::Mouse(at) => w.mouse(at),
        Do::Wheel(x, y, by, zooms) => { w.wheel(x, y, by, zooms); }
        Do::Key(k, h) => { w.key(k, h); }
        Do::Paste(c) => w.paste(&format!("{c} {c}{c}{c}\n{c}")),
        Do::Told(seed) => {
            let Some(mut t) = w.writes().map(|w| w.text.to_string()) else { return };
            let mut r = Rng::new(seed);
            let place = |near: usize| { let mut i = near.min(t.len()); while !t.is_char_boundary(i) { i -= 1 } i };
            let a = place(r.below(t.len() as u64 + 1) as usize);
            let b = place(a + r.below(9) as usize);
            t.replace_range(a..b, ["", "ё", "слово", "🇷🇺", "e\u{301}"][r.below(5) as usize]);
            let n = t.encode_utf16().count() as u64 + 2;
            w.told(&t, [0; 4].map(|_: u32| r.below(n) as usize));
        }
        Do::Size(e) => w.resize(e),
        Do::Poke(seed) => w.change(|a| poke(a, &mut Rng::new(seed))),
        Do::Wait(_) => {}
    }
}
/// How often each law had something to say.
#[derive(Clone, Copy, Debug, Default)]
pub struct Seen { pub steps: u32, pub painted: u32, pub presses: u32, pub moving: u32, /** taps begun while something moved */ pub answered: u32, /** taps that asked for the keyboard */ pub called: u32, /** keys after which the cursor was looked for */ pub written: u32, /** pictures with something selected, and with the menu over it */ pub picked: u32, pub menus: u32, /** steps with a thing carried */ pub carried: u32 }
impl std::ops::Add for Seen {
    type Output = Seen;
    fn add(self, o: Seen) -> Seen { Seen { steps: self.steps + o.steps, painted: self.painted + o.painted, presses: self.presses + o.presses, moving: self.moving + o.moving, answered: self.answered + o.answered, called: self.called + o.called, written: self.written + o.written, picked: self.picked + o.picked, menus: self.menus + o.menus, carried: self.carried + o.carried } }
}
/// 340 by 600: what is smaller may cut a word.
fn least(k: u16) -> (i32, i32) { ((340 * k as i32 + 255) / 256, (600 * k as i32 + 255) / 256) }
/// Is the window, without what the system covers, large enough for every word?
fn roomy(e: &Env) -> bool { let ([t, r, b, l], (w, h)) = (e.safe, least(e.dp)); e.w - l - r >= w && e.h - t - b >= h }
/// Plays `n` games on all processors, no more at once than there are of them.
pub fn all<T: Send>(n: u64, f: impl Fn(u64) -> T + Sync) -> Vec<T> {
    let next = AtomicU64::new(1);
    std::thread::scope(|s| {
        let play = || { let mut v = Vec::new(); loop { let i = next.fetch_add(1, Relaxed); if i > n { return v } v.push(f(i)) } };
        let t: Vec<_> = (0..std::thread::available_parallelism().map_or(4, |n| n.get())).map(|_| s.spawn(play)).collect();
        t.into_iter().flat_map(|t| t.join().expect("a law is broken")).collect()
    })
}
/// Law 7 at every density, with letters of the usual size and up to twice as large, in the smallest window: whatever
/// `ways` opened, every word has a place, and every letter of it is in the font; also a word behind a `when` that does not hold, or in a window
/// that nobody has opened. `make`: the app as whoever speaks this sees it: it is asked for every language in the
/// app's `lang/`. And law 12: what a system shows before the first picture has its colour.
pub fn every_word_has_a_place<A: App>(make: fn(&str) -> A, ways: &[fn(&mut A)]) {
    let name = |c: [u8; 4]| format!("\"#{:02X}{:02X}{:02X}\"", c[0], c[1], c[2]);
    let page = format!("page = [{}, {}]", name((A::look().light)(Role::Page)), name((A::look().dark)(Role::Page)));
    // a test runs in the folder of its app
    assert!(std::fs::read_to_string("Cargo.toml").is_ok_and(|s| s.contains(&page)), "law 12: Cargo.toml must say {page}");
    let speak = tongues();
    let bad = all(801, |i| { let mut bad = Vec::new(); for (more, speaks) in [0, 77, 128, 256].iter().flat_map(|m| speak.iter().map(move |s| (*m, s))) {
        let k = 127 + i as u16;
        let ((w, h), mut a, mut ui) = (least(k), make(speaks), Ui::new(A::screen));
        let e = Env { w, h, dp: k, sp: k + (k as u32 * more / 256) as u16, dark: false, still: true, ..Env::EMPTY };
        for (n, way) in ways.iter().enumerate() {
            way(&mut a);
            ui.update(&a, e);
            // what seldom is there costs a page each: a few densities say the same
            let behind = if i % 50 == 1 { ui.behind(&a) } else { Vec::new() };
            bad.extend(ui.squeezed(&a, true).into_iter().chain(behind).map(|(t, why)| (speaks, n, t, e, why)));
        }
    } bad });
    // of all densities one is enough, and a translator wants to hear of all words at once
    let mut words: Vec<_> = bad.into_iter().flatten().collect();
    words.sort_by_key(|(s, n, t, e, _)| (s.to_string(), t.clone(), *n, e.dp, e.sp));
    words.dedup_by(|a, b| (a.0, &a.2) == (b.0, &b.2));
    assert!(words.is_empty(), "law 7: not every word can be read\n{}", words.iter().map(|(s, n, t, e, why)| format!("`{t}`: {why}; in `{s}`, after way {n}, on {} x {} px, {} px to an inch, letters {} of 100\n", e.w, e.h, e.dp, 100 * e.sp as u32 / e.dp as u32)).collect::<String>());
}
/// The languages of the app whose folder this is, by the names of their files. Of an app without them: one that says nothing.
pub fn tongues() -> Vec<String> {
    let mut all: Vec<_> = std::fs::read_dir("lang").into_iter().flatten().flatten().filter_map(|f| Some(f.file_name().to_str()?.strip_suffix(".toml")?.to_string())).collect();
    if all.is_empty() { all.push(String::new()) }
    all.sort();
    all
}
fn env(r: &mut Rng, first: bool) -> Env {
    let k = if first { 256 } else { 128 + r.below(800) as u16 };
    // one in three is the smallest window in which every word has a place
    let (w, h) = if first { (360, 640) } else if r.below(3) == 0 { least(k) } else { (1 + r.below(900) as i32, 1 + r.below(900) as i32) };
    // people make the letters larger: up to twice, on Android
    let sp = if first { k } else { k + (k as u64 * [0, 0, 77, 256][r.below(4) as usize] / 256) as u16 };
    let safe = if r.below(2) == 0 { [0; 4] } else { [24, 0, 16, 0].map(|v| v * k as i32 / 256 % (1 + w.min(h) / 4)) };
    Env { w, h, dp: k, sp, dark: r.below(4) == 0, still: r.below(8) == 0, safe, solid: r.below(2) == 0, bare: !first && r.below(8) == 0 }
}
/// A law is broken: nobody need play on.
static BROKEN: AtomicBool = AtomicBool::new(false);
struct Player;
impl Drop for Player { fn drop(&mut self) { if std::thread::panicking() { BROKEN.store(true, Relaxed) } } }
/// How many random games: `LAW_SEEDS`, for whoever has more time.
pub fn seeds() -> u64 { std::env::var("LAW_SEEDS").ok().and_then(|n| n.parse().ok()).unwrap_or(96) }
/// Plays `steps` random steps on the app and holds every law after each. `poke`: a random change from outside.
pub fn hold<A: App>(make: impl FnOnce() -> A, poke: fn(&mut A, &mut Rng), seed: u64, steps: u32) -> Seen {
    let _player = Player;
    let mut r = Rng::new(seed);
    let mut a = Win { w: Window::new(make()), screen: Vec::new(), band: Vec::new(), now: (seed as u32).wrapping_mul(1_000_003).wrapping_sub(3_000) };
    let first = env(&mut r, true);
    a.w.resize(first);
    a.frame();
    // a page may be long: every game begins somewhere else on it, and now and then goes on at another place
    let far = |r: &mut Rng| Do::Wheel(180, 320, (0, (r.below(16_000) as i32 - 6000) * 256), false);
    let mut plan = vec![far(&mut r)];
    let mut seen = Seen { steps, ..Seen::default() };
    // the finger went down on something that lit up; whether something moved then
    let (mut lit, mut moves) = (None, false);
    // where something lit up: people aim, so most taps go to such places
    let mut known: Vec<(i32, i32)> = Vec::new();
    let mut clip = String::from("скопировано");
    for step in 0..steps {
        if BROKEN.load(Relaxed) { break }
        if plan.is_empty() {
            let e = a.w.env();
            let any = |r: &mut Rng| (r.below(e.w as u64) as i32, r.below(e.h as u64) as i32);
            let (x, y) = any(&mut r);
            // people see what is there: of ten places the first that answers in this way
            let mut there = |r: &mut Rng, way: usize| (0..10).map(|_| any(r)).find(|p| a.w.answers(p.0, p.1).1[way]);
            let (taps, rests) = (there(&mut r, 0), there(&mut r, 2));
            // what can be taken is rare, and is taken whenever it is seen
            match if rests.is_some() && r.below(4) == 0 { 21 } else { r.below(24) } {
                0 if r.below(2) == 0 => plan.push(Do::Size(env(&mut r, false))),
                // one thing alone: at night, or when the window over another app becomes the app itself
                0 => plan.push(Do::Size(match r.below(4) { 0 => Env { dark: !e.dark, ..e }, 1 => Env { bare: !e.bare, ..e }, 2 => Env { solid: !e.solid, ..e }, _ => Env { still: !e.still, ..e } })),
                1 => plan.push(Do::Size(first)),
                2..=9 => {
                    // people do not wait for a movement to end: most of the time the next tap comes at once
                    for _ in 0..1 + r.below(4) {
                        let mut within = |q: Rect| (q.x + r.below(q.w as u64) as i32, q.y + r.below(q.h as u64) as i32);
                        // who writes goes on in the text, in its menu and by its grips
                        let menu = a.w.menu();
                        let [g, h] = a.w.grips();
                        let near = [a.w.field().unwrap_or(Rect::ZERO), g, h, menu.get(step as usize % menu.len().max(1)).map_or(Rect::ZERO, |m| m.1)].map(|q| { let q = q.meet(Rect::new(0, 0, e.w, e.h)); (!q.is_empty()).then(|| within(q)) });
                        let aimed = match r.below(8) { 0 | 1 => None, 2..=4 => near[r.below(4) as usize], 5 => taps, _ => known.get(r.below(known.len() as u64) as usize).copied() };
                        let (x, y) = aimed.unwrap_or((r.below(e.w as u64) as i32, r.below(e.h as u64) as i32));
                        plan.push(Do::Touch(match r.below(9) { 0 => Touch::Press(r.below(2) == 0), 1 => Touch::Menu, _ => Touch::Down }, x, y));
                        // a finger rests a moment, and what is under it may go on meanwhile
                        let long = if r.below(3) == 0 { 900 } else { 300 };
                        if r.below(3) != 0 { plan.push(Do::Wait(r.below(long) as u32)) }
                        if r.below(5) == 0 { for _ in 0..r.below(4) { plan.push(Do::Touch(Touch::Move, x + r.below(120) as i32 - 60, y + r.below(90) as i32 - 45)) } }
                        // a quick finger is let go far away, and no movement was seen before
                        let far = [0, 0, 0, 0, 0, 0, -130, 130][r.below(8) as usize];
                        plan.push(Do::Touch(if r.below(12) == 0 { Touch::Cancel } else { Touch::Up }, x + far, y));
                    }
                }
                10..=14 => {
                    plan.push(Do::Touch(Touch::Down, x, y));
                    let (by, n) = (r.below(160) as i32 - 80, 1 + r.below(6) as i32);
                    for i in 1..=n { plan.push(Do::Touch(Touch::Move, x + i, y + by * i)); plan.push(Do::Wait(r.below(20) as u32)) }
                    plan.push(Do::Touch(Touch::Up, x + n, y + by * n));
                }
                15 if r.below(2) == 0 => plan.push(far(&mut r)),
                15 => { let mut by = || (r.below(1 << 18) as i32 - (1 << 17)) * if r.below(4) == 0 { 50 } else { 1 }; plan.push(Do::Wheel(x, y, (by(), by()), r.below(2) == 0)) }
                16 => {
                    // two fingers, each on its way, and either may leave first
                    let mut one = [(x, y), (x + r.below(300) as i32 - 150, y + r.below(300) as i32 - 150)];
                    let by = [0; 2].map(|_: i32| (r.below(60) as i32 - 30, r.below(60) as i32 - 30));
                    let first = |i: usize| if i == 0 { Do::Touch } else { Do::Second };
                    for (i, p) in one.iter().enumerate() { plan.push(first(i)(Touch::Down, p.0, p.1)); if r.below(3) == 0 { plan.push(Do::Wait(r.below(500) as u32)) } }
                    for _ in 0..r.below(7) { for i in 0..2 { one[i] = (one[i].0 + by[i].0, one[i].1 + by[i].1); plan.push(first(i)(Touch::Move, one[i].0, one[i].1)) } plan.push(Do::Wait(r.below(20) as u32)) }
                    let leaves = r.below(2) as usize;
                    for i in [leaves, 1 - leaves] {
                        plan.push(first(i)(if r.below(9) == 0 { Touch::Cancel } else { Touch::Up }, one[i].0, one[i].1));
                        let p = &mut one[1 - i];
                        if i == leaves { for _ in 0..r.below(4) { *p = (p.0 + 9, p.1 - 14); plan.push(first(1 - i)(Touch::Move, p.0, p.1)); plan.push(Do::Wait(12)) } }
                    }
                }
                17 => plan.push(Do::Mouse(if r.below(3) == 0 { None } else { Some((x, y)) })),
                18 | 19 => for _ in 0..1 + r.below(9) {
                    let h = Hold { shift: r.below(3) == 0, ctrl: r.below(4) == 0 };
                    let keys = [Key::Erase, Key::Delete, Key::Enter, Key::Left, Key::Right, Key::Up, Key::Down, Key::Home, Key::End, Key::PageUp, Key::PageDown];
                    plan.push(match r.below(24) { n @ 0..=10 => Do::Key(keys[n as usize], h), 11 => Do::Told(r.below(u64::MAX)), 12 => Do::Paste('ю'), _ => Do::Key(Key::Char(if h.ctrl { ['a', 'c', 'x', 'v', 'z', 'y'][r.below(6) as usize] } else if r.below(5) == 0 { ' ' } else { char::from_u32(0x410 + r.below(80) as u32).unwrap_or('?') }), h) })
                },
                20 => plan.push(if r.below(3) == 0 { Do::Key(Key::Back, Hold::default()) } else { Do::Poke(r.below(u64::MAX)) }),
                21 => {
                    // what may be taken is taken, and led somewhere else; often to an edge, where the page goes on by itself
                    let ((x, y), mouse, to) = (rests.unwrap_or((x, y)), r.below(3) == 0, any(&mut r));
                    // let go where it was, it opens its menu
                    let to = match r.below(6) { 0 => (to.0, 1), 1 => (to.0, e.h - 2), 2 | 3 => (x, y), _ => to };
                    plan.push(Do::Touch(if mouse { Touch::Press(false) } else { Touch::Down }, x, y));
                    if !mouse { plan.push(Do::Wait(400 + r.below(300) as u32)) }
                    let n = 1 + r.below(5) as i32;
                    for i in 1..=n { plan.push(Do::Touch(Touch::Move, x + (to.0 - x) * i / n, y + (to.1 - y) * i / n)); plan.push(Do::Wait(r.below(120) as u32)) }
                    plan.push(if r.below(9) == 0 { Do::Key(Key::Back, Hold::default()) } else { Do::Touch(if r.below(9) == 0 { Touch::Cancel } else { Touch::Up }, to.0, to.1) });
                }
                _ => plan.push(Do::Wait(r.below(700) as u32)),
            }
            plan.reverse();
        }
        let Some(d) = plan.pop() else { continue };
        if let Do::Wait(ms) = d { a.now = a.now.wrapping_add(ms) }
        let (dark, heard, over) = (!a.w.lights(), a.w.heard(), a.w.has_over());
        let carried = over && a.w.menu().is_empty();
        // a mouse takes a thing by pulling it, and may let it go in the same moment
        let pulls = matches!(d, Do::Touch(Touch::Press(_), x, y) if a.w.answers(x, y).1[2]);
        // while the finger rests, something may come and cover all of what is under it: then it means nothing
        let stays = a.w.stays();
        act(&mut a.w, d, a.now, poke);
        if a.w.calls() { assert!(matches!(d, Do::Touch(Touch::Up | Touch::Menu, ..)), "law 6: the keyboard is asked for by no tap: seed {seed} step {step} {d:?}"); seen.called += 1 }
        match a.w.clip() { Some(Clip::Take(t)) => { assert!(!t.is_empty(), "nothing is copied"); clip = t } Some(Clip::Give) => a.w.paste(&clip), None => {} }
        let pressed = matches!(d, Do::Touch(Touch::Down | Touch::Press(_), ..)) && dark && a.w.lights();
        match d {
            Do::Size(_) => known.clear(),
            Do::Touch(Touch::Down, x, y) if pressed => if known.len() < 64 { known.push((x, y)) } else { let i = r.below(64) as usize; known[i] = (x, y) },
            _ => {}
        }
        match d {
            Do::Touch(Touch::Down | Touch::Press(_), x, y) => lit = pressed.then_some((moves, heard, (x, y), pulls)),
            Do::Touch(Touch::Up, x, y) => if let Some((moved, before, at, pulls)) = lit.take() {
                // what a long press has sent was sent before the finger went away
                let away = at != (x, y);
                let sent = a.w.heard() > if away { heard } else { before };
                // what was carried is let go somewhere else than it was taken
                let sent = if carried || pulls && away { !away } else { sent };
                assert!(sent != away || !away && !stays, "law 5: {}: seed {seed} step {step}", if away { "the finger went away, and it was a tap" } else { "what lit up under the finger sent nothing" });
                seen.answered += (moved && sent) as u32;
            }
            Do::Wait(_) => {}
            _ => lit = None,
        }
        assert!(!matches!(d, Do::Touch(Touch::Up | Touch::Cancel, ..)) || !a.w.has_over() || !a.w.menu().is_empty(), "law 13: the finger is gone, and a thing is still carried: seed {seed} step {step}");
        seen.carried += carried as u32;
        a.now = a.now.wrapping_add(r.below(20) as u32);
        let (again, did) = a.frame();
        assert!(!a.w.calls(), "law 6: the keyboard comes by itself: seed {seed} step {step} {d:?}");
        let say = || format!("seed {seed} step {step} {d:?} on {:?}", a.w.env());
        moves = again;
        if pressed { seen.presses += 1; assert!(did, "law 4: the press does not show: {}", say()) }
        if again { seen.moving += 1 }
        if did { seen.painted += 1 }
        let what = say();
        let e = a.w.env();
        if roomy(&e) && let Some((t, why)) = a.w.squeezed().first() { panic!("law 7: no place for `{t}`: {why}; {what}") }
        if !a.w.menu().is_empty() { seen.menus += 1 }
        let field = a.w.field();
        if let (Some(w), Some(f)) = (a.w.writes(), field) {
            if w.at[0] != w.at[1] { seen.picked += 1 }
            let writes = match d { Do::Paste(_) => true, Do::Key(Key::Back, _) | Do::Key(Key::Char(_), Hold { ctrl: true, .. }) => false, /* what lies over the screen has the keys */ Do::Key(..) => !over, _ => false };
            if writes && !again && roomy(&e) {
                let c = w.cursor;
                assert!(c.y >= f.y && c.bottom() <= f.bottom() && c.x >= f.x && c.x <= f.right(), "law 11: the cursor {c:?} is outside of what is seen of its field, {f:?}: {what}");
                seen.written += 1
            }
        }
        if let Some((at, n)) = a.differs() { panic!("law 1: {n} pixels are not what they must be, the first at {at:?}: {what}") }
        if !again {
            let p = a.w.frame(a.now);
            assert!(p.changed.is_empty(), "law 2: painted {:?} though nothing changed: {what}", p.changed)
        }
    }
    // what a finger holds near an edge goes on as long as it does
    act(&mut a.w, Do::Touch(Touch::Cancel, 0, 0), a.now, poke);
    a.settle(16);
    seen
}
/// Law 15: whatever answers a finger is tried, each once, however seldom chance comes there, also what comes only after another; and after
/// each of them the page is right. How many there were.
pub fn all_that_answers<A: App>(make: fn() -> A) -> usize {
    // so high that the whole page is seen at once
    let e = Env { w: 360, h: 16_000, dp: 256, sp: 256, still: true, ..Env::EMPTY };
    let mut known = std::collections::HashSet::new();
    let mut ways: Vec<Vec<(i32, i32, usize)>> = vec![Vec::new()];
    while !ways.is_empty() {
        let came = all(ways.len() as u64, |n| {
            let way = &ways[n as usize - 1];
            let mut a = Win { w: Window::new(make()), screen: Vec::new(), band: Vec::new(), now: 0 };
            a.w.resize(e);
            a.settle(16);
            for (x, y, how) in way {
                for _ in 0..1 + (*how == 1) as u32 {
                    a.w.touch(Touch::Down, 0, *x, *y, a.now);
                    a.frame();
                    a.now += if *how == 2 { 900 } else { 40 };
                    a.frame();
                    a.w.touch(Touch::Up, 0, *x, *y, a.now);
                }
                // a second tap within this time would be a double one
                a.now += 600;
                a.settle(16);
            }
            if let Some((t, why)) = a.w.squeezed().first() { panic!("law 7: no place for `{t}`: {why}; after {way:?}") }
            if let Some((at, n)) = a.differs() { panic!("law 1: {n} pixels are not what they must be, the first at {at:?}, after {way:?}") }
            if let Some((x, y, _)) = way.last() { for dark in [false, true] {
                a.w.resize(Env { dark, ..e });
                a.settle(16);
                if let Some((n, of)) = a.presses(*x, *y) && n * 2 < of { panic!("law 4: a press hardly shows on what is at {x} {y} (one colour is to lie under all of it, as `bg`, `round` or `shape` paint it): {n} of {of} points, {}, after {way:?}", if dark { "by night" } else { "by day" }) }
            } a.w.resize(e); a.settle(16) }
            let mut there = Vec::new();
            for y in (4..e.h).step_by(8) { for x in (4..e.w).step_by(8) {
                let ([list, row, node], how) = a.w.answers(x, y);
                // the rows of a list are alike: the first of them and another one
                for (i, _) in how.iter().enumerate().filter(|(_, yes)| **yes) { there.push((([list, row.min(1), node], i), (x, y, i))) }
            } }
            (way.clone(), there)
        });
        ways = came.into_iter().flat_map(|(way, there)| there.into_iter().filter(|(what, _)| known.insert(*what)).map(|(_, at)| [&way[..], &[at]].concat()).collect::<Vec<_>>()).collect();
    }
    known.len()
}
/// Law 14: who uses it all day finds it as it was in the morning. The same fingers, keys and windows come again and again, and after each
/// round the app is as it was: then the window holds no more memory than long ago (the painted letters aside: they are let go when they are many). In how many rounds something was written.
pub fn lasts<A: App>(make: fn() -> A, seed: u64) -> usize {
    let mut a = Win { w: Window::new(make()), screen: Vec::new(), band: Vec::new(), now: 0 };
    let first = env(&mut Rng::new(seed), true);
    let (mut most, mut wrote) = ([0; 2], 0);
    // the same comes back every few rounds, not every round
    for round in 0..70 {
        let mut r = Rng::new(seed);
        for _ in 0..40 {
            let e = a.w.env();
            let (x, y) = (r.below(e.w as u64) as i32, r.below(e.h as u64) as i32);
            let to = (x + r.below(200) as i32 - 100, y + r.below(400) as i32 - 200);
            match r.below(12) {
                0 => a.w.resize(env(&mut r, false)),
                1 | 2 => { a.w.wheel(x, y, (0, (r.below(4000) as i32 - 2000) * 256), false); }
                3 | 4 => { a.w.touch(Touch::Down, 0, x, y, a.now); a.now += 16; a.frame(); a.w.touch(Touch::Move, 0, to.0, to.1, a.now); a.w.touch(Touch::Up, 0, to.0, to.1, a.now) }
                5 => { a.w.touch(Touch::Down, 0, x, y, a.now); a.now += 700; a.frame(); a.w.touch(Touch::Up, 0, x, y, a.now) }
                6 | 7 => for c in "слово word ".chars() { a.w.key(Key::Char(c), Hold::default()); },
                _ => { a.w.touch(Touch::Down, 0, x, y, a.now); a.w.touch(Touch::Up, 0, x, y, a.now) }
            }
            if let Some(Clip::Give) = a.w.clip() { a.w.paste("слово") }
            wrote += a.w.writes().is_some() as usize;
            a.now += r.below(60) as u32;
            a.frame();
        }
        for _ in 0..9 { a.w.key(Key::Back, Hold::default()); a.settle(16) }
        a.w.change(|a| *a = make());
        a.w.resize(first);
        a.settle(16);
        if round >= 10 { let m = &mut most[(round >= 40) as usize]; *m = (held() - a.w.letters().1 as isize).max(*m) }
    }
    assert!(most[1] <= most[0], "law 14: it grows for ever: after 40 rounds {} B, after 70 rounds {} B, seed {seed}", most[0], most[1]);
    wrote
}
/// Law 3, second half: the same fingers at the same moments, seen at different refresh rates, end in one picture, and
/// every movement lasts as long. Every
/// gesture begins on a resting screen: a finger stops a running list where the eye saw it, and that is a frame.
pub fn same_at_any_rate<A: App>(make: fn() -> A, seed: u64) {
    let end = |rate: u32| {
        let mut r = Rng::new(seed);
        let mut a = Win { w: Window::new(make()), screen: Vec::new(), band: Vec::new(), now: 0 };
        a.w.resize(env(&mut r, true));
        a.frame();
        let mut lasted = Vec::new();
        for _ in 0..30 {
            let (x, y) = (r.below(360) as i32, r.below(640) as i32);
            let n = if r.below(2) == 0 { 0 } else { 1 + r.below(5) as i32 };
            let by = r.below(120) as i32 - 60;
            // and one in three with two fingers, that get further from each other or nearer
            let (two, mid) = (r.below(3) == 0, y + 60);
            let mut steps = vec![(Touch::Down, y)];
            steps.extend((1..=n).map(|i| (Touch::Move, y + by * i)));
            steps.push((Touch::Up, y + by * n));
            for (t, y) in steps {
                let until = a.now + 1 + r.below(30) as u32;
                // refreshes fall where they fall; the finger comes at its own moment
                while a.now / rate < until / rate { a.now = (a.now / rate + 1) * rate; a.frame(); }
                a.now = until;
                a.w.touch(t, 0, x, y, a.now);
                if two { a.w.touch(t, 1, x + 40, 2 * mid - y, a.now) }
                a.frame();
            }
            let from = a.now;
            a.settle(rate);
            lasted.push(a.now - from);
        }
        // what turns is somewhere else at every moment
        a.w.resize(Env { still: true, ..a.w.env() });
        a.frame();
        (a.screen, lasted)
    };
    let (screen, lasted) = end(1);
    for rate in [16, 41] {
        let (s, l) = end(rate);
        assert!(s == screen, "law 3: the end depends on the refresh rate, seed {seed}");
        // the last frame falls after the end of the movement, by less than one refresh; one more says that it is over
        assert!(l.iter().zip(&lasted).all(|(l, want)| l.abs_diff(*want) <= 2 * rate), "law 3: a slower screen shows a slower movement, seed {seed}: {lasted:?} at 1 ms, {l:?} at {rate}");
    }
}

/// A disk that is not real: `disk.open::<Page>()` is the store that an app finds at its start, and `disk.takes(&mut page)` writes all that
/// the app wants to have written. So a test closes an app and opens it again:
///
/// ```ignore
/// let mut disk = Disk::default();
/// let mut p = Page::new(disk.open::<Page>());
/// p.update(Msg::More);
/// disk.takes(&mut p);
/// assert_eq!(Page::new(disk.open::<Page>()).count, 1);
/// ```
#[derive(Default)]
pub struct Disk(Vec<u8>);
impl Disk {
    /// What the app finds there.
    pub fn open<A: Keeps>(&self) -> Store { Store::open(A::Kept::LISTS, Some(&self.0), || 1 << 40) }
    /// It keeps what the app has done since then.
    pub fn takes<A: Keeps>(&mut self, a: &mut A) { self.has(a.store()) }
    fn has(&mut self, s: &mut Store) { while let Some(Job { whole, bytes }) = s.job() { if whole { self.0.clear() } self.0.extend(bytes); s.saved(true) } }
}
/// A look at the app without opening it: a picture of its window as a file, for whoever cannot see a window. The laws ask for none.
///
/// ```ignore
/// picture("dist/look.png", Page::default(), Env { w: 720, h: 1440, dp: 512, sp: 512, dark: true, ..Env::EMPTY });   // 256: a pixel for each unit
/// ```
pub fn picture<A: App>(file: &str, a: A, e: Env) {
    let mut w = Window::new(a);
    w.resize(Env { still: true, ..e });
    // what it asks of the system is there after the first frame, and what it moves has come to its end
    for i in 0..99 { if !w.frame(i * 16).again { break } }
    let mut px = vec![0; (e.w.max(1) * e.h.max(1)) as usize];
    w.repaint(&mut px, Rect::new(0, 0, e.w, e.h));
    let to = std::path::Path::new(file);
    if let Some(d) = to.parent() { std::fs::create_dir_all(d).unwrap_or_else(|e| panic!("{file}: {e}")) }
    std::fs::write(to, carb_image::png_of(e.w, &px)).unwrap_or_else(|e| panic!("{file}: {e}"))
}
/// Laws 8 to 10. `fill`: something to keep. `kept`: the app's `kept.txt`, one line for every number on the disk; it is written down when
/// this law fails, and says itself what is to stand there.
pub fn keeps<A: Keeps>(start: fn(Store) -> A, fill: fn(&mut Store), kept: &str) {
    fn clock() -> u64 { 1 << 40 }
    let open = |saved: Option<&[u8]>| Store::open(A::Kept::LISTS, saved, clock);
    let looks = |s: Store, e: Env| { let mut w = Window::new(start(s)); w.resize(e); w.today(20_000); w.lose(); let s = w.frame(0).screen; s.part(s.window()) };
    let sizes = [(360, 640, 256), (1080, 2160, 672), (900, 400, 256)].map(|(w, h, dp)| Env { w, h, dp, sp: dp, still: true, ..Env::EMPTY });

    let (mut full, mut disk) = (open(Some(&[])), Disk::default());
    fill(&mut full);
    disk.has(&mut full);
    let file = disk.0;
    // all of a page counts, not only what is seen of it first
    for e in sizes.map(|e| Env { h: e.h * 4, ..e }) {
        let mut full = open(Some(&[]));
        fill(&mut full);
        let was = looks(full, e);
        assert!(was != looks(open(Some(&[])), e), "law 8 has no case: `fill` changes nothing on the screen");
        assert!(was == looks(open(Some(&file)), e), "law 8: opened again, the app does not show what it showed");
    }

    let mut newer = b"crb2".to_vec();
    newer.extend(0u32.to_le_bytes());
    newer.extend(wire::sum(&[], b'2').to_le_bytes());
    for e in sizes { for some in [false, true] {
        let with = |saved: Option<&[u8]>| { let mut s = open(saved); if some { fill(&mut s) } s };
        let well = looks(with(Some(&[])), e);
        let mut failed = with(Some(&[]));
        assert!(failed.job().is_some());
        failed.saved(false);
        for (s, why) in [(with(None), Trouble::Read), (with(Some(&newer)), Trouble::Newer), (failed, Trouble::Write)] {
            assert!(s.trouble() == Some(why) && looks(s, e) != well, "law 9: the screen hides that nothing is kept: {why:?} at {} x {}", e.w, e.h);
        }
    } }

    let mut shape = A::Kept::SHAPE.to_vec();
    shape.sort_unstable();
    let shape: String = shape.iter().map(|(t, n, table, field, kind)| format!("{t}.{n} {table}.{field} {kind}\n")).collect();
    assert!(shape == kept.replace('\r', ""), "law 10: `keep!` and kept.txt differ. Numbers stand on people's disks: add a line for a new one, never give an old one another meaning or less room.\n{shape}");
}
