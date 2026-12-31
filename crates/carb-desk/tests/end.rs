//! The window is closed, or the machine is switched off: what the person did last is on the disk before the program is gone.
use carb::{App, Build, Look};
use carb_desk::Win;
use carb_laws::look::look;
use carb_store::{Files, Keeps, Slot, Start, Store, Text};
use std::cell::Cell;

carb_store::keep! { Kept; table Note, NewNote = 1 { text: Text = 1 } }
struct Page(Store);
impl App for Page {
    type Msg = ();
    fn look() -> &'static Look { look() }
    fn screen(u: &mut Build<Self, (), ()>) { u.space(); }
    fn update(&mut self, (): ()) {}
}
impl Keeps for Page { type Kept = Kept; fn store(&mut self) -> &mut Store { &mut self.0 } }
thread_local! {
    static NOW: Cell<u32> = const { Cell::new(0) };
    /// Until then somebody holds the file.
    static HELD: Cell<u32> = const { Cell::new(0) };
    static WRITTEN: Cell<usize> = const { Cell::new(0) };
}
#[derive(Default)]
struct Disk;
impl Files for Disk {
    fn open(&mut self, _: bool) -> bool { NOW.get() >= HELD.get() }
    fn write(&mut self, b: &[u8]) -> bool { WRITTEN.set(b.len()); true }
    fn sync(&mut self) -> bool { true }
    fn rename(&mut self) -> bool { true }
    fn sync_names(&mut self) -> bool { true }
}
/// Closed at 10 000, with something new, and the file held until `held`: how much is written, and how long the program is still there.
fn closed(failed_at: Option<u32>, held: u32) -> (usize, u32) {
    let start = |mut s: Store| { s.add(NewNote { text: "what the person did last" }); Page(s) };
    let (slot, mut w) = (Slot::new(), Win::new(start.window(|| Some(Vec::new()), || 1_800_000_000_000 + NOW.get() as u64)));
    slot.at(());
    HELD.set(held);
    WRITTEN.set(0);
    if let Some(at) = failed_at { NOW.set(at); w.keep(&slot); slot.save(Disk); w.keep(&slot); }
    NOW.set(10_000);
    w.drain::<_, Disk>(&slot, || NOW.get(), || NOW.set(NOW.get() + 50));
    (WRITTEN.get(), NOW.get() - 10_000)
}
#[test]
fn what_was_done_last_is_on_the_disk() {
    assert!(closed(None, 0).0 > 20 && closed(None, 0).1 == 0, "nobody holds the file");
    for (failed_at, held) in [(None, 10_001), (Some(9_500), 9_501), (Some(9_990), 11_500), (Some(8_000), 12_000)] {
        let (written, took) = closed(failed_at, held);
        assert!(written > 20 && took <= 3000, "the last writing failed at {failed_at:?}, the file was held until {held}: {written} B written after {took} ms");
    }
    let (written, took) = closed(None, u32::MAX);
    assert!(written == 0 && (2900..3200).contains(&took), "nothing can be written: it ends all the same, after {took} ms");
}
