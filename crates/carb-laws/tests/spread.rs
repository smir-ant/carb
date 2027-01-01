//! What a row or a column has left over, and where it goes.
use carb::{App, Build, Env, Len::{Dp, Fill}, Live, Look, Role, Spread, Window};
use carb_laws::look::look;
use std::cell::{Cell, RefCell};

const SIZE: i16 = 20;
thread_local! { static WANTS: Cell<(bool, Spread, u32, i16)> = const { Cell::new((false, Spread::Start, 0, 0)) }; static SEEN: RefCell<Vec<(i32, i32)>> = const { RefCell::new(Vec::new()) } }
#[derive(Default)]
struct Things;
fn things(u: &mut Build<Things, (), ()>) {
    let (col, _, n, _) = WANTS.get();
    for _ in 0..n { u.draw(SIZE, SIZE, |_, _| 0u32, if col { |_, r, _| SEEN.with_borrow_mut(|s| s.push((r.y, r.h))) } else { |_, r, _| SEEN.with_borrow_mut(|s| s.push((r.x, r.w))) }); }
}
impl App for Things {
    type Msg = ();
    fn look() -> &'static Look { look() }
    fn screen(u: &mut Build<Self, (), ()>) {
        let (col, spread, _, gap) = WANTS.get();
        if col { u.col(things).gap(gap).spread(spread).full() } else { u.row(things).gap(gap).spread(spread).full() }.bg(Role::Page);
    }
    fn update(&mut self, _: ()) {}
}
/// Where they stand in a window so long.
fn stand(col: bool, spread: Spread, n: u32, gap: i16, long: i32) -> Vec<(i32, i32)> {
    WANTS.set((col, spread, n, gap));
    SEEN.with_borrow_mut(Vec::clear);
    let mut w = Window::new(Things);
    w.resize(Env { w: if col { 200 } else { long }, h: if col { long } else { 200 }, still: true, ..Env::EMPTY });
    w.frame(0);
    // what lies in two strips of the screen is painted in each
    let mut all = SEEN.take();
    all.dedup();
    all
}
#[test]
fn what_is_left_goes_where_it_was_said() {
    for col in [false, true] { for n in 1..=5 { for gap in [0, 7] {
        let least = n as i32 * SIZE as i32 + (n as i32 - 1) * gap as i32;
        for long in least..least + 23 {
            for spread in [Spread::Start, Spread::Center, Spread::End, Spread::Between, Spread::Around, Spread::Evenly] {
                let all = stand(col, spread, n, gap, long);
                assert!(all.len() == n as usize && all.iter().all(|a| a.1 == SIZE as i32), "{spread:?}, {n} in {long}: {all:?}");
                let (first, last) = (all[0].0, long - all[all.len() - 1].0 - SIZE as i32);
                let gaps: Vec<i32> = all.windows(2).map(|a| a[1].0 - a[0].0 - SIZE as i32 - gap as i32).collect();
                let alike = |all: &[i32]| all.iter().max().zip(all.iter().min()).is_none_or(|(a, b)| a - b <= 1);
                let none = gaps.iter().all(|g| *g == 0);
                let ok = match spread {
                    Spread::Start => first == 0 && none,
                    Spread::Center => none && alike(&[first, last]),
                    Spread::End => last == 0 && none,
                    Spread::Between => first == 0 && (n == 1 || last == 0) && alike(&gaps),
                    // two halves meet between two things
                    Spread::Around => alike(&gaps) && alike(&[first, last]) && gaps.iter().all(|g| (g - first - last).abs() <= 1),
                    Spread::Evenly => alike(&gaps) && alike(&[first, last]) && gaps.iter().all(|g| (g - first).abs() <= 1),
                };
                assert!(ok && first + last + gaps.iter().sum::<i32>() == long - least, "{spread:?}, {n} with {gap} between in {long}: {all:?}");
            }
        }
    } } }
}
/// A row that is too long goes on in the next line, and each line shares what is left of it.
#[test]
fn each_line_shares_its_own() {
    assert_eq!(stand(false, Spread::Between, 5, 0, 70), [(0, 20), (25, 20), (50, 20), (0, 20), (50, 20)]);
}

/// Down a column as along a row: whoever is to be as large as there is room has what the others leave, and two of them have a half each.
struct Rest;
impl App for Rest {
    type Msg = ();
    fn look() -> &'static Look { look() }
    fn screen(u: &mut Build<Self, (), ()>) {
        fn seen(u: &mut Build<Rest, (), ()>, n: u32) -> carb::Made<'_, Rest, (), ()> { u.draw_with(0, 0, move |_, _| n, |_, r, _| SEEN.with_borrow_mut(|s| s.push(if WANTS.get().0 { (r.y, r.h) } else { (r.x, r.w) }))) }
        let all = |u: &mut Build<Self, (), ()>| { seen(u, 0).size(Dp(30), Dp(30)); seen(u, 1).size(Fill, Fill); seen(u, 2).size(Dp(20), Dp(20)); seen(u, 3).size(Fill, Fill); };
        if WANTS.get().0 { u.col(all) } else { u.row(all) }.gap(10).full();
    }
    fn update(&mut self, _: ()) {}
}
#[test]
fn who_fills_takes_what_is_left() {
    for col in [false, true] {
        WANTS.set((col, Spread::Start, 0, 0));
        SEEN.with_borrow_mut(Vec::clear);
        let mut w = Window::new(Rest);
        w.resize(Env { w: 300, h: 300, still: true, ..Env::EMPTY });
        w.frame(0);
        w.repaint(&mut vec![0; 300 * 300], carb::Rect::new(0, 0, 300, 300));
        let mut all = SEEN.with_borrow(|s| s.clone());
        all.sort();
        all.dedup();
        assert_eq!(all, [(0, 30), (40, 110), (160, 20), (190, 110)], "down: {col}");
    }
}
