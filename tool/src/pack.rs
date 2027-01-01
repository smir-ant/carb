//! Deterministic zip writer: entries sorted by name, one fixed time, no extra data but
//! the alignment padding of stored entries, no data descriptors, no zip64 (an APK never needs it). Same entries ->
//! same bytes.

use miniz_oxide::inflate::decompress_to_vec;
use std::num::NonZeroU64;

const LOCAL: u32 = 0x0403_4b50;
const CENTRAL: u32 = 0x0201_4b50;
const EOCD: u32 = 0x0605_4b50;
const LOCAL_LEN: usize = 30;
/// 1980-01-01 00:00:00 in MS-DOS format (the zip epoch): the one time of every entry.
const DOS_DATE: u16 = (1 << 5) | 1;
const DOS_TIME: u16 = 0;
/// How often zopfli goes over so many bytes, and into how many pieces it may cut each million of them, with codes of their own.
/// More than 60 times find nothing more, and of itself it makes 15 pieces, which is too few. (A packer of our own that works out
/// pieces, codes and repeats together found 47 bytes more in the planner.) A million takes ten seconds then: so an app with
/// megabytes of pictures would be waited for by the minute, at every build. The larger it is, the less often, and so it takes
/// the same ten seconds up to ten megabytes, and is larger by a third of a percent at most.
const fn work(bytes: usize) -> [usize; 2] {
    let millions = if bytes >> 20 > 0 { bytes >> 20 } else { 1 };
    [if millions < 12 { 60 / millions } else { 5 }, if millions < 7 { 100 / millions } else { 15 }]
}

/// How the bytes of an entry stand there; those that are stored begin at a multiple of four, as Android wants its resources.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Method { Deflate, Store }
pub struct Entry { pub name: String, pub data: Vec<u8>, pub method: Method }

/// The whole archive for `all`, in any order; two of one name are an error.
pub fn write(mut all: Vec<Entry>) -> Result<Vec<u8>, String> {
    all.sort_by(|a, b| a.name.cmp(&b.name));
    if let Some([a, _]) = all.array_windows().find(|[a, b]| a.name == b.name) { return Err(format!("duplicate entry `{}`", a.name)) }
    let (mut out, mut central) = (Vec::new(), Vec::new());
    let large = |_| "it exceeds the limits of a zip".to_owned();
    let long = |n: usize| u32::try_from(n).map_err(large);
    let short = |n: usize| u16::try_from(n).map_err(large);
    for e in &all {
        let (name, at) = (e.name.as_bytes(), long(out.len())?);
        let (method, version, body, pad) = match e.method {
            Method::Deflate => (8_u16, 20_u16, &deflate(&e.name, &e.data)?, 0),
            Method::Store => (0, 10, &e.data, (out.len() + LOCAL_LEN + name.len()).wrapping_neg() % 4),
        };
        // what stands in front of the entry and in the directory; no flags: no sum behind the data, plain names
        let mut same = Vec::new();
        for v in [version, 0, method, DOS_TIME, DOS_DATE] { put16(&mut same, v) }
        for v in [crc32(&e.data), long(body.len())?, long(e.data.len())?] { put32(&mut same, v) }
        put16(&mut same, short(name.len())?);
        put32(&mut out, LOCAL);
        out.extend_from_slice(&same);
        put16(&mut out, pad as u16);
        out.extend_from_slice(name);
        out.resize(out.len() + pad, 0);
        out.extend_from_slice(body);
        put32(&mut central, CENTRAL);
        put16(&mut central, 20); // made by: MS-DOS, zip 2.0 (no external attributes)
        central.extend_from_slice(&same);
        central.extend_from_slice(&[0; 12]); // extra, comment, disk, internal + external attributes
        put32(&mut central, at);
        central.extend_from_slice(name);
    }
    let (count, at) = (short(all.len())?, long(out.len())?);
    out.extend_from_slice(&central);
    for v in [EOCD, 0] { put32(&mut out, v) } // this disk, the central directory's disk
    for _ in 0..2 { put16(&mut out, count) }
    for v in [long(central.len())?, at] { put32(&mut out, v) }
    put16(&mut out, 0); // comment length
    Ok(out)
}

/// What is in a small archive that a tool of Android has just written, each entry as it was there: stored or deflated.
pub fn open(b: &[u8]) -> Option<Vec<Entry>> {
    let two = |o: usize| Some(usize::from(u16::from_le_bytes(*b.get(o..)?.first_chunk()?)));
    let four = |o: usize| usize::try_from(u32::from_le_bytes(*b.get(o..)?.first_chunk()?)).ok();
    let end = b.windows(4).rposition(|w| w == EOCD.to_le_bytes())?;
    let mut at = four(end + 16)?;
    (0..two(end + 10)?).map(|_| {
        let (stored, long, from) = (two(at + 10)? == 0, two(at + 28)?, four(at + 42)?);
        let data = from + LOCAL_LEN + two(from + 26)? + two(from + 28)?;
        let (name, body) = (b.get(at + 46..at + 46 + long)?, b.get(data..data + four(at + 20)?)?);
        at += 46 + long + two(at + 30)? + two(at + 32)?;
        let (data, method) = if stored { (body.to_vec(), Method::Store) } else { (decompress_to_vec(body).ok()?, Method::Deflate) };
        Some(Entry { name: String::from_utf8(name.to_vec()).ok()?, data, method })
    }).collect()
}
/// `data` the way a browser's `DecompressionStream("deflate")` takes it: two bytes ahead, a sum behind.
pub fn zlib(name: &str, data: &[u8]) -> Result<Vec<u8>, String> {
    Ok([&[0x78, 0xda], deflate(name, data)?.as_slice(), &adler(data).to_be_bytes()].concat())
}
/// The sum of zlib; Java's files have the same.
pub fn adler(data: &[u8]) -> u32 {
    let (a, b) = data.iter().fold((1u32, 0u32), |(a, b), x| { let a = (a + u32::from(*x)) % 65521; (a, (a + b) % 65521) });
    b << 16 | a
}
/// `data` deflated; the body is inflated back and must equal `data`.
fn deflate(name: &str, data: &[u8]) -> Result<Vec<u8>, String> {
    let [often, pieces] = work(data.len());
    let options = zopfli::Options { iteration_count: NonZeroU64::MIN.saturating_add(often as u64 - 1), maximum_block_splits: pieces as u16, ..zopfli::Options::default() };
    let mut body = Vec::new();
    zopfli::compress(options, zopfli::Format::Deflate, data, &mut body).map_err(|err| format!("entry `{name}`: zopfli: {err}"))?;
    if decompress_to_vec(&body).is_ok_and(|back| back == data) { Ok(body) } else { Err(format!("entry `{name}`: zopfli output does not inflate back to it")) }
}

fn put16(out: &mut Vec<u8>, v: u16) { out.extend_from_slice(&v.to_le_bytes()) }
fn put32(out: &mut Vec<u8>, v: u32) { out.extend_from_slice(&v.to_le_bytes()) }

/// CRC-32 (IEEE 802.3, reflected), bitwise: the parts of an APK are small.
pub fn crc32(data: &[u8]) -> u32 { !data.iter().fold(!0, |c, b| (0..8).fold(c ^ u32::from(*b), |c, _| c >> 1 ^ (c & 1) * 0xEDB8_8320)) }

/// The package with the block of signatures between its entries and its directory. The empty bytes that would make the
/// block a multiple of 4096 are left out: only fs-verity asks for that, which nothing here uses, and no signature speaks for
/// the block itself. `apksigner verify` has the last word.
pub fn signed(apk: &[u8], block: &[u8]) -> Option<Vec<u8>> {
    const EMPTY: [u8; 4] = 0x4272_6577_u32.to_le_bytes();
    let end = apk.len().checked_sub(22).filter(|e| apk.get(*e..).is_some_and(|b| b.starts_with(&EOCD.to_le_bytes())))?;
    let directory = u32::from_le_bytes(*apk.get(end + 16..)?.first_chunk()?) as usize;
    // the block: its size, pairs of (size, name, value), its size again, the magic
    let mut rest = block.strip_suffix(b"APK Sig Block 42")?.get(8..)?.split_last_chunk::<8>()?.0;
    let mut pairs = Vec::new();
    while !rest.is_empty() {
        let n = usize::try_from(u64::from_le_bytes(*rest.first_chunk()?)).ok()?;
        let (pair, more) = rest.split_at_checked(n.checked_add(8)?)?;
        if pair.get(8..12)? != EMPTY { pairs.extend_from_slice(pair) }
        rest = more;
    }
    let size = (pairs.len() as u64 + 24).to_le_bytes();
    let at = u32::try_from(directory + 8 + pairs.len() + 24).ok()?.to_le_bytes();
    Some([apk.get(..directory)?, &size, &pairs, &size, b"APK Sig Block 42", apk.get(directory..end + 16)?, &at, apk.get(end + 20..)?].concat())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(name: &str, data: &[u8], method: Method) -> Entry { Entry { name: name.into(), data: data.into(), method } }

    /// Two pairs and an empty one: the empty one goes, the rest and everything around it stays.
    #[test]
    fn a_signature_adds_nothing_but_itself() {
        let block = |pairs: &[(u32, usize)]| {
            let body: Vec<u8> = pairs.iter().flat_map(|(id, n)| [&(*n as u64 + 4).to_le_bytes()[..], &id.to_le_bytes(), &vec![7; *n]].concat()).collect();
            let size = (body.len() as u64 + 24).to_le_bytes();
            [&size[..], &body, &size, b"APK Sig Block 42"].concat()
        };
        let apk = |block: &[u8]| [b"entries", block, b"directory", &EOCD.to_le_bytes(), &[0; 12], &(7 + block.len() as u32).to_le_bytes(), &[0; 2]].concat();
        assert_eq!(signed(&apk(b""), &block(&[(1, 30), (0x4272_6577, 900), (2, 0)])), Some(apk(&block(&[(1, 30), (2, 0)]))));
        assert_eq!(signed(b"no zip at all, and longer than the end of one", &block(&[])), None);
        assert_eq!(signed(&apk(b""), b"no block"), None);
    }

    /// What is stored begins at a multiple of four, one after another; in which order they were given is all the same.
    #[test]
    fn what_is_packed_is_read_again() {
        let all = || vec![entry("a", b"12345", Method::Store), entry("b.arsc", b"arsc", Method::Store), entry("c.dex", &b"hello ".repeat(90), Method::Deflate), entry("lib/d.so", &[7; 5000], Method::Store), entry("e", b"", Method::Deflate)];
        let zip = write(all()).unwrap();
        assert_eq!(zip, write(all().into_iter().rev().collect()).unwrap());
        let (got, mut want) = (open(&zip).unwrap(), all());
        want.sort_by(|a, b| a.name.cmp(&b.name));
        assert_eq!(got.len(), want.len());
        for (g, w) in got.iter().zip(want) {
            assert_eq!((&g.name, &g.data, g.method), (&w.name, &w.data, w.method));
            if g.method == Method::Store { assert!(zip.windows(g.data.len()).enumerate().any(|(at, b)| at % 4 == 0 && b == g.data), "{} begins between two words", g.name) }
        }
        assert!(open(b"no zip at all, and longer than the end of one").is_none());
    }

    #[test]
    fn zlib_is_what_others_read() {
        let data = b"abcabcabc".repeat(9);
        assert_eq!(miniz_oxide::inflate::decompress_to_vec_zlib(&zlib("x", &data).unwrap()).unwrap(), data);
    }

    #[test]
    fn crc_check_value() {
        assert_eq!(crc32(b"123456789"), 0xCBF4_3926);
        assert_eq!(crc32(b""), 0);
    }

    /// So much is done for each million bytes that all of it takes as long as one of them, and later as little as there is.
    #[test]
    fn a_large_app_is_not_waited_for() {
        assert_eq!(work(80_000), [60, 100]);
        for millions in 1..200 { let [often, pieces] = work(millions << 20); assert!(millions * often * pieces <= 6000.max(millions * 75), "{millions} million bytes: {often} times over {pieces} pieces") }
    }

    #[test]
    fn duplicates_are_rejected() { assert_eq!(write(vec![entry("a", b"1", Method::Deflate), entry("a", b"2", Method::Store)]).unwrap_err(), "duplicate entry `a`") }
}
