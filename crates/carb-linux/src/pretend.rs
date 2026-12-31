//! The desktop of a test: a bus with one that answers for the portal. `carb-files` and `carb-print` have it from here, for their tests.
#![allow(dead_code, reason = "neither of them needs all of it")]
use alloc::{string::String, vec::Vec};
use carb_linux::{Fd, wait};
use std::{assert, assert_eq};

/// Values as they lie in a message, written here once more: what is tried must not vouch for itself.
#[derive(Default)]
pub struct Raw(pub Vec<u8>);
impl Raw {
    pub fn to(mut self, n: usize) -> Raw { while self.0.len() % n != 0 { self.0.push(0) } self }
    pub fn b(mut self, v: u8) -> Raw { self.0.push(v); self }
    pub fn u(self, v: u32) -> Raw { let mut r = self.to(4); r.0.extend(v.to_le_bytes()); r }
    pub fn d(self, v: f64) -> Raw { let mut r = self.to(8); r.0.extend(v.to_le_bytes()); r }
    pub fn s(self, s: &str) -> Raw { let mut r = self.u(s.len() as u32); r.0.extend(s.as_bytes()); r.b(0) }
    pub fn g(self, s: &str) -> Raw { let mut r = self.b(s.len() as u8); r.0.extend(s.as_bytes()); r.b(0) }
    /** a list, whose things begin at a multiple of this */ pub fn list(self, size: usize, f: impl FnOnce(Raw) -> Raw) -> Raw {
        let r = self.u(0);
        let at = r.0.len() - 4;
        let r = r.to(size);
        let from = r.0.len();
        let mut r = f(r);
        let n = (r.0.len() - from) as u32;
        r.0[at..at + 4].copy_from_slice(&n.to_le_bytes());
        r
    }
}
fn message(kind: u8, answers: u32, path: &str, member: &str, sig: &str, body: Raw) -> Vec<u8> {
    let mut h = Raw(std::vec![b'l', kind, 0, 1]).u(body.0.len() as u32).u(99).list(8, |h| h.to(8).b(5).g("u").u(answers).to(8).b(1).g("o").s(path).to(8).b(3).g("s").s(member).to(8).b(8).g("g").g(sig)).to(8);
    h.0.extend(body.0);
    h.0
}
/// What it was asked: whose word, its body, and what was handed over with it.
pub struct Asked { pub what: String, pub body: Vec<u8>, pub files: Vec<Fd> }
/// Answers one program that asks `about` something: `None`, there is no such portal; else the number of the answer and what it says.
pub fn desktop(l: &Fd, about: &str, answers: Option<(u32, Raw)>) -> Asked {
    wait(&[(l, false)], -1);
    let c = l.accept().expect("somebody asks");
    let (mut b, mut files) = (Vec::new(), Vec::new());
    let more = |b: &mut Vec<u8>, files: &mut Vec<Fd>| { assert!(wait(&[(&c, false)], 5000) != 0, "nothing more comes"); assert!(c.take(b, files), "nobody waits for the answer") };
    let from = loop { if let Some(n) = b.windows(7).position(|w| w == b"BEGIN\r\n") { break n + 7 } more(&mut b, &mut files) };
    b.drain(..from);
    assert!(c.put(b"OK 0123\r\nAGREE_UNIX_FD\r\n"));
    // a bus reads without files until its first answer
    while wait(&[(&c, false)], 60) != 0 { assert!(c.take(&mut b, &mut files), "nobody waits for the bus"); }
    assert!(files.is_empty(), "the bus knows nobody yet, and loses the file");
    loop {
        let at = |b: &[u8], i: usize| u32::from_le_bytes(b[i..i + 4].try_into().expect("four")) as usize;
        while b.len() < 16 || b.len() < (16 + at(&b, 12)).next_multiple_of(8) + at(&b, 4) { more(&mut b, &mut files) }
        let (head, serial) = ((16 + at(&b, 12)).next_multiple_of(8), at(&b, 8) as u32);
        let rest = b.split_off(head + at(&b, 4));
        let (h, body) = (b[..head].to_vec(), b[head..].to_vec());
        b = rest;
        let has = |w: &str| h.windows(w.len()).any(|p| p == w.as_bytes());
        if !has(about) { assert!(c.put(&message(2, serial, "/", "", "", Raw::default()))); continue }
        // so many files are said to come as do
        let said = h.windows(8).find(|w| w[..4] == [9, 1, b'u', 0]).map_or(0, |w| at(w, 4));
        assert_eq!(said, files.len(), "files that are said to come, and those that do");
        let request = "/org/freedesktop/portal/desktop/request/1_7/t";
        let out = match answers {
            None => message(3, serial, "/", "", "s", Raw::default().s("no such thing")),
            Some((how, says)) => [
                message(2, serial, "/", "", "o", Raw::default().s(request)),
                // of somebody else's wish
                message(4, 0, "/another/request", "Response", "ua{sv}", Raw::default().u(1).list(8, |r| r)),
                message(4, 0, request, "Response", "ua{sv}", Raw::default().u(how).list(8, |r| Raw([r.0, says.0].concat()))),
            ].concat(),
        };
        assert!(c.put(&out));
        let i = h.windows(4).position(|w| w == [3, 1, b's', 0]).expect("the name of the wish") + 4;
        return Asked { what: String::from_utf8_lossy(&h[i + 4..][..at(&h, i)]).into(), body, files }
    }
}
