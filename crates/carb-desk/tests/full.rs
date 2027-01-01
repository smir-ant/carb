//! A window over the whole screen has nothing of a window: no strip, no buttons, and a way out all the same.
#![cfg(feature = "full")]
use carb::{App, Build, Hold, Key, Look, Rect, Window};
use carb_desk::{Bar, Event, FULL, Then, Win};
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};

static HEARD: AtomicU32 = AtomicU32::new(0);
struct Page;
impl App for Page {
    type Msg = ();
    fn look() -> &'static Look { carb_laws::look::look() }
    fn screen(u: &mut Build<Page, (), ()>) { u.stack(|_| {}).high(2000); }
    fn update(&mut self, (): ()) {}
    fn news(&mut self) { HEARD.fetch_add(1, Relaxed); }
}
/// What the window paints by itself, over the page.
fn own(w: &mut Win) -> Option<Rect> { let mut under = Rect::ZERO; let d = w.draw(0, |_, _, o| under = o); assert_eq!(d.own.as_ref().map_or(Rect::ZERO, |o| o.0), under); d.own.map(|o| o.0) }

#[test]
fn a_whole_window_has_neither_strip_nor_buttons() {
    let mut w = Win::new(Box::new(Window::<Page>::new(Page)));
    w.looks(256, false, false);
    w.hears(Event::Size(800, 600, false), 0);
    let (high, close) = (Bar::high(256), (790, 10));
    assert!(own(&mut w).is_some() && w.button(close.0, close.1).is_some() && w.strip(400, 10) == Some(None), "an ordinary one has them");
    let back = |w: &mut Win| w.hears(Event::Stroke(Key::Back, Hold::default()), 0);
    back(&mut w);
    assert_eq!(FULL.wanted(), None, "the key that goes back leaves a window that is not whole as it is");
    for i in 0..2 {
        w.full(true);
        assert!(FULL.is() && w.button(close.0, close.1).is_none() && w.strip(400, 10).is_none() && own(&mut w).is_none(), "over the whole screen a window still has its strip or its buttons");
        w.looks(256, i == 0, false);
        assert!(w.strip(400, high - 1).is_none() && own(&mut w).is_none(), "the person has chosen other colours, and the strip is back over a whole page");
        assert_eq!(HEARD.load(Relaxed), 1, "the app hears once what it was started with");
        assert!(matches!(back(&mut w), Then::Nothing) && FULL.wanted() == Some(0) && FULL.wanted().is_none(), "there is no way out of a whole window");
        w.full(false);
        assert!(!FULL.is() && own(&mut w).is_some() && w.strip(400, high - 1).is_some(), "back again, the window has no strip or no buttons");
    }
}
