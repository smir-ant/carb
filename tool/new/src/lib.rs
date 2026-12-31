//! An app whole: it counts, and an element of its own shows how far. `cargo carb help` tells of every word here and of all the others.
#![no_std]
#![forbid(unsafe_code)]
extern crate alloc;
mod font { carb::font!(); }
use carb::{Align, App, Build, Len::{Dp, Fill}, Look, Role};
use carb::form;

/// The colours by day and by night, and the letters. `Role` says what a colour is for, and here is what it is.
static LOOK: Look = Look { light: |r| match r {
    Role::Page => [244, 245, 248, 255], Role::Card => [255, 255, 255, 255], Role::Well => [230, 233, 242, 255], Role::Text => [24, 26, 32, 255],
    Role::Dim => [104, 108, 120, 255], Role::Accent => [62, 84, 190, 255], Role::OnAccent => [255, 255, 255, 255], Role::Mark => [212, 219, 248, 255],
    Role::Glass => [250, 251, 255, 140], Role::Scrim => [20, 22, 30, 110], Role::Wash => [24, 26, 32, 30],
    Role::Red => [190, 60, 60, 255], Role::Green => [50, 124, 84, 255], Role::Blue => [50, 110, 190, 255], Role::Gold => [226, 170, 60, 255],
}, dark: |r| match r {
    Role::Page => [21, 22, 26, 255], Role::Card => [32, 34, 40, 255], Role::Well => [44, 47, 56, 255], Role::Text => [234, 236, 242, 255],
    Role::Dim => [148, 152, 164, 255], Role::Accent => [142, 160, 246, 255], Role::OnAccent => [18, 20, 32, 255], Role::Mark => [58, 66, 110, 255],
    Role::Glass => [40, 42, 50, 150], Role::Scrim => [0, 0, 0, 150], Role::Wash => [234, 236, 242, 40],
    Role::Red => [236, 128, 122, 255], Role::Green => [112, 196, 146, 255], Role::Blue => [120, 172, 240, 255], Role::Gold => [240, 196, 100, 255],
}, text: &font::TEXT, bold: &font::BOLD };

/// All that the app knows. The screen is asked for it again after every message, and only what has changed is painted.
#[derive(Default)]
pub struct Page { count: u32 }
/// All that can happen.
#[derive(Clone, Copy, PartialEq)]
pub enum Msg { Less, More, Is(u32) }

impl App for Page {
    type Msg = Msg;
    fn look() -> &'static Look { &LOOK }
    fn update(&mut self, m: Msg) {
        match m {
            Msg::Less => self.count = self.count.saturating_sub(1),
            Msg::More => self.count = (self.count + 1).min(999),
            Msg::Is(n) => self.count = n,
        }
    }
    /// Runs once: what is on the screen is said here, and what it shows are functions of the state.
    fn screen(u: &mut Build<Self, (), Msg>) {
        u.scroll(|u| {
            u.col(|u| {
                u.text(|_, _, t| { t.str("How many?"); }).font(26, 34).bold().wide(Fill).lines(2);
                u.text(|p, _, t| { t.num(p.count); }).font(48, 56).bold();
                u.row(|u| {
                    form::button(u, |_, _, t| { t.str("Less"); }, Msg::Less);
                    form::main(u, |_, _, t| { t.str("More"); }, Msg::More);
                }).gap(12);
                // seen only when there is something to say
                u.when(|p, _| p.count > 9, |u| { u.text(|_, _, t| { t.str("More than ten fingers can show."); }).ink(Role::Dim).wide(Fill).lines(3); });
                u.row(|u| for n in 1..=5 { dot(u, n) }).gap(10);
            }).pad(24, 20, 24, 20).gap(16).align(Align::Start);
        }).full().bg(Role::Page);
    }
}
/// An element of one's own is a function like this: a shape painted by hand, which says what a tap on it sends.
fn dot(u: &mut Build<Page, (), Msg>, n: u32) {
    u.stack(|u| {
        u.draw_with(0, 0, move |p, _| p.count >= n, |on, r, c| c.round(r, r.w, 0, if on { Role::Accent } else { Role::Well })).full();
    }).size(Dp(44), Dp(44)).tap(Msg::Is(n));
}
fn start() -> Page { Page::default() }
carb::main!(start);
