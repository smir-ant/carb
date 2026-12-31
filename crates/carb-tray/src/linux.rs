//! Desktops have agreed on a sign that says by itself what it is (`StatusNotifierItem`, from KDE), and on a menu that is asked
//! for line by line (`dbusmenu`). Whoever shows them is one program, the watcher; where there is none, there is no such place.
use crate::Tray;
use alloc::{string::String, vec::Vec};
use carb::{Drawing, Grow, Last, Once, whole};
use carb_linux::{AWAY, KEEP, app, asked, bus::{Bus, Get, Line, Msg, Put}, ends, news, opens, picture, stays};
use core::sync::atomic::{AtomicBool, AtomicUsize, Ordering::Relaxed};

const WATCHER: [&str; 3] = ["org.kde.StatusNotifierWatcher", "/StatusNotifierWatcher", "org.kde.StatusNotifierWatcher"];
const VALUES: &str = "org.freedesktop.DBus.Properties";
const ITEM: &str = "/StatusNotifierItem";
const MENU: &str = "/MenuBar";
/// The sizes of a bar on a screen of 100, 150, 200 and 300 hundredths.
const SIDES: [i32; 4] = [22, 32, 48, 64];

static ALL: Once<&'static Tray> = Once::new();
static LANGUAGE: AtomicUsize = AtomicUsize::new(0);
static ON: AtomicBool = AtomicBool::new(false);
/// This desktop was asked, and has no place.
static NONE: AtomicBool = AtomicBool::new(false);
/// With it the desktop lets a window come forward.
static TOKEN: Last<String> = Last::new();
static LINE: Line = Line::new();

pub fn has_place() -> bool { !NONE.load(Relaxed) }
pub fn keep(all: &'static Tray, language: usize, on: bool) {
    let spoke = LANGUAGE.swap(language, Relaxed);
    // that copy has no window: it waits for the time of a notice
    if ON.swap(on, Relaxed) == on && (!on || spoke == language) || asked(KEEP) { return }
    ALL.set(all);
    if !on { LINE.cut(); return stays(false) }
    // a program that begins without its window waits for the bar
    if asked(AWAY) { stays(true) }
    if !LINE.open(Bus::session(), works, lost) { place(false) }
}
fn place(is: bool) { NONE.store(!is, Relaxed); stays(is); news() }
fn lost() { place(false) }

fn works(mut bus: Bus) {
    bus.listen("type='signal',sender='org.freedesktop.DBus',member='NameOwnerChanged',arg0='org.kde.StatusNotifierWatcher'");
    // the watcher may be there before the bar
    bus.listen("type='signal',interface='org.kde.StatusNotifierWatcher',member='StatusNotifierHostRegistered'");
    let mut shown = seeks(&mut bus);
    // the bar has gone, or is not there yet where the person is logging in: until it comes a hidden window stays so, and a slow
    // computer needs its time for that
    let mut gone = asked(AWAY);
    while let Some(said) = bus.waits(if gone { 20_000 } else { -1 }) {
        let (mut answers, mut comes, mut there) = (Vec::new(), false, None);
        if gone && !said { there = Some(false) }
        let goes_on = bus.hear(|mut m| {
            if m.answers == shown { let is = !m.failed && m.body.number() == Some(1); if is || !gone { there = Some(is) } }
            else if m.member == "NameOwnerChanged" { m.body.s(); m.body.s(); comes = !m.body.s().is_empty(); gone = !comes }
            else if m.member == "StatusNotifierHostRegistered" { comes = true }
            else if let Some((who, n)) = m.asks { let (kinds, b) = answer(m); answers.add((carb::own(who), n, kinds, b)); }
        });
        for (who, n, kinds, b) in answers { bus.answer((&who, n), kinds, b) }
        if there == Some(true) { let mut b = Put::default(); b.s(ITEM); let [who, path, about] = WATCHER; bus.call([who, path, about, "RegisterStatusNotifierItem"], "s", b); }
        if let Some(is) = there { gone = false; place(is) }
        // there is a new bar
        if comes { shown = seeks(&mut bus) }
        if !goes_on { return }
    }
}
/// Does anybody show signs here? The number of the question.
fn seeks(bus: &mut Bus) -> u32 {
    let ([who, path, about], mut b) = (WATCHER, Put::default());
    b.s(about).s("IsStatusNotifierHostRegistered");
    bus.call([who, path, VALUES, "Get"], "ss", b)
}
/// What kinds of values the answer has, and the answer.
fn answer(mut m: Msg<'_>) -> (&'static str, Put) {
    let (menu, mut b) = (m.path == MENU, Put::default());
    let kinds = match (m.about, m.member) {
        (VALUES, "GetAll") => { b.many(8, |b| for v in VALUES_OF.iter().filter(|v| v.0 == menu) { b.one().s(v.1); value(b, v.1); }); "a{sv}" }
        (VALUES, "Get") => { m.body.s(); value(&mut b, m.body.s()); "v" }
        (_, "Activate" | "SecondaryActivate") => { opens(TOKEN.take().unwrap_or_default()); "" }
        (_, "ProvideXdgActivationToken") => { TOKEN.put(carb::own(m.body.s())); "" }
        (_, "GetLayout") => { layout(&mut b, m.body.u()); "u(ia{sv}av)" }
        // of all, whichever was asked for: there are few
        (_, "GetGroupProperties") => { b.many(8, |b| for i in (0..=last()).chain([THIN]) { line(b.one(), i); }); "a(ia{sv})" }
        (_, "AboutToShow") => { b.u(0); "b" }
        (_, "AboutToShowGroup") => { b.many(4, |_| {}).many(4, |_| {}); "aiai" }
        (_, "Event") => { let (n, what) = (m.body.u(), m.body.s()); if what == "clicked" { press(n) } "" }
        (_, "EventGroup") => { let mut all: Get<'_> = m.body.many(8); while all.one() { let (n, what) = (all.u(), all.s()); if what == "clicked" { press(n) } let kind = all.g(); if all.skip(kind, 8).is_none() { break } all.u(); } b.many(4, |_| {}); "ai" }
        _ => "",
    };
    (kinds, b)
}
/// What the sign says of itself, and (`true`) what the menu does.
const VALUES_OF: [(bool, &str); 11] = [(false, "Category"), (false, "Id"), (false, "Title"), (false, "Status"), (false, "IconName"), (false, "IconPixmap"), (false, "ItemIsMenu"), (false, "Menu"), (false, "ToolTip"), (true, "Version"), (true, "Status")];
fn value(b: &mut Put, of: &str) {
    match of {
        "Category" => b.g("s").s("ApplicationStatus"),
        "Id" => b.g("s").s(app()[1]),
        "Title" => b.g("s").s(app()[0]),
        // a menu knows "normal" and "notice", and takes what it does not know for the first
        "Status" => b.g("s").s("Active"),
        "ItemIsMenu" => b.g("b").u(0),
        "Menu" => b.g("o").s(MENU),
        "IconPixmap" => { b.g("a(iiay)"); icon(b) }
        "ToolTip" => { b.g("(sa(iiay)ss)").one().s("").many(8, |_| {}).s(app()[0]).s("") }
        "Version" => b.g("u").u(3),
        _ => b.g("s").s(""),
    };
}
/// The picture in every size, each point as four bytes: how much of it there is, red, green, blue.
fn icon(b: &mut Put) -> &mut Put {
    b.many(8, |b| if let Some(a) = picture() { for side in SIDES {
        let d = Drawing::art(a, side, side);
        b.one().u(side as u32).u(side as u32).many(1, |b| for p in d.px() { let [r, g, bl, a] = whole(*p).to_le_bytes(); for v in [a, r, g, bl] { b.b(v); } });
    } })
}
/// The number of the last line: 1 is the first, and a thin line above the last has none of ours.
fn last() -> u32 { ALL.get().map_or(0, |t| t.all.len() as u32 + 1) }
const THIN: u32 = 1000;
/// A line and what is said of it.
fn line(b: &mut Put, n: u32) {
    b.u(n).many(8, |b| {
        if n == THIN { b.one().s("type").g("s").s("separator"); }
        else if n == 0 { b.one().s("children-display").g("s").s("submenu"); }
        else if let Some(t) = ALL.get() {
            let mut says = String::new();
            // one such sign stands before a letter that is to be pressed
            for c in t.line(n as usize - 1, LANGUAGE.load(Relaxed)).chars() { if c == '_' { says.add('_'); } says.add(c); }
            b.one().s("label").g("s").s(&says);
        }
    });
}
fn layout(b: &mut Put, from: u32) {
    line(b.u(1).one(), from);
    b.many(1, |b| if from == 0 {
        let last = last();
        for n in 1..=last {
            if n == last && n > 1 { line(b.g("(ia{sv}av)").one(), THIN); b.many(1, |_| {}); }
            line(b.g("(ia{sv}av)").one(), n);
            b.many(1, |_| {});
        }
    });
}
fn press(n: u32) {
    let Some(t) = ALL.get() else { return };
    if n == last() { return ends() }
    let Some(comes) = (n as usize).checked_sub(1).and_then(|n| t.press(n)) else { return };
    if comes { opens(TOKEN.take().unwrap_or_default()) }
    news()
}
