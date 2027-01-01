//! What is said to the sound server of a desktop, PulseAudio or PipeWire in its place, and what it answers. Every value has
//! a letter before it that says its kind; a number begins with its large end.
#[cfg(test)] use crate::mix::Mix;
use alloc::vec::Vec;
use carb::Grow;

/// The words of the edition of 2009, which every server understands.
const VERSION: u32 = 15;
const AUTH: u32 = 8;
const NAME: u32 = 9;
const CREATE: u32 = 3;
/// The same for a stream that comes to us.
const HEAR: u32 = 5;
/// Before each message: its length, a stream or `NONE`, and three numbers for what is not used here.
const HEAD: usize = 20;
const NONE: u32 = u32::MAX;
pub const COOKIE: usize = 256;
/// So many bytes may wait at the server: a fortieth of a second.
const ROOM: u32 = 48000 * 4 / 40;

/// `out`: what is to be sent.
pub struct Talk { pub out: Vec<u8>, stream: u32, /** bytes it still wants */ wants: u32, rate: u32, /** there is no microphone, and the server gives what the machine itself plays */ pub own: bool }
fn number(b: &mut Vec<u8>, v: u32) { b.add(b'L'); b.add(&v.to_be_bytes()[..]); }
/// One property and the end of the list.
fn property(b: &mut Vec<u8>, key: &str, v: &str) {
    b.add(&b"Pt"[..]);
    b.add(key.as_bytes());
    b.add(0);
    number(b, v.len() as u32 + 1);
    b.add(b'x');
    b.add(&(v.len() as u32 + 1).to_be_bytes()[..]);
    b.add(v.as_bytes());
    b.add(&[0, b'N'][..]);
}
impl Talk {
    /// All that is to be said comes at once, and no answer is waited for. `cookie`: the word by which the server knows its
    /// own people. `mute`: nobody hears it.
    pub fn new(name: &str, cookie: &[u8; COOKIE], mute: bool) -> Talk {
        let mut t = Talk::begins(name, cookie);
        t.say(CREATE, |b| {
            // 16 bit, small end first, two sides; the server says its own rate, and that is how it gets it
            b.add(&[b'a', 3, 2, 0, 0, 0xbb, 0x80, b'm', 2, 1, 2][..]);
            // where to: it knows
            number(b, NONE);
            b.add(b'N');
            number(b, NONE);
            b.add(b'0');
            // it begins when this much is there, and that is at once
            for v in [ROOM, NONE, NONE, 0] { number(b, v) }
            b.add(&[b'v', 2, 0, 1, 0, 0, 0, 1, 0, 0][..]);
            // `fix_rate`, and later `adjust_latency`: the way to the ear is to be no longer than `ROOM`
            b.add(&b"0001000"[..]);
            b.add(if mute { &b"11"[..] } else { b"01" });
            property(b, "media.name", name);
            // how loud it is, the person has set
            b.add(if mute { &b"00100"[..] } else { b"00000" });
        });
        t
    }
    /// What the usual microphone hears, one side of 16 bit at this rate, comes to us, a fiftieth of a second at once.
    pub fn listens(name: &str, cookie: &[u8; COOKIE], rate: u32) -> Talk {
        let mut t = Talk::begins(name, cookie);
        t.say(HEAR, |b| {
            b.add(&[b'a', 3, 1][..]);
            b.add(&rate.to_be_bytes()[..]);
            b.add(&[b'm', 1, 0][..]);
            number(b, NONE);
            b.add(b'N');
            number(b, NONE);
            b.add(b'0');
            number(b, rate * 2 / 50);
            // nothing out of the usual; not only how loud it is; `adjust_latency`: soon
            b.add(&b"000000001"[..]);
            property(b, "media.name", name);
            // not what one program alone plays
            number(b, NONE);
            b.add(&b"000"[..]);
        });
        t
    }
    fn begins(name: &str, cookie: &[u8; COOKIE]) -> Talk {
        let mut t = Talk { out: Vec::new(), stream: NONE, wants: 0, rate: 0, own: false };
        t.say(AUTH, |b| { number(b, VERSION); b.add(b'x'); b.add(&(COOKIE as u32).to_be_bytes()[..]); b.add(&cookie[..]); });
        t.say(NAME, |b| property(b, "application.name", name));
        t
    }
    fn say(&mut self, what: u32, f: impl FnOnce(&mut Vec<u8>)) {
        let mut b = Vec::new();
        number(&mut b, what);
        // the answer comes with this number
        number(&mut b, what);
        f(&mut b);
        self.head(b.len() as u32, NONE);
        self.out.add(b.as_slice());
    }
    fn head(&mut self, n: u32, stream: u32) { for v in [n, stream, 0, 0, 0] { self.out.add(&v.to_be_bytes()[..]); } }
    /// Takes whole messages out of what has come, and what was heard to `to`; `None`: it does not want us, or no longer.
    pub fn hears(&mut self, got: &mut Vec<u8>, to: &mut dyn FnMut(&[u8])) -> Option<()> {
        let mut all = got.as_slice();
        while let Some((head, rest)) = all.split_first_chunk::<HEAD>() {
            let n = head.first_chunk().map_or(0, |b| u32::from_be_bytes(*b)) as usize;
            if n > 1 << 20 { return None }
            let Some((mut b, rest)) = rest.split_at_checked(n) else { break };
            all = rest;
            if head.get(4..8).is_some_and(|c| c == self.stream.to_be_bytes() && self.stream != NONE) { if !self.own { to(b) } continue }
            let mut next = || -> Option<u32> { let ([b'L', v @ ..], rest) = b.split_first_chunk::<5>()? else { return None }; b = rest; Some(u32::from_be_bytes(*v)) };
            match (next()?, next()?) {
                // it is known what for; or the stream was ended from outside
                (0 | 64, _) => return None,
                (2, CREATE) => {
                    let (stream, _, wants) = (next()?, next()?, next()?);
                    for _ in 0..4 { next()?; }
                    let [b'a', _, _, r @ ..] = b.first_chunk::<7>()? else { return None };
                    (self.stream, self.wants, self.rate) = (stream, wants, u32::from_be_bytes(*r));
                }
                (2, HEAR) => { self.stream = next()?; self.own = b.windows(9).any(|w| w == b".monitor\0") }
                (61, _) => if next()? == self.stream { self.wants = self.wants.saturating_add(next()?) },
                _ => {}
            }
        }
        *got = carb::gather(all.iter().copied());
        Some(())
    }
    /// As much as it wants, at the rate it has; `false`: it wants nothing now.
    pub fn gives(&mut self, mut next: impl FnMut(u32) -> [i16; 2]) -> bool {
        let n = self.wants.min(1 << 16) / 4;
        if n == 0 { return false }
        self.wants -= n * 4;
        self.head(n * 4, self.stream);
        for _ in 0..n { for v in next(self.rate) { self.out.add(&v.to_le_bytes()[..]); } }
        true
    }
}
/// A server that is not there reads every value as the real one does, and is as strict: anything else ends the talk.
#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Note, Wave, ask, tests::alone};
    struct Read<'a>(&'a [u8]);
    impl<'a> Read<'a> {
        fn some(&mut self, n: usize) -> &'a [u8] { let (a, b) = self.0.split_at(n); self.0 = b; a }
        fn plain(&mut self) -> u32 { u32::from_be_bytes(self.some(4).try_into().expect("four bytes")) }
        fn kind(&mut self, k: u8) { let is = self.some(1)[0]; assert_eq!(is as char, k as char, "{} bytes before the end", self.0.len()) }
        fn u(&mut self) -> u32 { self.kind(b'L'); self.plain() }
        fn yes(&mut self) -> bool { match self.some(1)[0] { b'1' => true, b'0' => false, k => panic!("{} is no yes and no no", k as char) } }
        fn text(&mut self) -> Option<&'a str> { if self.0[0] == b'N' { self.some(1); return None } self.kind(b't'); let n = self.0.iter().position(|b| *b == 0).expect("an end"); let s = self.some(n + 1); Some(std::str::from_utf8(&s[..n]).expect("letters")) }
        fn properties(&mut self) -> Vec<(&'a str, &'a [u8])> { self.kind(b'P'); let mut all = Vec::new(); while let Some(k) = self.text() { let n = self.u(); self.kind(b'x'); assert_eq!(self.plain(), n); all.push((k, self.some(n as usize))) } all }
    }
    fn answer(values: &[&[u8]]) -> Vec<u8> { let b = values.concat(); [&(b.len() as u32).to_be_bytes()[..], &[255; 4], &[0; 12], &b].concat() }
    fn u(v: u32) -> Vec<u8> { [&b"L"[..], &v.to_be_bytes()].concat() }
    #[test]
    fn a_server_understands_every_word() {
        let _alone = alone();
        static NOTE: Wave = Wave::notes(&[Note { hz: 700, ms: 200 }]);
        let (mut talk, mut mix) = (Talk::new("Имя", &[7; COOKIE], true), Mix::new(0));
        let (mut heard, mut to_us, mut got) = (Vec::new(), Vec::new(), Vec::new());
        ask(&NOTE);
        let (mut wants, mut over) = (0, false);
        for turn in 0.. {
            assert!(turn < 4000, "it does not end");
            let out = std::mem::take(&mut talk.out);
            let mut r = Read(&out);
            while !r.0.is_empty() {
                let (n, stream) = (r.plain() as usize, r.plain());
                assert_eq!(r.some(12), [0; 12]);
                let mut r = Read(r.some(n));
                if stream != NONE { assert!(stream == 5 && n <= wants, "more than was asked for"); wants -= n; heard.extend_from_slice(r.some(n)); continue }
                match (r.u(), r.u()) {
                    (8, tag) => {
                        assert_eq!(r.u(), 15);
                        r.kind(b'x');
                        assert!(r.plain() == 256 && r.some(256) == [7; 256]);
                        to_us.extend(answer(&[&u(2), &u(tag), &u(35)]));
                    }
                    (9, tag) => { assert_eq!(r.properties(), [("application.name", "Имя\0".as_bytes())]); to_us.extend(answer(&[&u(2), &u(tag), &u(77)])) }
                    (3, tag) => {
                        r.kind(b'a');
                        assert_eq!((r.some(2), r.plain()), (&[3, 2][..], 48000), "16 bit, two sides");
                        r.kind(b'm');
                        assert_eq!(r.some(3), [2, 1, 2]);
                        assert_eq!((r.u(), r.text(), r.u(), r.yes()), (NONE, None, NONE, false), "to the usual device, as much as it likes, not held back");
                        assert_eq!((r.u(), r.u(), r.u(), r.u()), (4800, NONE, NONE, 0));
                        r.kind(b'v');
                        assert_eq!((r.some(1), r.plain(), r.plain()), (&[2][..], 0x10000, 0x10000));
                        assert_eq!([(); 7].map(|()| r.yes()), [false, false, false, true, false, false, false], "at the rate of the device");
                        assert_eq!([r.yes(), r.yes()], [true, true], "mute, and soon");
                        assert_eq!(r.properties(), [("media.name", "Имя\0".as_bytes())]);
                        assert_eq!([(); 5].map(|()| r.yes()), [false, false, true, false, false]);
                        wants = 4096;
                        let sizes: Vec<u8> = [5, 9, 4096, 1 << 20, 4096, 4096, 1024].into_iter().flat_map(u).collect();
                        to_us.extend(answer(&[&u(2), &u(tag), &sizes, &[b'a', 3, 2], &44100u32.to_be_bytes(), &[b'm', 2, 1, 2], &u(0), b"tsink\x000U", &[0; 8]]));
                    }
                    (what, _) => panic!("nobody has asked for {what}"),
                }
                assert!(r.0.is_empty(), "{} bytes too many", r.0.len());
            }
            if over { break }
            // the device takes some and asks for more; news of other things come between, and all of it in pieces
            if wants < 2048 && !heard.is_empty() { to_us.extend(answer(&[&u(61), &u(NONE), &u(5), &u(1024)])); wants += 1024; to_us.extend(answer(&[&u(86), &u(NONE), &u(5)])) }
            let n = to_us.len().min(1 + turn * 7 % 60);
            got.extend(to_us.drain(..n));
            talk.hears(&mut got, &mut |_| panic!("nobody listens")).expect("it wants us");
            over = talk.gives(|rate| { mix.rate = rate; mix.next() }) && mix.rests();
        }
        // the same as without a server
        ask(&NOTE);
        let mut mix = Mix::new(44100);
        let want: Vec<u8> = (0..heard.len() / 4).flat_map(|_| mix.next()).flat_map(i16::to_le_bytes).collect();
        assert!(heard == want && (1.2..1.3).contains(&(heard.len() as f64 / 4.0 / 44100.0)), "{} bytes", heard.len());
    }
    #[test]
    fn a_server_lets_us_hear() {
        let mut talk = Talk::listens("a", &[7; COOKIE], 16000);
        let out = std::mem::take(&mut talk.out);
        let (mut r, mut to_us) = (Read(&out), Vec::new());
        for what in [8, 9, 5] {
            let (n, stream) = (r.plain() as usize, r.plain());
            assert_eq!((r.some(12), stream), (&[0; 12][..], NONE));
            let mut r = Read(r.some(n));
            assert_eq!(r.u(), what);
            let tag = r.u();
            if what != 5 { to_us.extend(answer(&[&u(2), &u(tag), &u(35)])); continue }
            r.kind(b'a');
            assert_eq!((r.some(2), r.plain()), (&[3, 1][..], 16000), "16 bit, one side");
            r.kind(b'm');
            assert_eq!(r.some(2), [1, 0]);
            assert_eq!((r.u(), r.text(), r.u(), r.yes(), r.u()), (NONE, None, NONE, false, 640), "from the usual one, not held back, fifty times a second");
            assert_eq!([(); 9].map(|()| r.yes()), [false, false, false, false, false, false, false, false, true]);
            assert_eq!(r.properties(), [("media.name", &b"a\0"[..])]);
            assert_eq!((r.u(), [(); 3].map(|()| r.yes())), (NONE, [false; 3]));
            assert!(r.0.is_empty(), "{} bytes too many", r.0.len());
            to_us.extend(answer(&[&u(2), &u(tag), &u(0), &u(9), &u(4096), &u(640), &[b'a', 3, 1], &16000u32.to_be_bytes(), &[b'm', 1, 0], &u(0), b"tsource\x000U", &[0; 8]]));
        }
        assert!(r.0.is_empty());
        // stream 0, and in pieces
        for v in [[1u8; 6], [2; 6]] { to_us.extend([&6u32.to_be_bytes()[..], &[0; 16], &v].concat()); }
        let (mut got, mut heard) = (Vec::new(), Vec::new());
        for part in to_us.chunks(7) { got.extend_from_slice(part); talk.hears(&mut got, &mut |b| heard.extend_from_slice(b)).expect("it wants us"); }
        assert_eq!(heard, [[1u8; 6], [2; 6]].concat());
        // a machine without a microphone
        let mut own = answer(&[&u(2), &u(5), &u(0), &u(9), &u(4096), &u(640), &[b'a', 3, 1], &16000u32.to_be_bytes(), &[b'm', 1, 0], &u(0), b"tspeaker.monitor\x000U", &[0; 8]]);
        own.extend([&6u32.to_be_bytes()[..], &[0; 16], &[1; 6]].concat());
        let mut talk = Talk::listens("a", &[0; COOKIE], 16000);
        talk.hears(&mut own, &mut |_| panic!("it hears what the machine itself plays")).expect("it wants us");
        assert!(talk.own);
    }
    #[test]
    fn a_server_may_say_no() {
        for no in [answer(&[&u(0), &u(3), &u(1)]), answer(&[&u(64), &u(NONE), &u(5)]), answer(&[&u(2), &u(3), &u(5)]), answer(&[b"t"]), vec![255; 40]] {
            let mut t = Talk::new("a", &[0; COOKIE], false);
            assert!(t.hears(&mut no.clone(), &mut |_| ()).is_none());
            for n in 0..no.len().min(20) { assert!(t.hears(&mut no[..n].to_vec(), &mut |_| ()).is_some(), "it is not all here yet") }
        }
    }
}
