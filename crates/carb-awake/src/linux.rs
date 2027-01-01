//! Two are asked, for no desktop has only one who turns the screen off. The window says it in the words of its desktop:
//! Wayland and X11 both have some. And the service of the desktop, which may count for itself, is told on the bus: that of KDE
//! hears nothing else on X11. Either forgets it as soon as we are gone.
use super::{HELD, Relaxed, SHOWN};
use carb_linux::{app, bus::{Bus, Line, Put}, lit, news};
const SAVER: &str = "org.freedesktop.ScreenSaver";
static LINE: Line = Line::new();
pub fn open() {}
/// The service lets go when the line ends.
pub fn work(on: bool) -> bool {
    HELD.store(lit(on), Relaxed);
    if on { LINE.open(Bus::session(), |mut b| {
        let mut p = Put::default();
        p.s(app()[1]).s(app()[0]);
        let asked = b.call([SAVER, "/org/freedesktop/ScreenSaver", SAVER, "Inhibit"], "ss", p);
        while b.waits(-1).is_some() && b.hear(|m| if m.answers == asked && !m.failed && SHOWN.works() { HELD.store(true, Relaxed); news() }) {}
    }, || {}); } else { LINE.cut() }
    on
}
