//! XXH64, the published algorithm: any other program can check a file with a library of its own.
const P: [u64; 5] = [0x9e37_79b1_85eb_ca87, 0xc2b2_ae3d_27d4_eb4f, 0x1656_67b1_9e37_79f9, 0x85eb_ca77_c2b2_ae63, 0x27d4_eb2f_1656_67c5];
fn round(a: u64, x: u64) -> u64 { a.wrapping_add(x.wrapping_mul(P[1])).rotate_left(31).wrapping_mul(P[0]) }
pub fn xxh64(b: &[u8], seed: u64) -> u64 {
    let (stripes, mut tail) = b.as_chunks::<32>();
    let mut h = if stripes.is_empty() { seed.wrapping_add(P[4]) } else {
        let (mut a, mut c, mut d, mut e) = (seed.wrapping_add(P[0]).wrapping_add(P[1]), seed.wrapping_add(P[1]), seed, seed.wrapping_sub(P[0]));
        for s in stripes {
            if let [p, q, r, t] = s.as_chunks::<8>().0 {
                (a, c, d, e) = (round(a, u64::from_le_bytes(*p)), round(c, u64::from_le_bytes(*q)), round(d, u64::from_le_bytes(*r)), round(e, u64::from_le_bytes(*t)));
            }
        }
        let h = a.rotate_left(1).wrapping_add(c.rotate_left(7)).wrapping_add(d.rotate_left(12)).wrapping_add(e.rotate_left(18));
        [a, c, d, e].iter().fold(h, |h, v| (h ^ round(0, *v)).wrapping_mul(P[0]).wrapping_add(P[3]))
    };
    h = h.wrapping_add(b.len() as u64);
    while let Some((w, r)) = tail.split_first_chunk::<8>() {
        h = (h ^ round(0, u64::from_le_bytes(*w))).rotate_left(27).wrapping_mul(P[0]).wrapping_add(P[3]);
        tail = r;
    }
    if let Some((w, r)) = tail.split_first_chunk::<4>() {
        h = (h ^ (u32::from_le_bytes(*w) as u64).wrapping_mul(P[0])).rotate_left(23).wrapping_mul(P[1]).wrapping_add(P[2]);
        tail = r;
    }
    for x in tail { h = (h ^ (*x as u64).wrapping_mul(P[4])).rotate_left(11).wrapping_mul(P[0]) }
    h = (h ^ (h >> 33)).wrapping_mul(P[1]);
    h = (h ^ (h >> 29)).wrapping_mul(P[2]);
    h ^ (h >> 32)
}
/// The values the author of the algorithm publishes.
#[test]
fn the_published_values() {
    assert_eq!([xxh64(b"", 0), xxh64(b"a", 0), xxh64(b"abc", 0)], [0xef46_db37_51d8_e999, 0xd24e_c4f1_a98c_6e5b, 0x44bc_2cf5_ad77_0999]);
    assert_eq!(xxh64(b"Nobody inspects the spammish repetition", 0), 0xfbce_a83c_8a37_8bf1);
}
