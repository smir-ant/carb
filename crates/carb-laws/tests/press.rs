//! What is pressed shows it, whatever colour it stands on and however that colour came there.
use carb::{App, Build, Canvas, Look, Rect, Role};
use carb_laws::{all, all_that_answers, hold, look::look};
use std::sync::LazyLock;

/// Grounds of all kinds, greys and strong colours, each by day and by night; what lies over what is pressed is as thin as in the apps.
static LOOK: LazyLock<Look> = LazyLock::new(|| Look { light: |r| if r == Role::Wash { [21, 22, 26, 28] } else { one(r, 0) }, dark: |r| if r == Role::Wash { [236, 238, 244, 36] } else { one(r, 6) }, ..*look() });
fn one(r: Role, by: usize) -> [u8; 4] { let [a, b, c] = ALL.iter().position(|a| *a == r).and_then(|i| GROUNDS.get((i + by) % ALL.len())).copied().unwrap_or([255; 3]); [a, b, c, 255] }
const GROUNDS: [[u8; 3]; 13] = [[0; 3], [90; 3], [143; 3], [144; 3], [255; 3], [255, 0, 0], [0, 140, 0], [0, 255, 0], [0, 0, 255], [255, 255, 0], [255, 120, 255], [0, 200, 255], [232, 89, 12]];
const ALL: [Role; 13] = [Role::Page, Role::Card, Role::Well, Role::Text, Role::Dim, Role::Accent, Role::OnAccent, Role::Mark, Role::Glass, Role::Red, Role::Green, Role::Blue, Role::Gold];
struct Wall { on: usize }
fn role(w: &Wall) -> Role { ALL.get(w.on).copied().unwrap_or(Role::Page) }
fn paint(n: u32, r: Rect, c: &mut Canvas) { if let Some(role) = ALL.get(n as usize) { c.round(r, 20, 0, *role) } }
impl App for Wall {
    type Msg = u8;
    fn look() -> &'static Look { &LOOK }
    fn screen(u: &mut Build<Self, (), u8>) {
        u.col(|u| {
            // its own ground, one of what it stands on, one painted by a thing in it, one that such a thing says it has
            u.text(|_, _, t| { t.str("own"); }).pad(12, 16, 12, 16).bg_by(|w, _| role(w)).radius(20).tap(0);
            u.row(|u| { u.text(|_, _, t| { t.str("of another"); }).pad(12, 16, 12, 16).radius(9).tap(1); }).pad(9, 9, 9, 9).bg_by(|w, _| role(w));
            u.stack(|u| { u.draw(0, 0, |w, _| w.on as u32, paint).full(); u.text(|_, _, t| { t.str("painted"); }).pad(12, 16, 12, 16); }).radius(20).tap(2);
            u.stack(|u| { u.space().full().bg_by(|w, _| role(w)).radius(9); u.text(|_, _, t| { t.str("in it"); }).pad(12, 16, 12, 16); }).radius(9).tap(3);
            u.text(|_, _, t| { t.str("of the page"); }).pad(12, 16, 12, 16).tap(4);
        }).gap(8).full().bg(Role::Page);
    }
    fn update(&mut self, _: u8) {}
}
fn wall<const N: usize>() -> Wall { Wall { on: N } }
#[test]
fn a_press_shows_on_every_colour() {
    let make: [fn() -> Wall; ALL.len()] = [wall::<0>, wall::<1>, wall::<2>, wall::<3>, wall::<4>, wall::<5>, wall::<6>, wall::<7>, wall::<8>, wall::<9>, wall::<10>, wall::<11>, wall::<12>];
    for (i, f) in make.into_iter().enumerate() { assert_eq!(all_that_answers(f), 5, "on {i}") }
}
#[test]
fn the_laws_hold() { all(24, |seed| hold(|| Wall { on: seed as usize % ALL.len() }, |w, r| w.on = r.below(ALL.len() as u64) as usize, seed, 200)); }
