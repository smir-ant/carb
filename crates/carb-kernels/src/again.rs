//! What comes again: for files of pictures.

kernel! {
    /// The bits that all of them have.
    common(s: &[u32]) -> u32 { s.iter().fold(!0, |a, p| a & p) }
}
kernel! {
    /// How many are the same in both.
    alike(a: &[u32], b: &[u32]) -> usize { a.iter().zip(b).map(|(a, b)| (a == b) as u32).sum::<u32>() as usize }
}
kernel! {
    /// How many from the first on are the same in both.
    same(a: &[u32], b: &[u32]) -> usize {
        let whole = a.as_chunks::<8>().0.iter().zip(b.as_chunks::<8>().0).take_while(|(a, b)| a.iter().zip(*b).fold(0, |d, (a, b)| d | (a ^ b)) == 0).count() * 8;
        let rest = |s| <[u32]>::get(s, whole..).unwrap_or(&[]).iter();
        whole + rest(a).zip(rest(b)).take_while(|(a, b)| a == b).count()
    }
}
kernel! {
    /// How many from the first on are this.
    run(s: &[u32], p: u32) -> usize {
        let whole = s.as_chunks::<8>().0.iter().take_while(|s| s.iter().fold(0, |d, a| d | (a ^ p)) == 0).count() * 8;
        whole + s.get(whole..).unwrap_or(&[]).iter().take_while(|a| **a == p).count()
    }
}
kernel! {
    /// Each byte less the one of the other.
    apart(to: &mut [u32], a: &[u32], b: &[u32]) {
        // borrows are kept from going on to the next byte
        for (to, (a, b)) in to.iter_mut().zip(a.iter().zip(b)) { let top = 0x8080_8080; *to = ((a | top) - (b & !top)) ^ ((a ^ !b) & top) }
    }
}
kernel! {
    /// The two sums by which "zlib" knows that nothing was lost, with `many` bytes of each point more in them, from byte `from` on, each
    /// point `times` times.
    sums_of(sums: [u64; 2], s: &[u32], from: u32, many: u32, times: u64) -> [u64; 2] {
        let [mut one, mut all] = sums;
        // of a point: the sum of its bytes, and that of each as many times as there are bytes from it to the end of the point
        let of = |p: u32| {
            let p = p >> (8 * from & 31) & !0 >> (32 - 8 * many & 31);
            let (a, b) = (p & 0xff_00ff, p >> 8 & 0xff_00ff);
            let n = a + b;
            let n = (n + (n >> 16)) & 0xffff;
            (n, ((a * 2 + (a << 18)) >> 16) + ((b + (b * 3 << 16)) >> 16) - (4 - many) * n)
        };
        let mut s = s;
        while times == 1 && let Some((eight, rest)) = s.split_first_chunk::<8>() {
            let eight = eight.map(of);
            let (n, deep) = eight.iter().fold((0, 0), |(n, deep), e| (n + e.0, deep + e.1));
            let far = eight.iter().zip([7, 6, 5, 4, 3, 2, 1, 0]).map(|(e, i)| e.0 * i).sum::<u32>();
            all += many as u64 * (8 * one + far as u64) + deep as u64;
            one += n as u64;
            s = rest;
        }
        for p in s {
            let (n, deep) = of(*p);
            all += many as u64 * (times * one + n as u64 * (times * times.wrapping_sub(1) / 2)) + times * deep as u64;
            one += times * n as u64;
        }
        [one, all]
    }
}
