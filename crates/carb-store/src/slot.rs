//! One job between two threads: the window's, which offers it and later asks how it ended, and whichever does it. No
//! picture ever waits for the disk, and nobody has to remember whose turn it is.
use crate::{Files, work};
use carb::{Job, Last, Once};
use core::sync::atomic::{AtomicU8, Ordering::{AcqRel, Acquire, Release}};

const FREE: u8 = 0;
const OFFERED: u8 = 1;
const HELD: u8 = 2;
const DONE: u8 = 3;
const FAILED: u8 = 4;
/// `P`: where the files are, in the words of the system. Until that is said there is no slot.
pub struct Slot<P> { place: Once<P>, state: AtomicU8, job: Last<Job> }
impl<P> Slot<P> {
    /// Nothing is to be written yet.
    pub const fn new() -> Slot<P> { Slot { place: Once::new(), state: AtomicU8::new(FREE), job: Last::new() } }
    fn turn(&self, from: u8, to: u8) -> bool { self.state.compare_exchange(from, to, AcqRel, Acquire).is_ok() }
    /// Before anything else.
    pub fn at(&self, place: P) { self.place.set(place) }
    /// Where it writes to.
    pub fn place(&self) -> Option<&P> { self.place.get() }
    /// `false`: the last job is not over.
    pub fn free(&self) -> bool { self.place().is_some() && self.state.load(Acquire) == FREE }
    /// Only when `free`; `false`: it was not, and the job is lost.
    pub fn offer(&self, j: Job) -> bool {
        let ok = self.place().is_some() && self.turn(FREE, HELD);
        if ok { self.job.put(j); self.state.store(OFFERED, Release) }
        ok
    }
    /// How the last job ended; said once.
    pub fn ended(&self) -> Option<bool> { if self.turn(DONE, FREE) { Some(true) } else if self.turn(FAILED, FREE) { Some(false) } else { None } }
    /// Does the job that is offered, if there is one, on whatever thread; `false`: it failed.
    pub fn save(&self, mut files: impl Files) -> bool {
        if !self.turn(OFFERED, HELD) { return true }
        let ok = self.job.take().is_some_and(|j| work(&mut files, &j));
        self.state.store(if ok { DONE } else { FAILED }, Release);
        ok
    }
}
