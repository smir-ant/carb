//! A desktop reads what it offers with a program from a page about it: `carb_linux::offers`. Pressed, a shortcut starts the
//! program with a word (`shortcut:2`), and that hands it to the one that runs.
use crate::{Shortcut, Shortcuts};
use alloc::{string::String, vec::Vec};
use carb::{Grow, Out, Rect, Role};
use carb_linux::{KEEP, SHORTCUT, asked, offers, opened_with, path};
pub const IS: bool = true;
pub fn opened() -> Option<u32> { opened_with(SHORTCUT) }
pub fn open(all: &'static Shortcuts, language: usize) {
    // that copy has no window: it waits for the time of a notice
    if asked(KEEP) { return }
    let mut each = Vec::new();
    for s in all.all {
        let (mut word, mut name) = (String::new(), String::new());
        Out(&mut word).str(SHORTCUT).str(":").num(s.id);
        Out(&mut name).str("shortcut-").num(s.id).str(".svg");
        let Some(p) = path(&name) else { return };
        each.add((word, s.name(language), p));
    }
    offers(all.mark(language), &each, |i| all.all.get(i).map_or(String::new(), |s| svg(all, s)));
}
/// A sign on a round ground, as sharp as the desktop wants it.
fn svg(all: &Shortcuts, s: &Shortcut) -> String {
    let mut to = String::new();
    let mut o = Out(&mut to);
    let fill = |o: &mut Out, r| { let [r, g, b, _] = (all.look.light)(r); o.str("fill=\"rgb(").num(r as u32).str(",").num(g as u32).str(",").num(b as u32).str(")\""); };
    o.str("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"64\" height=\"64\" viewBox=\"0 0 100 100\"><circle cx=\"50\" cy=\"50\" r=\"50\" ");
    fill(&mut o, Role::Accent);
    let [w, h] = s.icon.size.map(|v| v.max(1) as i32);
    o.str("/><svg x=\"20\" y=\"20\" width=\"60\" height=\"60\" viewBox=\"0 0 ").num(w as u32).str(" ").num(h as u32).str("\"><path ");
    fill(&mut o, Role::OnAccent);
    o.str(" d=\"");
    // what is past its edge a picture within a picture does not show
    for i in 0..s.icon.shapes.len() { s.icon.path(i, Rect::new(0, 0, w, h), &mut o) }
    o.str("\"/></svg></svg>");
    to
}
