use super::{WHICH, is, sees as saw};
use alloc::borrow::Cow;
use carb::{Drawing, Last, Rect};
use carb_android::{java::JBytes, news};
use core::sync::atomic::{AtomicI32, Ordering::Relaxed};
/// The file, and its number: a player that was put away may still ask for something.
static FILE: Last<Cow<'static, [u8]>> = Last::new();
static TURN: AtomicI32 = AtomicI32::new(0);
mod java {
    use super::*;
    carb_android::part! { "carb/play/Play"; java { fn put(turn: i32, size: i32, name: &str); fn go(on: i32); fn to(ms: i32); fn look(); fn eye(on: i32); fn at(x: i32, y: i32, w: i32, h: i32); }
        rust {
            is(_e, said: i32, at: i32, long: i32) -> () { super::is(said as u32, at.max(0) as u32, long.max(0) as u32); news() }
            sees(_e, w: i32, h: i32) -> () { saw(WHICH.load(Relaxed), Drawing::under(w, h, super::at)); news() }
            // on a thread of the player; nothing: there is no more
            bytes(e, turn: i32, at: i32, n: i32) -> JBytes {
                e.bytes(&FILE.with(|f| f.as_ref().filter(|_| turn == TURN.load(Relaxed)).and_then(|f| f.get(at.max(0) as usize..)).map(|f| carb::gather(f.iter().take(n.max(0) as usize).copied())).unwrap_or_default()))
            }
        } }
}
fn at(r: Rect) { java::at(r.x, r.y, r.w, r.h); }
pub use java::open;
pub fn put(file: Cow<'static, [u8]>, name: &str) { let (n, turn) = (file.len() as i32, TURN.fetch_add(1, Relaxed) + 1); FILE.put(file); java::put(turn, n, name); }
pub fn go(on: bool) { java::go(on as i32); }
pub fn to(ms: u32) { java::to(ms as i32); }
pub fn look() { java::look(); }
pub fn eye(on: bool) { java::eye(on as i32); }
