//! Two cards: what people choose and set with, and languages. The state is the app's own: an element keeps nothing.
use crate::{list::LEFT, page::{BELL_SIGN, DOWN, Msg, PEN, Page, UP, Ui, small}, say::HeShe};
use carb::{Art, Len::*, Out, Role::*, Spread};
use carb::form;
use carb::words::{flag, flags, say};

/// What is chosen: of several things a bit for each, of one its number.
pub struct Form { show: u8, first: u8, view: u8, quiet: bool, topics: u8, often: u8, days: u8, larger: u8, mark: u8, open: Option<List>, pub name: alloc::string::String, she: bool, apples: u32 }
/// The lists that open.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum List { Often, Days }
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Set { Show(u8), First(u8), View(u8), Quiet, Topic(u8), Often(u8), Day(u8), Size(u8), Mark(u8), List(List), She(bool), Less, More }
impl Default for Form { fn default() -> Form { Form { show: 0, first: 0, view: 1, quiet: false, topics: 1, often: 1, days: 0b10101, larger: 4, mark: 1, open: None, name: alloc::string::String::new(), she: false, apples: 3 } } }
impl Form {
    pub fn on(&mut self, s: Set) {
        match s {
            Set::Show(n) => self.show ^= 1 << n,
            Set::Topic(n) => self.topics ^= 1 << n,
            Set::Day(n) => self.days ^= 1 << n,
            Set::First(n) => self.first = n,
            Set::View(n) => self.view = n,
            Set::Quiet => self.quiet = !self.quiet,
            Set::Often(n) => (self.often, self.open) = (n, None),
            Set::Size(n) => self.larger = n,
            Set::Mark(n) => self.mark = n,
            Set::List(l) => self.open = if self.open == Some(l) { None } else { Some(l) },
            Set::She(she) => self.she = she,
            Set::Less => self.apples = self.apples.saturating_sub(1),
            Set::More => self.apples = (self.apples + 1).min(999),
        }
    }
}
impl Form { fn who(&self) -> HeShe { if self.she { HeShe::She } else { HeShe::He } } }
fn head(u: &mut Ui, says: form::Says<Page>) { u.text(says).font(13, 18).ink(Dim).wide(Fill).lines(3).pad(6, 0, 0, 0); }

pub fn elements(u: &mut Ui) {
    small(u, say!(elements_say));
    head(u, say!(show));
    form::checks(u, |p, n| p.form.show >> n & 1 == 0, |n| Msg::Set(Set::Show(n)), &[(0, say!(show_done)), (1, say!(show_undated)), (2, say!(show_calendar))]);
    head(u, say!(first_day));
    form::radios(u, |p, n| p.form.first == n, |n| Msg::Set(Set::First(n)), &[(0, say!(monday)), (1, say!(sunday))]);
    head(u, say!(view));
    form::segments(u, |p, n| p.form.view == n, |n| Msg::Set(Set::View(n)), &[(0, say!(day)), (1, say!(week)), (2, say!(month))]);
    form::switch(u, say!(remind), |p| !p.form.quiet, Msg::Set(Set::Quiet));
    head(u, say!(topics));
    form::chips(u, |p, n| p.form.topics >> n & 1 != 0, |n| Msg::Set(Set::Topic(n)), &[(0, say!(home)), (1, say!(work)), (2, say!(shopping)), (3, say!(sport))]);
    head(u, say!(repeats));
    form::select(u, |p, _| p.form.open == Some(List::Often), Msg::Set(Set::List(List::Often)), |p, n| p.form.often == n, |n| Msg::Set(Set::Often(n)), &[(0, say!(never)), (1, say!(each_day)), (2, say!(each_week)), (3, say!(each_month))]);
    head(u, say!(on_days));
    form::select_many(u, |p, _| p.form.open == Some(List::Days), Msg::Set(Set::List(List::Days)), |p, n| p.form.days >> n & 1 != 0, |n| Msg::Set(Set::Day(n)), say!(no_days), &[
        (0, say!(mon)), (1, say!(tue)), (2, say!(wed)), (3, say!(thu)), (4, say!(fri)), (5, say!(sat)), (6, say!(sun))]);
    head(u, |p, _, t| p.say().letter_size(t, p.form.larger as u32 + 12));
    form::slider(u, (12, 40), |p| p.form.larger as i32 + 12, |n| Msg::Set(Set::Size((n - 12) as u8)));
    head(u, say!(evenly));
    u.row(|u| for (n, (i, rgb)) in [(&PEN, 0xD6336C), (&BELL_SIGN, 0xE8590C), (&UP, 0x2B8A3E), (&DOWN, 0x1971C2), (&LEFT, 0x7048E8)].into_iter().enumerate() { mark(u, n as u8, i, rgb) }).spread(Spread::Between).wide(Fill);
}
/// An element of one's own is a function: this one is round, has a picture and no words, and its colours say which one is chosen.
fn mark(u: &mut Ui, n: u8, icon: &'static Art, rgb: u32) {
    u.draw_with(48, 48, move |p, _| (if p.form.mark == n { Some(rgb) } else { None }, icon), |(on, icon), r, c| {
        c.round(r, r.w, 0, on.map_or(Well, Own));
        c.icon(icon, r.inset(r.w * 7 / 24), on.map_or(Text, |_| Own(0xFFFFFF)))
    }).tap(Msg::Set(Set::Mark(n))).radius(24);
}

pub fn languages(u: &mut Ui) {
    small(u, say!(languages_say));
    u.write(|p, _, t| { t.str(&p.form.name); }, |p, t| p.form.name = t).hint(say!(your_name)).pad(11, 14, 11, 14).bg(Well).radius(12);
    form::segments(u, |p, she| p.form.she == she, |she| Msg::Set(Set::She(she)), &[(false, say!(he)), (true, say!(she))]);
    form::steps(u, |p, _, t| p.say().apples(t, p.form.apples), Msg::Set(Set::Less), Msg::Set(Set::More));
    // a sentence for him and one for her, and a number in it that is counted as this language counts
    u.text(|p, _, t| p.say().hello(t, |t: &mut Out| name(p, t))).font(18, 24).bold().wide(Fill).lines(9);
    u.text(|p, _, t| p.say().came(t, p.form.who(), |t: &mut Out| name(p, t), |t: &mut Out| p.say().apples(t, p.form.apples))).wide(Fill).lines(9);
    head(u, say!(all_flags));
    u.row(|u| for i in 0..flags::ALL.len() as u32 { u.draw_with(36, 27, move |_, _| i, |i, r, c| flag(flags::ALL.get(i as usize).copied(), r, c)); }).gap(8);
}
fn name(p: &Page, t: &mut Out) { t.str(if p.form.name.is_empty() { p.say().friend(p.form.who()) } else { &p.form.name }); }
