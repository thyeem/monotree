//! A module for implementing some helpful functions for `monotree`.
use crate::*;
use num::{NumCast, PrimInt};
use rand::Rng;
use std::cmp;
use std::ops::Range;

#[macro_export]
/// std::cmp::max() extension for use with multiple arguments.
macro_rules! max {
    ($x:expr) => ($x);
    ($x:expr, $($e:expr),+) => (cmp::max($x, max!($($e),+)));
}

#[macro_export]
/// std::cmp::min() extension for use with multiple arguments.
macro_rules! min {
    ($x:expr) => ($x);
    ($x:expr, $($e:expr),+) => (cmp::min($x, min!($($e),+)));
}

#[macro_export]
/// Convert `bytes` slice into `hex` string.
macro_rules! hex {
    ($bytes:expr) => {{
        hex::encode($bytes)
    }};
}

#[macro_export]
/// Convert elapsed time in nano second (`u128`) into appropriate format of time (`String`).
macro_rules! fmtime {
    ($t:expr) => {{
        match $t as f64 {
            t if t > 1e9 => format!("{:.4} s", 1e-9 * t),
            t if t > 1e6 => format!("{:.4} ms", 1e-6 * t),
            t if t > 1e3 => format!("{:.4} us", 1e-3 * t),
            t if t > 1e0 => format!("{:.4} ns", 1e-0 * t),
            _ => format!("under 1 ns"),
        }
    }};
}

#[macro_export]
/// Simple benchmark tool for runtime measure of a code block.
///
/// For the given block code, it adds up total time during `LOOPS`-time run
/// and then print and return the total time.
/// When `LOOPS` is 0, it only runs once without `STDOUT`.
macro_rules! perf {
    ($n:expr, $label:expr, $code:block) => {{
        let label = match $label.trim().len() {
            0 => stringify!($code),
            _ => $label,
        };
        let tick = std::time::Instant::now();
        match $n {
            0 => $code,
            _ => (0..$n).for_each(|_| $code),
        }
        let tock = tick.elapsed().as_nanos();
        match $n {
            0 => tock,
            _ => {
                let elapsed = fmtime!(tock);
                let div = if $n == 0 { 1 } else { $n };
                let mean = fmtime!(tock / div as u128);
                println!("\n{}", label);
                println!("{} loop(s): {}  ({}, on average)", $n, elapsed, mean);
                tock
            }
        }
    }};
}

/// Cast from a typed scalar to another based on `num_traits`
pub fn cast<T: NumCast, U: NumCast>(n: T) -> U {
    NumCast::from(n).unwrap()
}

/// Generate a random byte based on `rand::random`.
pub fn random_byte() -> u8 {
    rand::random::<u8>()
}

/// Generate random bytes of the given length.
pub fn random_bytes(n: usize) -> Vec<u8> {
    (0..n).map(|_| random_byte()).collect()
}

/// Generate a random `Hash`, byte-array of `HASH_LEN` length.
pub fn random_hash() -> Hash {
    slice_to_hash(&random_bytes(HASH_LEN))
}

/// Generate a vector of random `Hash` with the given length.
pub fn random_hashes(n: usize) -> Vec<Hash> {
    (0..n).map(|_| random_hash()).collect()
}

/// Get a fixed length byte-array or `Hash` from slice.
pub fn slice_to_hash(slice: &[u8]) -> Hash {
    let mut hash = [0x00; HASH_LEN];
    hash.copy_from_slice(slice);
    hash
}

/// Shuffle a slice using _Fisher-Yates_ algorithm.
pub fn shuffle<T: Clone>(slice: &mut [T]) {
    let mut rng = rand::thread_rng();
    let s = slice.len();
    (0..s).for_each(|i| {
        let q = rng.gen_range(0..s);
        slice.swap(i, q);
    });
}

/// Get sorted indices from unsorted slice.
pub fn get_sorted_indices<T>(slice: &[T], reverse: bool) -> Vec<usize>
where
    T: Clone + cmp::Ord,
{
    let mut t: Vec<_> = slice.iter().enumerate().collect();
    if reverse {
        t.sort_unstable_by(|(_, a), (_, b)| b.cmp(a));
    } else {
        t.sort_unstable_by(|(_, a), (_, b)| a.cmp(b));
    }
    t.iter().map(|(i, _)| *i).collect()
}

#[inline]
fn byte_at(bytes: &[u8], idx: usize) -> u8 {
    bytes.get(idx).copied().unwrap_or(0)
}

/// Get length of the longest common prefix bits for the given two slices.
pub fn len_lcp<T>(a: &[u8], m: &Range<T>, b: &[u8], n: &Range<T>) -> T
where
    T: PrimInt + NumCast,
    Range<T>: Iterator<Item = T>,
{
    if m.end <= m.start || n.end <= n.start {
        return cast(0);
    }

    let max_bits = min!(m.end - m.start, n.end - n.start).to_usize().unwrap();
    let a_start = m.start.to_usize().unwrap();
    let b_start = n.start.to_usize().unwrap();

    if (a_start & 7) == (b_start & 7) {
        let mut matched = 0usize;
        let rem = a_start & 7;
        let mut ai = a_start >> 3;
        let mut bi = b_start >> 3;

        if rem != 0 {
            let take = (8 - rem).min(max_bits);
            let diff = (byte_at(a, ai) ^ byte_at(b, bi)) << rem;
            let lz = diff.leading_zeros() as usize;
            if lz < take {
                return cast(lz);
            }
            matched = take;
            if matched == max_bits {
                return cast(matched);
            }
            ai += 1;
            bi += 1;
        }

        while matched < max_bits && ai + 8 <= a.len() && bi + 8 <= b.len() {
            let rem_bits = max_bits - matched;
            let wa = u64::from_be_bytes(a[ai..ai + 8].try_into().unwrap());
            let wb = u64::from_be_bytes(b[bi..bi + 8].try_into().unwrap());
            let diff = wa ^ wb;
            if rem_bits < 64 {
                return cast(matched + (diff.leading_zeros() as usize).min(rem_bits));
            }
            if diff != 0 {
                return cast(matched + diff.leading_zeros() as usize);
            }
            matched += 64;
            ai += 8;
            bi += 8;
        }

        while matched < max_bits {
            if ai >= a.len() && bi >= b.len() {
                return cast(max_bits);
            }
            let rem_bits = max_bits - matched;
            let diff = byte_at(a, ai) ^ byte_at(b, bi);
            if diff != 0 {
                return cast(matched + (diff.leading_zeros() as usize).min(rem_bits));
            }
            if rem_bits <= 8 {
                return cast(max_bits);
            }
            matched += 8;
            ai += 1;
            bi += 1;
        }
        return cast(matched);
    }

    let mut matched = 0usize;
    while matched < max_bits {
        let ap = a_start + matched;
        let bp = b_start + matched;
        let ai = ap >> 3;
        let ao = ap & 7;
        let bi = bp >> 3;
        let bo = bp & 7;
        let rem_bits = max_bits - matched;

        if ai + 8 <= a.len() && bi + 8 <= b.len() {
            let step = rem_bits.min(64 - ao.max(bo));
            let wa = u64::from_be_bytes(a[ai..ai + 8].try_into().unwrap()) << ao;
            let wb = u64::from_be_bytes(b[bi..bi + 8].try_into().unwrap()) << bo;
            let lz = (wa ^ wb).leading_zeros() as usize;
            if lz < step {
                return cast(matched + lz);
            }
            matched += step;
        } else {
            if ai >= a.len() && bi >= b.len() {
                return cast(max_bits);
            }
            let step = rem_bits.min(16 - ao.max(bo));
            let wa = u16::from_be_bytes([byte_at(a, ai), byte_at(a, ai + 1)]) << ao;
            let wb = u16::from_be_bytes([byte_at(b, bi), byte_at(b, bi + 1)]) << bo;
            let lz = (wa ^ wb).leading_zeros() as usize;
            if lz < step {
                return cast(matched + lz);
            }
            matched += step;
        }
    }
    cast(matched)
}

static BIT_MASKS: [u8; 8] = [0x80, 0x40, 0x20, 0x10, 0x08, 0x04, 0x02, 0x01];

/// Get `i`-th bit from bytes slice. Index `i` starts from 0.
#[inline]
pub fn bit<T: PrimInt + NumCast>(bytes: &[u8], i: T) -> bool {
    let i_usize = i.to_usize().unwrap();
    let q = i_usize >> 3;
    let r = i_usize & 7;
    if q >= bytes.len() {
        return false;
    }
    bytes[q] & BIT_MASKS[r] != 0
}

/// Get the required length of bytes from a `Range`, bits indices across the bytes.
pub fn nbytes_across<T: PrimInt + NumCast>(start: T, end: T) -> T {
    let eight = cast(8);
    let bits = end - (start - start % eight);
    (bits + eight - T::one()) / eight
}

/// Convert big-endian bytes into base10 or decimal number.
#[inline]
pub fn bytes_to_int<T: PrimInt + NumCast>(bytes: &[u8]) -> T {
    let sum = bytes
        .iter()
        .fold(0usize, |acc, &b| (acc << 8) | (b as usize));
    cast(sum)
}

/// Get a compressed bytes (leading-zero-truncated big-endian bytes) from a `u64`.
pub fn int_to_bytes(number: u64) -> Vec<u8> {
    match number {
        0 => vec![0x00],
        _ => number
            .to_be_bytes()
            .iter()
            .skip_while(|&x| *x == 0x00)
            .copied()
            .collect(),
    }
}

/// Convert a Vec slice of bit or `bool` into a number as `usize`.
#[inline]
pub fn bits_to_usize(bits: &[bool]) -> usize {
    bits.iter()
        .fold(0usize, |acc, &b| (acc << 1) | (b as usize))
}
/// Convert a bytes slice into a Vec of bit.
pub fn bytes_to_bits(bytes: &[u8]) -> Vec<bool> {
    bytes_to_slicebit(bytes, &(0..bytes.len() * 8))
}

/// Convert (bytes slice + Range) representation into bits in forms of `Vec<bool>`.
pub fn bytes_to_slicebit<T>(bytes: &[u8], range: &Range<T>) -> Vec<bool>
where
    T: PrimInt + NumCast,
    Range<T>: Iterator<Item = T>,
{
    range.clone().map(|x| bit(bytes, x)).collect()
}

/// Convert bits, Vec slice of `bool` into bytes, `Vec<u8>`.
pub fn bits_to_bytes(bits: &[bool]) -> Vec<u8> {
    bits.rchunks(8)
        .rev()
        .map(|v| bits_to_usize(v) as u8)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_bit() {
        let bytes = [0x73, 0x6f, 0x66, 0x69, 0x61];
        assert_eq!(bit(&bytes, 10), true);
        assert_eq!(bit(&bytes, 20), false);
        assert_eq!(bit(&bytes, 30), false);
    }

    #[test]
    fn test_nbyte_across() {
        assert_eq!(nbytes_across(0, 8), 1);
        assert_eq!(nbytes_across(1, 7), 1);
        assert_eq!(nbytes_across(5, 9), 2);
        assert_eq!(nbytes_across(9, 16), 1);
        assert_eq!(nbytes_across(7, 19), 3);
    }

    #[test]
    fn test_bytes_to_int() {
        let number: usize = bytes_to_int(&[0x73, 0x6f, 0x66, 0x69, 0x61]);
        assert_eq!(number, 495790221665usize);
    }

    #[test]
    fn test_usize_to_bytes() {
        assert_eq!(
            int_to_bytes(495790221665u64),
            [0x73, 0x6f, 0x66, 0x69, 0x61]
        );
    }

    #[test]
    fn test_bytes_to_bits() {
        assert_eq!(
            bytes_to_bits(&[0x33, 0x33]),
            [
                false, false, true, true, false, false, true, true, false, false, true, true,
                false, false, true, true,
            ]
        );
    }

    #[test]
    fn test_bits_to_bytes() {
        let bits = [
            false, false, true, true, false, false, true, true, false, false, true, true, false,
            false, true, true,
        ];
        assert_eq!(bits_to_bytes(&bits), [0x33, 0x33]);
    }

    #[test]
    fn test_bits_to_usize() {
        assert_eq!(
            bits_to_usize(&[
                false, false, true, true, false, false, true, true, false, false, true, true,
                false, false, true, true,
            ]),
            13107usize
        );
    }

    #[test]
    fn test_len_lcp() {
        let sofia = [0x73, 0x6f, 0x66, 0x69, 0x61];
        let maria = [0x6d, 0x61, 0x72, 0x69, 0x61];
        assert_eq!(len_lcp(&sofia, &(0..3), &maria, &(0..3)), 3);
        assert_eq!(len_lcp(&sofia, &(0..3), &maria, &(5..9)), 0);
        assert_eq!(len_lcp(&sofia, &(2..9), &maria, &(18..30)), 5);
        assert_eq!(len_lcp(&sofia, &(20..30), &maria, &(3..15)), 4);
    }

    #[test]
    fn test_len_lcp_bit_exact_parity() {
        fn ref_len_lcp(a: &[u8], m: &Range<u16>, b: &[u8], n: &Range<u16>) -> u16 {
            if m.end <= m.start || n.end <= n.start {
                return 0;
            }
            let count = (0u16..min!(m.end - m.start, n.end - n.start))
                .take_while(|&i| bit(a, m.start + i) == bit(b, n.start + i))
                .count();
            count as u16
        }

        // Sweep aligned, partial-byte, cross-offset unaligned, empty, and past-end ranges.
        let mut st = 0x1234_5678_9ABC_DEF0u64;
        let mut next_u64 = || {
            st ^= st >> 12;
            st ^= st << 25;
            st ^= st >> 27;
            st.wrapping_mul(0x2545_F491_4F6C_DD1D)
        };

        for len_a in [0usize, 1, 2, 7, 8, 9, 15, 16, 32] {
            for len_b in [0usize, 1, 7, 8, 16, 32] {
                let mut a = vec![0u8; len_a];
                let mut b = vec![0u8; len_b];
                for x in &mut a {
                    *x = next_u64() as u8;
                }
                for x in &mut b {
                    *x = next_u64() as u8;
                }
                for sa in [0u16, 1, 3, 7, 8, 9, 15, 63, 64] {
                    for sb in [0u16, 1, 3, 7, 8, 13, 63, 64] {
                        for span in [0u16, 1, 5, 8, 17, 64, 128, 256] {
                            let ma = sa..sa.saturating_add(span);
                            let nb = sb..sb.saturating_add(span);
                            assert_eq!(
                                len_lcp(&a, &ma, &b, &nb),
                                ref_len_lcp(&a, &ma, &b, &nb),
                                "mismatch len_a={len_a} len_b={len_b} ma={ma:?} nb={nb:?}"
                            );
                        }
                    }
                }
            }
        }

        // Exact-match and single-bit-flip sweep across all 256 bit positions on 32-byte keys.
        let mut base = [0u8; 32];
        for (i, byte) in base.iter_mut().enumerate() {
            *byte = (i as u8).wrapping_mul(0x37).wrapping_add(0xA5);
        }
        for flip_bit in 0u16..256 {
            let mut other = base;
            other[(flip_bit >> 3) as usize] ^= 0x80u8 >> (flip_bit & 7);
            for start in [0u16, 1, 3, 7, 8, 15, 63, 64, 127, 200] {
                if start <= flip_bit {
                    assert_eq!(
                        len_lcp(&base, &(start..256), &other, &(start..256)),
                        flip_bit - start
                    );
                }
            }
        }

        // Cross-offset shifted equality check (0xAA shifted by 1 bit == 0x55).
        let aa = [0xAAu8; 32];
        let f5 = [0x55u8; 32];
        assert_eq!(len_lcp(&aa, &(1u16..255), &f5, &(0u16..254)), 254);
        assert_eq!(len_lcp(&aa, &(3u16..255), &f5, &(0u16..252)), 252);
    }

    #[test]
    fn test_node_bits_serialization_roundtrip() {
        let mut tree = Monotree::<database::MemoryDB, hasher::Blake3>::new("");
        let mut st = 0xCAFE_BABE_DEAD_BEEFu64;
        let mut next_hash = || {
            let mut h = [0u8; HASH_LEN];
            for chunk in h.chunks_exact_mut(8) {
                st ^= st >> 12;
                st ^= st << 25;
                st ^= st >> 27;
                let v = st.wrapping_mul(0x2545_F491_4F6C_DD1D);
                chunk.copy_from_slice(&v.to_be_bytes());
            }
            h
        };
        let keys: Vec<Hash> = (0..128).map(|_| next_hash()).collect();
        let leaves: Vec<Hash> = (0..128).map(|_| next_hash()).collect();
        let root = tree.inserts(None, &keys, &leaves).unwrap();
        assert!(root.is_some());
        let hasher = hasher::Blake3::new();
        for (k, v) in keys.iter().zip(leaves.iter()) {
            assert_eq!(tree.get(root.as_ref(), k).unwrap(), Some(*v));
            let proof = tree.get_merkle_proof(root.as_ref(), k).unwrap();
            assert!(verify_proof(&hasher, root.as_ref(), v, proof.as_ref()));
        }
        let empty = tree.removes(root.as_ref(), &keys).unwrap();
        assert_eq!(empty, None);
    }
}
