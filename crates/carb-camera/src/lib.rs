//! What the camera sees, live, in the app's own window. For the app it is a picture like any other, and whatever may lie over a
//! picture may lie over it: a frame, the outline of a face, a word.
//!
//! There is no "begin" and no "stop": the camera works while something on the screen shows it, and not a moment longer. Only a
//! photo that was asked for is still taken: whoever has pressed goes on at once to where it will stand.
//!
//! ```ignore
//! u.when(|p, _| p.camera.may(), |u| { u.picture(|p, _| p.camera.see(if p.selfie { Side::Front } else { Side::Back })).wide(Fill).high(420).radius(18); });
//! u.when(|p, _| !p.camera.may(), |u| button(u, "Включить камеру", Msg::Camera));      // `camera.ask()`
//! while let Some(photo) = page.camera.take() { … }        // in `news`: always, for it brings what `see` shows; a photo after `snap`
//! ```
//!
//! Where there is none: `said` is `Cannot`, and a `when` with `may` has something else in its place.
#![no_std]
#[cfg(test)] extern crate std;
extern crate alloc;
use alloc::vec::Vec;
pub use carb::Stands as Said;
use carb::{Drawing, Every, Last, May, Once};
use core::sync::atomic::{AtomicBool, AtomicU32, Ordering::{Relaxed, SeqCst}};
#[cfg(any(windows, target_os = "linux", test))] mod jpeg;
carb::sys!(android web windows linux);

#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
/// Which of the cameras.
pub enum Side {
    /// Away from the person.
    #[default] Back,
    /// Towards the person; they see themselves as in a mirror, and a photo is as others see them. The camera of a computer is
    /// one of these.
    Front,
}
/// `default()`: a camera that is not real and sees one grey picture as soon as it is asked for, for the laws.
#[derive(Default)]
pub struct Camera { live: bool, now: Option<Seen>, /** a photo that is not real */ snapped: bool }
/// A picture, and which side has seen it.
struct Seen { by: u32, is: Drawing }
impl Camera {
    /// That of this machine. Once, where the app starts.
    pub fn open() -> Camera { sys::open(); Camera { live: true, ..Camera::default() } }
    /// What this side sees now, upright; nothing while it begins. Who reads this wants to see it, and the camera works for it. A
    /// machine that has only one of the two shows that one.
    pub fn see(&self, side: Side) -> Option<&Drawing> {
        let side = side as u32;
        if self.live {
            // the other one from now on: the same work, begun anew, when the photo of this one is there
            if !shoots() && SIDE.swap(side, Relaxed) != side { MAY.anew() }
            MAY.read()
        }
        self.now.as_ref().filter(|s| s.by == side || !self.live || sys::UNDER).map(|s| &s.is)
    }
    /// How it stands: why there is nothing to `see`.
    pub fn said(&self) -> Said {
        if !self.live { return if self.now.is_some() { Said::Works } else { Said::Nothing } }
        MAY.stands(self.now.is_some())
    }
    /// The person lets it: there is something to `see`, now or in a moment.
    pub fn may(&self) -> bool { self.said().may() }
    /// There are two sides to choose from.
    pub fn both(&self) -> bool { !self.live || HAS.load(Relaxed) & BOTH != 0 }
    /// There is a light beside the one that works now.
    pub fn has_light(&self) -> bool { !self.live || HAS.load(Relaxed) & LIGHT != 0 }
    /// Switches the light, until the camera stops or the other side is shown.
    pub fn light(&self, on: bool) { if self.live { sys::light(on) } }
    /// Asks the person, by the question of the system, where it wants that; after a tap, or a browser does not ask. Who has
    /// refused for good is led to the settings, if the system has a way there.
    pub fn ask(&mut self) { if self.live { sys::ask() } else { self.now = grey() } }
    /// Takes a photo, as fine as this camera can: `take` has it a moment later.
    pub fn snap(&mut self) { if !self.live { self.snapped = true } else if MAY.works() { SHOOTS.store(true, Relaxed); SINCE.is_due(0); sys::snap() } }
    /// Always in `news`: from now on `see` has the newest picture. A photo after `snap`: a JPEG as a file has it, for `carb::image`
    /// to read, or to keep. One without a byte did not come out.
    pub fn take(&mut self) -> Option<Vec<u8>> {
        if !self.live { return core::mem::take(&mut self.snapped).then(Vec::new) }
        let new = NEW.take();
        if !MAY.works() && !sys::UNDER { self.now = None } else if new.is_some() && let Some(old) = core::mem::replace(&mut self.now, new) && !sys::UNDER { SPARE.put(old.is.into_px()) }
        let photo = PHOTO.take();
        // it is there, or the camera is not
        if photo.is_some() || MAY.last() != May::YES { SHOOTS.store(false, Relaxed) }
        photo
    }
    /// `f` looks at what comes, up to ten times in a second, on a thread aside: neither the window nor the camera waits for it, and
    /// what comes meanwhile it does not see. For `carb::code`. Said once, where the app starts.
    pub fn each(&self, f: Reads) { if self.live { EACH.set(f) } }
}
/// How light each point is, how far one row is from the next, and how wide and high it is, as the camera lies. `true`: `news` has
/// something new.
pub type Reads = fn(&[u8], usize, [usize; 2]) -> bool;
fn grey() -> Option<Seen> { let px = carb::gather((0..64 * 48).map(|i| if i / 64 / 8 % 2 == i % 64 / 8 % 2 { 0xFF70_7070 } else { 0xFF90_9090 })); Some(Seen { by: 0, is: Drawing::solid(64, px) }) }

/// What the machine has, a bit for each.
static HAS: AtomicU32 = AtomicU32::new(0);
const BOTH: u32 = 1;
const LIGHT: u32 = 2;
/// The side that is wanted.
static SIDE: AtomicU32 = AtomicU32::new(0);
// the only way to the real one, which would see the room of whoever tries this: no test has it
static MAY: May = May::new(|| if !cfg!(test) { sys::look() }, |on| {
    if !on { rests() }
    cfg!(test) && on || !cfg!(test) && sys::work(on)
}).holds(shoots);
/// A photo was asked for, and is on its way. There are systems that lose one and say nothing: five seconds are enough for any.
fn shoots() -> bool {
    if SHOOTS.load(Relaxed) && SINCE.is_due(5000) { SHOOTS.store(false, Relaxed) }
    SHOOTS.load(Relaxed)
}
static SHOOTS: AtomicBool = AtomicBool::new(false);
static SINCE: Every = Every::new();
/// The newest picture, on its way to the window; the room of one that was shown, for the next; and the photo.
static NEW: Last<Seen> = Last::new();
static SPARE: Last<Vec<u32>> = Last::new();
static PHOTO: Last<Vec<u8>> = Last::new();
static EACH: Once<Reads> = Once::new();
/// One for whoever looks aside, whether that goes on, and how many pictures there were.
#[allow(dead_code)]
static LOOK: Last<(Vec<u8>, usize)> = Last::new();
static LOOKS: AtomicBool = AtomicBool::new(false);
static CAME: AtomicU32 = AtomicU32::new(0);

/// Nothing of what was seen stays in memory.
fn rests() { SHOOTS.store(false, Relaxed); NEW.take(); SPARE.take(); LOOK.take(); HAS.fetch_and(!LIGHT, Relaxed); }
#[allow(dead_code)]
fn has(what: u32, yes: bool) { if yes { HAS.fetch_or(what, Relaxed); } else { HAS.fetch_and(!what, Relaxed); } }
/// Room for a picture of `n` points. `None`: nobody looks any more.
#[allow(dead_code)]
fn room(n: usize) -> Option<Vec<u32>> {
    // one that was never shown has room too
    let mut px = SPARE.take().or_else(|| NEW.take().map(|s| s.is.into_px())).unwrap_or_default();
    if px.len() != n { drop(px); px = carb::points(n) }
    (n > 0 && MAY.works()).then_some(px)
}
/// The camera has brought a picture, `w` wide. `false`: nobody looks any more.
#[allow(dead_code)]
fn sees(by: u32, w: usize, px: Vec<u32>) -> bool {
    let is = Drawing::solid(w as i32, px);
    if EACH.get().is_some() && CAME.fetch_add(1, Relaxed).is_multiple_of(3) && !LOOKS.swap(true, SeqCst) {
        let mut light = carb::bytes(is.px().len());
        carb_kernels::grey::grey(&mut light, is.px());
        LOOK.put((light, w));
        sys::aside()
    }
    NEW.put(Seen { by, is });
    // it may have been stopped meanwhile
    if !MAY.works() { rests(); return false }
    true
}
/// On a thread aside.
#[allow(dead_code)]
fn looked() { if let (Some(f), Some((light, w))) = (EACH.get(), LOOK.take()) { f(&light, w, [w, light.len().checked_div(w).unwrap_or(0)]); } LOOKS.store(false, SeqCst) }
#[cfg(test)] mod tests;
