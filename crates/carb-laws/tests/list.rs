//! A list, from outside: it knows only the rows that are seen, and it stands as if it knew them all.
use carb::{App, Build, Env, Len, Live, Look, Role, Touch, Window};
use carb_laws::{Lines as _, Rng, all, look::look, seeds};

/// The rows have names, and by its name each has its height and its colour.
#[derive(Default)]
struct Book { rows: Vec<u32>, goes: (u32, u32), said: Vec<Msg> }
#[derive(Clone, Copy, PartialEq, Debug)]
enum Msg { Tap(u32), Double(u32), Hold(u32) }
const ROLES: [Role; 5] = [Role::Card, Role::Well, Role::Gold, Role::Accent, Role::Green];
const HIGH: [i16; 4] = [20, 33, 71, 160];
fn high(name: u32) -> i32 { HIGH[name as usize % 4] as i32 }
fn colour(name: u32) -> Role { ROLES[name as usize % 5] }
impl App for Book {
    type Msg = Msg;
    fn look() -> &'static Look { look() }
    fn screen(u: &mut Build<Self, (), Msg>) {
        u.list(|b, _| b.rows.len() as u32, |b, _, i| b.rows.get(i as usize).copied().unwrap_or(9999), |u| {
            u.col(|u| for i in 0..4 {
                let of: [fn(&Book, u32) -> bool; 4] = [|_, n| n % 4 == 0, |_, n| n % 4 == 1, |_, n| n % 4 == 2, |_, n| n % 4 == 3];
                u.when(of[i], |u| { u.draw(0, HIGH[i], |_, n| n, |n, r, c| c.fill(r, colour(n as u32))).wide(Len::Fill); }).wide(Len::Fill);
            }).wide(Len::Fill).tap_with(Msg::Tap).double_with(Msg::Double).hold_with(Msg::Hold);
        }).goes(|b, _| b.goes);
    }
    fn update(&mut self, m: Msg) { self.said.push(m) }
}
const W: i32 = 90;
fn window(b: Book, h: i32) -> Window<Book> { let mut w = Window::new(b); w.resize(Env { w: W, h, still: true, ..Env::EMPTY }); w.frame(0); w }
fn role(r: Role) -> u32 { let [r, g, b, _] = (look().light)(r); u32::from_le_bytes([r, g, b, 255]) }

/// Moved, sent to a row, made longer, shorter, empty, or seen in another window: what is seen is a piece of one long picture of all the rows,
/// and it never goes past either end of that.
#[test]
fn it_is_a_piece_of_all_its_rows() {
    let moved: usize = all(seeds(), |seed| {
        let mut r = Rng::new(seed);
        let some = |r: &mut Rng, n: u64| (0..r.below(n)).map(|_| r.below(1000) as u32).collect::<Vec<_>>();
        let (mut h, mut rows, mut goes) = (100 + r.below(400) as i32, some(&mut r, 40), (0, 0));
        let mut w = window(Book { rows: rows.clone(), ..Book::default() }, h);
        // so much of all the rows is above the edge
        let (mut at, mut moved) = (0i64, 0);
        for step in 0..40 {
            let all = |rows: &[u32]| rows.iter().map(|n| high(*n) as i64).sum::<i64>();
            let was = at;
            match r.below(9) {
                0..4 => { let by = r.below(900) as i32 - 450; w.wheel(30, 50, (0, by * 256), false); at += by as i64 }
                4 => { let by = [100_000, -100_000][r.below(2) as usize]; w.wheel(30, 50, (0, by * 256), false); at += by as i64 }
                5 if !rows.is_empty() => { goes = (goes.0 + 1, r.below(rows.len() as u64) as u32); at = all(&rows[..goes.1 as usize]) }
                6 => { let new = some(&mut r, 9); rows.extend(new) }
                7 => { let n = r.below(rows.len() as u64 + 1) as usize; rows.truncate(n) }
                8 => { h = 100 + r.below(400) as i32; w.resize(Env { w: W, h, still: true, ..Env::EMPTY }) }
                _ => {}
            }
            w.change(|b| (b.rows, b.goes) = (rows.clone(), goes));
            w.frame(step * 16);
            at = at.min(all(&rows) - h as i64).max(0);
            moved += usize::from(at != was);
            let long: Vec<u32> = rows.iter().flat_map(|n| std::iter::repeat_n(role(colour(*n)), high(*n) as usize)).skip(at as usize).chain(std::iter::repeat(role(Role::Page))).take(h as usize).collect();
            let is: Vec<u32> = (0..h).map(|y| Live::picture(&w).line(y)[40]).collect();
            if let Some(y) = (0..h as usize).find(|y| is[*y] != long[*y]) { panic!("seed {seed}, step {step}: at {y} of {h} there is another thing; {at} px are above, of {}", all(&rows)) }
        }
        moved
    }).into_iter().sum();
    assert!(moved > 500, "{moved}: it hardly moved");
}
/// What one taps is the row that one sees. If the app has put others in its place and there was no picture of that yet, the row that was
/// seen is meant, and never the one that has come there.
#[test]
fn a_tap_means_the_row_that_is_seen() {
    let rows: Vec<u32> = vec![4, 8, 12, 16, 20, 24, 28, 32, 36, 40, 44, 48];
    // each is 20 high; the third one
    let (y, seen) = (50, 12);
    for before in [true, false] { for hold in [false, true] {
        let mut w = window(Book { rows: rows.clone(), ..Book::default() }, 200);
        let new = |b: &mut Book| b.rows.insert(0, 100);
        if before { w.change(new) }
        w.touch(Touch::Down, 0, 30, y, 1000);
        if !before { w.change(new) }
        if hold { w.touch(Touch::Move, 0, 30, y, 1500) }
        w.touch(Touch::Up, 0, 30, y, 1510);
        for m in &w.app().said { assert!(matches!(m, Msg::Tap(n) | Msg::Hold(n) if *n == seen), "changed before the finger came: {before}, a rest: {hold}: {:?}", w.app().said) }
        if !hold { w.touch(Touch::Down, 0, 30, y, 1000); }
        // and after a picture it is the row that has come there
        w.frame(1600);
        w.change(|b| b.said.clear());
        w.touch(Touch::Up, 0, 30, y, 1601);
        w.touch(Touch::Down, 0, 30, y, 3000);
        w.touch(Touch::Up, 0, 30, y, 3050);
        assert_eq!(w.app().said.last(), Some(&Msg::Tap(8)));
    } }
    // nothing at all has changed: then it is said
    let mut w = window(Book { rows, ..Book::default() }, 200);
    w.touch(Touch::Down, 0, 30, y, 1000);
    w.touch(Touch::Up, 0, 30, y, 1010);
    assert_eq!(w.app().said, [Msg::Tap(seen)]);
}
