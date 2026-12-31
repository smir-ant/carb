//! A second page, which comes over the first one: a list of any length that is kept, by days, with all that a person does to
//! it. What stands in a row is asked of the store, and only of the rows that are seen.
use crate::{kept::{ALL, Is, NewTask, OPEN, Task}, page::{Msg, Page, Ui, over, small}, year::date};
use alloc::string::String;
use carb::{Art, Align::*, Build, Canvas, Grow, Len::*, Out, Rect, Role::{self, *}};
use carb::form::{button, check, main, segments};
use carb::store::{Id, Of, Row as Told, Store};
use carb::words::say;

/// `edits`: the task in the window, none if it is a new one. `gone`: the one deleted a moment ago.
#[derive(Default)]
pub struct List { pub shows: bool, pub writes: bool, /** which wish it is, and the row the list goes to */ goes: (u32, u32), edits: Option<Id<Task>>, gone: Option<Id<Task>>, title: String, day: u32, tag: u8 }
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Do { Shows(bool), Toggle(Id<Task>), HideDone, /** to the first task of this day, or of the next that has one */ Today, New, Edit(Id<Task>), /** so many days from now */ Day(u32), Tag(u8), Save, Delete, Restore, Hundred }
/// A line of the list; `first`: its day begins here.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Row { id: Id<Task>, first: bool }

impl Page {
    pub(crate) fn lists(&mut self, d: Do) {
        // a deletion can be taken back until the person does something else
        let gone = self.list.gone.take();
        match d {
            Do::Shows(is) => self.list.shows = is,
            Do::Toggle(id) => { let done = self.store.get(id).is_some_and(|t| t.get(Task::done)); self.store.put(id, Task::done, !done); }
            Do::HideDone => { let on = self.store.one(Is::hide_done); self.store.set(Is::hide_done, !on) }
            Do::Today => {
                let (mut from, mut to) = (0, self.count());
                while from < to { let i = from + (to - from) / 2; if self.day(i) < Some(self.today) { from = i + 1 } else { to = i } }
                self.list.goes = (self.list.goes.0.wrapping_add(1), from);
            }
            Do::New => {
                if self.list.edits.take().is_some() { self.list.title.clear() }
                (self.list.writes, self.list.day, self.list.tag) = (true, self.today, 0);
            }
            Do::Edit(id) => if let Some(t) = self.store.get(id) {
                self.list.title.clear();
                self.list.title.add(t.get(Task::title));
                (self.list.writes, self.list.edits, self.list.day, self.list.tag) = (true, Some(id), t.get(Task::day), t.get(Task::tag));
            },
            Do::Day(d) => self.list.day = self.today + d,
            Do::Tag(t) => self.list.tag = t,
            Do::Save => if self.can_save() {
                let (title, day, tag) = (core::mem::take(&mut self.list.title), self.list.day, self.list.tag);
                match self.list.edits.take() {
                    Some(id) if self.store.put(id, Task::title, &title) => { self.store.put(id, Task::day, day); self.store.put(id, Task::tag, tag); }
                    // a new one, or one that another window has deleted meanwhile
                    _ => { self.store.add(NewTask { title: &title, day, done: false, tag }); }
                }
                self.list.writes = false;
            },
            Do::Delete => if let Some(id) = self.list.edits.take() {
                self.store.delete(id);
                self.list.title.clear();
                (self.list.writes, self.list.gone) = (false, Some(id));
            },
            Do::Restore => if let Some(id) = gone { self.store.restore(id); },
            Do::Hundred => for i in 0..100 { let mut s = String::new(); self.say().task_n(&mut Out(&mut s), i + 1); self.store.add(NewTask { title: &s, day: self.today + i / 4, done: i % 5 == 3, tag: (i % 4) as u8 }); },
        }
    }
    fn can_save(&self) -> bool { !self.list.title.trim_ascii().is_empty() }
    fn shown(&self) -> Of<Task> { if self.store.one(Is::hide_done) { OPEN } else { ALL } }
    fn count(&self) -> u32 { self.store.count(self.shown()) }
    fn row(&self, i: u32) -> Row { Row { id: self.store.nth(self.shown(), i).unwrap_or(Id::new(0)), first: i.checked_sub(1).is_none_or(|before| self.day(before) != self.day(i)) } }
    fn day(&self, i: u32) -> Option<u32> { Some(self.store.get(self.store.nth(self.shown(), i)?)?.get(Task::day)) }
    fn task(&self, r: Row) -> Option<Told<'_, Task>> { self.store.get(r.id) }
    fn is_done(&self, r: Row) -> bool { self.task(r).is_some_and(|t| t.get(Task::done)) }
    fn day_name(&self, day: u32, t: &mut Out) {
        match day.wrapping_sub(self.today) as i32 {
            0 => { t.str(self.say().today()); } 1 => { t.str(self.say().tomorrow()); } -1 => { t.str(self.say().yesterday()); }
            _ => { let (y, m, d) = date(day); t.two(d).str(".").two(m).str(".").num(y); }
        }
    }
}
pub static LEFT: Art = carb::art!(24, "M15 4 17 6 11 12 17 18 15 20 7 12Z");
fn dot(t: u32, r: Rect, c: &mut Canvas) { c.round(r, r.w, 0, colour(t)) }
fn colour(t: u32) -> Role { match t { 0 => Green, 1 => Blue, 2 => Gold, _ => Red } }
fn line(u: &mut Build<Page, Row, Msg>) {
    u.col(|u| {
        u.when(|_, r| r.first, |u| { u.text(|p, r, t| if let Some(x) = p.task(r) { p.day_name(x.get(Task::day), t) }).font(14, 20).bold().ink(Dim).pad(18, 16, 6, 16); });
        u.row(|u| {
            u.stack(|u| { u.draw(24, 24, |p, r| p.is_done(r), |on, r, c| carb::form::square(i32::from(on) * 1024, r, c)); }).size(Dp(48), Dp(48)).align(Center).radius(24).tap_with(|r| Msg::List(Do::Toggle(r.id)));
            u.text(|p, r, t| if let Some(x) = p.task(r) { t.str(x.get(Task::title)); }).wide(Fill).lines(3).pad(8, 8, 8, 0)
                .strike(|p, r| p.is_done(r)).ink_by(|p, r| if p.is_done(r) { Dim } else { Text });
            u.draw(10, 10, |p, r| p.task(r).map_or(0, |t| t.get(Task::tag) as u32), dot);
        }).pad(2, 18, 2, 6).min_h(56).tap_with(|r| Msg::List(Do::Edit(r.id)));
    });
}
pub fn page(u: &mut Ui) {
    u.page(|p, _| p.list.shows, Msg::List(Do::Shows(false)), |u| { u.stack(|u| {
        u.col(|u| {
            u.row(|u| {
                u.stack(|u| { u.draw(24, 24, |_, _| false, |_, r, c| c.icon(&LEFT, r, Text)); }).size(Dp(48), Dp(48)).align(Center).radius(24).tap(Msg::List(Do::Shows(false)));
                u.text(say!(tasks)).font(24, 32).bold().wide(Fill).lines(2);
            }).pad(8, 16, 4, 6);
            u.col(|u| {
                u.row(|u| { main(u, say!(new_task), Msg::List(Do::New)); button(u, say!(today), Msg::List(Do::Today)); }).gap(8);
                check(u, say!(hide_done), |p| p.store.one(Is::hide_done), Msg::List(Do::HideDone));
                small(u, |p, _, t| if p.store.count(ALL) == 0 { t.str(p.say().no_tasks()); } else { p.say().left(t, p.store.count(OPEN)) });
                u.when(|p, _| p.store.count(ALL) == 0, |u| { button(u, say!(hundred), Msg::List(Do::Hundred)); });
            }).gap(6).pad(0, 16, 6, 16);
            u.list(|p, _| p.count(), |p, _, i| p.row(i), line).goes(|p, _| p.list.goes);
        }).full().max_w(760);
        u.fade(|p, _| p.list.gone.is_some(), |u| { u.col(|u| {
            u.space();
            u.row(|u| { u.text(say!(deleted)).wide(Fill).lines(2); button(u, say!(restore), Msg::List(Do::Restore)); }).gap(8).pad(8, 8, 8, 18).bg(Card).radius(30);
        }).full().max_w(760).pad(0, 16, 20, 16); });
    }).full().align(Center); });
    over(u, |p, _| p.list.writes, |p, _, t| { t.str(if p.list.edits.is_some() { p.say().task() } else { p.say().new_task() }); }, |u| {
        u.write(|p, _, t| { t.str(&p.list.title); }, |p, t| p.list.title = t).hint(say!(what_to_do)).enter(Msg::List(Do::Save)).ready().lines(6).pad(12, 14, 12, 14).bg(Well).radius(12);
        segments(u, |p, n| p.list.day == p.today + n, |n| Msg::List(Do::Day(n)), &[(0, say!(today)), (1, say!(tomorrow)), (7, say!(in_a_week))]);
        u.row(|u| for t in 0..4 { u.stack(|u| { u.draw_with(30, 30, move |p, _| (t, p.list.tag as u32 == t), |(t, on), r, c| { if on { c.round(r, r.w, (r.w / 15).max(1), Text) } dot(t, r.inset(r.w / 6), c) }); }).size(Dp(48), Dp(48)).align(Center).radius(24).tap(Msg::List(Do::Tag(t as u8))); });
        u.row(|u| {
            main(u, say!(save), Msg::List(Do::Save));
            button(u, say!(cancel), Msg::Shut);
            u.when(|p, _| p.list.edits.is_some(), |u| { button(u, say!(remove), Msg::List(Do::Delete)); });
        }).gap(8);
    });
}
/// Something to look at, for the checks.
pub fn fill(s: &mut Store, n: u32) {
    for i in 0..n { s.add(NewTask { title: ["Купить билеты", "Записаться к врачу и взять с собой прошлые заключения", "Полить цветы", "Call mom"].get((i * 7 % 4) as usize).copied().unwrap_or(""), day: 20_000 + i / 6, done: i % 5 == 3, tag: (i * 3 % 4) as u8 }); }
}
