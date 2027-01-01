//! What is heard, as numbers.
use crate::{ask, mix::{Mix, Tape}, *};
use std::{f64::consts::TAU, sync::{Mutex, MutexGuard}};

/// What is asked for is asked of the whole program: one test at a time.
pub fn alone() -> MutexGuard<'static, ()> { static ONE: Mutex<()> = Mutex::new(()); let g = ONE.lock().unwrap_or_else(|e| e.into_inner()); asked().for_each(drop); g }
fn keep<T>(v: T) -> &'static T { Box::leak(Box::new(v)) }
fn chunk(name: &str, b: &[u8]) -> Vec<u8> { let mut c = [name.as_bytes(), &(b.len() as u32).to_le_bytes(), b].concat(); if b.len() % 2 == 1 { c.push(0) } c }
fn riff(kind: u16, sides: u16, rate: u32, block: u16, bits: u16, more: &[u8], data: &[u8]) -> Vec<u8> {
    let form = [&kind.to_le_bytes()[..], &sides.to_le_bytes(), &rate.to_le_bytes(), &(rate * block as u32).to_le_bytes(), &block.to_le_bytes(), &bits.to_le_bytes(), more].concat();
    chunk("RIFF", &[&b"WAVE"[..], &chunk("LIST", b"odd"), &chunk("fmt ", &form), &chunk("data", data)].concat())
}
fn pcm(sides: u16, rate: u32, v: impl Iterator<Item = f64>) -> &'static Wave { let data: Vec<u8> = v.flat_map(|v| (v.round() as i16).to_le_bytes()).collect(); file(riff(1, sides, rate, 2 * sides, 16, &[], &data)) }
fn file(b: Vec<u8>) -> &'static Wave { keep(Wave::file(keep(b).as_slice())) }
fn tone(hz: f64, rate: u32, n: usize, high: f64) -> impl Iterator<Item = f64> { (0..n).map(move |i| (i as f64 * hz * TAU / rate as f64).sin() * high) }
/// All that comes out, to the last sound.
fn all(m: &mut Mix) -> Vec<[i16; 2]> { let mut v = vec![m.next()]; while !m.rests() { v.push(m.next()); assert!(v.len() < 40_000_000, "it does not end") } v }
fn heard(rate: u32, w: &[&'static Wave]) -> Vec<[i16; 2]> { for w in w { ask(w) } all(&mut Mix::new(rate)) }
/// The longest way between two frames that follow each other.
fn jump(v: &[[i16; 2]]) -> i32 { v.windows(2).map(|w| (w[1][0] as i32 - w[0][0] as i32).abs()).max().unwrap_or(0) }
/// How large the tone `hz` is in it, and how large everything else.
fn parts(v: &[[i16; 2]], hz: f64, rate: u32) -> (f64, f64) {
    let (mut s, mut c) = (0.0, 0.0);
    let at = |i: usize| (i as f64 * hz * TAU / rate as f64).sin_cos();
    // whole turns, or the two are not apart
    let n = ((v.len() as f64 * hz / rate as f64).floor() * rate as f64 / hz).round() as usize;
    for (i, v) in v[..n].iter().enumerate() { s += v[0] as f64 * at(i).0; c += v[0] as f64 * at(i).1 }
    (s, c) = (s * 2.0 / n as f64, c * 2.0 / n as f64);
    let rest = v[..n].iter().enumerate().map(|(i, v)| (v[0] as f64 - s * at(i).0 - c * at(i).1).powi(2)).sum::<f64>() / n as f64;
    ((s * s + c * c).sqrt(), (rest * 2.0).sqrt())
}

#[test]
fn a_file_sounds_as_it_lies() {
    let _alone = alone();
    let v: Vec<f64> = (0..5000).flat_map(|i| { let v = (i as f64 / 9.0).sin() * 30000.0 * (i.min(4999 - i) as f64 / 2500.0); [v, -v / 2.0] }).collect();
    let out = heard(48000, &[pcm(2, 48000, v.iter().copied())]);
    // it comes a block late: so much is looked ahead
    let want: Vec<[i16; 2]> = v.chunks(2).map(|v| [v[0].round() as i16, v[1].round() as i16]).collect();
    assert!(out[32..5032] == want, "not one bit is another");
    assert!(out[5200..].iter().all(|v| *v == [0; 2]));
    // half as loud, and never louder than it is
    let of = |hundredths| heard(48000, &[keep(Wave::file(keep(riff(1, 1, 48000, 2, 16, &[], &[0, 0, 16, 39, 0, 0]))).loud(hundredths))])[33][0];
    assert_eq!([of(50), of(100), of(200)], [5000, 10000, 10000]);
}
#[test]
fn a_note_is_that_note_and_soft_at_its_ends() {
    let _alone = alone();
    for (rate, hz) in [(48000, 440), (44100, 1319), (16000, 262), (192000, 3000)] {
        let out = heard(rate, &[keep(Wave::notes(keep([Note { hz, ms: 300 }])))]);
        let n = rate as usize / 1000;
        let (is, rest) = parts(&out[20 * n..240 * n], hz as f64, rate);
        assert!((is - 16384.0).abs() < 60.0 && rest < 40.0, "{hz} at {rate}: {is}, beside it {rest}");
        assert!(jump(&out) as f64 <= hz as f64 * TAU / rate as f64 * 16384.0 * 1.02 + 2.0, "{hz} at {rate}: a click of {}", jump(&out));
        assert!(out[32 + 301 * n..].iter().all(|v| *v == [0; 2]), "it ends in time");
        assert!(out[32 + 290 * n..32 + 295 * n].iter().any(|v| v[0].abs() > 100), "and not before");
    }
    // a rest between two
    let out = heard(48000, &[keep(Wave::notes(keep([Note { hz: 500, ms: 50 }, Note { hz: 0, ms: 50 }, Note { hz: 0, ms: 0 }, Note { hz: 1000, ms: 50 }])))]);
    let loud = |ms: usize| out[32 + ms * 48..][..240].iter().map(|v| v[0].abs()).max();
    assert!(loud(20) > Some(15000) && loud(55) == Some(0) && loud(90) == Some(0) && loud(115) > Some(15000) && loud(151) == Some(0));
}
/// At another rate a tone stays that tone, nothing comes to it, and what a device cannot take is not there.
#[test]
fn another_rate_is_the_same_sound() {
    let _alone = alone();
    for (from, to, hz) in [(22050, 48000, 1000.0), (44100, 48000, 5000.0), (48000, 44100, 3000.0), (8000, 192000, 440.0), (44100, 16000, 1000.0), (96000, 48000, 10000.0), (48000, 8000, 700.0)] {
        let out = heard(to, &[pcm(1, from, tone(hz, from, from as usize / 2, 20000.0))]);
        assert!((out.len() as f64 - to as f64 * 1.5).abs() < to as f64 * 0.03, "{from} to {to}: as long as it was, {}", out.len());
        let (is, rest) = parts(&out[to as usize / 10..to as usize * 4 / 10], hz, to);
        assert!((is - 20000.0).abs() < 20.0 && rest < 8.0, "{hz} from {from} to {to}: {is}, beside it {rest}");
    }
    for (from, to, hz) in [(48000, 16000, 13000.0), (44100, 8000, 6500.0)] {
        let out = heard(to, &[pcm(1, from, tone(hz, from, from as usize / 2, 20000.0))]);
        let most = out[to as usize / 10..to as usize * 4 / 10].iter().map(|v| v[0].abs()).max();
        assert!(most < Some(12), "{hz} from {from} at {to} comes back as another tone: {most:?}");
    }
    // the device becomes another one in the middle: the tone goes on
    ask(pcm(1, 32000, tone(500.0, 32000, 32000, 20000.0)));
    let mut m = Mix::new(48000);
    for _ in 0..24000 { m.next(); }
    m.rate = 16000;
    let out = all(&mut m);
    let (is, _) = parts(&out[1000..7000], 500.0, 16000);
    assert!((is - 20000.0).abs() < 20.0 && (out.len() as i32 - 24000).abs() < 300, "{is}, {}", out.len());
}
#[test]
fn packed_files_are_read_as_others_read_them() {
    let _alone = alone();
    // a block of `ffmpeg -c:a adpcm_ima_wav`, and a sum of what ffmpeg makes of it
    for (sides, sum, hex) in [(1u16, 0x4e88154bu32, "f1164500ccaa893154332290cbbdac8a2144431291cbbcac8931453212a9ccac9b1053342290dbdb9a1942341391dabcab1853341390ccbc8a20443302c9ccab"),
        (2, 0x914c15e4, "f116450083e74600ccaa89318b51430154332290babd0943cbbdac8a2491dbab21444312284413a891cbbcaccc9a30448931453202b9bd8912a9ccac422482db9b105334ab1963222290dbdb90bc9c209a1942345303b8cc1391dabc8a313501ab185334caac1a421390ccbc2491cbac8a204433285313a802c9ccabcc9a3035")] {
        let block: Vec<u8> = (0..hex.len() / 2).map(|i| u8::from_str_radix(&hex[2 * i..][..2], 16).expect("hex")).collect();
        let all = [&block[..], &block, &block[..sides as usize * 12]].concat();
        let w = file(riff(17, sides, 48000, 64 * sides, 4, &[2, 0, 121, 0], &all));
        let Kind::File(f) = w.kind else { panic!("it is a file") };
        let mut r = mix::Reader::new(f);
        let v: Vec<[i32; 2]> = core::iter::from_fn(|| r.lies()).collect();
        assert_eq!(v.len(), 121 + 121 + 17, "two whole blocks and the beginning of one");
        let of = |v: &[[i32; 2]]| v.iter().flat_map(|v| v[..sides as usize].to_vec()).fold(0u32, |h, v| h.wrapping_mul(31).wrapping_add(v as u32));
        assert_eq!((of(&v[..121]), of(&v[121..242])), (sum, sum), "sides: {sides}");
    }
}
/// Whatever comes, it ends, and nothing is read that is not there.
#[test]
fn a_broken_file_is_silent() {
    let mut n = 0x9e37_79b9u32;
    let mut dice = move |of: usize| { n ^= n << 13; n ^= n >> 17; n ^= n << 5; n as usize % of };
    let noise: Vec<u8> = (0..600).map(|_| dice(256) as u8).collect();
    let whole = [riff(1, 2, 44100, 4, 16, &[], &noise), riff(17, 1, 22050, 64, 4, &[2, 0, 121, 0], &noise), riff(17, 2, 8000, 128, 4, &[2, 0, 121, 0], &noise),
        riff(0xfffe, 1, 48000, 2, 16, &[22, 0, 16, 0, 4, 0, 0, 0, 1, 0, 0, 0, 0, 0, 16, 0, 128, 0, 0, 170, 0, 56, 155, 113], &noise)];
    // how long it is heard, in frames
    let heard = |b: Vec<u8>, rate: u32| {
        let Kind::File(f) = file(b).kind else { return 0 };
        let (mut r, speed) = (mix::Reader::new(f), mix::Speed::new(f.rate, rate));
        core::iter::from_fn(|| r.next(&speed)).take(1 << 20).filter(|v| *v != [0; 2]).count()
    };
    for b in &whole {
        assert!(heard(b.clone(), 48000) > 200);
        let head = b.windows(4).position(|w| w == b"data").expect("a file") + 8;
        for n in 0..b.len() { let long = heard(b[..n].to_vec(), 48000); assert!(n > head || long == 0, "a head of {n} is no sound") }
        for i in 0..5000 {
            let mut b = b.clone();
            for _ in 0..=dice(3) { let at = dice(if i % 3 == 0 { b.len() } else { head }); b[at] = [dice(256) as u8, 0, 255][dice(3)] }
            // the slowest there is, on the fastest device
            assert!(heard(b, [48000, 44100, 8000, 192000][dice(4)]) < 1400 * 192);
        }
    }
    for other in [riff(1, 1, 48000, 1, 8, &[], &noise), riff(1, 3, 48000, 6, 16, &[], &noise), riff(1, 1, 0, 2, 16, &[], &noise), riff(3, 1, 48000, 4, 32, &[], &noise), riff(17, 1, 8000, 0, 4, &[], &noise), riff(17, 2, 8000, 66, 4, &[], &noise), b"RIFF".to_vec(), Vec::new()] {
        assert_eq!(heard(other, 48000), 0);
    }
}
/// Many at once are turned down together: no wave loses its top, and one alone is as it was.
#[test]
fn many_at_once_stay_whole() {
    let _alone = alone();
    let some: Vec<&'static Wave> = [300.0, 410.0, 530.0, 670.0, 790.0].map(|hz| pcm(1, 48000, tone(hz, 48000, 48000, 32000.0))).to_vec();
    let out = heard(48000, &some);
    let most = out.iter().map(|v| (v[0] as i32).abs()).max().unwrap_or(0);
    assert!((30000..=32767).contains(&most), "{most}");
    // cut off, or turned within a few frames, it would be steeper than all of them together at their loudest
    let steep: f64 = [300.0, 410.0, 530.0, 670.0, 790.0].iter().map(|hz| hz * TAU / 48000.0 * 32000.0).sum();
    assert!((jump(&out) as f64) < steep, "{} of {steep}", jump(&out));
    let flat = out.windows(4).filter(|w| w[0][0].unsigned_abs() > 32000 && w.iter().all(|v| v[0] == w[0][0])).count();
    assert_eq!(flat, 0, "a top is cut off");
    // the short ones are over, and what remains is itself again
    let (long, short) = (pcm(1, 48000, tone(200.0, 48000, 96000, 20000.0)), pcm(1, 48000, tone(900.0, 48000, 9600, 30000.0)));
    let (out, one) = (heard(48000, &[long, short]), heard(48000, &[long]));
    assert!(out[90000..96000] == one[90000..96000] && out[..9600] != one[..9600]);
}
#[test]
fn nothing_clicks() {
    let _alone = alone();
    // a file that begins and ends in the middle of a wave
    let v = (0..4800).map(|i| (i as f64 * 200.0 * TAU / 48000.0).cos() * 30000.0);
    let (steep, rough) = (200.0 * TAU / 48000.0 * 30000.0 + 30000.0 / 128.0 * 2.0, pcm(1, 48000, v));
    for rate in [48000, 96000] { let out = heard(rate, &[rough]); assert!((jump(&out) as f64) < steep, "the ends at {rate}: {}", jump(&out)) }
    // stopped in the middle
    let long = pcm(1, 48000, tone(200.0, 48000, 96000, 30000.0));
    let mut s = Sound { live: true };
    for after in [1, 7, 480, 1000, 1500, 5003] {
        ask(long);
        let mut m = Mix::new(48000);
        let mut out: Vec<[i16; 2]> = (0..after).map(|_| m.next()).collect();
        s.stop();
        out.extend(all(&mut m));
        assert!((jump(&out) as f64) < steep, "stopped after {after}: {}", jump(&out));
        assert!(out[after + 64 + 240..].iter().all(|v| *v == [0; 2]), "in five milliseconds it is silent");
    }
}
#[test]
fn a_stop_is_for_what_was_before_it() {
    let _alone = alone();
    let (a, b) = (keep(Wave::notes(keep([Note { hz: 400, ms: 100 }]))), keep(Wave::notes(keep([Note { hz: 1000, ms: 100 }]))));
    let mut s = Sound { live: true };
    ask(a);
    s.stop();
    ask(b);
    let out = all(&mut Mix::new(48000));
    let (is, rest) = parts(&out[500..2500], 1000.0, 48000);
    assert!(is > 16000.0 && rest < 100.0, "only what came after it: {is}, {rest}");
    ask(a);
    s.stop();
    assert!(all(&mut Mix::new(48000)).iter().all(|v| *v == [0; 2]));
}
/// A tap after a tap: the first one is not cut off, and more than there is room for lets the oldest go.
#[test]
fn a_sound_goes_over_itself() {
    let _alone = alone();
    let w = pcm(1, 48000, tone(100.0, 48000, 48000, 6000.0));
    let mut m = Mix::new(48000);
    ask(w);
    let mut out: Vec<[i16; 2]> = (0..480 * 4).map(|_| m.next()).collect();
    ask(w);
    out.extend((0..480 * 8).map(|_| m.next()));
    let most = |v: &[[i16; 2]]| v.iter().map(|v| v[0]).max().unwrap_or(0);
    assert!((5990..6010).contains(&most(&out[..1900])) && (11980..12020).contains(&most(&out[2500..])), "{} {}", most(&out[..1900]), most(&out[2500..]));
    for _ in 0..40 { ask(w); for _ in 0..480 { out.push(m.next()); } }
    assert!(jump(&out) < 6000 * 16 / 70, "{}", jump(&out));
    let mut n = 0;
    while !m.rests() { m.next(); n += 1 }
    assert!(n < 97_000, "{n}");
}
#[test]
fn the_silent_one_touches_nothing() {
    let _alone = alone();
    let mut s = Sound::default();
    s.play(keep(Wave::notes(&[Note { hz: 400, ms: 100 }])));
    s.stop();
    assert!(!asks() && !RUNS.load(SeqCst));
}
#[test]
fn a_tape_goes_to_any_place() {
    let v: Vec<u8> = tone(440.0, 8000, 24_000, 9000.0).flat_map(|v| (v.round() as i16).to_le_bytes()).collect();
    let plain = riff(1, 1, 8000, 2, 16, &[], &v);
    // packed, two sides: 57 frames in 64 bytes
    let packed = riff(17, 2, 8000, 64, 4, &[2, 0, 57, 0], &[7; 64 * 400]);
    for (b, long) in [(&plain, 3000), (&packed, 2850)] {
        let mut t = Tape::new(b).expect("a tape");
        assert_eq!((t.long(), t.at()), (long, 0));
        let mut n = 0;
        while t.next(8000).is_some() { n += 1 }
        assert!((n as i32 - long as i32 * 8).abs() < 200 && t.at() == long, "{n} frames, at {}", t.at());
        // back again, and at another pace, as the device may have it
        for (to, rate) in [(1000, 8000), (2000, 48_000), (0, 44_100)] {
            t.to(to);
            assert!(t.at().abs_diff(to) < 9, "{to}: at {}", t.at());
            for _ in 0..rate / 2 { assert!(t.next(rate).is_some()) }
            assert!(t.at().abs_diff(to + 500) < 15, "{to} at the rate {rate}: half a second later at {}", t.at());
        }
        t.to(99_999);
        assert_eq!(t.at(), long);
        assert!((0..999).any(|_| t.next(8000).is_none()));
    }
    // it is the same sound there
    let mut t = Tape::new(&plain).expect("a tape");
    t.to(1500);
    for _ in 0..500 { t.next(8000); }
    for i in 0..200 { let at = (12_500 + i) * 2; assert_eq!(t.next(8000), Some([i16::from_le_bytes([v[at], v[at + 1]]); 2])) }
    assert!(Tape::new(b"RIFF").is_none() && Tape::new(&[]).is_none());
}
