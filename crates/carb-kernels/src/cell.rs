//! Two places where threads meet, and one call of the system leaves something for the next.
use alloc::vec::Vec;
use core::{cell::UnsafeCell, sync::atomic::{AtomicBool, AtomicU8, Ordering::{AcqRel, Acquire, Release}}};

/// Said once and read by everybody; what is said later is not heard.
pub struct Once<T> { said: AtomicU8, is: UnsafeCell<Option<T>> }
// SAFETY: `is` is written by the one thread whose exchange has made `said` 1, and that comes once; read only after it is 2.
unsafe impl<T: Send + Sync> Sync for Once<T> {}
impl<T> Once<T> {
    /// Nothing is said yet: for a `static`.
    pub const fn new() -> Once<T> { Once { said: AtomicU8::new(0), is: UnsafeCell::new(None) } }
    /// Says it, if nobody has.
    pub fn set(&self, v: T) {
        if self.said.compare_exchange(0, 1, AcqRel, Acquire).is_err() { return }
        // SAFETY: as above.
        unsafe { *self.is.get() = Some(v) };
        self.said.store(2, Release);
    }
    /// What was said.
    pub fn get(&self) -> Option<&T> {
        if self.said.load(Acquire) < 2 { return None }
        // SAFETY: as above.
        unsafe { (*self.is.get()).as_ref() }
    }
}
impl<T> Default for Once<T> { fn default() -> Once<T> { Once::new() } }

/// What one thread leaves for another, or one call of the system for the next; of things that are brought, the newest. Whoever
/// comes while it is in use waits, so nobody keeps it for long.
pub struct Last<T> { busy: AtomicBool, is: UnsafeCell<Option<T>> }
// SAFETY: `is` is touched only by the thread that has made `busy` true, until it makes it false.
unsafe impl<T: Send> Sync for Last<T> {}
impl<T> Last<T> {
    /// Nothing lies there: for a `static`.
    pub const fn new() -> Last<T> { Last { busy: AtomicBool::new(false), is: UnsafeCell::new(None) } }
    /// Does something with what lies there, while nobody else can.
    pub fn with<R>(&self, f: impl FnOnce(&mut Option<T>) -> R) -> R {
        while self.busy.swap(true, Acquire) { core::hint::spin_loop() }
        // SAFETY: as above.
        let r = f(unsafe { &mut *self.is.get() });
        self.busy.store(false, Release);
        r
    }
    /// Lays it there, in the place of what lay there.
    pub fn put(&self, v: T) { let _was = self.with(|is| is.replace(v)); }
    /// Said once.
    pub fn take(&self) -> Option<T> { self.with(Option::take) }
}
/// And of things of which none may be lost, all.
impl<T> Last<Vec<T>> { /** Lays it behind the others. */ pub fn add(&self, v: T) { self.with(|is| crate::one_more(is.get_or_insert_with(Vec::new), v)) } }
impl<T> Default for Last<T> { fn default() -> Last<T> { Last::new() } }
/// One thread brings, another takes: nothing comes twice, nothing comes torn, and the last one comes.
#[test]
fn the_newest_goes_from_one_thread_to_another() {
    extern crate std;
    static L: Last<std::vec::Vec<u32>> = Last::new();
    const N: u32 = 100_000;
    let brings = std::thread::spawn(|| for n in 1..=N { L.put(std::vec![n; 3]) });
    let mut was = 0;
    // whether it is over is asked first: so what came last is still found, and nobody waits for what is lost
    while { let over = brings.is_finished(); if let Some(v) = L.take() { assert!(v.len() == 3 && v.iter().all(|x| *x == v[0]) && v[0] > was, "{v:?} after {was}"); was = v[0] } !over } {}
    brings.join().expect("the other thread");
    assert_eq!((was, L.take()), (N, None));
}
/// While one has it, another one waits, and comes as soon as it is free.
#[test]
fn whoever_comes_meanwhile_waits() {
    extern crate std;
    static L: Last<u32> = Last::new();
    static CAME: AtomicU8 = AtomicU8::new(0);
    std::thread::scope(|s| {
        L.with(|is| {
            s.spawn(|| { CAME.store(1, Release); L.with(|_| CAME.store(2, Release)) });
            while CAME.load(Acquire) == 0 { std::thread::yield_now() }
            for _ in 0..50 { std::thread::sleep(core::time::Duration::from_millis(2)); assert!(CAME.load(Acquire) == 1, "two have it at once") }
            *is = Some(7);
        });
    });
    assert_eq!((CAME.load(Acquire), L.take()), (2, Some(7)));
}
#[test]
fn many_threads_lose_nothing() {
    extern crate std;
    static ALL: Last<Vec<u32>> = Last::new();
    let mut all = Vec::new();
    std::thread::scope(|s| {
        let they = [0, 1, 2, 3].map(|t| s.spawn(move || for i in 0..1000 { ALL.add(t * 1000 + i) }));
        while { let over = they.iter().all(|t| t.is_finished()); all.extend(ALL.take().unwrap_or_default()); !over } {}
    });
    for t in 0..4 { assert!(all.iter().filter(|n| **n / 1000 == t).copied().eq(t * 1000..t * 1000 + 1000), "each in its order") }
}
