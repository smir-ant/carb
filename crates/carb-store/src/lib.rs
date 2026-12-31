//! What an app keeps between its runs. The app reads and writes rows in memory, at once; every change is a fact with a
//! stamp, and of two facts about one cell the later wins, on any device and in any order. So the file is a list of facts,
//! a second window is told the same facts, and another device can be.
//!
//! Nothing is to be remembered here: whatever one update has changed is written as a whole without a word from the app,
//! an app that takes a `Store` and does not hand it back does not compile, and a screen that hides trouble fails a law.
#![no_std]
#![forbid(unsafe_code)]
extern crate alloc;
mod disk;
mod slot;
#[cfg(feature = "keep")] mod store;
#[cfg(feature = "keep")] mod table;
#[cfg(feature = "keep")] #[doc(hidden)] pub mod wire;
#[cfg(feature = "keep")] mod xxh;
use alloc::{boxed::Box, vec::Vec};
use core::mem::ManuallyDrop;
use carb::{App, Live, Window};
#[cfg(feature = "keep")] use carb::{Job, Keeper};
pub use disk::{Files, work};
pub use slot::Slot;
#[cfg(feature = "keep")] pub use store::{Store, Trouble};
#[cfg(feature = "keep")] pub use table::{Field, Id, Keep, Kind, List, New, Of, Row, Shape, Single, Table, Text, each_once};
#[doc(hidden)] pub type Bytes = Vec<u8>;

/// An app with a store: `start` takes it, `store` shows where it is.
#[cfg(feature = "keep")]
pub trait Keeps: App { /** What it keeps: the type that `keep!` has made. */ type Kept: Keep; /** Where it has the store. */ fn store(&mut self) -> &mut Store; }
/// The keeper of such an app.
#[cfg(feature = "keep")]
pub struct Stored;
#[cfg(feature = "keep")]
impl<A: Keeps> Keeper<A> for Stored {
    fn job(a: &mut A) -> Option<Job> { a.store().job() }
    fn saved(a: &mut A, ok: bool) { a.store().saved(ok) }
    fn heard(a: &mut A, j: &Job) { a.store().heard(j) }
}
/// How an app begins: `fn start() -> App`, or `fn start(store: Store) -> App` if it keeps something. The type of `start`
/// decides, and an app of the first kind carries nothing of the second.
pub trait Start<How> {
    /// It has a store.
    const KEEPS: bool;
    /// The window of such an app. `saved`: what lies on the disk, read only if it is asked for.
    fn window(self, saved: impl FnOnce() -> Option<Vec<u8>>, clock: fn() -> u64) -> Box<dyn Live>;
}
impl<A: App, F: FnOnce() -> A> Start<()> for F {
    const KEEPS: bool = false;
    fn window(self, _: impl FnOnce() -> Option<Vec<u8>>, _: fn() -> u64) -> Box<dyn Live> { Box::new(ManuallyDrop::new(Window::new(self()))) }
}
#[cfg(feature = "keep")]
impl<A: Keeps, F: FnOnce(Store) -> A> Start<Stored> for F {
    const KEEPS: bool = true;
    fn window(self, saved: impl FnOnce() -> Option<Vec<u8>>, clock: fn() -> u64) -> Box<dyn Live> {
        Box::new(ManuallyDrop::new(Window::<A, Stored>::keeping(self(Store::open(A::Kept::LISTS, saved().as_deref(), clock)))))
    }
}
