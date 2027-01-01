//! The painter's hot loops, written once. Everything that blends is one formula, `mix`:
//! `out = round((src * m + dst * (255 - m * alpha(src) / 255)) / 255)`, one rounding per channel, integers only:
//! the same bytes on every processor. `m` = coverage, `src` = a premultiplied colour or pixels, bytes R, G, B, A.
#![no_std]
extern crate alloc;
use alloc::{alloc::{alloc, handle_alloc_error, realloc}, vec::Vec};
use core::{alloc::Layout, mem::{forget, replace}};
#[cfg(target_arch = "aarch64")]
#[path = "neon.rs"]
mod v;
#[cfg(target_arch = "x86_64")]
#[path = "sse2.rs"]
mod v;
#[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
#[path = "wasm.rs"]
mod v;
#[cfg(not(any(target_arch = "aarch64", target_arch = "x86_64", all(target_arch = "wasm32", target_feature = "simd128"))))]
#[path = "scalar.rs"]
mod v;
use v::*;
pub mod grey;

/// Room for so many `more`, and where there is something already, for as many again: who comes often waits seldom. `exact`: no
/// more than was asked for. Every heap of ours ends the program when there is no memory, so nobody has to ask how it went.
/// Everything that grows comes here: std's own way of it is four times as long, and it is in every app.
#[cold]
#[inline(never)]
pub fn room<T>(v: &mut Vec<T>, more: usize, exact: bool) {
    /// Where the things are now, and for how many there is room.
    /// SAFETY: at `at` is room for `had` things like `one`, by the allocator of the app, and `n` of them are there.
    #[inline(never)]
    unsafe fn grown(at: *mut u8, had: usize, n: usize, more: usize, exact: bool, one: Layout) -> (*mut u8, usize) {
        let n = n.saturating_add(more);
        // there is always room for things of no size
        if n <= had { return (at, had) }
        let n = if exact { n } else { n.max(had * 2).max(4) };
        // SAFETY: as above; this is not 0, and so much as no address space has nobody gives.
        unsafe {
            let new = Layout::from_size_align_unchecked(n.saturating_mul(one.size()).min(isize::MAX as usize + 1 - one.align()), one.align());
            let at = if had == 0 { alloc(new) } else { realloc(at, Layout::from_size_align_unchecked(had * one.size(), one.align()), new.size()) };
            if at.is_null() { handle_alloc_error(new) }
            (at, n)
        }
    }
    // SAFETY: what a `Vec` holds is so. Then the same things lie there, and what they had is gone: nobody frees it, the old
    // `Vec` is only forgotten.
    forget(unsafe { let (at, n) = grown(v.as_mut_ptr().cast(), v.capacity(), v.len(), more, exact, Layout::new::<T>()); replace(v, Vec::from_raw_parts(at.cast(), v.len(), n)) })
}
/// So many zeros, at once and not one by one.
macro_rules! zeros { ($($name:ident: $t:ty),*) => { $(#[doc(hidden)] #[inline(never)] pub fn $name(n: usize) -> alloc::vec::Vec<$t> {
    let mut v: alloc::vec::Vec<$t> = alloc::vec::Vec::new();
    room(&mut v, n, true);
    // SAFETY: there is room for so many, and a number of zero bytes is zero.
    unsafe { v.as_mut_ptr().write_bytes(0, n); v.set_len(n) }
    v
})* } }
zeros! { bytes: u8, points: u32, fours: [u32; 4] }
/// The same points in memory of their own.
#[inline(never)]
#[doc(hidden)] pub fn copied(px: &[u32]) -> alloc::vec::Vec<u32> { let mut v = points(px.len()); for (to, p) in v.iter_mut().zip(px) { *to = *p } v }

/// The whole root of a number, by Newton from above.
#[inline(never)]
pub fn root(v: u64) -> u32 {
    let mut r = 1u64 << ((65 - v.leading_zeros()) / 2);
    loop { let n = (r + v.checked_div(r).unwrap_or(0)) >> 1; if n >= r { return r as u32 } r = n }
}

/// A kernel: safe code compiled with the vector set every processor of the target has.
macro_rules! kernel {
    ($(#[$doc:meta])* $name:ident$(<$(const $n:ident: usize),*>)?($($a:ident: $t:ty),*) $(-> $r:ty)? $body:block) => {
        $(#[$doc])*
        #[inline]
        pub fn $name$(<$(const $n: usize),*>)?($($a: $t),*) $(-> $r)? {
            #[inline(never)]
            #[cfg_attr(target_arch = "aarch64", target_feature(enable = "neon"))]
            #[cfg_attr(target_arch = "x86_64", target_feature(enable = "sse2"))]
            #[cfg_attr(all(target_arch = "wasm32", target_feature = "simd128"), target_feature(enable = "simd128"))]
            fn go$(<$(const $n: usize),*>)?($($a: $t),*) $(-> $r)? $body
            // SAFETY: NEON is part of AArch64 and SSE2 of x86_64; `v` is SIMD128 only when the build has it.
            #[allow(unused_unsafe)]
            unsafe { go$(::<$($n),*>)?($($a),*) }
        }
    };
}
mod again;
mod cell;
mod pack;
mod size;
pub use {again::*, cell::*, pack::*, size::*};
/// One more.
#[inline]
pub fn one_more<T>(v: &mut Vec<T>, x: T) {
    if v.len() == v.capacity() { room(v, 1, false) }
    // SAFETY: there is room for it behind the last one.
    unsafe { v.as_mut_ptr().add(v.len()).write(x); v.set_len(v.len() + 1) }
}
/// All of these.
#[inline(never)]
pub fn more(v: &mut Vec<u8>, x: &[u8]) {
    if v.capacity() - v.len() < x.len() { room(v, x.len(), false) }
    // SAFETY: there is room for them behind the last one, and nobody else has that memory.
    unsafe { v.as_mut_ptr().add(v.len()).copy_from_nonoverlapping(x.as_ptr(), x.len()); v.set_len(v.len() + x.len()) }
}
/// SAFETY: whole letters after whole letters.
#[inline]
pub fn letters(s: &mut alloc::string::String, x: &str) { more(unsafe { s.as_mut_vec() }, x.as_bytes()) }
/// `body` on every group of 4 pixels of `d` with the matching groups of 4 elements of `s`; the last 1-3 pixels go
/// through a zero-padded copy.
macro_rules! quads {
    ($d:ident, $($s:ident)?; |$p:ident $(, $q:ident)?| $body:expr) => {{
        let n = $d.len()$(.min($s.len()))?;
        let Some(d) = $d.get_mut(..n) else { return };
        let (dq, dt) = d.as_chunks_mut::<4>();
        quads!(@zip dq $(, $s)?; |$p $(, $q)?| $body);
        if !dt.is_empty() {
            let mut b = [pad(dt)];
            $(let $s = &[pad($s.get(n - dt.len()..n).unwrap_or(&[]))][..];)?
            { let dq = &mut b; quads!(@one dq $(, $s)?; |$p $(, $q)?| $body); }
            for (p, r) in dt.iter_mut().zip(b[0]) { *p = r }
        }
    }};
    (@zip $d:ident; |$p:ident| $body:expr) => { for $p in $d.iter_mut() { store($p, $body) } };
    (@zip $d:ident, $s:ident; |$p:ident, $q:ident| $body:expr) => { for ($p, $q) in $d.iter_mut().zip($s.as_chunks::<4>().0) { store($p, $body) } };
    (@one $d:ident; |$p:ident| $body:expr) => { for $p in $d.iter_mut() { store($p, $body) } };
    (@one $d:ident, $s:ident; |$p:ident, $q:ident| $body:expr) => { for ($p, $q) in $d.iter_mut().zip($s) { store($p, $body) } };
}
/// The 1-3 elements of `s`, zero-padded to 4.
#[inline(always)]
fn pad<T: Copy + Default>(s: &[T]) -> [T; 4] { core::array::from_fn(|i| s.get(i).copied().unwrap_or_default()) }

kernel! {
    /// Opaque colour.
    fill(d: &mut [u32], c: u32) {
        // sixteen at once: written so, a phone does it twice as fast as `fill` of std
        let (d, rest) = d.as_chunks_mut::<16>();
        for d in d { *d = [c; 16] }
        for p in rest { *p = c }
    }
}
kernel! {
    /// The pixels of `s`, as many as both have.
    copy(d: &mut [u32], s: &[u32]) { for (d, s) in d.iter_mut().zip(s) { *d = *s } }
}
kernel! {
    /// One colour at its own opacity.
    tint(d: &mut [u32], c: u32) {
        let (s, x) = (splat(c), splat(!0));
        let y = not(alpha(s));
        quads!(d, ; |p| mix(s, x, load(p), y));
    }
}
kernel! {
    /// One colour through coverage bytes.
    mask(d: &mut [u32], m: &[u8], c: u32) {
        let s = splat(c);
        if c >> 24 == 255 { quads!(d, m; |p, m| { let x = spread(*m); mix(s, x, load(p), not(x)) }); return }
        let (a, z) = (alpha(s), splat(0));
        quads!(d, m; |p, m| { let x = spread(*m); mix(s, x, load(p), not(mix(a, x, z, z))) });
    }
}
kernel! {
    /// `d = back + (d - back) * f / 255`: a finished group of drawing shown at one opacity over what was there.
    toward(d: &mut [u32], back: &[u32], f: u8) {
        let y = splat(u32::from(f) * 0x0101_0101);
        let x = not(y);
        quads!(d, back; |p, q| mix(load(p), y, load(q), x));
    }
}
kernel! {
    /// Premultiplied pixels over what is there, at one opacity.
    lay(d: &mut [u32], s: &[u32], f: u8) {
        let (x, z) = (splat(u32::from(f) * 0x0101_0101), splat(0));
        quads!(d, s; |p, q| { let s = load(q); mix(s, x, load(p), not(mix(alpha(s), x, z, z))) });
    }
}
kernel! {
    /// A whole coverage picture (a letter, an icon): rows of `q` groups of 4, at `d[0]`, `stride` apart. Empty groups
    /// (more than half of a letter) cost one comparison.
    glyph(d: &mut [u32], stride: usize, m: &[[u8; 4]], q: usize, c: u32) {
        let s = splat(c);
        let (a, z) = (alpha(s), splat(0));
        let opaque = c >> 24 == 255;
        let mut rest = m;
        for row in d.chunks_mut(stride.max(1)) {
            let Some((m, r)) = rest.split_at_checked(q) else { return };
            rest = r;
            for (p, m) in row.as_chunks_mut::<4>().0.iter_mut().zip(m) {
                if *m == [0; 4] { continue }
                let x = spread(*m);
                let v = mix(s, x, load(p), if opaque { not(x) } else { not(mix(a, x, z, z)) });
                store(p, v);
            }
        }
    }
}

kernel! {
    /// What is there, as seen through one premultiplied colour, and no more of it than there was.
    veil(d: &mut [u32], c: u32) {
        let s = splat(c);
        let y = not(alpha(s));
        quads!(d, ; |p| { let p = load(p); mix(s, alpha(p), p, y) });
    }
}
kernel! {
    /// Only as much of each pixel as its coverage byte says.
    cut(d: &mut [u32], m: &[u8]) { let z = splat(0); quads!(d, m; |p, m| mix(load(p), spread(*m), z, z)); }
}

kernel! {
    /// What every `side` pixels, 256 at most, come to, each channel for itself.
    sum(sums: &mut [[u16; 4]], s: &[u32], side: usize) {
        for (sum, s) in sums.iter_mut().zip(s.chunks(side.max(1))) {
            let mut all = [0u32; 4];
            for p in s { for (a, b) in all.iter_mut().zip(p.to_le_bytes()) { *a += b as u32 } }
            for (s, a) in sum.iter_mut().zip(all) { *s = a as u16 }
        }
    }
}

kernel! {
    /// And of such rows one after another.
    sums(all: &mut [[u32; 4]], row: &[[u16; 4]]) { for (all, row) in all.iter_mut().zip(row) { for (a, r) in all.iter_mut().zip(row) { *a += *r as u32 } } }
}
kernel! {
    /// Each of `n` points, `by` apart, from `at` on, becomes one half itself and a quarter each of its neighbours. Beyond the
    /// ends all goes on as it is there.
    smooth(p: &mut [[u32; 4]], at: usize, by: usize, n: usize) {
        let Some(mut last) = p.get(at).copied() else { return };
        for i in at..at + n {
            let i = at + (i - at) * by;
            let Some(here) = p.get(i).copied() else { return };
            let next = if i + by < at + n * by { p.get(i + by).copied().unwrap_or(here) } else { here };
            if let Some(p) = p.get_mut(i) { for (p, (a, b)) in p.iter_mut().zip(last.into_iter().zip(next)) { *p = (*p * 2 + a + b + 2) >> 2 } }
            last = here;
        }
    }
}

/// The same pixels in the order of a desktop: B, G, R, A.
#[inline(never)]
pub fn turn(d: &mut [u32]) { for p in d { *p = *p & 0xff00_ff00 | *p << 16 & 0xff_0000 | *p >> 16 & 0xff } }

/// Every kernel against the formula in the module comment, pixel by pixel. A plain function, so that the same check
/// runs in `cargo test`, in a browser and on a phone. Returns how many pixels differ.
#[cfg(any(test, feature = "proof"))]
pub fn proof(seed: u32) -> u32 {
    let mut r = seed | 1;
    let mut next = move || { r ^= r << 13; r ^= r >> 17; r ^= r << 5; r };
    let div = |v: u32| (v * 2 + 255) / 510;
    let pre = |c: u32| { let [r, g, b, a] = c.to_le_bytes(); u32::from_le_bytes([r.min(a), g.min(a), b.min(a), a]) };
    let blend = |s: u32, m: u32, d: u32| {
        let k = 255 - div(m * (s >> 24));
        u32::from_le_bytes(core::array::from_fn(|i| div(u32::from(s.to_le_bytes()[i]) * m + u32::from(d.to_le_bytes()[i]) * k) as u8))
    };
    let mut bad = 0;
    for round in 0..4000u32 {
        let n = (next() % 41) as usize;
        let mut d = [0u32; 40];
        let mut m = [0u8; 40];
        let mut b = [0u32; 40];
        for v in &mut d { *v = next() | 0xff00_0000 }
        for v in &mut b { *v = next() | 0xff00_0000 }
        for v in &mut m { *v = match next() % 4 { 0 => 0, 1 => 255, _ => next() as u8 } }
        let c = pre(match round % 3 { 0 => next() | 0xff00_0000, _ => next() });
        let f = next() as u8;
        let mut was = |run: &dyn Fn(&mut [u32]), want: &dyn Fn(usize, u32) -> u32| {
            let mut got = d;
            run(&mut got[..n]);
            for i in 0..40 { bad += u32::from(got[i] != if i < n { want(i, d[i]) } else { d[i] }) }
        };
        was(&|d| fill(d, c), &|_, _| c);
        was(&|d| tint(d, c), &|_, p| blend(c, 255, p));
        was(&|d| mask(d, &m, c), &|i, p| blend(c, u32::from(m[i]), p));
        was(&|d| toward(d, &b, f), &|i, p| u32::from_le_bytes(core::array::from_fn(|k| div(u32::from(p.to_le_bytes()[k]) * u32::from(f) + u32::from(b[i].to_le_bytes()[k]) * (255 - u32::from(f))) as u8)));
        let s: [u32; 40] = core::array::from_fn(|i| pre(b[i] ^ u32::from(m[i]) << 24));
        was(&|d| lay(d, &s, f), &|i, p| blend(s[i], u32::from(f), p));
        was(&|d| { copy(d, &s); veil(d, c) }, &|i, _| { let (s, c) = (s[i].to_le_bytes().map(u32::from), c.to_le_bytes().map(u32::from)); u32::from_le_bytes(core::array::from_fn(|k| div(c[k] * s[3] + s[k] * (255 - c[3])) as u8)) });
        was(&|d| cut(d, &m), &|i, p| blend(p, u32::from(m[i]), 0));
        was(&|d| turn(d), &|_, p| { let [r, g, b, a] = p.to_le_bytes(); u32::from_le_bytes([b, g, r, a]) });
        // rows of 10 pixels, 8 of them under the picture
        was(&|d| glyph(d, 10, &m[..32].as_chunks::<4>().0[..n / 10 * 2], 2, c), &|i, p| if i % 10 < 8 && i / 10 < n / 10 { blend(c, u32::from(m[i / 10 * 8 + i % 10]), p) } else { p });
    }
    bad
}
/// A heap that looks whether everything comes back as it was given out.
#[cfg(test)]
mod strict {
    extern crate std;
    use core::alloc::{GlobalAlloc, Layout};
    struct Heap;
    const HEAD: usize = 64;
    /// What a test prints is kept until it ends, and this one ends with the program.
    fn told(what: &[u8]) { let _ = std::io::Write::write_all(&mut std::io::stderr(), what); }
    fn whole(l: Layout) -> Layout { Layout::from_size_align(l.size() + HEAD, HEAD).expect("a size") }
    // SAFETY: the heap of std, with a head before each piece that says how it was asked for; nothing here aligns to more.
    unsafe impl GlobalAlloc for Heap {
        unsafe fn alloc(&self, l: Layout) -> *mut u8 { unsafe { let p = std::alloc::System.alloc(whole(l)); p.cast::<Layout>().write(l); p.add(HEAD) } }
        unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
            unsafe {
                let p = p.sub(HEAD);
                if p.cast::<Layout>().read() != l { told(b"a piece of memory comes back as another one\n"); std::process::abort() }
                std::alloc::System.dealloc(p, whole(l))
            }
        }
    }
    #[global_allocator] static HEAP: Heap = Heap;
}
#[cfg(test)]
#[test]
fn what_grows_keeps_what_it_has() {
    use alloc::rc::Rc;
    let (one, mut all, mut wide, mut none) = (Rc::new(7), Vec::new(), Vec::new(), Vec::new());
    for i in 0..1000 {
        one_more(&mut all, (i as u8, Rc::clone(&one)));
        one_more(&mut wide, [i as u128; 3]);
        one_more(&mut none, ());
        assert!(all.capacity() <= (2 * i).max(4) && all.iter().zip(0..).all(|(a, n): (_, usize)| a.0 == n as u8 && *a.1 == 7) && wide.iter().zip(0..).all(|(a, n)| *a == [n; 3]));
    }
    assert_eq!((Rc::strong_count(&one), none.len()), (1001, 1000));
    // no more than was asked for; of nothing, nothing; and what std does with it afterwards is right as well
    room(&mut wide, 500, true);
    room(&mut none, usize::MAX, true);
    let mut empty = Vec::<u32>::new();
    room(&mut empty, 0, true);
    assert_eq!((wide.capacity(), empty.capacity(), points(0).capacity(), points(9).capacity()), (1500, 0, 0, 9));
    wide.shrink_to_fit();
    wide.push([0; 3]);
    drop(all);
    assert_eq!((Rc::strong_count(&one), wide.len()), (1, 1001));
}
#[cfg(test)]
#[test]
fn a_root_is_the_whole_root() {
    for v in (0..70_000).chain((0..32).flat_map(|b| [(1u64 << (2 * b)) - 1, 1 << (2 * b), (1 << (2 * b)) + 1])).chain([u64::MAX >> 2]) { assert_eq!(root(v) as u64, v.isqrt(), "of {v}") }
}
#[test]
fn a_packed_row_is_the_row() {
    let mut r = 9_u32;
    let mut to = |n: u32| { r ^= r << 13; r ^= r >> 17; r ^= r << 5; r % n };
    let (mut words, mut points) = (0, 0);
    for round in 0..20_000 {
        let w = to(if round % 4 == 0 { 40 } else { 700 }) as usize;
        let mut row = alloc::vec::Vec::new();
        while row.len() < w { let (n, c) = (1 + to(90) as usize, to(3)); if to(4) == 0 { row.extend((0..n).map(|i| c + i as u32)) } else { row.extend((0..n).map(|_| c)) } }
        row.truncate(w);
        // nothing is written beyond the room it asks for
        let mut all = alloc::vec![7; packed(w)];
        let n = pack(&mut all, &row);
        assert!(n <= all.len(), "{w} points came to {n} words");
        (words, points) = (words + n, points + w);
        let (from, most) = (to(w as u32 + 3) as usize, to(w as u32 + 3) as usize);
        let mut got = alloc::vec![7; most];
        unpack(&mut got, &all[..n], from);
        for (i, p) in got.iter().enumerate() { assert_eq!(*p, row.get(from + i).copied().unwrap_or(7), "{w} points, from {from}, point {i}") }
    }
    assert!(words * 3 < points * 2, "{words} words for {points} points: nothing is packed");
}
#[cfg(test)]
#[test]
fn every_kernel_is_the_formula() { for seed in 1..=20 { assert_eq!(proof(seed * 77_777), 0, "seed {seed}") } }

/// Two sets on one machine: the plain one serves targets without vectors, so it is held to the same numbers here.
#[cfg(all(test, target_arch = "x86_64"))]
#[path = "scalar.rs"]
#[allow(dead_code)]
mod plain;
#[cfg(all(test, target_arch = "x86_64"))]
#[test]
fn the_plain_set_is_the_vector_set() {
    for i in 0..=0xffffu32 {
        let (a, x) = (i & 255, i >> 8);
        let (p, q) = ([a * 0x0101_0101, (255 - a) * 0x0101_0101, x << 24 | a, a << 8], [x as u8, !x as u8, 255, 0]);
        let slow = plain::mix(p, plain::spread(q), plain::not(p), plain::not(plain::spread(q)));
        // SAFETY: SSE2 is part of x86_64.
        let out = |v: B| { let mut p = [0; 4]; unsafe { store(&mut p, v) }; p };
        assert_eq!(slow, out(unsafe { mix(load(&p), spread(q), not(load(&p)), not(spread(q))) }));
        let slow = plain::high(plain::add(p, plain::not(p)), plain::sub(plain::times(p, [(i >> 1) * 0x1_0001; 4]), p));
        // SAFETY: as above.
        assert_eq!(slow, out(unsafe { high(add(load(&p), not(load(&p))), sub(times(load(&p), splat((i >> 1) * 0x1_0001)), load(&p))) }));
    }
}
