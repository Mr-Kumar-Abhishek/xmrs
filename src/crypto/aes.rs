//! Pure-Rust FIPS 197 AES-128/256 key expansion, single round (enc/dec),
//! and runtime-dispatched hardware AES-NI (`x86_64`) / ARMv8 Crypto (`aarch64`).

const SBOX: [u8; 256] = [
    0x63, 0x7c, 0x77, 0x7b, 0xf2, 0x6b, 0x6f, 0xc5, 0x30, 0x01, 0x67, 0x2b, 0xfe, 0xd7, 0xab, 0x76,
    0xca, 0x82, 0xc9, 0x7d, 0xfa, 0x59, 0x47, 0xf0, 0xad, 0xd4, 0xa2, 0xaf, 0x9c, 0xa4, 0x72, 0xc0,
    0xb7, 0xfd, 0x93, 0x26, 0x36, 0x3f, 0xf7, 0xcc, 0x34, 0xa5, 0xe5, 0xf1, 0x71, 0xd8, 0x31, 0x15,
    0x04, 0xc7, 0x23, 0xc3, 0x18, 0x96, 0x05, 0x9a, 0x07, 0x12, 0x80, 0xe2, 0xeb, 0x27, 0xb2, 0x75,
    0x09, 0x83, 0x2c, 0x1a, 0x1b, 0x6e, 0x5a, 0xa0, 0x52, 0x3b, 0xd6, 0xb3, 0x29, 0xe3, 0x2f, 0x84,
    0x53, 0xd1, 0x00, 0xed, 0x20, 0xfc, 0xb1, 0x5b, 0x6a, 0xcb, 0xbe, 0x39, 0x4a, 0x4c, 0x58, 0xcf,
    0xd0, 0xef, 0xaa, 0xfb, 0x43, 0x4d, 0x33, 0x85, 0x45, 0xf9, 0x02, 0x7f, 0x50, 0x3c, 0x9f, 0xa8,
    0x51, 0xa3, 0x40, 0x8f, 0x92, 0x9d, 0x38, 0xf5, 0xbc, 0xb6, 0xda, 0x21, 0x10, 0xff, 0xf3, 0xd2,
    0xcd, 0x0c, 0x13, 0xec, 0x5f, 0x97, 0x44, 0x17, 0xc4, 0xa7, 0x7e, 0x3d, 0x64, 0x5d, 0x19, 0x73,
    0x60, 0x81, 0x4f, 0xdc, 0x22, 0x2a, 0x90, 0x88, 0x46, 0xee, 0xb8, 0x14, 0xde, 0x5e, 0x0b, 0xdb,
    0xe0, 0x32, 0x3a, 0x0a, 0x49, 0x06, 0x24, 0x5c, 0xc2, 0xd3, 0xac, 0x62, 0x91, 0x95, 0xe4, 0x79,
    0xe7, 0xc8, 0x37, 0x6d, 0x8d, 0xd5, 0x4e, 0xa9, 0x6c, 0x56, 0xf4, 0xea, 0x65, 0x7a, 0xae, 0x08,
    0xba, 0x78, 0x25, 0x2e, 0x1c, 0xa6, 0xb4, 0xc6, 0xe8, 0xdd, 0x74, 0x1f, 0x4b, 0xbd, 0x8b, 0x8a,
    0x70, 0x3e, 0xb5, 0x66, 0x48, 0x03, 0xf6, 0x0e, 0x61, 0x35, 0x57, 0xb9, 0x86, 0xc1, 0x1d, 0x9e,
    0xe1, 0xf8, 0x98, 0x11, 0x69, 0xd9, 0x8e, 0x94, 0x9b, 0x1e, 0x87, 0xe9, 0xce, 0x55, 0x28, 0xdf,
    0x8c, 0xa1, 0x89, 0x0d, 0xbf, 0xe6, 0x42, 0x68, 0x41, 0x99, 0x2d, 0x0f, 0xb0, 0x54, 0xbb, 0x16,
];

const INV_SBOX: [u8; 256] = [
    0x52, 0x09, 0x6a, 0xd5, 0x30, 0x36, 0xa5, 0x38, 0xbf, 0x40, 0xa3, 0x9e, 0x81, 0xf3, 0xd7, 0xfb,
    0x7c, 0xe3, 0x39, 0x82, 0x9b, 0x2f, 0xff, 0x87, 0x34, 0x8e, 0x43, 0x44, 0xc4, 0xde, 0xe9, 0xcb,
    0x54, 0x7b, 0x94, 0x32, 0xa6, 0xc2, 0x23, 0x3d, 0xee, 0x4c, 0x95, 0x0b, 0x42, 0xfa, 0xc3, 0x4e,
    0x08, 0x2e, 0xa1, 0x66, 0x28, 0xd9, 0x24, 0xb2, 0x76, 0x5b, 0xa2, 0x49, 0x6d, 0x8b, 0xd1, 0x25,
    0x72, 0xf8, 0xf6, 0x64, 0x86, 0x68, 0x98, 0x16, 0xd4, 0xa4, 0x5c, 0xcc, 0x5d, 0x65, 0xb6, 0x92,
    0x6c, 0x70, 0x48, 0x50, 0xfd, 0xed, 0xb9, 0xda, 0x5e, 0x15, 0x46, 0x57, 0xa7, 0x8d, 0x9d, 0x84,
    0x90, 0xd8, 0xab, 0x00, 0x8c, 0xbc, 0xd3, 0x0a, 0xf7, 0xe4, 0x58, 0x05, 0xb8, 0xb3, 0x45, 0x06,
    0xd0, 0x2c, 0x1e, 0x8f, 0xca, 0x3f, 0x0f, 0x02, 0xc1, 0xaf, 0xbd, 0x03, 0x01, 0x13, 0x8a, 0x6b,
    0x3a, 0x91, 0x11, 0x41, 0x4f, 0x67, 0xdc, 0xea, 0x97, 0xf2, 0xcf, 0xce, 0xf0, 0xb4, 0xe6, 0x73,
    0x96, 0xac, 0x74, 0x22, 0xe7, 0xad, 0x35, 0x85, 0xe2, 0xf9, 0x37, 0xe8, 0x1c, 0x75, 0xdf, 0x6e,
    0x47, 0xf1, 0x1a, 0x71, 0x1d, 0x29, 0xc5, 0x89, 0x6f, 0xb7, 0x62, 0x0e, 0xaa, 0x18, 0xbe, 0x1b,
    0xfc, 0x56, 0x3e, 0x4b, 0xc6, 0xd2, 0x79, 0x20, 0x9a, 0xdb, 0xc0, 0xfe, 0x78, 0xcd, 0x5a, 0xf4,
    0x1f, 0xdd, 0xa8, 0x33, 0x88, 0x07, 0xc7, 0x31, 0xb1, 0x12, 0x10, 0x59, 0x27, 0x80, 0xec, 0x5f,
    0x60, 0x51, 0x7f, 0xa9, 0x19, 0xb5, 0x4a, 0x0d, 0x2d, 0xe5, 0x7a, 0x9f, 0x93, 0xc9, 0x9c, 0xef,
    0xa0, 0xe0, 0x3b, 0x4d, 0xae, 0x2a, 0xf5, 0xb0, 0xc8, 0xeb, 0xbb, 0x3c, 0x83, 0x53, 0x99, 0x61,
    0x17, 0x2b, 0x04, 0x7e, 0xba, 0x77, 0xd6, 0x26, 0xe1, 0x69, 0x14, 0x63, 0x55, 0x21, 0x0c, 0x7d,
];

const RCON: [u8; 10] = [0x01, 0x02, 0x04, 0x08, 0x10, 0x20, 0x40, 0x80, 0x1b, 0x36];

#[inline(always)]
fn xtime(x: u8) -> u8 {
    (x << 1) ^ (((x >> 7) & 1) * 0x1b)
}

#[inline(always)]
fn gf_mul(mut a: u8, mut b: u8) -> u8 {
    let mut p = 0u8;
    for _ in 0..8 {
        if (b & 1) != 0 {
            p ^= a;
        }
        a = xtime(a);
        b >>= 1;
    }
    p
}

#[inline(always)]
fn sub_word(w: u32) -> u32 {
    ((SBOX[(w >> 24) as usize] as u32) << 24)
        | ((SBOX[((w >> 16) & 0xff) as usize] as u32) << 16)
        | ((SBOX[((w >> 8) & 0xff) as usize] as u32) << 8)
        | (SBOX[(w & 0xff) as usize] as u32)
}

#[inline(always)]
fn sl_xor(mut tmp: [u32; 4]) -> [u32; 4] {
    tmp[1] ^= tmp[0];
    tmp[2] ^= tmp[1];
    tmp[3] ^= tmp[2];
    tmp
}

#[inline(always)]
fn words_from_bytes(b: &[u8; 16]) -> [u32; 4] {
    [
        u32::from_le_bytes([b[0], b[1], b[2], b[3]]),
        u32::from_le_bytes([b[4], b[5], b[6], b[7]]),
        u32::from_le_bytes([b[8], b[9], b[10], b[11]]),
        u32::from_le_bytes([b[12], b[13], b[14], b[15]]),
    ]
}

#[inline(always)]
fn bytes_from_words(w: [u32; 4]) -> [u8; 16] {
    let mut out = [0u8; 16];
    out[0..4].copy_from_slice(&w[0].to_le_bytes());
    out[4..8].copy_from_slice(&w[1].to_le_bytes());
    out[8..12].copy_from_slice(&w[2].to_le_bytes());
    out[12..16].copy_from_slice(&w[3].to_le_bytes());
    out
}

/// CryptoNight 10-round AES-256 key expansion (matching `aes_genkey` in XMRig).
pub fn expand_key_256(key: &[u8; 32]) -> [[u8; 16]; 10] {
    let mut xout0 = words_from_bytes(key[0..16].try_into().unwrap());
    let mut xout2 = words_from_bytes(key[16..32].try_into().unwrap());
    let mut rk = [[0u8; 16]; 10];
    rk[0] = bytes_from_words(xout0);
    rk[1] = bytes_from_words(xout2);

    for (idx, &rcon) in [0x01u8, 0x02, 0x04, 0x08].iter().enumerate() {
        let k1 = sub_word(xout2[3]).rotate_right(8) ^ (rcon as u32);
        xout0 = sl_xor(xout0);
        for w in &mut xout0 {
            *w ^= k1;
        }
        let k2 = sub_word(xout0[3]);
        xout2 = sl_xor(xout2);
        for w in &mut xout2 {
            *w ^= k2;
        }
        rk[2 + idx * 2] = bytes_from_words(xout0);
        rk[3 + idx * 2] = bytes_from_words(xout2);
    }
    rk
}

pub fn expand_key_128(key: &[u8; 16]) -> [[u8; 16]; 11] {
    let mut rk = [[0u8; 16]; 11];
    rk[0].copy_from_slice(key);
    for r in 0..10 {
        let prev = rk[r];
        let mut next = [0u8; 16];
        next[0] = prev[0] ^ SBOX[prev[13] as usize] ^ RCON[r];
        next[1] = prev[1] ^ SBOX[prev[14] as usize];
        next[2] = prev[2] ^ SBOX[prev[15] as usize];
        next[3] = prev[3] ^ SBOX[prev[12] as usize];
        for i in 4..16 {
            next[i] = prev[i] ^ next[i - 4];
        }
        rk[r + 1] = next;
    }
    rk
}

/// Returns true if hardware AES instructions are available at runtime.
pub fn has_hw_aes() -> bool {
    #[cfg(all(feature = "std", target_arch = "x86_64"))]
    {
        return std::is_x86_feature_detected!("aes");
    }
    #[cfg(all(feature = "std", target_arch = "aarch64"))]
    {
        return std::arch::is_aarch64_feature_detected!("aes");
    }
    #[allow(unreachable_code)]
    false
}

/// Portable software FIPS 197 AES encryption round (SubBytes + ShiftRows + MixColumns + AddRoundKey).
#[inline(always)]
pub fn aes_round_soft(state: &[u8; 16], key: &[u8; 16]) -> [u8; 16] {
    let s = [
        SBOX[state[0] as usize],
        SBOX[state[5] as usize],
        SBOX[state[10] as usize],
        SBOX[state[15] as usize],
        SBOX[state[4] as usize],
        SBOX[state[9] as usize],
        SBOX[state[14] as usize],
        SBOX[state[3] as usize],
        SBOX[state[8] as usize],
        SBOX[state[13] as usize],
        SBOX[state[2] as usize],
        SBOX[state[7] as usize],
        SBOX[state[12] as usize],
        SBOX[state[1] as usize],
        SBOX[state[6] as usize],
        SBOX[state[11] as usize],
    ];
    let mut out = [0u8; 16];
    for c in 0..4 {
        let i = c * 4;
        let a0 = s[i];
        let a1 = s[i + 1];
        let a2 = s[i + 2];
        let a3 = s[i + 3];
        let t = a0 ^ a1 ^ a2 ^ a3;
        out[i] = a0 ^ t ^ xtime(a0 ^ a1) ^ key[i];
        out[i + 1] = a1 ^ t ^ xtime(a1 ^ a2) ^ key[i + 1];
        out[i + 2] = a2 ^ t ^ xtime(a2 ^ a3) ^ key[i + 2];
        out[i + 3] = a3 ^ t ^ xtime(a3 ^ a0) ^ key[i + 3];
    }
    out
}

/// Portable software FIPS 197 AES decryption round (InvShiftRows + InvSubBytes + InvMixColumns + AddRoundKey).
#[inline(always)]
pub fn aes_round_dec_soft(state: &[u8; 16], key: &[u8; 16]) -> [u8; 16] {
    let s = [
        INV_SBOX[state[0] as usize],
        INV_SBOX[state[13] as usize],
        INV_SBOX[state[10] as usize],
        INV_SBOX[state[7] as usize],
        INV_SBOX[state[4] as usize],
        INV_SBOX[state[1] as usize],
        INV_SBOX[state[14] as usize],
        INV_SBOX[state[11] as usize],
        INV_SBOX[state[8] as usize],
        INV_SBOX[state[5] as usize],
        INV_SBOX[state[2] as usize],
        INV_SBOX[state[15] as usize],
        INV_SBOX[state[12] as usize],
        INV_SBOX[state[9] as usize],
        INV_SBOX[state[6] as usize],
        INV_SBOX[state[3] as usize],
    ];
    let mut out = [0u8; 16];
    for c in 0..4 {
        let i = c * 4;
        let a0 = s[i];
        let a1 = s[i + 1];
        let a2 = s[i + 2];
        let a3 = s[i + 3];
        out[i] = gf_mul(a0, 14) ^ gf_mul(a1, 11) ^ gf_mul(a2, 13) ^ gf_mul(a3, 9) ^ key[i];
        out[i + 1] = gf_mul(a0, 9) ^ gf_mul(a1, 14) ^ gf_mul(a2, 11) ^ gf_mul(a3, 13) ^ key[i + 1];
        out[i + 2] = gf_mul(a0, 13) ^ gf_mul(a1, 9) ^ gf_mul(a2, 14) ^ gf_mul(a3, 11) ^ key[i + 2];
        out[i + 3] = gf_mul(a0, 11) ^ gf_mul(a1, 13) ^ gf_mul(a2, 9) ^ gf_mul(a3, 14) ^ key[i + 3];
    }
    out
}

#[cfg(all(feature = "std", target_arch = "x86_64"))]
#[target_feature(enable = "aes")]
unsafe fn aes_round_x86(state: &[u8; 16], key: &[u8; 16]) -> [u8; 16] {
    use core::arch::x86_64::{_mm_aesenc_si128, _mm_loadu_si128, _mm_storeu_si128, __m128i};
    let s = _mm_loadu_si128(state.as_ptr() as *const __m128i);
    let k = _mm_loadu_si128(key.as_ptr() as *const __m128i);
    let r = _mm_aesenc_si128(s, k);
    let mut out = [0u8; 16];
    _mm_storeu_si128(out.as_mut_ptr() as *mut __m128i, r);
    out
}

#[cfg(all(feature = "std", target_arch = "x86_64"))]
#[target_feature(enable = "aes")]
unsafe fn aes_round_dec_x86(state: &[u8; 16], key: &[u8; 16]) -> [u8; 16] {
    use core::arch::x86_64::{_mm_aesdec_si128, _mm_loadu_si128, _mm_storeu_si128, __m128i};
    let s = _mm_loadu_si128(state.as_ptr() as *const __m128i);
    let k = _mm_loadu_si128(key.as_ptr() as *const __m128i);
    let r = _mm_aesdec_si128(s, k);
    let mut out = [0u8; 16];
    _mm_storeu_si128(out.as_mut_ptr() as *mut __m128i, r);
    out
}

#[cfg(all(feature = "std", target_arch = "aarch64"))]
#[target_feature(enable = "aes")]
unsafe fn aes_round_arm(state: &[u8; 16], key: &[u8; 16]) -> [u8; 16] {
    use core::arch::aarch64::{vaeseq_u8, vaesmcq_u8, veorq_u8, vdupq_n_u8, vld1q_u8, vst1q_u8};
    let s = vld1q_u8(state.as_ptr());
    let k = vld1q_u8(key.as_ptr());
    let zero = vdupq_n_u8(0);
    let r = veorq_u8(vaesmcq_u8(vaeseq_u8(s, zero)), k);
    let mut out = [0u8; 16];
    vst1q_u8(out.as_mut_ptr(), r);
    out
}

#[cfg(all(feature = "std", target_arch = "aarch64"))]
#[target_feature(enable = "aes")]
unsafe fn aes_round_dec_arm(state: &[u8; 16], key: &[u8; 16]) -> [u8; 16] {
    use core::arch::aarch64::{vaesdq_u8, vaesimcq_u8, veorq_u8, vdupq_n_u8, vld1q_u8, vst1q_u8};
    let s = vld1q_u8(state.as_ptr());
    let k = vld1q_u8(key.as_ptr());
    let zero = vdupq_n_u8(0);
    let r = veorq_u8(vaesimcq_u8(vaesdq_u8(s, zero)), k);
    let mut out = [0u8; 16];
    vst1q_u8(out.as_mut_ptr(), r);
    out
}

/// Single AES encryption round with runtime hardware acceleration when available.
#[inline(always)]
pub fn aes_round(state: &[u8; 16], key: &[u8; 16]) -> [u8; 16] {
    #[cfg(all(feature = "std", target_arch = "x86_64"))]
    {
        if std::is_x86_feature_detected!("aes") {
            return unsafe { aes_round_x86(state, key) };
        }
    }
    #[cfg(all(feature = "std", target_arch = "aarch64"))]
    {
        if std::arch::is_aarch64_feature_detected!("aes") {
            return unsafe { aes_round_arm(state, key) };
        }
    }
    aes_round_soft(state, key)
}

/// Single AES decryption round with runtime hardware acceleration when available.
#[inline(always)]
pub fn aes_round_dec(state: &[u8; 16], key: &[u8; 16]) -> [u8; 16] {
    #[cfg(all(feature = "std", target_arch = "x86_64"))]
    {
        if std::is_x86_feature_detected!("aes") {
            return unsafe { aes_round_dec_x86(state, key) };
        }
    }
    #[cfg(all(feature = "std", target_arch = "aarch64"))]
    {
        if std::arch::is_aarch64_feature_detected!("aes") {
            return unsafe { aes_round_dec_arm(state, key) };
        }
    }
    aes_round_dec_soft(state, key)
}

pub fn aes128_encrypt_block(pt: &[u8; 16], key: &[u8; 16]) -> [u8; 16] {
    let rk = expand_key_128(key);
    let mut s = [0u8; 16];
    for i in 0..16 {
        s[i] = pt[i] ^ rk[0][i];
    }
    for r in 1..10 {
        s = aes_round(&s, &rk[r]);
    }
    // Final round (SubBytes + ShiftRows + AddRoundKey, no MixColumns)
    let mut out = [
        SBOX[s[0] as usize],
        SBOX[s[5] as usize],
        SBOX[s[10] as usize],
        SBOX[s[15] as usize],
        SBOX[s[4] as usize],
        SBOX[s[9] as usize],
        SBOX[s[14] as usize],
        SBOX[s[3] as usize],
        SBOX[s[8] as usize],
        SBOX[s[13] as usize],
        SBOX[s[2] as usize],
        SBOX[s[7] as usize],
        SBOX[s[12] as usize],
        SBOX[s[1] as usize],
        SBOX[s[6] as usize],
        SBOX[s[11] as usize],
    ];
    for i in 0..16 {
        out[i] ^= rk[10][i];
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::job::encode_hex;

    #[test]
    fn matches_fips197_appendix_b() {
        let key: [u8; 16] = [
            0x00, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09, 0x0a, 0x0b, 0x0c, 0x0d,
            0x0e, 0x0f,
        ];
        let pt: [u8; 16] = [
            0x00, 0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77, 0x88, 0x99, 0xaa, 0xbb, 0xcc, 0xdd,
            0xee, 0xff,
        ];
        let ct = aes128_encrypt_block(&pt, &key);
        assert_eq!(encode_hex(&ct), "69c4e0d86a7b0430d8cdb78070b4c55a");
    }

    #[test]
    fn hw_aes_matches_software_round_for_round() {
        let st = [0x12u8; 16];
        let key = [0x34u8; 16];
        assert_eq!(aes_round(&st, &key), aes_round_soft(&st, &key));
        assert_eq!(aes_round_dec(&st, &key), aes_round_dec_soft(&st, &key));
    }

    #[test]
    fn expand_key_256_produces_distinct_subkeys() {
        let key = [0x5au8; 32];
        let rk = expand_key_256(&key);
        assert_eq!(rk[0], key[0..16]);
        assert_eq!(rk[1], key[16..32]);
        assert_ne!(rk[2], rk[0]);
        assert_ne!(rk[9], rk[1]);
    }
}
