//! A library ends with a list of its sections, for those who look into it. The loader of Android wants the list to be there,
//! and reads two of them.
use std::iter::once;

/// The same library with these two alone: how it is put together, and the names for that. `None`: this is no library of 64 bits.
pub fn short(so: &[u8]) -> Option<Vec<u8>> {
    let num = |at: usize, n: usize| so.get(at..at.checked_add(n)?).map(|b| b.iter().rev().fold(0, |a, b| a << 8 | usize::from(*b)));
    if !so.starts_with(b"\x7fELF\x02\x01") { return None }
    let table = |from, long, n| Some((num(from, 8)?, num(long, 2)?, num(n, 2)?));
    let ((parts, long, n), (all, each, m)) = (table(32, 54, 56)?, table(40, 58, 60)?);
    // what is behind the last part that comes into memory nobody misses
    let end = (0..n).map(|i| parts + i * long).filter(|p| num(*p, 4) == Some(1)).map(|p| Some(num(p + 8, 8)? + num(p + 32, 8)?)).collect::<Option<Vec<_>>>()?.into_iter().max()?;
    let section = |i: usize| so.get(all + i * each..).and_then(|s| s.first_chunk::<64>());
    let mut how = *(0..m).filter_map(section).find(|s| s.get(4) == Some(&6))?;
    let mut names = *section(usize::from(*how.get(40)?))?;
    // neither has a name of its own any more, and the names are the first in the list
    for s in [&mut how, &mut names] { s.get_mut(..4)?.fill(0) }
    how.get_mut(40..44)?.copy_from_slice(&1u32.to_le_bytes());
    let mut out = so.get(..end)?.to_vec();
    out.resize(end.next_multiple_of(8), 0);
    let at = out.len() as u64;
    out.extend(once([0; 64]).chain([names, how]).flatten());
    out.get_mut(40..48)?.copy_from_slice(&at.to_le_bytes());
    out.get_mut(60..64)?.copy_from_slice(&[3, 0, 1, 0]);
    Some(out)
}

#[cfg(test)]
mod tests {
    /// What the loader asks for (`linker_phdr.cpp`, Android 11 to 16): a list, an entry in it for the names of sections, the
    /// section that says how it is put together, at the place where the part of this kind is, and with it a section of names.
    #[test]
    fn the_loader_finds_what_it_looks_for() {
        let num = |b: &[u8], at: usize, n: usize| b[at..at + n].iter().rev().fold(0, |a, b| a << 8 | usize::from(*b));
        let mut so = [b"\x7fELF\x02\x01\x01".to_vec(), vec![0; 500]].concat();
        let mut put = |at: usize, n: usize, v: usize| so[at..at + n].copy_from_slice(&v.to_le_bytes()[..n]);
        for (at, n, v) in [(32, 8, 64), (54, 2, 56), (56, 2, 2), (40, 8, 251), (58, 2, 64), (60, 2, 4), (62, 2, 3)] { put(at, n, v) }
        // a part that is loaded, up to byte 203, and the one that says how; then the sections: none, one more, how, names
        for (at, n, v) in [(64, 4, 1), (72, 8, 0), (96, 8, 203), (120, 4, 2), (128, 8, 180), (152, 8, 16)] { put(at, n, v) }
        for (i, kind, from, long, with) in [(1, 1, 176, 4, 0), (2, 6, 180, 16, 3), (3, 3, 196, 7, 0)] { for (at, n, v) in [(0, 4, 9), (4, 4, kind), (24, 8, from), (32, 8, long), (40, 4, with)] { put(251 + i * 64 + at, n, v) } }
        let got = super::short(&so).unwrap();
        assert_eq!((&got[..40], &got[64..203]), (&so[..40], &so[64..203]));
        let (list, n, own) = (num(&got, 40, 8), num(&got, 60, 2), num(&got, 62, 2));
        assert_eq!((list % 8, n, own, got.len()), (0, 3, 1, list + 3 * 64));
        let how = (0..n).map(|i| list + i * 64).find(|s| num(&got, s + 4, 4) == 6).unwrap();
        let names = list + num(&got, how + 40, 4) * 64;
        assert_eq!((num(&got, how + 24, 8), num(&got, how + 32, 8), num(&got, names + 4, 4), num(&got, names + 24, 8), num(&got, names + 32, 8)), (180, 16, 3, 196, 7));
        assert!(super::short(b"no library").is_none() && super::short(&so[..300]).is_none());
    }
}
