//! A browser makes sound on a thread of its own that has no way into this program. So a second copy of the program lives
//! there (`web.js`), and it makes the sound. A wave is a constant and lies in both copies at one place: its address is all
//! that goes over.
use crate::{RUNS, STOPS, Wave, ask, asked, mix::Mix};
use carb::Last;
use core::sync::atomic::Ordering::SeqCst;
/// A browser takes so many frames at once.
const FRAMES: usize = 128;
static MIX: Last<(Mix, [[i16; 2]; FRAMES])> = Last::new();
carb_web::exports! {
    // the copy is told, and asked for the next frames; null: there is nothing to hear
    fn sound_play(w: &'static Wave) { ask(w) }
    fn sound_stop() { STOPS.fetch_add(1, SeqCst); }
    fn sound_frames(rate: u32) -> *const [i16; 2] {
        MIX.with(|m| {
            let (mix, out) = m.get_or_insert_with(|| (Mix::new(rate), [[0; 2]; FRAMES]));
            for f in out.iter_mut() { *f = mix.next() }
            if mix.rests() { core::ptr::null() } else { out.as_ptr() }
        })
    }
}
pub fn open() {}
/// One word goes over for each: where the wave lies, or 0, stop.
pub fn start() -> bool { asked().for_each(|w| tell(core::ptr::from_ref(w).expose_provenance() as u32)); RUNS.store(false, SeqCst); true }
pub fn stop() { tell(0) }
fn tell(at: u32) { carb_web::ask("sound", &[carb_web::Word::N(at)]) }
