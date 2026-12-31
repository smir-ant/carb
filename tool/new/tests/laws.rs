//! What holds for every app of carb (`cargo carb help laws`), tried on this one with random fingers.
use carb::Env;
use carb_laws::{all, all_that_answers, every_word_has_a_place, hold, lasts, picture, same_at_any_rate};
use {lib}::Page;

#[test]
fn the_laws_hold() { all(8, |seed| hold(Page::default, |_, _| {}, seed, 200)); }
#[test]
fn the_end_does_not_depend_on_the_refresh_rate() { all(4, |seed| same_at_any_rate(Page::default, seed)); }
#[test]
fn whatever_answers_is_tried() { assert!(all_that_answers(Page::default) > 6) }
#[test]
fn it_lasts() { all(4, |seed| lasts(Page::default, seed)); }
#[test]
fn every_word_has_its_place() { every_word_has_a_place(|_| Page::default(), &[|_| {}]); }

/// No law: a look at the app for whoever cannot open a window. `cargo test look -- --ignored` writes `dist/day.png` and `dist/night.png`.
#[test]
#[ignore = "it only writes two pictures"]
fn look() { for (file, dark) in [("dist/day.png", false), ("dist/night.png", true)] { picture(file, Page::default(), Env { w: 720, h: 1280, dp: 512, sp: 512, dark, ..Env::EMPTY }) } }
