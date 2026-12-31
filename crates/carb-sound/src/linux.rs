//! The sound server of the desktop, over its socket. Who has none is silent.
use crate::{leaves, mix::Mix, over, pulse::{COOKIE, Talk}};
use alloc::{boxed::Box, vec::Vec};
use carb::Grow;
use carb_linux::{Fd, app, env, file, thread, wait};
use core::ffi::CStr;

pub fn open() {}
pub fn start() -> bool { thread(Box::new(work)) }
fn work() {
    let mut mix = Mix::new(0);
    loop {
        // it may begin anew under us
        if !(0..3).any(|_| sounds(&mut mix, app()[0], false).is_some()) { return over() }
        if leaves() { return }
    }
}
/// The path that a word of the desktop begins.
fn path(word: &CStr, more: &str) -> Option<Vec<u8>> { let mut p = Vec::new(); p.add(env(word)?.to_bytes()); p.add(more.as_bytes()); Some(p) }
pub fn dial() -> Option<Fd> {
    // `unix:/run/…`, or the path alone; what is on another computer is left alone
    let named = env(c"PULSE_SERVER").and_then(|s| s.to_bytes().split(|b| *b == b' ').map(|a| a.strip_prefix(b"unix:").unwrap_or(a)).find(|a| a.first() == Some(&b'/')));
    if let Some(p) = named { return Fd::dial(p) }
    [(c"PULSE_RUNTIME_PATH", "/native"), (c"XDG_RUNTIME_DIR", "/pulse/native")].iter().find_map(|(w, more)| Fd::dial(&path(w, more)?))
}
pub fn cookie() -> [u8; COOKIE] {
    [(c"PULSE_COOKIE", ""), (c"XDG_CONFIG_HOME", "/pulse/cookie"), (c"HOME", "/.config/pulse/cookie"), (c"HOME", "/.pulse-cookie")].iter()
        .find_map(|(w, more)| file(&path(w, more)?)?.first_chunk().copied()).unwrap_or([0; COOKIE])
}
/// Until there is nothing more to hear; `None`: there is no server, or it has gone.
fn sounds(mix: &mut Mix, name: &str, mute: bool) -> Option<()> { talks(Talk::new(name, &cookie(), mute), &mut |_| (), &mut |t| t.gives(|rate| { mix.rate = rate; mix.next() }) && mix.rests()) }
/// Until `over` says so; what is heard goes to `heard`. `None`: there is no server, or it has gone.
pub fn talks(mut talk: Talk, heard: &mut dyn FnMut(&[u8]), over: &mut dyn FnMut(&mut Talk) -> bool) -> Option<()> {
    let (server, mut got) = (dial()?, Vec::new());
    loop {
        if !server.send(&mut talk.out, &mut Vec::new()) { return None }
        // it asks many times a second; one that says nothing for so long is gone
        if wait(&[(&server, !talk.out.is_empty())], 2000) == 0 { return None }
        while let Some(n) = server.read(&mut got) { if n == 0 { return None } }
        talk.hears(&mut got, heard)?;
        if over(&mut talk) { return Some(()) }
    }
}
/// On the real server of this desktop, if there is one, and mute.
#[cfg(test)]
#[test]
fn a_server_plays_and_rests() {
    use crate::{Note, Wave, ask, tests::alone};
    use std::{println, time::Instant};
    static NOTE: Wave = Wave::notes(&[Note { hz: 440, ms: 500 }]);
    let _alone = alone();
    if dial().is_none() { return println!("there is no such service here: sound") }
    let mut least = f64::MAX;
    for n in 1.. {
        ask(&NOTE);
        let (from, mut mix) = (Instant::now(), Mix::new(0));
        sounds(&mut mix, "carb trial", true).expect("the server takes it");
        let took = from.elapsed().as_secs_f64();
        println!("half a second of sound and a second of rest, at {} a second: {took:.3} s", mix.rate);
        least = least.min(took);
        // the server takes it as fast as it is heard and not at once; a machine with much else to do is slower, but not every time
        assert!(took > 1.3 && (n < 9 || least < 5.0), "{took}, and at best {least}");
        if n > 1 && least < 5.0 { break }
    }
}
