//! Pure-Rust CryptoNight PoW engine (`cn/0`, `cn/1`, `cn/2`, `cn-lite`, `cn-heavy`, `cn-pico`)
//! matching Monero/XMRig reference behavior and official test vectors.

use crate::algorithm::{AlgorithmFamily, AlgorithmId};
use crate::crypto::aes::{aes_round, expand_key_256};
use crate::crypto::extra_hashes::{blake256, groestl256, jh256, skein256};
use crate::crypto::keccak::{keccak1600_state, keccak_f1600};

const TWEAK1_TABLE: [u32; 256] = [
    268435456, 0, 268435456, 0, 268435456, 0, 268435456, 0, 268435456, 0, 268435456, 0, 268435456, 0, 268435456, 0,
    805306368, 0, 805306368, 0, 805306368, 0, 805306368, 0, 805306368, 0, 805306368, 0, 805306368, 0, 805306368, 0,
    268435456, 268435456, 268435456, 268435456, 268435456, 268435456, 268435456, 268435456, 268435456, 268435456, 268435456, 268435456, 268435456, 268435456, 268435456, 268435456,
    805306368, 268435456, 805306368, 268435456, 805306368, 268435456, 805306368, 268435456, 805306368, 268435456, 805306368, 268435456, 805306368, 268435456, 805306368, 268435456,
    268435456, 0, 268435456, 0, 268435456, 0, 268435456, 0, 268435456, 0, 268435456, 0, 268435456, 0, 268435456, 0,
    805306368, 0, 805306368, 0, 805306368, 0, 805306368, 0, 805306368, 0, 805306368, 0, 805306368, 0, 805306368, 0,
    268435456, 268435456, 268435456, 268435456, 268435456, 268435456, 268435456, 268435456, 268435456, 268435456, 268435456, 268435456, 268435456, 268435456, 268435456, 268435456,
    805306368, 268435456, 805306368, 268435456, 805306368, 268435456, 805306368, 268435456, 805306368, 268435456, 805306368, 268435456, 805306368, 268435456, 805306368, 268435456,
    268435456, 0, 268435456, 0, 268435456, 0, 268435456, 0, 268435456, 0, 268435456, 0, 268435456, 0, 268435456, 0,
    805306368, 0, 805306368, 0, 805306368, 0, 805306368, 0, 805306368, 0, 805306368, 0, 805306368, 0, 805306368, 0,
    268435456, 268435456, 268435456, 268435456, 268435456, 268435456, 268435456, 268435456, 268435456, 268435456, 268435456, 268435456, 268435456, 268435456, 268435456, 268435456,
    805306368, 268435456, 805306368, 268435456, 805306368, 268435456, 805306368, 268435456, 805306368, 268435456, 805306368, 268435456, 805306368, 268435456, 805306368, 268435456,
    268435456, 0, 268435456, 0, 268435456, 0, 268435456, 0, 268435456, 0, 268435456, 0, 268435456, 0, 268435456, 0,
    805306368, 0, 805306368, 0, 805306368, 0, 805306368, 0, 805306368, 0, 805306368, 0, 805306368, 0, 805306368, 0,
    268435456, 268435456, 268435456, 268435456, 268435456, 268435456, 268435456, 268435456, 268435456, 268435456, 268435456, 268435456, 268435456, 268435456, 268435456, 268435456,
    805306368, 268435456, 805306368, 268435456, 805306368, 268435456, 805306368, 268435456, 805306368, 268435456, 805306368, 268435456, 805306368, 268435456, 805306368, 268435456,
];

#[inline(always)]
fn read_u64_le(buf: &[u8]) -> u64 {
    u64::from_le_bytes(buf[..8].try_into().unwrap())
}

#[inline(always)]
fn write_u64_le(buf: &mut [u8], val: u64) {
    buf[..8].copy_from_slice(&val.to_le_bytes());
}

#[inline(always)]
fn pair_to_bytes(lo: u64, hi: u64) -> [u8; 16] {
    let mut b = [0u8; 16];
    b[0..8].copy_from_slice(&lo.to_le_bytes());
    b[8..16].copy_from_slice(&hi.to_le_bytes());
    b
}

#[inline(always)]
fn bytes_to_pair(b: &[u8]) -> (u64, u64) {
    (read_u64_le(&b[0..8]), read_u64_le(&b[8..16]))
}

#[inline(always)]
fn xor16(dst: &mut [u8; 16], src: &[u8; 16]) {
    for i in 0..16 {
        dst[i] ^= src[i];
    }
}

#[inline(always)]
fn add_epi64(a: &[u8; 16], b: &[u8; 16]) -> [u8; 16] {
    let (a0, a1) = bytes_to_pair(a);
    let (b0, b1) = bytes_to_pair(b);
    pair_to_bytes(a0.wrapping_add(b0), a1.wrapping_add(b1))
}

#[inline(always)]
fn mul128(a: u64, b: u64) -> (u64, u64) {
    let prod = (a as u128) * (b as u128);
    ((prod >> 64) as u64, prod as u64)
}

#[inline(always)]
fn int_sqrt_v2(n0: u64) -> u64 {
    let r = f64::from_bits((n0 >> 12) + (1023u64 << 52)).sqrt();
    let mut r_bits = r.to_bits();
    let s = r_bits >> 20;
    r_bits >>= 19;
    let x2 = (s.wrapping_sub(1022u64 << 32)).wrapping_mul(
        r_bits
            .wrapping_sub(s)
            .wrapping_sub(1022u64 << 32)
            .wrapping_add(1),
    );
    if x2 < n0 {
        r_bits = r_bits.wrapping_add(1);
    }
    r_bits
}

#[inline(always)]
fn mix_and_propagate(blocks: &mut [[u8; 16]; 8]) {
    let tmp0 = blocks[0];
    for i in 0..7 {
        let next = blocks[i + 1];
        xor16(&mut blocks[i], &next);
    }
    xor16(&mut blocks[7], &tmp0);
}

fn is_cn1(algo: AlgorithmId) -> bool {
    matches!(
        algo,
        AlgorithmId::Cn1 | AlgorithmId::CnLite1 | AlgorithmId::CnHeavyTube | AlgorithmId::CnRto
    )
}

fn is_cn2(algo: AlgorithmId) -> bool {
    matches!(
        algo,
        AlgorithmId::Cn2
            | AlgorithmId::CnR
            | AlgorithmId::CnHalf
            | AlgorithmId::CnRwz
            | AlgorithmId::CnZls
            | AlgorithmId::CnDouble
            | AlgorithmId::CnPico0
            | AlgorithmId::CnPicoTlo
            | AlgorithmId::CnUpx2
    )
}

fn is_reverse_shuffle(algo: AlgorithmId) -> bool {
    matches!(algo, AlgorithmId::CnRwz | AlgorithmId::CnUpx2)
}

pub fn cryptonight_hash(input: &[u8], algo: AlgorithmId) -> [u8; 32] {
    if is_cn1(algo) && input.len() < 43 {
        return [0u8; 32];
    }

    let mem_size = algo.l3_memory().max(128 * 1024);
    let half_mem = matches!(algo, AlgorithmId::CnPico0 | AlgorithmId::CnUpx2);
    let mask = if half_mem {
        (mem_size / 2) - 16
    } else {
        mem_size - 16
    };
    let explode_size = if half_mem { mem_size / 2 } else { mem_size };
    let iters = algo.cn_iterations();
    let is_heavy = algo.family() == AlgorithmFamily::CnHeavy;

    let mut state = keccak1600_state(input);

    // 1. Explode scratchpad with AES-256 (state[0..32])
    let rk_init = expand_key_256(state[0..32].try_into().unwrap());
    let mut blocks = [[0u8; 16]; 8];
    for i in 0..8 {
        blocks[i].copy_from_slice(&state[64 + i * 16..80 + i * 16]);
    }
    if is_heavy {
        for _ in 0..16 {
            for r in 0..10 {
                for b in &mut blocks {
                    *b = aes_round(b, &rk_init[r]);
                }
            }
            mix_and_propagate(&mut blocks);
        }
    }

    let mut scratchpad = vec![0u8; explode_size];
    for chunk_off in (0..explode_size).step_by(128) {
        for r in 0..10 {
            for b in &mut blocks {
                *b = aes_round(b, &rk_init[r]);
            }
        }
        for i in 0..8 {
            scratchpad[chunk_off + i * 16..chunk_off + (i + 1) * 16].copy_from_slice(&blocks[i]);
        }
    }
    let save_blocks = blocks;

    // 2. Memory-hard mixing loop
    let mut al = read_u64_le(&state[0..8]) ^ read_u64_le(&state[32..40]);
    let mut ah = read_u64_le(&state[8..16]) ^ read_u64_le(&state[40..48]);
    let mut idx = al;

    let mut bx0 = pair_to_bytes(
        read_u64_le(&state[16..24]) ^ read_u64_le(&state[48..56]),
        read_u64_le(&state[24..32]) ^ read_u64_le(&state[56..64]),
    );
    let mut bx1 = pair_to_bytes(
        read_u64_le(&state[64..72]) ^ read_u64_le(&state[80..88]),
        read_u64_le(&state[72..80]) ^ read_u64_le(&state[88..96]),
    );

    let tweak1_2 = if is_cn1(algo) {
        read_u64_le(&input[35..43]) ^ read_u64_le(&state[192..200])
    } else {
        0
    };

    let mut div_res = read_u64_le(&state[96..104]);
    let mut sqrt_res = read_u64_le(&state[104..112]);
    let cn1 = is_cn1(algo);
    let cn2 = is_cn2(algo);
    let rev = is_reverse_shuffle(algo);

    for _ in 0..iters {
        let off1 = (idx as usize) & mask;
        let ax = pair_to_bytes(al, ah);
        let mem_blk: [u8; 16] = scratchpad[off1..off1 + 16].try_into().unwrap();
        let mut cx = aes_round(&mem_blk, &ax);

        if cn2 {
            let chunk1: [u8; 16] = scratchpad[(off1 ^ if rev { 0x30 } else { 0x10 })..][..16]
                .try_into()
                .unwrap();
            let chunk2: [u8; 16] = scratchpad[(off1 ^ 0x20)..][..16].try_into().unwrap();
            let chunk3: [u8; 16] = scratchpad[(off1 ^ if rev { 0x10 } else { 0x30 })..][..16]
                .try_into()
                .unwrap();
            scratchpad[(off1 ^ 0x10)..][..16].copy_from_slice(&add_epi64(&chunk3, &bx1));
            scratchpad[(off1 ^ 0x20)..][..16].copy_from_slice(&add_epi64(&chunk1, &bx0));
            scratchpad[(off1 ^ 0x30)..][..16].copy_from_slice(&add_epi64(&chunk2, &ax));
            let mut out = bx0;
            xor16(&mut out, &cx);
            scratchpad[off1..off1 + 16].copy_from_slice(&out);
        } else if cn1 {
            let mut tmp = bx0;
            xor16(&mut tmp, &cx);
            let (t0, mut t1) = bytes_to_pair(&tmp);
            t1 ^= TWEAK1_TABLE[(t1 as u32 >> 24) as usize] as u64;
            write_u64_le(&mut scratchpad[off1..off1 + 8], t0);
            write_u64_le(&mut scratchpad[off1 + 8..off1 + 16], t1);
        } else {
            let mut out = bx0;
            xor16(&mut out, &cx);
            scratchpad[off1..off1 + 16].copy_from_slice(&out);
        }

        idx = read_u64_le(&cx[0..8]);
        let off2 = (idx as usize) & mask;
        let mut cl = read_u64_le(&scratchpad[off2..off2 + 8]);
        let ch = read_u64_le(&scratchpad[off2 + 8..off2 + 16]);

        if cn2 {
            let (cx0, cx1) = bytes_to_pair(&cx);
            cl ^= div_res ^ (sqrt_res << 32);
            let d = ((cx0.wrapping_add(sqrt_res << 1)) as u32) | 0x8000_0001;
            let q32 = (cx1 / (d as u64)) as u32 as u64;
            let r32 = (cx1 % (d as u64)) << 32;
            div_res = q32.wrapping_add(r32);
            sqrt_res = int_sqrt_v2(cx0.wrapping_add(div_res));
        }

        let (mut hi, mut lo) = mul128(idx, cl);

        if cn2 {
            let c1_raw: [u8; 16] = scratchpad[(off2 ^ 0x10)..][..16].try_into().unwrap();
            let mut c1 = c1_raw;
            xor16(&mut c1, &pair_to_bytes(hi, lo));
            let c2: [u8; 16] = scratchpad[(off2 ^ 0x20)..][..16].try_into().unwrap();
            hi ^= read_u64_le(&c2[0..8]);
            lo ^= read_u64_le(&c2[8..16]);
            let c3: [u8; 16] = scratchpad[(off2 ^ 0x30)..][..16].try_into().unwrap();
            if rev {
                scratchpad[(off2 ^ 0x10)..][..16].copy_from_slice(&add_epi64(&c1, &bx1));
                scratchpad[(off2 ^ 0x20)..][..16].copy_from_slice(&add_epi64(&c3, &bx0));
            } else {
                scratchpad[(off2 ^ 0x10)..][..16].copy_from_slice(&add_epi64(&c3, &bx1));
                scratchpad[(off2 ^ 0x20)..][..16].copy_from_slice(&add_epi64(&c1, &bx0));
            }
            scratchpad[(off2 ^ 0x30)..][..16].copy_from_slice(&add_epi64(&c2, &ax));
        }

        al = al.wrapping_add(hi);
        ah = ah.wrapping_add(lo);

        write_u64_le(&mut scratchpad[off2..off2 + 8], al);
        if algo == AlgorithmId::CnHeavyTube || algo == AlgorithmId::CnRto {
            write_u64_le(&mut scratchpad[off2 + 8..off2 + 16], ah ^ tweak1_2 ^ al);
        } else if cn1 {
            write_u64_le(&mut scratchpad[off2 + 8..off2 + 16], ah ^ tweak1_2);
        } else {
            write_u64_le(&mut scratchpad[off2 + 8..off2 + 16], ah);
        }

        al ^= cl;
        ah ^= ch;
        idx = al;

        if is_heavy {
            let n = read_u64_le(&scratchpad[(idx as usize & mask)..]) as i64;
            let d = (read_u64_le(&scratchpad[(idx as usize & mask) + 8..]) as i32) as i64;
            let d5 = d | 5;
            let q = n / d5;
            write_u64_le(&mut scratchpad[(idx as usize & mask)..], (n ^ q) as u64);
            idx = (d ^ q) as u64;
        }

        if cn2 {
            bx1 = bx0;
        }
        bx0 = cx;
        let _ = &mut cx;
    }

    // 3. Implode scratchpad with AES-256 (state[32..64])
    let rk_end = expand_key_256(state[32..64].try_into().unwrap());
    for i in 0..8 {
        blocks[i].copy_from_slice(&state[64 + i * 16..80 + i * 16]);
    }
    for part in 0..(if half_mem { 2 } else { 1 }) {
        if half_mem && part == 1 {
            let mut exp_blocks = save_blocks;
            for chunk_off in (0..explode_size).step_by(128) {
                for r in 0..10 {
                    for b in &mut exp_blocks {
                        *b = aes_round(b, &rk_init[r]);
                    }
                }
                for i in 0..8 {
                    scratchpad[chunk_off + i * 16..chunk_off + (i + 1) * 16]
                        .copy_from_slice(&exp_blocks[i]);
                }
            }
        }
        for chunk_off in (0..explode_size).step_by(128) {
            for i in 0..8 {
                let pad: [u8; 16] = scratchpad[chunk_off + i * 16..chunk_off + (i + 1) * 16]
                    .try_into()
                    .unwrap();
                xor16(&mut blocks[i], &pad);
            }
            for r in 0..10 {
                for blk in &mut blocks {
                    *blk = aes_round(blk, &rk_end[r]);
                }
            }
            if is_heavy {
                mix_and_propagate(&mut blocks);
            }
        }
    }
    if is_heavy {
        for chunk_off in (0..mem_size).step_by(128) {
            for i in 0..8 {
                let pad: [u8; 16] = scratchpad[chunk_off + i * 16..chunk_off + (i + 1) * 16]
                    .try_into()
                    .unwrap();
                xor16(&mut blocks[i], &pad);
            }
            for r in 0..10 {
                for blk in &mut blocks {
                    *blk = aes_round(blk, &rk_end[r]);
                }
            }
            mix_and_propagate(&mut blocks);
        }
    }
    for i in 0..8 {
        state[64 + i * 16..80 + i * 16].copy_from_slice(&blocks[i]);
    }

    // 4. Keccak-f[1600] + NIST SHA-3 finalist dispatch
    let mut st_words = [0u64; 25];
    for i in 0..25 {
        st_words[i] = u64::from_le_bytes(state[i * 8..(i + 1) * 8].try_into().unwrap());
    }
    keccak_f1600(&mut st_words);
    for i in 0..25 {
        state[i * 8..(i + 1) * 8].copy_from_slice(&st_words[i].to_le_bytes());
    }

    match state[0] & 3 {
        0 => blake256(&state),
        1 => groestl256(&state),
        2 => jh256(&state),
        _ => skein256(&state),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::job::encode_hex;

    const TEST_INPUT_0: [u8; 76] = [
        0x03, 0x05, 0xA0, 0xDB, 0xD6, 0xBF, 0x05, 0xCF, 0x16, 0xE5, 0x03, 0xF3, 0xA6, 0x6F, 0x78,
        0x00, 0x7C, 0xBF, 0x34, 0x14, 0x43, 0x32, 0xEC, 0xBF, 0xC2, 0x2E, 0xD9, 0x5C, 0x87, 0x00,
        0x38, 0x3B, 0x30, 0x9A, 0xCE, 0x19, 0x23, 0xA0, 0x96, 0x4B, 0x00, 0x00, 0x00, 0x08, 0xBA,
        0x93, 0x9A, 0x62, 0x72, 0x4C, 0x0D, 0x75, 0x81, 0xFC, 0xE5, 0x76, 0x1E, 0x9D, 0x8A, 0x0E,
        0x6A, 0x1C, 0x3F, 0x92, 0x4F, 0xDD, 0x84, 0x93, 0xD1, 0x11, 0x56, 0x49, 0xC0, 0x5E, 0xB6,
        0x01,
    ];

    #[test]
    fn matches_official_monero_cryptonight_vectors() {
        assert_eq!(
            encode_hex(&cryptonight_hash(&TEST_INPUT_0, AlgorithmId::Cn0)),
            "1a3ffbee909b420d91f7be6e5fb56db71b3110d886011e877ee5786afd080100"
        );
        assert_eq!(
            encode_hex(&cryptonight_hash(&TEST_INPUT_0, AlgorithmId::Cn1)),
            "f22d3d6203d2a08b41d9027278d8bcc983acada9b68e52e3c689692a50e921d9"
        );
        assert_eq!(
            encode_hex(&cryptonight_hash(&TEST_INPUT_0, AlgorithmId::Cn2)),
            "97378282cf10e7ad033f7b8074c40e14d06e7f609dddda787680b58c05f43d21"
        );
        assert_eq!(
            encode_hex(&cryptonight_hash(&TEST_INPUT_0, AlgorithmId::CnLite1)),
            "6d8cdc444e9bbbfd68fc43fcd4855b228c8a1bd91d9d00285bec02b7ca2d6741"
        );
        assert_eq!(
            encode_hex(&cryptonight_hash(&TEST_INPUT_0, AlgorithmId::CnPico0)),
            "08f421d7833117300eda66e98f4a2569093df300500173944efc401e9a4a17af"
        );
    }
}
