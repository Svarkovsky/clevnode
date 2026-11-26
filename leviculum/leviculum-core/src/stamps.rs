//! RNS 1.6.x fixed-point (Q8.8) proof-of-work stamp primitives.
//!
//! Mirrors Python `RNS.Stamps` (`RNS/Stamps.py`), strictly `no_std + alloc`,
//! integer-only on the verification hot path, and explicit big-endian for
//! cross-architecture parity (including 32-bit big-endian MIPS).

use sha2::{Digest, Sha256};

/// Full stamp / SHA-256 digest length in bytes.
pub const STAMP_SIZE: usize = 32;

/// Detached stamp length inside announce and path-request `ext_payload`
/// (`RNS.Identity.STAMPLENGTH`).
pub const DST_STAMP_LEN: usize = 14;

/// Extended payload header length (`marker(1) + flags(1)`).
pub const EXT_HEADER_LEN: usize = 2;

/// Link-request cost field length at the tail of an announce `ext_payload`.
pub const LR_COST_LEN: usize = 2;

/// Total announce `ext_payload` length (`2 + 14 + 2 = 18` bytes).
pub const EXT_PAYLOAD_LEN: usize = EXT_HEADER_LEN + DST_STAMP_LEN + LR_COST_LEN;

/// Total path-request `ext_payload` length (`2 + 14 = 16` bytes).
pub const PR_EXT_PAYLOAD_LEN: usize = EXT_HEADER_LEN + DST_STAMP_LEN;

/// Unallocated MsgPack byte used as the `ext_payload` marker (`0xC1`).
pub const EXT_PAYLOAD_MARKER: u8 = 0xC1;

/// Path-request `ext_flags` marker for lenient-relayed unstamped requests.
pub const PR_FLAG_LENIENT_RELAYED: u8 = 0xFF;

/// Fractional fixed-point bit count (1/256 cost increments).
pub const COST_FP_BITS: u32 = 8;

/// Fixed-point unit (`1.0 == 256`).
pub const COST_FP: u32 = 1 << COST_FP_BITS;

/// Normalized mantissa bit width used in [`TAB`].
pub const MANTISSA_BITS: u32 = 33;

/// Global cap on detached stamp cost (`RNS.Transport.STAMP_COST_CAP`).
pub const STAMP_COST_CAP: u16 = 100;

/// Global cap in fixed-point Q8.8 units (`100 * 256 = 25600`).
pub const STAMP_COST_CAP_FP: u16 = STAMP_COST_CAP * (COST_FP as u16);

/// Default required announce destination stamp cost (`23.5` in Q8.8 = `6016`).
pub const DEFAULT_DESTINATION_COST_FP: u16 = 23 * 256 + 128;

/// Default required path-request stamp cost (`15.8` rounded in Q8.8 = `4045`).
pub const DEFAULT_PR_COST_FP: u16 = 4045;

/// Default required link-request stamp cost (`12.5` in Q8.8 = `3200`).
pub const DEFAULT_LR_COST_FP: u16 = 12 * 256 + 128;

/// Authoritative fixed-point stamp target mantissa table from `RNS/Stamps.py`.
///
/// `TAB[f] = floor(2^33 * 2^(f/256))`, for `f = 0..256`.
/// Stored in static `.rodata` (2 KiB) so embedded and 128 KiB-stack targets
/// never allocate it on the stack.
static TAB: [u64; 256] = [
    0x200000000, 0x201635f4b, 0x202c7b53f, 0x2042d0287, 0x2059347ce, 0x206fa85c2,
    0x20862bd0d, 0x209cbee5e, 0x20b361a62, 0x20ca141c7, 0x20e0d653b, 0x20f7a856e,
    0x210e8a30e, 0x21257becc, 0x213c7d958, 0x21538f363, 0x216ab0d9f, 0x2181e28bc,
    0x21992456e, 0x21b076467, 0x21c7d865a, 0x21df4abfb, 0x21f6cd5ff, 0x220e6051a,
    0x222603a02, 0x223db756b, 0x22557b80d, 0x226d5029e, 0x2285355d5, 0x229d2b269,
    0x22b531914, 0x22cd48a8e, 0x22e57078f, 0x22fda90d2, 0x2315f2711, 0x232e4cb06,
    0x2346b7d6d, 0x235f33f02, 0x2377c1080, 0x23905f2a5, 0x23a90e62d, 0x23c1cebd6,
    0x23daa045f, 0x23f383087, 0x240c7710c, 0x24257c6af, 0x243e9322f, 0x2457bb44f,
    0x2470f4dce, 0x248a3ff70, 0x24a39c9f6, 0x24bd0ae23, 0x24d68acbc, 0x24f01c683,
    0x2509bfc3e, 0x252374eb2, 0x253d3bea3, 0x255714cda, 0x2570ffa1b, 0x258afc72e,
    0x25a50b4dc, 0x25bf2c3ec, 0x25d95f527, 0x25f3a4957, 0x260dfc146, 0x262865dbd,
    0x2642e1f89, 0x265d70775, 0x26781164c, 0x2692c4cdc, 0x26ad8abf2, 0x26c86345b,
    0x26e34e6e7, 0x26fe4c463, 0x27195cda0, 0x27348036e, 0x274fb669c, 0x276aff7fd,
    0x27865b862, 0x27a1ca89d, 0x27bd4c982, 0x27d8e1be3, 0x27f48a095, 0x28104586c,
    0x282c1443e, 0x2847f64e1, 0x2863ebb2a, 0x287ff47f0, 0x289c10c0c, 0x28b840854,
    0x28d483da3, 0x28f0dacd1, 0x290d456b8, 0x2929c3c32, 0x294655e1a, 0x2962fbd4d,
    0x297fb5aa6, 0x299c83702, 0x29b96533f, 0x29d65b03b, 0x29f364ed3, 0x2a1082fe8,
    0x2a2db5459, 0x2a4afbd07, 0x2a6856ad3, 0x2a85c5e9e, 0x2aa34994b, 0x2ac0e1bbd,
    0x2ade8e6d6, 0x2afc4fb7c, 0x2b1a25a92, 0x2b38104ff, 0x2b560fba9, 0x2b7423f75,
    0x2b924d14b, 0x2bb08b213, 0x2bcede2b5, 0x2bed4641b, 0x2c0bc372e, 0x2c2a55cd9,
    0x2c48fd607, 0x2c67ba3a3, 0x2c868c699, 0x2ca573fd7, 0x2cc47104a, 0x2ce3838e1,
    0x2d02aba89, 0x2d21e9633, 0x2d413cccf, 0x2d60a5f4e, 0x2d8024ea1, 0x2d9fb9bba,
    0x2dbf6478c, 0x2ddf2530b, 0x2dfefbf2a, 0x2e1ee8cde, 0x2e3eebd1d, 0x2e5f050dd,
    0x2e7f34914, 0x2e9f7a6ba, 0x2ebfd6ac8, 0x2ee049635, 0x2f00d29fb, 0x2f2172715,
    0x2f4228e7d, 0x2f62f612e, 0x2f83da026, 0x2fa4d4c5f, 0x2fc5e66d9, 0x2fe70f092,
    0x30084ea87, 0x3029a55ba, 0x304b13329, 0x306c983d7, 0x308e348c4, 0x30afe82f3,
    0x30d1b3368, 0x30f395b26, 0x31158fb31, 0x3137a148f, 0x3159ca845, 0x317c0b75a,
    0x319e642d6, 0x31c0d4bc1, 0x31e35d322, 0x3205fda05, 0x3228b6172, 0x324b86a75,
    0x326e6f619, 0x32917056b, 0x32b489979, 0x32d7bb34e, 0x32fb053fb, 0x331e67c8f,
    0x3341e2e19, 0x3365769aa, 0x338923054, 0x33ace8329, 0x33d0c633c, 0x33f4bd1a0,
    0x3418ccf6b, 0x343cf5db1, 0x346137d89, 0x348593008, 0x34aa07647, 0x34ce9515e,
    0x34f33c266, 0x3517fca78, 0x353cd6aaf, 0x3561ca426, 0x3586d77fa, 0x35abfe747,
    0x35d13f32b, 0x35f699cc4, 0x361c0e531, 0x36419cd93, 0x366745709, 0x368d082b6,
    0x36b2e51bc, 0x36d8dc53e, 0x36feede5f, 0x372519e44, 0x374b60614, 0x3771c16f3,
    0x37983d209, 0x37bed387e, 0x37e584b7a, 0x380c50c28, 0x383337bb0, 0x385a39b3f,
    0x388156bff, 0x38a88ef1f, 0x38cfe25ca, 0x38f751131, 0x391edb280, 0x394680aea,
    0x396e41b9d, 0x39961e5cd, 0x39be16aab, 0x39e62ab6b, 0x3a0e5a940, 0x3a36a6561,
    0x3a5f0e101, 0x3a8791d59, 0x3ab031b9f, 0x3ad8edd0c, 0x3b01c62d9, 0x3b2abae3f,
    0x3b53cc07b, 0x3b7cf9ac7, 0x3ba643e60, 0x3bcfaac83, 0x3bf92e66f, 0x3c22ced63,
    0x3c4c8c29e, 0x3c7666762, 0x3ca05dcf1, 0x3cca7248c, 0x3cf4a3f78, 0x3d1ef2ef9,
    0x3d495f454, 0x3d73e90cf, 0x3d9e905b1, 0x3dc955443, 0x3df437dcc, 0x3e1f38396,
    0x3e4a566ed, 0x3e759291b, 0x3ea0ecb6d, 0x3ecc64f31, 0x3ef7fb5b3, 0x3f23b0044,
    0x3f4f83033, 0x3f7b746d2, 0x3fa784571, 0x3fd3b2d65,
];

/// Convert a floating-point stamp cost to fixed-point Q8.8 units.
///
/// Mirrors `RNS.Stamps.cost_to_fp` (`math.floor(float(cost) * 256 + 0.5)`),
/// clamped to `[0, STAMP_COST_CAP_FP]`. Written without `f64::floor` so it
/// compiles in `#![no_std]`.
pub fn cost_to_fp(cost: f64) -> u16 {
    if !(cost > 0.0) {
        return 0;
    }
    let cap = STAMP_COST_CAP as f64;
    let clamped = if cost > cap { cap } else { cost };
    // `clamped >= 0.0`, so `trunc` (`as u32`) equals `floor` cleanly.
    let v = (clamped * (COST_FP as f64) + 0.5) as u32;
    v.min(STAMP_COST_CAP_FP as u32) as u16
}

/// Convert fixed-point Q8.8 units back to `f64` (`fp / 256.0`).
#[inline]
pub const fn fp_to_cost(fp: u16) -> f64 {
    (fp as f64) / (COST_FP as f64)
}

/// Quantize a floating-point cost onto the 1/256 fixed-point grid.
#[inline]
pub fn quantize_cost(cost: f64) -> f64 {
    fp_to_cost(cost_to_fp(cost))
}

/// Decode a Q8.8 cost from big-endian `(int_byte, frac_byte)` wire/API order.
#[inline]
pub const fn fp_from_be_bytes(b: [u8; 2]) -> u16 {
    ((b[0] as u16) << 8) | (b[1] as u16)
}

/// Encode a Q8.8 cost into `(int_byte, frac_byte)` order (`RNS.Stamps.fp_to_bytes`).
#[inline]
pub const fn fp_to_be_bytes(fp: u16) -> [u8; 2] {
    [((fp >> 8) & 0xFF) as u8, (fp & 0xFF) as u8]
}

/// Compute the big-endian 256-bit target threshold for a fixed-point cost `fp`.
///
/// Returns `None` when `fp == 0` (target `2^256`, which accepts every hash).
/// Mirrors `RNS.Stamps.target_from_fp`.
pub fn target_from_fp(fp: u16) -> Option<[u8; STAMP_SIZE]> {
    if fp == 0 {
        return None;
    }

    let d = 65536u32 - (fp as u32);
    let i = d / COST_FP;
    let f = (d % COST_FP) as usize;
    let mant = TAB[f];

    let mut words = [0u64; 4];
    if i >= MANTISSA_BITS {
        let shift = i - MANTISSA_BITS;
        let word_from_lsb = (shift / 64) as usize;
        let bit_in_word = shift % 64;
        if word_from_lsb < 4 {
            let val = (mant as u128) << bit_in_word;
            words[3 - word_from_lsb] = val as u64;
            let hi = (val >> 64) as u64;
            if hi != 0 && word_from_lsb < 3 {
                words[3 - (word_from_lsb + 1)] = hi;
            }
        }
    } else {
        words[3] = mant >> (MANTISSA_BITS - i);
    }

    let mut target = [0u8; STAMP_SIZE];
    for (idx, w) in words.iter().enumerate() {
        target[idx * 8..(idx + 1) * 8].copy_from_slice(&w.to_be_bytes());
    }
    Some(target)
}

/// Compute `SHA-256(workblock || stamp)` without allocating a concatenated buffer.
#[inline]
pub fn stamp_digest(workblock: &[u8], stamp: &[u8]) -> [u8; STAMP_SIZE] {
    let mut hasher = Sha256::new();
    hasher.update(workblock);
    hasher.update(stamp);
    hasher.finalize().into()
}

/// Validate `stamp` against `workblock` for fixed-point cost `target_cost_fp`.
///
/// Mirrors `RNS.Stamps.stamp_valid`. Returns `false` if `target_cost_fp`
/// exceeds [`STAMP_COST_CAP_FP`].
pub fn stamp_valid_fp(workblock: &[u8], stamp: &[u8], target_cost_fp: u16) -> bool {
    if target_cost_fp > STAMP_COST_CAP_FP {
        return false;
    }
    let Some(target) = target_from_fp(target_cost_fp) else {
        return true;
    };
    let digest = stamp_digest(workblock, stamp);
    digest <= target
}

/// Compute the quantized fixed-point value (`value * 256`) of `stamp` against `workblock`.
///
/// Mirrors `RNS.Stamps.stamp_value`, returning Q8.8 fixed-point (`u32` so an
/// all-zero digest yields `256 << 8` without overflowing `u16`).
pub fn stamp_value_fp(workblock: &[u8], stamp: &[u8]) -> u32 {
    let digest = stamp_digest(workblock, stamp);

    let mut lz: u32 = 0;
    for &byte in &digest {
        if byte == 0 {
            lz += 8;
        } else {
            lz += byte.leading_zeros();
            break;
        }
    }
    if lz == 256 {
        return 256 << COST_FP_BITS;
    }

    let bl = 256 - lz;
    let mn = if bl <= 34 {
        let tail = u64::from_be_bytes([
            digest[24], digest[25], digest[26], digest[27], digest[28], digest[29], digest[30],
            digest[31],
        ]);
        tail << (34 - bl)
    } else {
        let byte_idx = (lz / 8) as usize;
        if byte_idx <= 24 {
            let word = u64::from_be_bytes([
                digest[byte_idx],
                digest[byte_idx + 1],
                digest[byte_idx + 2],
                digest[byte_idx + 3],
                digest[byte_idx + 4],
                digest[byte_idx + 5],
                digest[byte_idx + 6],
                digest[byte_idx + 7],
            ]);
            let bit_in_byte = lz % 8;
            word >> (30 - bit_in_byte)
        } else {
            let tail = u64::from_be_bytes([
                digest[24], digest[25], digest[26], digest[27], digest[28], digest[29], digest[30],
                digest[31],
            ]);
            tail >> (bl - 34)
        }
    };

    let k = TAB.partition_point(|&entry| entry <= mn) as u32;
    ((lz + 1) << COST_FP_BITS) - k
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::format;
    use alloc::string::String;

    #[test]
    fn tab_digest_matches_python_reference() {
        let mut csv = String::new();
        for (idx, v) in TAB.iter().enumerate() {
            if idx > 0 {
                csv.push(',');
            }
            csv.push_str(&format!("{v}"));
        }
        let digest = crate::crypto::sha256(csv.as_bytes());
        assert_eq!(
            hex::encode(digest),
            "55ba3ce1df224895b0dfdc102eb4359fc2f5a7efefee68df0cc90c8a8ac24f48"
        );
        assert_eq!(TAB[0], 1u64 << MANTISSA_BITS);
        assert!(TAB.windows(2).all(|w| w[1] > w[0]));
    }

    #[test]
    fn cost_to_fp_matches_python_rounding_and_clamping() {
        assert_eq!(cost_to_fp(0.0), 0);
        assert_eq!(cost_to_fp(-1.5), 0);
        assert_eq!(cost_to_fp(f64::NAN), 0);
        assert_eq!(cost_to_fp(12.5), 3200);
        assert_eq!(cost_to_fp(15.8), 4045);
        assert_eq!(cost_to_fp(23.5), 6016);
        assert_eq!(cost_to_fp(25.0), 6400);
        assert_eq!(cost_to_fp(100.0), 25600);
        assert_eq!(cost_to_fp(150.0), 25600);
    }

    #[test]
    fn target_from_fp_matches_integer_power_of_two_and_fractional() {
        assert_eq!(target_from_fp(0), None);
        // Integer cost 16.0 -> 1 << (256 - 16) = 1 << 240 -> byte[1] == 0x01
        let t16 = target_from_fp(16 * 256).unwrap();
        let mut expected16 = [0u8; 32];
        expected16[1] = 0x01;
        assert_eq!(t16, expected16);

        // Golden vectors from Python RNS 1.6.1 `RNS.Stamps.target_from_cost(c)`
        assert_eq!(
            hex::encode(target_from_fp(DEFAULT_LR_COST_FP).unwrap()),
            "000b504f333c0000000000000000000000000000000000000000000000000000"
        );
        assert_eq!(
            hex::encode(target_from_fp(DEFAULT_PR_COST_FP).unwrap()),
            "000125e857118000000000000000000000000000000000000000000000000000"
        );
        assert_eq!(
            hex::encode(target_from_fp(DEFAULT_DESTINATION_COST_FP).unwrap()),
            "0000016a09e66780000000000000000000000000000000000000000000000000"
        );
        assert_eq!(
            hex::encode(target_from_fp(cost_to_fp(25.0)).unwrap()),
            "0000008000000000000000000000000000000000000000000000000000000000"
        );
    }

    #[test]
    fn stamp_value_fp_and_valid_match_python_vectors() {
        let material = b"test-material";
        let s1 = hex::decode("0000001700000000000000000000").unwrap();
        assert!(stamp_valid_fp(material, &s1, cost_to_fp(8.5)));
        assert_eq!(stamp_value_fp(material, &s1), 2514);
        assert!(!stamp_valid_fp(material, &s1, 2515));

        let s2 = hex::decode("0000150300000000000000000000").unwrap();
        assert!(stamp_valid_fp(material, &s2, DEFAULT_PR_COST_FP));
        assert_eq!(stamp_value_fp(material, &s2), 4794);
        assert!(!stamp_valid_fp(material, &s2, 4795));
    }
}
