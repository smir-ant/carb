use super::*;
use std::{sync::Mutex, vec::Vec};

/// The statics are one for the whole program, and tests run side by side.
static ONE: Mutex<()> = Mutex::new(());
fn spot_at(near: u32, when: u32) -> Spot { Spot { lat: 1, lon: -1, near, when } }

/// The way of Vincenty over the ellipsoid of the satellites, right to a millimetre: what `metres` is judged by.
fn exact(a: (i32, i32), b: (i32, i32)) -> f64 {
    let (big, f) = (6_378_137.0f64, 1.0 / 298.257_223_563);
    let small = big * (1.0 - f);
    let r = |x: i32| (x as f64 / 1e7).to_radians();
    let (u1, u2, l) = (((1.0 - f) * r(a.0).tan()).atan(), ((1.0 - f) * r(b.0).tan()).atan(), r(b.1) - r(a.1));
    let ((s1, c1), (s2, c2)) = (u1.sin_cos(), u2.sin_cos());
    let mut la = l;
    for _ in 0..200 {
        let (sl, cl) = la.sin_cos();
        let ss = ((c2 * sl).powi(2) + (c1 * s2 - s1 * c2 * cl).powi(2)).sqrt();
        if ss == 0.0 { return 0.0 }
        let cs = s1 * s2 + c1 * c2 * cl;
        let si = ss.atan2(cs);
        let sa = c1 * c2 * sl / ss;
        let ca = 1.0 - sa * sa;
        let m = if ca == 0.0 { 0.0 } else { cs - 2.0 * s1 * s2 / ca };
        let c = f / 16.0 * ca * (4.0 + f * (4.0 - 3.0 * ca));
        let next = l + (1.0 - c) * f * sa * (si + c * ss * (m + c * cs * (2.0 * m * m - 1.0)));
        if (next - la).abs() < 1e-12 {
            let u = ca * (big * big - small * small) / (small * small);
            let k = 1.0 + u / 16384.0 * (4096.0 + u * (-768.0 + u * (320.0 - 175.0 * u)));
            let g = u / 1024.0 * (256.0 + u * (-128.0 + u * (74.0 - 47.0 * u)));
            let d = g * ss * (m + g / 4.0 * (cs * (2.0 * m * m - 1.0) - g / 6.0 * m * (4.0 * ss * ss - 3.0) * (4.0 * m * m - 3.0)));
            return small * k * (si - d)
        }
        la = next;
    }
    f64::NAN
}

#[test] fn between_cities() {
    let (moscow, petersburg, london, new_york, sydney, quito) = ((557_558_000, 376_173_000), (599_343_000, 303_351_000), (515_074_000, -1_278_000), (407_128_000, -740_060_000), (-338_688_000, 1_512_093_000), (-1_807_000, -784_678_000));
    for (a, b, km) in [(moscow, petersburg, 634), (london, new_york, 5585), (moscow, sydney, 14_496), (london, sydney, 16_994), (quito, new_york, 4563)] {
        let (m, e) = (metres(a, b), exact(a, b));
        assert!((m as f64 / 1000.0 - km as f64).abs() < km as f64 * 0.005, "{m} metres and not {km} km");
        assert!((m as f64 - e).abs() < e * 0.002, "{m} and not {e}");
        assert_eq!(m, metres(b, a), "the way back is as long");
    }
}
#[test] fn near_and_far_and_at_the_ends_of_the_map() {
    // a step of a metre or so, a street, a town; everywhere on the earth, over the line where the days change too
    let mut worst = 0.0f64;
    for lat in (-89..=89).step_by(7) { for lon in (-180..180).step_by(23) { for step in [90, 9_000, 900_000, 90_000_000] { for (n, e) in [(1, 0), (0, 1), (1, 1), (-1, 1)] {
        let a = (lat * 10_000_000, lon * 10_000_000);
        let b = ((a.0 + n * step).clamp(-900_000_000, 900_000_000), a.1 + e * step);
        let (m, x) = (metres(a, b) as f64, exact(a, b));
        if x.is_nan() { continue }
        assert!((m - x).abs() <= 1.0 + x * 0.002, "{m} and not {x} from {a:?} to {b:?}");
        if x > 1000.0 { worst = worst.max((m - x).abs() / x) }
    } } } }
    assert!(worst < 0.002, "{worst}");
    assert_eq!(metres((0, 1_799_999_000), (0, -1_799_999_000)), 22, "over the line where the days change");
    assert_eq!(metres((557_558_000, 376_173_000), (557_558_000, 376_173_000)), 0);
    let half = metres((900_000_000, 0), (-900_000_000, 0));
    assert!((19_964_000..20_044_000).contains(&half), "from pole to pole {half}");
}
#[test] fn no_number_breaks_the_distance() {
    let odd = [i32::MIN, i32::MIN + 1, -1_800_000_001, -900_000_001, -1, 0, 1, 900_000_001, 1_800_000_001, i32::MAX];
    for a in odd { for b in odd { for c in odd { for d in odd { assert!(metres((a, b), (c, d)) < 20_100_000) } } } }
}
#[test] fn a_better_place_wins() {
    let said = |old: (u32, u32), new: (u32, u32)| better(spot_at(new.0, new.1), spot_at(old.0, old.1));
    assert!(said((800, 100), (12, 101)), "finer");
    assert!(!said((12, 100), (800, 101)), "rough, a second after a fine one");
    assert!(said((12, 100), (800, 130)), "rough, but the fine one is half a minute old");
    assert!(said((12, 100), (15, 101)), "as fine, and newer");
    assert!(!said((12, 100), (12, 50)), "as fine, and older");
}
#[test] fn it_works_only_while_it_may() {
    let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
    let p = Place { live: true, said: Said::Nothing };
    let looks = || carb::look(0, || (p.at(), p.said())).0;
    carb::seen(true);
    assert_eq!(looks(), (None, Said::Nothing));
    is(May::YES);
    keep(spot_at(10, 100));
    assert_eq!(looks(), (None, Said::Waits), "where it was before it began to look");
    keep(spot_at(10, 100));
    assert_eq!(looks(), (Some(spot_at(10, 100)), Said::Here));
    is(May::NO);
    assert_eq!((looks(), MAY.works()), ((None, Said::No), false), "what the person takes back is forgotten at once");
    // switched off for the whole machine, or nothing to know it by: it waits for that to change
    for (n, said) in [(OFF, Said::No), (BLIND, Said::Cannot)] { is(n); assert_eq!((looks(), MAY.works()), ((None, said), true)); }
    carb::seen(false);
    is(May::NOTHING);
}
#[test] fn what_is_kept_is_what_was_found() {
    let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
    forget();
    for s in [Spot { lat: -338_688_000, lon: 1_512_093_000, near: 4, when: 1_800_000_000 }, Spot { lat: 515_074_000, lon: -1_278_000, near: 0, when: u32::MAX }] {
        keep(s);
        assert_eq!(spot(), Some(s));
    }
    forget();
}
#[test] fn what_is_no_place_is_not_taken() {
    let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
    forget();
    for (lat, lon, near, when) in [(f64::NAN, 0.0, 1.0, 1), (0.0, f64::INFINITY, 1.0, 1), (90.1, 0.0, 1.0, 1), (0.0, -180.1, 1.0, 1), (0.0, 0.0, f64::NAN, 1), (0.0, 0.0, -1.0, 1), (0.0, 0.0, 1.0, 0)] { found(lat, lon, near, when); assert_eq!(spot(), None, "{lat} {lon} {near} {when}"); }
    found(-33.86880004, 151.20929996, 1e300, 7);
    assert_eq!(spot(), Some(Spot { lat: -338_688_000, lon: 1_512_093_000, near: u32::MAX, when: 7 }), "to the nearest, on both sides of zero");
    forget();
}
#[test] fn in_the_laws_it_is_somewhere_as_soon_as_it_is_asked() {
    let mut p = Place::default();
    assert_eq!((p.at(), p.said()), (None, Said::Nothing));
    p.ask();
    assert!(p.at().is_some() && p.said() == Said::Here);
    let all: Vec<u32> = p.at().iter().map(|s| s.near).collect();
    assert_eq!(all, [20]);
}
