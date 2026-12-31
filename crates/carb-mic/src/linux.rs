//! The sound server of the desktop, which also hears. It asks nobody: what a program of the person may, all of them may.
use super::{MAY, May, RATE, hears};
pub use carb_linux::Runs;
use carb_linux::{app, thread, wait};
use carb_sound::{cookie, dial, pulse::Talk, talks};
pub fn open() { MAY.is(if dial().is_some() { May::YES } else { May::CANNOT }) }
/// One may have been plugged in meanwhile.
pub fn look() { if MAY.last() == May::CANNOT { open() } }
pub fn ask() { open() }
pub fn work(on: bool) -> bool { on && super::RUNS.go(thread) }
pub fn rests() { carb_linux::news(); wait(&[], 1000); }
pub fn listens() -> Option<()> { talks(Talk::listens(app()[0], &cookie(), RATE), &mut |b| { hears(b); }, &mut |t| { if t.own { MAY.is(May::CANNOT); carb_linux::news() } !MAY.works() }) }
