//! The day of an app: it ends at midnight, and the clock on the wall may be changed by hand at any time.
use carb::{App, Build, Look, Window};
use carb_laws::look::look;
use std::{cell::RefCell, sync::atomic::{AtomicU64, Ordering::Relaxed}};

thread_local! { static TOLD: RefCell<Vec<u32>> = const { RefCell::new(Vec::new()) } }
struct Page;
impl App for Page {
    type Msg = ();
    fn look() -> &'static Look { look() }
    fn screen(u: &mut Build<Self, (), ()>) { u.space(); }
    fn update(&mut self, (): ()) {}
    fn today(&mut self, day: u32) { TOLD.with_borrow_mut(|t| t.push(day)) }
    fn news(&mut self) { TOLD.with_borrow_mut(|t| t.push(NEWS)) }
}
const HOUR: u64 = 3_600_000;
const NEWS: u32 = u32::MAX;
static CLOCK: AtomicU64 = AtomicU64::new(0);

#[test]
fn the_day_is_told_in_time() {
    carb::clock(|| CLOCK.load(Relaxed));
    let mut w: Box<dyn carb::Live> = Box::new(Window::new(Page));
    let mut at = |t: u64, now: u32| { CLOCK.store(t, Relaxed); w.frame(now).wake };
    assert_eq!(at(100 * 24 * HOUR + 23 * HOUR + 30 * 60_000, 0), 1_800_000, "it is midnight in half an hour");
    // the same day goes on: that is no news
    assert_eq!(at(100 * 24 * HOUR + 23 * HOUR + 40 * 60_000, 600_000), 1_200_000);
    // nobody touches anything; the person sets the clock by hand: that is seen within the hour
    let wait = at(101 * 24 * HOUR + HOUR, 1_800_000);
    assert!(wait <= HOUR as u32, "it looks at the date again only in {wait} ms, and the clock may be set by hand");
    assert!(at(300 * 24 * HOUR, 1_800_000 + wait) <= HOUR as u32);
    // a part has news on another day, and no picture was asked for since: the app knows the day before it hears of that
    CLOCK.store(301 * 24 * HOUR, Relaxed);
    w.news();
    TOLD.with_borrow(|t| assert_eq!(**t, [100, 101, 300, 301, NEWS]));
}
