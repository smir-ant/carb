use carb_laws::{Rng, all, all_that_answers, every_word_has_a_place, hold, keeps, lasts, same_at_any_rate, seeds, tongues};
use carb::store::{Id, Keep, Keeps, Store};
use polygon::{kept::{ALL, Is, Kept, Task}, list::Do, page::{CARDS, Msg, Over, Page, Parts, fill}};

fn new(s: Store) -> Page { Page::new(s, Parts::default()) }
fn demo() -> Page { speaks("en") }
fn speaks(l: &str) -> Page { let mut s = Store::open(Kept::LISTS, Some(&[]), || 1 << 40); fill(&mut s); s.set(Is::language, l); all_open(new(s)) }
/// The first two are open already.
fn all_open(mut p: Page) -> Page { for n in 2..CARDS as u8 { carb::App::update(&mut p, Msg::Open(n)) } p }
/// The second page, with a long list or a short one.
fn list(l: &str) -> Page { let mut p = speaks(l); do_(&mut p, Do::Shows(true)); p }
fn do_(p: &mut Page, d: Do) { carb::App::update(p, Msg::List(d)) }
fn some(p: &mut Page, r: &mut Rng) -> Option<Id<Task>> { let all = p.store().count(ALL); (all > 0).then(|| p.store().nth(ALL, r.below(all as u64) as u32)).flatten() }
fn poke(p: &mut Page, r: &mut Rng) {
    if r.below(4) == 0 { do_(p, Do::Shows(r.below(3) > 0)) }
    if let Some(id) = some(p, r) {
        match r.below(4) {
            0 => { let title = p.store().get(id).map(|t| format!("{} ещё слово", t.get(Task::title))); if let Some(t) = title { p.store().put(id, Task::title, &t); } }
            1 => { p.store().delete(id); }
            2 => { carb::App::today(p, 20_000 + r.below(70) as u32); do_(p, Do::Today) }
            _ => do_(p, Do::HideDone),
        }
    }
    if r.below(9) == 0 { p.came(carb::files::File { name: String::new(), bytes: Vec::new(), how: carb::files::How::Picked }) }
    if r.below(3) == 0 { carb::App::update(p, Msg::Open(r.below(CARDS as u64) as u8)) }
    p.store().set(Is::note, &"слово ".repeat(r.below(30) as usize));
}
#[test]
fn the_laws_hold() {
    let speak = tongues();
    let seen = all(seeds() / 2, |seed| hold(|| (if seed % 2 == 0 { speaks } else { list })(&speak[seed as usize % speak.len()]), poke, seed, 400)).into_iter().reduce(|a, b| a + b).unwrap_or_default();
    println!("{seen:?}");
    assert!(seen.painted > 0 && seen.presses > 100 && seen.moving > 100 && seen.menus > 30 && seen.carried > 50, "a law had no case: {seen:?}");
}
#[test]
fn whatever_answers_is_tried() { let n = all_that_answers(demo); println!("{n} answer"); assert!(n > 180, "only {n} answer a finger") }
#[test]
fn it_lasts() { assert!(all(12, |seed| lasts(if seed % 2 == 0 { demo } else { || list("en") }, seed)).iter().sum::<usize>() > 100, "nothing was written") }
#[test]
fn the_end_does_not_depend_on_the_refresh_rate() { all(16, |seed| same_at_any_rate(if seed % 2 == 0 { demo } else { || list("en") }, seed)); }
#[test]
fn every_word_has_its_place() {
    fn say(p: &mut Page, m: Msg) { carb::App::update(p, m) }
    every_word_has_a_place(speaks, &[|_| {}, |p| for m in [Msg::Tap, Msg::Double, Msg::Hold, Msg::Count] { for _ in 0..999 { say(p, m) } }, |p| { say(p, Msg::Over(Over::Glass)); say(p, Msg::Where); say(p, Msg::Ask); say(p, Msg::Torch); say(p, Msg::Theme) }, |p| p.store().set(Is::note, ""), |p| { say(p, Msg::Soon); say(p, Msg::Over(Over::Alarm)) }, |p| say(p, Msg::Over(Over::Write)), |p| { say(p, Msg::Over(Over::Write)); say(p, Msg::Write) }, |p| say(p, Msg::Over(Over::Note))]);
    fn first(p: &mut Page) -> Option<Id<Task>> { p.store().nth(ALL, 0) }
    fn edit(p: &mut Page) { if let Some(id) = first(p) { p.store().put(id, Task::title, &"слово ".repeat(90)); do_(p, Do::Edit(id)) } }
    every_word_has_a_place(list, &[|_| {}, |p| do_(p, Do::HideDone), |p| do_(p, Do::New), edit, |p| { edit(p); do_(p, Do::Delete) }, |p| while let Some(id) = first(p) { p.store().delete(id); }]);
}
/// And the word is there before the next picture: a menu, or a shortcut, may ask for it.
#[test]
fn another_language_is_spoken_at_once() {
    let mut p = demo();
    for (n, l) in [(5, "ru"), (0, "en"), (4, "kk")] {
        carb::App::update(&mut p, Msg::Speak(n));
        assert_eq!(p.store().one(Is::language), l);
        assert_eq!(carb::Acts::word(&p, carb::Act::Cut), carb::Acts::word(&speaks(l), carb::Act::Cut));
    }
    assert_ne!(carb::Acts::word(&p, carb::Act::Cut), carb::Acts::word(&demo(), carb::Act::Cut));
}
#[test]
fn what_is_kept_is_there_again() { keeps(|s| all_open(new(s)), fill, include_str!("../kept.txt")) }
/// A telephone number, a date or a price from elsewhere has signs in it that are no letters: they take no room, and a space of any width is a
/// space. A letter that nobody has named here is a box all the same.
#[test]
fn what_a_text_brings_along_is_not_seen() {
    let look = <Page as carb::App>::look();
    for (f, bold) in [(look.text, false), (look.bold, true)] {
        let of = |t: &str| f.width(t, 20);
        for (theirs, ours) in [("\u{202a}+7 900\u{202c}", "+7 900"), ("30.\u{200e}12.\u{200f}2026", "30.12.2026"), ("пере\u{ad}нос\u{200b}", "перенос"), ("10\u{202f}000\u{a0}₽", "10 000 ₽"), ("\u{feff}a\u{2009}b\u{fe0f}", "a b"), ("\u{2066}x\u{2069}\u{2060}", "x")] {
            assert_eq!(of(theirs), of(ours), "bold: {bold}, {theirs:?}");
        }
        // a name from a Mac: the letters are in two signs each, and look the same but for a dot of forty; over a capital
        // letter the sign stands lower, for the font says elsewhere how much higher that one is
        let ink = |t: &str| {
            let d = carb::Drawing::new(<Page as carb::App>::look(), false, 60, 60, |_, c| { c.line(f, 40, 10 * 64, 0, 60, t, carb::Role::Text); });
            let dark = |x: usize, y: usize| d.px()[y * 60 + x] >> 24 > 99;
            let on: Vec<_> = (0..3600).map(|i| (i % 60, i / 60)).filter(|p| dark(p.0, p.1)).collect();
            [on.iter().map(|p| p.0).min(), on.iter().map(|p| p.0).max(), on.iter().map(|p| p.1).min(), on.iter().map(|p| p.1).max(), (0..60).find(|y| on.iter().any(|p| p.1 == *y) && !on.iter().any(|p| p.1 == y + 1))].map(|v| v.expect("nothing is painted"))
        };
        assert_eq!(of("И\u{306}Е\u{308}"), of("ЙЁ"));
        for (two, one) in [("и\u{306}", "й"), ("е\u{308}", "ё")] {
            let (a, b) = (ink(two), ink(one));
            assert!(of(two) == of(one) && a.iter().zip(b).all(|(a, b)| a.abs_diff(b) <= 1), "bold: {bold}, {one}: {a:?} and {b:?}");
        }
        assert!(of("\u{4e00}") > of(" ") && of("\u{2028}") > of(" "));
    }
}
