//! What is drawn is what was said: the same by plain geometry, point by point and far too slowly to be shown.
use carb::{App, Build, Drawing, Env, Len::*, Live, Look, Rect, Role, Window};
use carb_laws::{Lines as _, Rng, all, look::look, seeds};

const SIDE: i32 = 48;
/// How much of a pixel is in a box with round corners: of 256 places in it.
fn covers(x: i32, y: i32, [l, t, r, b]: [f64; 4], round: f64) -> f64 {
    let mut n = 0;
    for i in 0..16 { for j in 0..16 {
        let (px, py) = (x as f64 + (i as f64 + 0.5) / 16.0, y as f64 + (j as f64 + 0.5) / 16.0);
        if px < l || px >= r || py < t || py >= b { continue }
        // how far into a corner
        let (dx, dy) = ((l + round - px).max(px - r + round).max(0.0), (t + round - py).max(py - b + round).max(0.0));
        n += (dx * dx + dy * dy <= round * round) as i32
    } }
    n as f64 / 256.0
}
/// How far from the truth a pixel may be, of 255: where a round edge goes through it, or by it so near that it is a matter of rounding,
/// by what no eye sees.
fn near(x: i32, y: i32, [l, t, r, b]: [f64; 4], round: f64) -> f64 {
    let (px, py) = (x as f64 + 0.5, y as f64 + 0.5);
    let (dx, dy) = ((l + round - px).max(px - r + round), (t + round - py).max(py - b + round));
    if round == 0.0 || dx <= -1.0 || dy <= -1.0 || ((dx * dx + dy * dy).sqrt() - round).abs() >= 1.5 { 1.0 } else { 24.0 }
}
#[derive(Clone, Copy, Debug)]
struct Shape { r: [i32; 4], radius: i32, ring: i32, colour: u32, level: i32, within: [i32; 4] }
#[test]
fn a_shape_is_what_geometry_says() {
    let worst = all(seeds() * 20, |seed| {
        let mut rng = Rng::new(seed);
        let mut n = |a: i32, b: i32| a + rng.below((b - a) as u64) as i32;
        let shapes: Vec<Shape> = (0..n(1, 4)).map(|_| Shape {
            r: [n(-20, 40), n(-20, 40), n(0, 60), n(0, 60)], radius: if n(0, 3) == 0 { 0 } else { n(0, 40) }, ring: if n(0, 2) == 0 { 0 } else { n(1, 12) },
            colour: n(0, 99) as u32, level: if n(0, 2) == 0 { 1024 } else { n(0, 1025) }, within: if n(0, 2) == 0 { [-99, -99, 299, 299] } else { [n(-5, 40), n(-5, 40), n(1, 50), n(1, 50)] },
        }).collect();
        let rect = |[x, y, w, h]: [i32; 4]| Rect::new(x, y, w, h);
        let d = Drawing::new(look(), false, SIDE, SIDE, |_, c| for s in &shapes { c.within(rect(s.within), |c| c.shape(rect(s.r), s.radius, s.ring, Role::Own(s.colour), s.level)) });
        let mut worst = 0.0f64;
        for y in 0..SIDE { for x in 0..SIDE {
            let (mut want, mut may_be) = ([0.0f64; 4], 1.0);
            for s in &shapes {
                let ([a, b, w, h], [l, t, ww, wh]) = (s.r, s.within);
                if w <= 0 || h <= 0 || x < l || y < t || x >= l + ww || y >= t + wh { continue }
                let (small, side) = (w.min(h), [a as f64, b as f64, (a + w) as f64, (b + h) as f64]);
                // a circle of one pixel is that pixel
                let round = if (w, h) == (1, 1) { 0.0 } else { (s.radius as f64).min(small as f64 / 2.0) };
                let mut much = covers(x, y, side, round);
                let mut may = near(x, y, side, round);
                if s.ring > 0 && s.ring * 2 < small {
                    let k = s.ring as f64;
                    let (side, round) = ([side[0] + k, side[1] + k, side[2] - k, side[3] - k], (round - k).max(0.0));
                    much -= covers(x, y, side, round);
                    may = may.max(near(x, y, side, round))
                }
                may_be += may;
                let [red, green, blue, _] = (look().light)(Role::Own(s.colour)).map(|v| v as f64 / 255.0);
                let a = much * s.level as f64 / 1024.0;
                for (to, c) in want.iter_mut().zip([red, green, blue, 1.0]) { *to = *to * (1.0 - a) + c * a }
            }
            let is = d.px()[(y * SIDE + x) as usize].to_le_bytes();
            let far = is.iter().zip(want).map(|(i, w)| (*i as f64 - w * 255.0).abs()).fold(0.0, f64::max);
            // inside there is nothing to round but the last bit of each layer
            assert!(far <= may_be, "seed {seed}, at {x} {y}: {is:?}, and it is {:?}; {shapes:?}", want.map(|w| (w * 255.0).round()));
            worst = worst.max(far)
        } }
        worst
    }).into_iter().fold(0.0, f64::max);
    println!("the worst: {worst} of 255");
}

/// Things that lie over each other and come together come as one: nowhere does one of them show through another.
#[test]
fn what_comes_comes_as_a_whole() {
    struct Page { there: bool, blue: bool }
    impl App for Page {
        type Msg = ();
        fn look() -> &'static Look { look() }
        fn screen(u: &mut Build<Self, (), ()>) {
            u.stack(|u| {
                u.draw(0, 0, |s, _| s.blue, |b, r, c| for x in 0..9 { c.fill(Rect::new(r.x + x * 40, r.y, 40, r.h), Role::Own(x as u32 % 3 + 50 * b as u32)) }).full();
                u.fade(|s, _| s.there, |u| {
                    u.space().size(Dp(200), Dp(200)).bg(Role::Red).radius(40);
                    u.space().size(Dp(120), Dp(240)).bg(Role::Own(7)).radius(9);
                    u.text(|_, _, t| { t.str("both of them"); }).ink(Role::Text);
                });
            }).full();
        }
        fn update(&mut self, _: ()) {}
    }
    let (w, h) = (331, 307);
    let mut win = Window::new(Page { there: false, blue: false });
    win.resize(Env { w, h, ..Env::EMPTY });
    win.frame(0);
    let look = |win: &Window<Page>| { let p = Live::picture(win); (0..h).flat_map(|y| p.line(y)).map(|p| p.to_le_bytes()).collect::<Vec<_>>() };
    let (none, mut way, mut t) = (look(&win), Vec::new(), 0);
    win.change(|p| p.there = true);
    while { t += 16; win.frame(t).again } { way.push(look(&win)); assert!(t < 3000) }
    let all = look(&win);
    assert!(way.len() > 4 && none != all);
    let mut before = 0.0;
    for (i, now) in way.iter().enumerate() {
        // how far it has come: the same for every point, and never past the end
        let (mut from, mut to) = (0.0f64, 1.0f64);
        for ((a, b), n) in none.iter().zip(&all).zip(now) { for k in 0..4 {
            let (a, b, n) = (a[k] as f64, b[k] as f64, n[k] as f64);
            if a == b { assert!((n - a).abs() <= 1.0, "frame {i}: what does not change has changed"); continue }
            let (x, y) = ((n - a - 2.0 * (b - a).signum()) / (b - a), (n - a + 2.0 * (b - a).signum()) / (b - a));
            (from, to) = (from.max(x), to.min(y))
        } }
        assert!(from <= to, "frame {i}: not as a whole: from {from} to {to}");
        // and it comes slowly: each time there is more of it, and not all at once
        assert!(to >= before && from < before + 0.5, "frame {i}: there was {before} of it, and now there is {from}");
        before = from;
    }
}

/// A picture is the same wherever it lies and however little of it is seen; and a point of it is where it has to be: its middle in the middle, as
/// large as it takes to leave nothing free.
#[test]
fn a_picture_is_the_same_wherever_it_lies() {
    let worst = all(seeds() * 10, |seed| {
        let mut rng = Rng::new(seed);
        let mut n = |a: i32, b: i32| a + rng.below((b - a) as u64) as i32;
        // a colour that changes evenly says where each of its points has gone
        let (w, h) = (n(8, 90), n(8, 90));
        let even = Drawing::solid(w, (0..w * h).map(|i| { let v = |at: i32, of: i32| (at * 255 / (of - 1)) as u32; v(i % w, w) | v(i / w, h) << 8 | 0xff80_0000 }).collect());
        let any = Drawing::solid(w, (0..w * h).map(|_| n(0, 1 << 24) as u32 | 0xff00_0000).collect());
        let (r, radius) = (Rect::new(n(-30, 40), n(-30, 40), n(1, 70), n(1, 70)), n(0, 20));
        let within = Rect::new(n(-5, 40), n(-5, 40), n(1, 60), n(1, 60));
        const ALL: i32 = 72;
        let whole = Drawing::new(look(), false, ALL, ALL, |_, c| c.picture(&any, Rect::new(1, 1, r.w, r.h), radius));
        let part = Drawing::new(look(), false, SIDE, SIDE, |_, c| c.within(within, |c| c.picture(&any, r, radius)));
        let level = Drawing::new(look(), false, SIDE, SIDE, |_, c| c.within(within, |c| c.picture(&even, r, 0)));
        let scale = (r.w as f64 / w as f64).max(r.h as f64 / h as f64);
        let mut worst = 0.0f64;
        for y in 0..SIDE { for x in 0..SIDE {
            let i = (y * SIDE + x) as usize;
            let here = within.holds(x, y) && r.holds(x, y);
            assert_eq!(part.px()[i], if here { whole.px()[((y - r.y + 1) * ALL + x - r.x + 1) as usize] } else { 0 }, "seed {seed}: {w} x {h} in {r:?}, radius {radius}, of which {within:?} is seen, at {x} {y}");
            if !here { continue }
            let [red, green, ..] = level.px()[i].to_le_bytes();
            for (is, at, from, long, of) in [(red, x, r.x, r.w, w), (green, y, r.y, r.h, h)] {
                // the place in the picture, whose first point has its middle at a half; beyond the outermost points there is nothing more
                let p = ((at - from) as f64 + 0.5 - long as f64 / 2.0) / scale + of as f64 / 2.0 - 0.5;
                // one that is made smaller shows what lies about the place, and at its side that is on one hand only
                let wide = (0.5 / scale).max(0.5);
                let (lo, hi) = ((p - wide).max(0.0), (p + wide).min(of as f64 - 1.0));
                let (lo, hi) = (lo.min(of as f64 - 1.0) * 255.0 / (of as f64 - 1.0), hi.max(0.0) * 255.0 / (of as f64 - 1.0));
                let far = (lo - is as f64).max(is as f64 - hi).max(0.0);
                assert!(far < 3.0, "seed {seed}: {w} x {h} in {r:?}, at {x} {y}: {is}, and it is between {lo} and {hi}");
                worst = worst.max(far)
            }
        } }
        worst
    }).into_iter().fold(0.0, f64::max);
    println!("the worst: {worst} of 255");
}
/// Places are sets of points: what two have in common, and the smallest one that holds both.
#[test]
fn places_are_sets_of_points() {
    let mut rng = Rng::new(5);
    for _ in 0..9999 {
        let mut n = |a: i32, b: i32| a + rng.below((b - a) as u64) as i32;
        let [a, b] = [0; 2].map(|_| Rect::new(n(-9, 9), n(-9, 9), n(0, 9), n(0, 9)));
        let on = |f: &dyn Fn(i32, i32) -> bool| (-9..20).flat_map(|y| (-9..20).map(move |x| (x, y))).filter(|(x, y)| f(*x, *y)).collect::<Vec<_>>();
        assert_eq!(on(&|x, y| a.meet(b).holds(x, y)), on(&|x, y| a.holds(x, y) && b.holds(x, y)), "{a:?} and {b:?}");
        let both = on(&|x, y| a.holds(x, y) || b.holds(x, y));
        let ends = |f: &dyn Fn(&(i32, i32)) -> i32| both.iter().map(f).min().zip(both.iter().map(f).max()).unwrap_or((0, -1));
        let ((l, r), (t, d)) = (ends(&|p| p.0), ends(&|p| p.1));
        assert_eq!(on(&|x, y| a.join(b).holds(x, y)), on(&|x, y| (l..=r).contains(&x) && (t..=d).contains(&y)), "{a:?} and {b:?}");
    }
}
/// A point goes to a file and comes back as it was, however little of it there is.
#[test]
fn no_point_is_lost_in_a_file() {
    for a in 0..=255u32 { for c in 0..=a {
        let p = u32::from_le_bytes([c as u8, (a - c) as u8, (c / 2) as u8, a as u8]);
        assert_eq!(Drawing::read(1, vec![carb::whole(p)]).px(), [p], "{p:x}")
    } }
}
