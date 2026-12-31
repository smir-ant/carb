//! What sounds: a file or notes. A file is looked through while the app is built: nothing of that is in the program.
use carb::Once;
use core::sync::atomic::AtomicU32;

/// `hz` 0: a rest.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Note { pub hz: u16, pub ms: u16 }
/// A sound. It is a `static`: `play` remembers in it that it was asked for.
pub struct Wave { pub(crate) kind: Kind, /** hundredths */ pub(crate) loud: u8, /** how often all was stopped before that, plus one */ pub(crate) asked: AtomicU32, pub(crate) next: Once<&'static Wave> }
impl Wave {
    /// A WAV file: PCM of 16 bit or IMA ADPCM, a quarter of its size; mono or stereo. Any other is silent.
    pub const fn file(b: &'static [u8]) -> Wave { Wave::of(match file(b) { Some(f) => Kind::File(f), None => Kind::Notes(&[]) }) }
    /// One after another; each begins and ends softly.
    pub const fn notes(n: &'static [Note]) -> Wave { Wave::of(Kind::Notes(n)) }
    /// In hundredths of what it is without this word; not more.
    pub const fn loud(self, hundredths: u8) -> Wave { Wave { loud: if hundredths < 100 { hundredths } else { 100 }, ..self } }
    const fn of(kind: Kind) -> Wave { Wave { kind, loud: 100, asked: AtomicU32::new(0), next: Once::new() } }
}
#[derive(Clone, Copy)] pub(crate) enum Kind { Notes(&'static [Note]), File(File<'static>) }
#[derive(Clone, Copy)] pub(crate) struct File<'a> { pub data: &'a [u8], pub rate: u32, /** frames, at most */ pub most: u32, /** 1 or 2 */ pub sides: usize, /** bytes that are packed together; 0: they are not packed */ pub block: usize }

pub(crate) const fn file(b: &[u8]) -> Option<File<'_>> {
    let Some(([b'R', b'I', b'F', b'F', _, _, _, _, b'W', b'A', b'V', b'E'], mut rest)) = b.split_first_chunk::<12>() else { return None };
    let (mut form, mut most) = (None, u32::MAX);
    while let Some((&[a, b, c, d, n @ ..], after)) = rest.split_first_chunk::<8>() {
        let n = u32::from_le_bytes(n) as usize;
        // one that was written in one go does not know its length: it is what there is
        let (body, next): (&[u8], &[u8]) = match after.split_at_checked(n) { Some(v) => v, None => (after, &[]) };
        match &[a, b, c, d] {
            b"fmt " => form = format(body),
            b"fact" => if let Some(n) = body.first_chunk() { most = u32::from_le_bytes(*n) },
            b"data" => return match form { Some(f) => Some(File { data: body, most: if f.block == 0 || most == 0 { u32::MAX } else { most }, ..f }), None => None },
            _ => {}
        }
        rest = match next.split_first() { Some((_, r)) if n % 2 == 1 => r, _ => next };
    }
    None
}
const fn format(b: &[u8]) -> Option<File<'_>> {
    let Some((&[k0, k1, s0, s1, r0, r1, r2, r3, _, _, _, _, b0, b1, bits, _], more)) = b.split_first_chunk::<16>() else { return None };
    let (mut kind, sides, rate, block) = (u16::from_le_bytes([k0, k1]), u16::from_le_bytes([s0, s1]) as usize, u32::from_le_bytes([r0, r1, r2, r3]), u16::from_le_bytes([b0, b1]) as usize);
    // the longer form says the kind further on
    if kind == 0xfffe && let Some(&[_, _, _, _, _, _, _, _, k0, k1]) = more.first_chunk::<10>() { kind = u16::from_le_bytes([k0, k1]) }
    if sides < 1 || sides > 2 || rate < 1000 || rate > 400_000 { return None }
    let block = match (kind, bits) {
        (1, 16) if block == sides * 2 => 0,
        // the first frame of a side in four bytes, then eight frames of each in turn
        (17, 4) if block > sides * 4 && block % (sides * 4) == 0 => block,
        _ => return None,
    };
    Some(File { data: b, rate, most: 0, sides, block })
}
