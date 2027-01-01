use carb_laws::{all, all_that_answers, every_word_has_a_place, hold, lasts, same_at_any_rate};
use hello::Hello;
#[test]
fn the_laws_hold() { all(4, |seed| hold(|| Hello, |_, _| {}, seed, 100)); }
#[test]
fn the_end_does_not_depend_on_the_refresh_rate() { all(2, |seed| same_at_any_rate(|| Hello, seed)); }
#[test]
fn whatever_answers_is_tried() { assert_eq!(all_that_answers(|| Hello), 0); }
#[test]
fn it_lasts() { all(2, |seed| lasts(|| Hello, seed)); }
#[test]
fn every_word_has_its_place() { every_word_has_a_place(|_| Hello, &[|_| {}]); }
