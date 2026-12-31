//! What stands on a tag, by the rules of the NFC Forum: records, one after another. The tag was written by a stranger, so any
//! byte may be a lie: what does not add up ends the reading, and what was understood before that stands.
use crate::Note;
use alloc::{string::String, vec::Vec};
use carb::Grow;

/// An address is written without its beginning, if that is one of these.
pub const BEGINS: [&str; 36] = ["", "http://www.", "https://www.", "http://", "https://", "tel:", "mailto:", "ftp://anonymous:anonymous@", "ftp://ftp.", "ftps://", "sftp://", "smb://", "nfs://", "ftp://", "dav://", "news:", "telnet://", "imap:",
    "rtsp://", "urn:", "pop:", "sip:", "sips:", "tftp:", "btspp://", "btl2cap://", "btgoep://", "tcpobex://", "irdaobex://", "file://", "urn:epc:id:", "urn:epc:tag:", "urn:epc:pat:", "urn:epc:raw:", "urn:epc:", "urn:nfc:"];
/// The bits of the first byte: this record is the last; it goes on in the next one; its length is one byte and not four; it
/// has a name. The lowest three say whose the kind is: 1 of the forum, 3 the kind is itself an address, 6 as the piece before.
const LAST: u8 = 0x40;
const GOES_ON: u8 = 0x20;
const SHORT: u8 = 0x10;
const NAMED: u8 = 8;

pub fn read(b: &[u8]) -> Vec<Note> { let mut all = Vec::new(); records(b, true, &mut all); all }
fn records(mut b: &[u8], outer: bool, all: &mut Vec<Note>) {
    let (mut kind, mut whole): ((u8, &[u8]), Vec<u8>) = ((0, &[]), Vec::new());
    while let Some((head, of, body, rest)) = record(b) {
        b = rest;
        // what it is stands on the first piece
        if head & 7 != 6 { (kind, whole) = ((head & 7, of), Vec::new()) }
        whole.add(body);
        if head & GOES_ON != 0 { continue }
        // an address with its title and more, in a message of its own; that has no such thing in it again
        if kind == (1, b"Sp") { if outer { records(&whole, false, all) } }
        else if let Some(n) = note(kind, &whole) { all.add(n); }
        if head & LAST != 0 { break }
    }
}
/// The first byte, the kind, the body, and what comes after it.
fn record(b: &[u8]) -> Option<(u8, &[u8], &[u8], &[u8])> {
    let ([head, kind], b) = b.split_first_chunk()?;
    let (long, b) = if head & SHORT != 0 { let (n, b) = b.split_first()?; (*n as usize, b) } else { let (n, b) = b.split_first_chunk()?; (u32::from_be_bytes(*n) as usize, b) };
    let (name, b) = if head & NAMED != 0 { let (n, b) = b.split_first()?; (*n as usize, b) } else { (0, b) };
    let (kind, b) = b.split_at_checked(*kind as usize)?;
    let (body, b) = b.get(name..)?.split_at_checked(long)?;
    Some((*head, kind, body, b))
}
fn note(kind: (u8, &[u8]), b: &[u8]) -> Option<Note> {
    let n = match kind {
        // how the letters are written, and how long the language before them is
        (1, b"T") => { let (how, b) = b.split_first()?; let b = b.get((how & 0x3f) as usize..)?; Note::Text(if how & 0x80 != 0 { wide(b) } else { plain("", b) }) }
        (1, b"U") => { let (n, b) = b.split_first()?; Note::Address(plain(BEGINS.get(*n as usize).unwrap_or(&""), b)) }
        (3, b) => Note::Address(plain("", b)),
        _ => return None,
    };
    let (Note::Text(s) | Note::Address(s)) = &n;
    (!s.is_empty()).then_some(n)
}
fn plain(begin: &str, b: &[u8]) -> String {
    let mut s = String::new();
    s.add(begin);
    for c in b.utf8_chunks() { s.add(c.valid()); if !c.invalid().is_empty() { s.add('\u{fffd}'); } }
    s
}
/// Two bytes for a letter, the great one first unless a mark says otherwise.
fn wide(b: &[u8]) -> String {
    let (small, b) = match b { [0xff, 0xfe, b @ ..] => (true, b), [0xfe, 0xff, b @ ..] => (false, b), b => (false, b) };
    carb::utf16(&mut b.as_chunks::<2>().0.iter().map(|u| if small { u16::from_le_bytes(*u) } else { u16::from_be_bytes(*u) }))
}
/// One note is one record, and the only one.
pub fn write(n: &Note) -> Vec<u8> {
    let mut body = Vec::new();
    let kind = match n {
        // nobody has said in which language: the standard has a word for that
        Note::Text(s) => { body.add(b"\x03und".as_slice()); body.add(s.as_bytes()); b'T' }
        Note::Address(s) => {
            let (i, begin) = BEGINS.iter().enumerate().filter(|b| s.starts_with(*b.1)).max_by_key(|b| b.1.len()).unwrap_or((0, &""));
            body.add(i as u8);
            body.add(s.as_bytes().get(begin.len()..).unwrap_or(&[]));
            b'U'
        }
    };
    let mut all = Vec::new();
    match u8::try_from(body.len()) { Ok(n) => { all.add([0x80 | LAST | SHORT | 1, 1, n].as_slice()); } Err(_) => { all.add([0x80 | LAST | 1, 1].as_slice()); all.add((body.len() as u32).to_be_bytes().as_slice()); } }
    all.add(kind);
    all.add(body.as_slice());
    all
}
