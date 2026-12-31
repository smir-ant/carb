//! A Linux has no player that every machine is sure to have. What needs none is played here: files of the kind WAV, a recording for
//! one. Any other is honestly refused.
use super::{AT, IS, LONG, Relaxed, Said, is};
use alloc::{borrow::Cow, sync::Arc};
use carb::Last;
use carb_linux::{Runs, app, news, thread};
use carb_sound::{Tape, cookie, pulse::Talk, talks};
use core::sync::atomic::{AtomicBool, AtomicU32, Ordering::SeqCst};
static FILE: Last<Arc<Cow<'static, [u8]>>> = Last::new();
/// How many files there were; where to go in this one, `NONE` nowhere; whether it is to go on; somebody plays, or is about to.
static TURN: AtomicU32 = AtomicU32::new(0);
static TO: AtomicU32 = AtomicU32::new(NONE);
static GOES: AtomicBool = AtomicBool::new(false);
static RUNS: Runs = Runs::new(|| GOES.load(SeqCst), || plays(app()[0], false));
const NONE: u32 = u32::MAX;
pub fn open() {}
pub fn put(file: Cow<'static, [u8]>, _: &str) {
    GOES.store(false, SeqCst);
    let long = Tape::new(&file).map(|t| t.long());
    FILE.put(Arc::new(file));
    TURN.fetch_add(1, SeqCst);
    TO.store(NONE, SeqCst);
    is(if long.is_some() { Said::Rests } else { Said::Cannot } as u32, 0, long.unwrap_or(0))
}
pub fn go(on: bool) {
    if on == (IS.load(Relaxed) == Said::Plays as u32) || !matches!(IS.load(Relaxed), 2 | 3) { return }
    if on && AT.load(Relaxed) >= LONG.load(Relaxed) { AT.store(0, Relaxed) }
    IS.store(if on { Said::Plays } else { Said::Rests } as u32, Relaxed);
    GOES.store(on, SeqCst);
    if on && !RUNS.go(thread) { GOES.store(false, SeqCst); IS.store(Said::Rests as u32, Relaxed) }
}
pub fn to(ms: u32) { TO.store(ms, SeqCst) }
/// It says itself where it is.
pub fn look() {}
pub fn eye(_: bool) {}
/// Until it is to rest, there is another file, or it has come to its end.
fn plays(name: &str, mute: bool) {
    let (turn, file) = (TURN.load(SeqCst), FILE.with(|f| f.clone()));
    let Some(mut tape) = file.as_ref().and_then(|f| Tape::new(f)) else { return GOES.store(false, SeqCst) };
    tape.to(AT.load(Relaxed));
    // the device still has some of it when the last of it is given
    let (mut quiet, mut over) = (0, false);
    let went = talks(Talk::new(name, &cookie(), mute), &mut |_| (), &mut |t| {
        if TURN.load(SeqCst) != turn { return true }
        let to = TO.swap(NONE, SeqCst);
        if to != NONE { tape.to(to); quiet = 0 }
        t.gives(|rate| tape.next(rate).unwrap_or_else(|| { quiet += 1; over = quiet > rate / 10; [0; 2] }));
        AT.store(tape.at(), Relaxed);
        over || !GOES.load(SeqCst)
    });
    if TURN.load(SeqCst) == turn && (over || went.is_none()) { GOES.store(false, SeqCst); IS.store(Said::Rests as u32, Relaxed); if over { AT.store(LONG.load(Relaxed), Relaxed) } news() }
}
