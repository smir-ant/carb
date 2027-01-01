//! All that touches the system: sockets, memory shared with the desktop, the clock and the program itself.
#![allow(unsafe_code)]
use alloc::{boxed::Box, vec::Vec};
use carb::Grow;
use carb_desk::Work;
use carb_posix::{ANEW, INTERRUPTED, LATER, errno, moves, path};
use core::{alloc::{GlobalAlloc, Layout}, ffi::{CStr, c_char, c_void}, ops::Deref, ptr::null_mut, sync::atomic::{AtomicU8, Ordering::Relaxed}};

type P = *mut c_void;
#[repr(C)] struct Vector { at: P, n: usize }
#[repr(C)] struct Message { name: P, name_n: u32, parts: *mut Vector, parts_n: usize, more: P, more_n: usize, flags: i32 }
#[repr(C)] pub struct Poll { fd: i32, wants: i16, has: i16 }
#[cfg(feature = "parts")] #[repr(C)] #[derive(Default)] struct Time { sec: i32, min: i32, hour: i32, day: i32, month: i32, year: i32, rest: [i32; 3], off: i64, zone: usize }
#[link(name = "c")] unsafe extern "C" {
    fn getenv(name: *const c_char) -> *const c_char;
    fn putenv(what: *const AtomicU8) -> i32;
    safe fn getuid() -> u32;
    safe fn socket(family: i32, kind: i32, how: i32) -> i32;
    safe fn shutdown(f: i32, how: i32) -> i32;
    fn connect(f: i32, to: *const u8, n: u32) -> i32;
    fn getsockopt(f: i32, level: i32, what: i32, to: *mut u32, n: *mut u32) -> i32;
    fn bind(f: i32, to: *const u8, n: u32) -> i32;
    safe fn listen(f: i32, n: i32) -> i32;
    fn accept4(f: i32, from: P, n: P, how: i32) -> i32;
    fn sendmsg(f: i32, m: *const Message, how: i32) -> isize;
    fn recvmsg(f: i32, m: *mut Message, how: i32) -> isize;
    fn read(f: i32, to: *mut u8, n: usize) -> isize;
    fn pread(f: i32, to: *mut u8, n: usize, at: i64) -> isize;
    fn poll(p: *mut Poll, n: usize, ms: i32) -> i32;
    fn pipe2(f: *mut [i32; 2], how: i32) -> i32;
    safe fn timerfd_create(clock: i32, how: i32) -> i32;
    fn timerfd_settime(f: i32, how: i32, to: *const [i64; 4], was: P) -> i32;
    safe fn flock(f: i32, how: i32) -> i32;
    safe fn fcntl(f: i32, what: i32, ...) -> i32;
    fn mkdir(path: *const u8, how: u32) -> i32;
    fn unlink(path: *const u8) -> i32;
    fn memfd_create(name: *const c_char, how: u32) -> i32;
    safe fn ftruncate(f: i32, n: i64) -> i32;
    #[cfg(feature = "parts")] safe fn lseek(f: i32, at: i64, from: i32) -> i64;
    fn mmap(at: P, n: usize, may: i32, how: i32, f: i32, from: i64) -> P;
    fn munmap(at: P, n: usize) -> i32;
    #[cfg(feature = "parts")] fn localtime_r(t: *const i64, to: *mut Time) -> P;
    fn signal(s: i32, f: usize) -> usize;
    fn pthread_create(t: *mut usize, how: P, f: extern "C" fn(P) -> P, with: P) -> i32;
    safe fn pthread_detach(t: usize) -> i32;
    safe fn _exit(code: i32) -> !;
    fn malloc(n: usize) -> *mut u8;
    fn realloc(p: *mut u8, n: usize) -> *mut u8;
    fn free(p: *mut u8);
}
/// A stream; closed when the process turns into another program; does not wait.
const SOCK: i32 = 0o2004001;

/// Something open in the kernel: also a line to somebody else.
pub struct Fd(carb_posix::Fd);
impl Deref for Fd { type Target = carb_posix::Fd; fn deref(&self) -> &carb_posix::Fd { &self.0 } }
impl Fd {
    fn new(f: i32) -> Option<Fd> { carb_posix::Fd::new(f).map(Fd) }
    /// Another program has left it open for this one.
    pub fn left(name: &CStr) -> Option<Fd> { env(name)?.to_str().ok()?.parse().ok().and_then(Fd::new) }
    /// A name that begins with a zero is no file: whoever uses this computer can take it and hear what is meant for another. So
    /// under such a one only a program of this person is believed.
    pub fn dial(place: &[u8]) -> Option<Fd> {
        let (f, a, n) = named(place)?;
        // SAFETY: as long as they say; the kernel tells who has it: the process, the person and the group.
        let (mut who, mut room) = ([0u32, u32::MAX, 0], 12);
        let ours = unsafe { connect(f.n(), a.as_ptr(), n) == 0 && (place.first() != Some(&0) || getsockopt(f.n(), 1, 17, who.as_mut_ptr(), &mut room) == 0 && who[1] == getuid()) };
        ours.then_some(f)
    }
    /// Where others can call. Whoever was there before is not called any more; most often that is a program that is gone.
    pub fn listen(place: &[u8]) -> Option<Fd> {
        if place.first() == Some(&0) { return None }
        let (f, a, n) = named(place)?;
        // SAFETY: the path in it has its end.
        unsafe { unlink(a.get(2..)?.as_ptr()) };
        (unsafe { bind(f.n(), a.as_ptr(), n) } == 0 && listen(f.n(), 4) == 0).then_some(f)
    }
    /// The file `path`, for this process alone; or not: `true`, another one has it. `waits`: until that one has not.
    pub fn lock(path: &[u8], waits: bool) -> Result<Fd, bool> {
        let f = Fd(carb_posix::Fd::open(&[path], 0o2000102, 0o600).ok_or(false)?);
        if flock(f.n(), if waits { 2 } else { 6 }) == 0 { Ok(f) } else { Err(errno() == LATER) }
    }
    /// The same thing once more.
    pub fn again(&self) -> Option<Fd> { Fd::new(fcntl(self.n(), 1030, 0)) }
    /// Whoever waits for something to come here is through.
    #[cfg(feature = "parts")]
    pub fn hang_up(&self) { shutdown(self.n(), 2); }
    /// Says it, and that this was all; the other side may still answer.
    pub fn over_with(&self, b: &[u8]) -> bool { self.put(b) && shutdown(self.n(), 1) == 0 }
    pub fn accept(&self) -> Option<Fd> { Fd::new(unsafe { accept4(self.n(), null_mut(), null_mut(), SOCK & !1) }) }
    /// The end to read from, which never keeps us waiting, and the one to write to: another program gets it as it knows it.
    pub fn pipe() -> Option<(Fd, Fd)> { let mut f = [0; 2]; (unsafe { pipe2(&mut f, 0o2000000) } == 0 && fcntl(f[0], 4, 0o4000) == 0).then(|| Some((Fd::new(f[0])?, Fd::new(f[1])?))).flatten() }
    /// What there is now, at most; `None`: nothing yet; `Some(0)`: nothing any more.
    pub fn read(&self, to: &mut Vec<u8>) -> Option<usize> {
        let mut part = [0u8; 1 << 12];
        // SAFETY: into an array of that size.
        let n = unsafe { read(self.n(), part.as_mut_ptr(), part.len()) };
        if n < 0 { return if matches!(errno(), LATER | INTERRUPTED) { None } else { Some(0) } }
        to.add(part.get(..n as usize)?);
        Some(n as usize)
    }
    /// All of `n` bytes that lie in it from its beginning.
    pub fn all(&self, n: usize) -> Option<Vec<u8>> {
        let (mut all, mut part) = (Vec::new(), [0u8; 1 << 12]);
        while all.len() < n {
            // SAFETY: into an array of that size.
            let got = unsafe { pread(self.n(), part.as_mut_ptr(), part.len().min(n - all.len()), all.len() as i64) };
            if got <= 0 { return None }
            all.add(part.get(..got as usize)?);
        }
        Some(all)
    }
    /// Sends as much as goes, and takes it out of `b`; `false`: nobody listens any more.
    pub fn send(&self, b: &mut Vec<u8>, with: &mut Vec<Fd>) -> bool {
        while !b.is_empty() {
            let mut room = Room::new();
            let mut parts = Vector { at: b.as_mut_ptr().cast(), n: b.len() };
            let more = room.put(with);
            let m = Message { name: null_mut(), name_n: 0, parts: &mut parts, parts_n: 1, more: if more == 0 { null_mut() } else { room.0.as_mut_ptr().cast() }, more_n: more, flags: 0 };
            // SAFETY: structures of our own that outlive the call.
            let n = unsafe { sendmsg(self.n(), &m, 0x4000) };
            if n <= 0 { return matches!(errno(), LATER | INTERRUPTED) }
            // the kernel has its own by now
            with.clear();
            b.drain(..(n as usize).min(b.len()));
        }
        true
    }
    /// What has come, and what was handed over with it; `false`: the other side is gone.
    pub fn take(&self, b: &mut Vec<u8>, with: &mut Vec<Fd>) -> bool {
        let mut part = [0u8; 1 << 14];
        loop {
            let mut room = Room::new();
            let mut parts = Vector { at: part.as_mut_ptr().cast(), n: part.len() };
            let mut m = Message { name: null_mut(), name_n: 0, parts: &mut parts, parts_n: 1, more: room.0.as_mut_ptr().cast(), more_n: size_of::<Room>(), flags: 0 };
            // SAFETY: structures of our own; what is handed over is closed when the process turns into another program.
            let n = unsafe { recvmsg(self.n(), &mut m, 0x4000_0000) };
            if n < 0 { return matches!(errno(), LATER | INTERRUPTED) }
            room.get(m.more_n, with);
            if n == 0 { return false }
            b.add(part.get(..n as usize).unwrap_or(&[]));
        }
    }
}
/// A name of a socket as the kernel takes it.
fn named(place: &[u8]) -> Option<(Fd, Vec<u8>, u32)> {
    if place.len() > 107 { return None }
    let mut a = Vec::new();
    for part in [&[1, 0], place, &[0]] { a.add(part) }
    let n = a.len() as u32 - (place.first() == Some(&0)) as u32;
    Some((Fd::new(socket(1, SOCK, 0))?, a, n))
}
/// Room for what is handed over beside a message: at most 28 at once, more than anybody sends.
#[repr(C, align(8))] struct Room([u32; 32]);
impl Room {
    fn new() -> Room { Room([0; 32]) }
    /// How much of the room it takes.
    fn put(&mut self, with: &[Fd]) -> usize {
        if with.is_empty() { return 0 }
        let n = with.len().min(28);
        // the length in 8 bytes, whose words these are, and which
        (self.0[0], self.0[2], self.0[3]) = (16 + 4 * n as u32, 1, 1);
        self.0.iter_mut().skip(4).zip(with).for_each(|(to, f)| *to = f.n() as u32);
        16 + (4 * n).next_multiple_of(8)
    }
    fn get(&self, all: usize, with: &mut Vec<Fd>) {
        if all < 16 || self.0[2] != 1 || self.0[3] != 1 { return }
        self.0.iter().skip(4).take((self.0[0] as usize).min(all).saturating_sub(16) / 4).filter_map(|f| Fd::new(*f as i32)).for_each(|f| { with.add(f); });
    }
}
/// Sleeps until something comes to one of them, or somebody can take more where the word is true; `ms` below 0: for ever.
/// Which ones have something.
pub fn wait(all: &[(&Fd, bool)], ms: i32) -> u32 {
    let mut p: Vec<Poll> = Vec::new();
    for (f, out) in all { p.add(Poll { fd: f.n(), wants: 1 | if *out { 4 } else { 0 }, has: 0 }); }
    // SAFETY: as many as there are.
    if unsafe { poll(p.as_mut_ptr(), p.len(), ms) } <= 0 { return 0 }
    p.iter().enumerate().fold(0, |n, (i, p)| if p.has != 0 { n | 1 << i } else { n })
}

/// Memory that this program and the desktop have in common.
pub struct Shared { /** for the desktop */ pub fd: Option<Fd>, at: *mut u32, n: usize }
impl Shared {
    pub fn new(n: usize) -> Option<Shared> {
        // SAFETY: a string with its end; the kernel finds the place.
        unsafe {
            let fd = Fd::new(memfd_create(c"carb".as_ptr(), 1))?;
            if ftruncate(fd.n(), n as i64 * 4) != 0 { return None }
            let at = mmap(null_mut(), n * 4, 3, 1, fd.n(), 0);
            (at as isize != -1).then(|| Shared { fd: Some(fd), at: at.cast(), n })
        }
    }
    /// The desktop only reads it, and at worst it sees a picture that is half new.
    pub fn px(&mut self) -> &mut [u32] { unsafe { core::slice::from_raw_parts_mut(self.at, self.n) } }
}
impl Drop for Shared { fn drop(&mut self) { unsafe { munmap(self.at.cast(), self.n * 4) }; } }

/// A word the desktop has said to all its programs.
pub fn env(name: &CStr) -> Option<&'static CStr> {
    // SAFETY: nobody changes them while the program runs.
    let p = unsafe { getenv(name.as_ptr()) };
    if p.is_null() { return None }
    Some(unsafe { CStr::from_ptr(p) }).filter(|s| !s.is_empty())
}
pub fn who() -> u32 { getuid() }
pub use carb_posix::{now, wall};
/// Where the person is `musl` reads once, and again only when `TZ` has changed. So it has one, if nobody has given one: a name of the
/// file with everybody's zone, and by turns another name of the same file.
static ZONE: [AtomicU8; 19] = { let (b, mut to, mut i) = (b"TZ=:/etc/localtime", [const { AtomicU8::new(0) }; 19], 0); while i < b.len() { to[i] = AtomicU8::new(b[i]); i += 1 } to };
fn zone() { ZONE[3].fetch_xor(b':' ^ b'/', Relaxed); }
/// Milliseconds since 1970 on the clock of the person, wherever they have come to.
pub fn here() -> u64 { zone(); carb_posix::here() }
/// Every folder on the way.
pub fn make(dir: &[u8]) {
    for i in 1..=dir.len() {
        if i < dir.len() && dir.get(i) != Some(&b'/') { continue }
        // SAFETY: a string with its end.
        let d = path(&[dir.get(..i).unwrap_or(&[])]);
        unsafe { mkdir(d.as_ptr(), 0o700) };
    }
}
/// On a thread of its own. `false`: the system has none for us, and nothing is done.
#[cfg(feature = "parts")] pub fn thread(f: Work) -> bool { spawn(f).is_ok() }
/// Does it away from the window; where there is no thread, here and now.
pub fn aside(f: Work) { if let Err(f) = spawn(f) { f() } }
fn spawn(f: Work) -> Result<(), Work> {
    extern "C" fn go(p: P) -> P {
        // SAFETY: the box that was made below, for this thread alone.
        (unsafe { Box::from_raw(p.cast::<Work>()) })();
        null_mut()
    }
    let (mut t, p) = (0, Box::into_raw(Box::new(f)));
    // SAFETY: the box is the thread's; if there is none, it is ours again.
    unsafe { if pthread_create(&mut t, null_mut(), go, p.cast()) != 0 { return Err(*Box::from_raw(p)) } pthread_detach(t); }
    Ok(())
}
/// All of a file.
pub fn file(path: &[u8]) -> Option<Vec<u8>> { carb_posix::file(&[path]) }
/// Where a link leads.
pub fn leads(link: &CStr) -> Vec<u8> {
    let (mut b, mut p) = ([0; 1 << 12], Vec::new());
    #[link(name = "c")] unsafe extern "C" { fn readlink(path: *const c_char, to: *mut u8, n: usize) -> isize; }
    // SAFETY: a string with its end, into an array of that size.
    let n = unsafe { readlink(link.as_ptr(), b.as_mut_ptr(), b.len()) };
    p.add(b.get(..n.max(0) as usize).unwrap_or(&[]));
    p
}
/// `b` in the place of `at`: written beside it first, so whoever reads finds the old one or the new. `sure`: also if the power
/// fails right after. `None`: nothing can be put beside it.
fn instead(at: &[u8], beside: &[u8], how: i32, may: i32, b: &[u8], sure: bool) -> Option<bool> {
    let new: [&[u8]; 2] = [at, beside];
    let f = carb_posix::Fd::open(&new, how, may)?;
    let ok = f.put(b) && (!sure || f.sync()) && moves(&new, &[at]);
    // SAFETY: a string with its end.
    if !ok { unsafe { unlink(path(&new).as_ptr()) }; }
    Some(ok)
}
/// A file of ours.
pub fn put(at: &str, b: &[u8], sure: bool) -> bool { instead(at.as_bytes(), b".new", ANEW, 0o600, b, sure) == Some(true) }
/// A moment to wait for, by the clock on the wall: a night of sleep and another time set by hand count.
pub struct Timer(Fd);
impl Timer {
    pub fn new() -> Option<Timer> { Fd::new(timerfd_create(0, 0o2004000)).map(Timer) }
    /// Milliseconds since 1970; 0: never. Whatever was due is over. It also wakes when somebody sets the clock.
    pub fn at(&self, ms: u64) { unsafe { timerfd_settime(self.0.n(), 3, &[0, 0, (ms / 1000) as i64, (ms % 1000 * 1_000_000) as i64], null_mut()) }; }
    pub fn fd(&self) -> &Fd { &self.0 }
}
/// A file that lies nowhere, with this in it: for another program to read.
#[cfg(feature = "parts")]
pub fn memory(b: &[u8]) -> Option<Fd> {
    // SAFETY: a name with its end; a descriptor of our own.
    let f = Fd::new(unsafe { memfd_create(c"carb".as_ptr(), 1) })?;
    // whoever reads it begins where it begins
    (f.put(b) && lseek(f.n(), 0, 0) == 0).then_some(f)
}
/// How many bytes this person may still write there.
#[cfg(feature = "parts")]
pub fn room(dir: &str) -> Option<u64> {
    #[repr(C)] struct Room { unit: usize, one: usize, all: u64, free: u64, ours: u64, rest: [u64; 16] }
    #[link(name = "c")] unsafe extern "C" { fn statvfs(path: *const u8, to: *mut Room) -> i32; }
    let (p, mut r) = (path(&[dir.as_bytes()]), Room { unit: 0, one: 0, all: 0, free: 0, ours: 0, rest: [0; 16] });
    // SAFETY: a string with its end, and more room than the structure takes.
    (unsafe { statvfs(p.as_ptr(), &mut r) } == 0).then(|| r.ours.saturating_mul(r.one as u64))
}
/// The first thing `f` finds among the words the program was started with.
#[cfg(any(feature = "proof", feature = "parts"))]
pub fn words<T>(f: impl FnMut(&[u8]) -> Option<T>) -> Option<T> { file(b"/proc/self/cmdline")?.split(|b| *b == 0).skip(1).find_map(f) }
/// Is this one of them?
#[cfg(any(feature = "proof", feature = "parts"))]
pub fn asked(word: &str) -> bool { words(|w| (w == word.as_bytes()).then_some(())).is_some() }
pub fn say(b: &[u8]) { carb_posix::put(1, b); }

/// Nobody defines it in what ships: code that can panic does not link.
#[cfg(not(debug_assertions))] pub fn hole() -> ! { unsafe extern "C" { fn a_panic_can_be_reached_from_here() -> !; } unsafe { a_panic_can_be_reached_from_here() } }
#[cfg(debug_assertions)] pub fn hole() -> ! { _exit(3) }
/// Somebody who does not listen to the end must not end the program.
/// And a program started by this one is nobody's child: nobody asks how it ended.
pub fn begin() { unsafe { signal(13, 1); signal(17, 1); if getenv(c"TZ".as_ptr()).is_null() { putenv(ZONE.as_ptr()); } } }
#[cfg(feature = "parts")] pub use parts::*;
/// What only the parts of the system need.
#[cfg(feature = "parts")]
mod parts {
    use super::{ANEW, CStr, Fd, P, Time, Vec, c_char, errno, instead, null_mut, path, unlink};
    use alloc::string::String;
    use carb::Grow;
    #[link(name = "c")] unsafe extern "C" {
        static environ: *const *const c_char;
        fn mktime(t: *mut Time) -> i64;
        fn ioctl(f: i32, what: usize, with: *mut u32) -> i32;
        safe fn inotify_init1(how: i32) -> i32;
        fn inotify_add_watch(f: i32, path: *const c_char, what: u32) -> i32;
        fn posix_spawnp(pid: *mut i32, file: *const u8, more: *const Room, how: *const Room, words: *const *const u8, env: *const *const c_char) -> i32;
        fn posix_spawn_file_actions_init(a: *mut Room) -> i32;
        fn posix_spawn_file_actions_destroy(a: *mut Room) -> i32;
        fn posix_spawn_file_actions_adddup2(a: *mut Room, from: i32, to: i32) -> i32;
        fn posix_spawn_file_actions_addopen(a: *mut Room, f: i32, path: *const c_char, how: i32, may: u32) -> i32;
        fn posix_spawnattr_init(a: *mut Room) -> i32;
        fn posix_spawnattr_setflags(a: *mut Room, how: i16) -> i32;
        fn posix_spawnattr_setsigdefault(a: *mut Room, all: *const [u64; 16]) -> i32;
    }
    /// More than either of the two structures for a new program takes.
    #[repr(C, align(16))] struct Room([u64; 64]);
    fn ended(s: &str) -> Vec<u8> { path(&[s.as_bytes()]) }
    const TOKEN: &[u8] = b"XDG_ACTIVATION_TOKEN=";
    /// Starts a program that lives on by itself; `file`: its path, or a name to look for. `with`: what it reads from. `false`: there is none.
    pub fn start(file: &str, words: &[&str], token: Option<&str>, with: Option<&Fd>) -> bool {
        let words: Vec<Vec<u8>> = carb::gather(core::iter::once(file).chain(words.iter().copied()).map(ended));
        let words: Vec<*const u8> = carb::gather(words.iter().map(|w| w.as_ptr()).chain([core::ptr::null()]));
        let (mut more, mut how, mut pid, token, nowhere) = (Room([0; 64]), Room([0; 64]), 0, token.map(|t| path(&[TOKEN, t.as_bytes()])), c"/dev/null".as_ptr());
        // SAFETY: strings with their ends and rooms that are large enough, all of them alive until the call is over.
        unsafe {
            // what was said to us, but for what is ours alone: the token we came with, and the zone
            let mut said = Vec::new();
            let mut e = environ;
            while !(*e).is_null() { if !CStr::from_ptr(*e).to_bytes().starts_with(TOKEN) && *e != super::ZONE.as_ptr().cast() { said.add(*e) } e = e.add(1) }
            if let Some(t) = &token { said.add(t.as_ptr().cast()) }
            said.add(core::ptr::null());
            posix_spawn_file_actions_init(&mut more);
            posix_spawnattr_init(&mut how);
            match with { Some(f) => posix_spawn_file_actions_adddup2(&mut more, f.n(), 0), None => posix_spawn_file_actions_addopen(&mut more, 0, nowhere, 0, 0) };
            for f in [1, 2] { posix_spawn_file_actions_addopen(&mut more, f, nowhere, 1, 0); }
            // a session of its own: the end of a terminal is not its end; and what `begin` has turned off for us it has as usual
            posix_spawnattr_setsigdefault(&mut how, &core::array::from_fn(|i| if i == 0 { 1 << 12 | 1 << 16 } else { 0 }));
            posix_spawnattr_setflags(&mut how, 128 | 4);
            let ok = posix_spawnp(&mut pid, words.first().copied().unwrap_or(core::ptr::null()), &more, &how, words.as_ptr(), said.as_ptr()) == 0;
            posix_spawn_file_actions_destroy(&mut more);
            ok
        }
    }
    /// Shows a file or an address in the program that the desktop has for it, and waits until that is done; `false`: there is none.
    pub fn shown(what: &str) -> bool {
        let Some((says, to)) = Fd::pipe() else { return false };
        // nobody is told how a program has ended that lives on by itself: here a shell has a word for it
        if !start("sh", &["-c", "xdg-open \"$0\" < /dev/null || echo no >&0", what], None, Some(&to)) { return false }
        drop(to);
        let mut all = Vec::new();
        loop { super::wait(&[(&says, false)], -1); if says.read(&mut all) == Some(0) { return all.is_empty() } }
    }
    /// What this program was given to read from.
    pub fn given() -> Option<Fd> { Fd::new(0) }
    /// There is something to read here whenever the person has come to another zone: something was put into the folder where that stands.
    pub fn moves_on() -> Option<Fd> {
        let f = Fd::new(inotify_init1(0o2004000))?;
        // SAFETY: a string with its end. Made there, or moved there.
        (unsafe { inotify_add_watch(f.n(), c"/etc".as_ptr(), 0x180) } >= 0).then_some(f)
    }
    /// The second since 1970 at which it is this minute of this day (since 1970) where the person now is.
    pub fn moment_of(day: u32, minute: u32) -> i64 {
        let mut t = Time { day: 1 + day as i32, year: 70, min: minute as i32, ..Time::default() };
        super::zone();
        // whether it is summer time, the system knows
        t.rest[2] = -1;
        unsafe { mktime(&mut t) }
    }
    /// The hour and the minute of a moment where the person now is.
    pub fn clock_of(at: i64) -> (u32, u32) {
        let mut t = Time::default();
        // SAFETY: two structures of our own.
        unsafe { super::localtime_r(&at, &mut t) };
        (t.hour as u32, t.min as u32)
    }
    /// The program ends here.
    pub fn leave() -> ! { super::_exit(0) }
    /// A file for the person: what stood there stays until all of the new one is written; where nothing can be put beside it, in
    /// its place.
    pub fn save(at: &[u8], b: &[u8]) -> bool {
        let mut beside = Vec::new();
        loop {
            beside.add(&b".part"[..]);
            if let Some(ok) = instead(at, &beside, 0o2000301, 0o666, b, true) { return ok }
            // the name is taken, by somebody else or since the power has failed: another one
            if carb_posix::errno() != 17 { return carb_posix::Fd::open(&[at], ANEW, 0o666).is_some_and(|f| f.put(b) && f.sync()) }
        }
    }
    /// A file of the person, to read. One that is a wire to another program does not hold us up.
    pub fn look(at: &[u8]) -> Option<Fd> { carb_posix::Fd::open(&[at], 0o2004000, 0).map(Fd) }
    /// Memory that a device has, and we only read.
    pub struct Theirs(super::Shared);
    impl Theirs {
        /// So many bytes of it, from `from` on.
        pub fn of(f: &Fd, n: usize, from: i64) -> Option<Theirs> {
            // SAFETY: the kernel finds the place.
            let at = unsafe { super::mmap(null_mut(), n, 1, 1, f.n(), from) };
            if at as isize == -1 { return None }
            Some(Theirs(super::Shared { fd: None, at: at.cast(), n: n.div_ceil(4) }))
        }
        // SAFETY: whole pages are there, until this is dropped.
        pub fn bytes(&self) -> &[u8] { unsafe { core::slice::from_raw_parts(self.0.at.cast(), self.0.n * 4) } }
    }
    impl Fd {
        /// To talk with; or what the kernel has against it.
        pub fn device(at: &[u8]) -> Result<Fd, i32> { carb_posix::Fd::open(&[at], 0o2004002, 0).map(Fd).ok_or_else(errno) }
        /// The question `n` of those that devices of the kind `of` know. `v` goes there (`way` 1), comes back (2), or both (3).
        /// # Safety
        /// Where the kernel looks for an address in `v`, there is a good one.
        pub unsafe fn does<const N: usize>(&self, of: u8, n: u32, way: u32, v: &mut [u32; N]) -> Result<(), i32> {
            // SAFETY: the question says itself how much it reads and writes, and that is `v`.
            if unsafe { ioctl(self.n(), (way << 30 | (N as u32 * 4) << 16 | (of as u32) << 8 | n) as usize, v.as_mut_ptr()) } < 0 { Err(errno()) } else { Ok(()) }
        }
    }
    pub fn remove(at: &str) { unsafe { unlink(ended(at).as_ptr()) }; }
    /// The names in the folder of the app.
    pub fn within() -> Vec<String> {
        /// As both libraries of C have it where a number has 64 bits.
        #[repr(C)] struct Entry { no: [u64; 2], long: u16, kind: u8, name: [c_char; 256] }
        #[link(name = "c")] unsafe extern "C" { fn opendir(path: *const u8) -> P; fn readdir(d: P) -> *const Entry; fn closedir(d: P) -> i32; }
        let mut all = Vec::new();
        let Some(p) = carb_posix::SLOT.place().map(|d| path(&[d])) else { return all };
        // SAFETY: a string with its end; an entry is there until the next one is asked for, and its name has an end.
        unsafe {
            let d = opendir(p.as_ptr());
            if d.is_null() { return all }
            while let e = readdir(d) && !e.is_null() { all.add(crate::utf8(CStr::from_ptr((&raw const (*e).name).cast()).to_bytes())); }
            closedir(d);
        }
        all
    }
}
pub struct Heap;
// SAFETY: `malloc` aligns to 16; a larger alignment ends the program, and so does a lack of memory.
unsafe impl GlobalAlloc for Heap {
    #[inline] unsafe fn alloc(&self, l: Layout) -> *mut u8 { if l.align() > 16 { _exit(4) } or_end(unsafe { malloc(l.size()) }) }
    unsafe fn dealloc(&self, p: *mut u8, _: Layout) { unsafe { free(p) } }
    unsafe fn realloc(&self, p: *mut u8, _: Layout, n: usize) -> *mut u8 { or_end(unsafe { realloc(p, n) }) }
}
#[inline(always)] fn or_end(p: *mut u8) -> *mut u8 { if p.is_null() { _exit(5) } p }
/// All of an app's `main.rs`: `program!(app::run)`.
#[doc(hidden)]
#[macro_export]
macro_rules! program { ($run:path) => {
    #[unsafe(no_mangle)] extern "C" fn main() -> i32 { $run(); 0 }
    #[global_allocator] static HEAP: $crate::Heap = $crate::Heap;
    #[panic_handler] fn panic(_: &core::panic::PanicInfo<'_>) -> ! { $crate::hole() }
} }
