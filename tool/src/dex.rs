//! R8 signs its work with two hundred letters about itself that no phone reads and no option leaves out.

/// The same file without them: as many signs that weigh nothing stand there, the last of all words as before. `None`: R8 has
/// written something else.
pub fn unsigned(mut dex: Vec<u8>) -> Option<Vec<u8>> {
    let from = dex.windows(5).rposition(|w| w == b"~~R8{")?;
    let to = from + dex.get(from..)?.iter().position(|b| *b == 0)?;
    dex.get_mut(from..to)?.fill(b'~');
    // the head says what comes behind it: SHA-1 of all from byte 32 on, and before that a sum of all from byte 12 on
    let sha = sha1(dex.get(32..)?);
    dex.get_mut(12..32)?.copy_from_slice(&sha);
    let sum = crate::pack::adler(dex.get(12..)?);
    dex.get_mut(8..12)?.copy_from_slice(&sum.to_le_bytes());
    Some(dex)
}
fn sha1(data: &[u8]) -> [u8; 20] {
    let mut h = [0x6745_2301u32, 0xefcd_ab89, 0x98ba_dcfe, 0x1032_5476, 0xc3d2_e1f0];
    let mut all = [data, &[0x80]].concat();
    all.resize((all.len() + 8).next_multiple_of(64) - 8, 0);
    all.extend((data.len() as u64 * 8).to_be_bytes());
    for block in all.as_chunks::<64>().0 {
        let mut w: Vec<u32> = block.as_chunks::<4>().0.iter().map(|b| u32::from_be_bytes(*b)).collect();
        for i in 16..80 { w.push((w[i - 3] ^ w[i - 8] ^ w[i - 14] ^ w[i - 16]).rotate_left(1)) }
        let [mut a, mut b, mut c, mut d, mut e] = h;
        for (i, w) in w.iter().enumerate() {
            let (f, k) = match i / 20 { 0 => (b & c | !b & d, 0x5a82_7999), 1 => (b ^ c ^ d, 0x6ed9_eba1), 2 => (b & c | b & d | c & d, 0x8f1b_bcdc), _ => (b ^ c ^ d, 0xca62_c1d6u32) };
            (a, b, c, d, e) = (a.rotate_left(5).wrapping_add(f).wrapping_add(e).wrapping_add(k).wrapping_add(*w), a, b.rotate_left(30), c, d);
        }
        for (h, x) in h.iter_mut().zip([a, b, c, d, e]) { *h = h.wrapping_add(x) }
    }
    let mut out = [0; 20];
    for (o, h) in out.as_chunks_mut::<4>().0.iter_mut().zip(h) { *o = h.to_be_bytes() }
    out
}

#[cfg(test)]
mod tests {
    /// The sums that the standard itself names, and one for each way a text can end in a block.
    #[test]
    fn a_sum_is_what_the_standard_says() {
        let hex = |b: &[u8]| super::sha1(b).iter().map(|b| format!("{b:02x}")).collect::<String>();
        assert_eq!(hex(b"abc"), "a9993e364706816aba3e25717850c26c9cd0d89d");
        assert_eq!(hex(b""), "da39a3ee5e6b4b0d3255bfef95601890afd80709");
        assert_eq!(hex(b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"), "84983e441c3bd26ebaae4aa1f95129e5e54670f1");
        assert_eq!(hex(&[b'a'; 1_000_000]), "34aa973cd4c4daa4f61eeb2bdbad27316534016f");
    }
    /// Another word is no signature: the file is not touched, and who builds hears it.
    #[test]
    fn what_is_not_signed_so_is_not_touched() { assert!(super::unsigned(vec![b'~'; 99]).is_none()) }
}
