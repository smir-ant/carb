//! The polygon: every ability of carb on one page, to be tried with one's own hands on every system.
#![no_std]
extern crate alloc;
pub mod forms;
pub mod kept;
pub mod list;
pub mod look;
pub mod page;
mod say { carb::words::words!(); }
mod year;
use page::{Page, Parts};
#[cfg(not(feature = "proof"))]
fn start(store: carb::store::Store) -> Page { let parts = Parts::open(&store); Page::new(store, parts) }
/// The game that is played on every machine must find the same on each, and in every card.
#[cfg(feature = "proof")]
fn start(mut store: carb::store::Store) -> Page { page::fill(&mut store); let mut p = Page::new(store, Parts::default()); p.open = !0; p }
carb::main!(start);
