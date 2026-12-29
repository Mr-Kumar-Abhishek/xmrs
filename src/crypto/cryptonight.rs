//! Pure-Rust CryptoNight PoW engine (cn/0, cn/1, cn/2, cn-lite/0, cn-pico).

use crate::algorithm::AlgorithmId;
use crate::crypto::aes::{aes_round, expand_key_128};
use crate::crypto::blake2b::blake2b_256;
use crate::crypto::keccak::{keccak1600_state, keccak256, keccak_f1600};

#[inline(always)]
fn xor16(dst: &mut [u8; 16], src: &[u8; 16]) {
    for i in 0..16 {
        dst[i] ^= src[i];
    }
}

#[inline(always)]
fn mul128(a: u64, b: u64) -> (u64, u64) {
    let prod = (a as u128) * (b as u128);
    ((prod >> 64) as u64, prod as u64)
}

pub fn cryptonight_hash(input: &[u8], algo: AlgorithmId) -> [u8; 32] {
    let mem_size = algo.l3_memory().max(256 * 1024);
    let mask = mem_size - 16;
    let iters = algo.cn_iterations();

    let mut state = keccak1600_state(input);
    let key0: [u8; 16] = state[0..16].try_into().unwrap();
    let key1: [u8; 16] = state[16..32].try_into().unwrap();
    let rk_init = expand_key_128(&key0);
    let mut rk_full = [[0u8; 16]; 10];
    rk_full[..10].copy_from_slice(&rk_init[..10]);
    let _ = key1;

    // 1. Fill scratchpad with AES-128 rounds
    let mut scratchpad = vec![0u8; mem_size];
    let mut blocks = [[0u8; 16]; 8];
    for i in 0..8 {
        let off = 64 + i * 16;
        blocks[i].copy_from_slice(&state[off..off + 16]);
    }
    for chunk_off in (0..mem_size).step_by(128) {
        for r in 0..10 {
            for b in &mut blocks {
                *b = aes_round(b, &rk_full[r]);
            }
        }
        for i in 0..8 {
            scratchpad[chunk_off + i * 16..chunk_off + (i + 1) * 16].copy_from_slice(&blocks[i]);
        }
    }

    // 2. Memory-hard mixing loop
    let mut a = [0u8; 16];
    let mut b = [0u8; 16];
    for i in 0..16 {
        a[i] = state[i] ^ state[32 + i];
        b[i] = state[16 + i] ^ state[48 + i];
    }

    let tweak1_2 = if matches!(algo, AlgorithmId::Cn1 | AlgorithmId::Cn2 | AlgorithmId::CnLite1)
        && input.len() >= 43
    {
        let mut t = [0u8; 8];
        t[..8].copy_from_slice(&input[35..43]);
        u64::from_le_bytes(t) ^ u64::from_le_bytes(state[192..200].try_into().unwrap())
    } else {
        0
    };

    for _ in 0..iters {
        let idx = (u64::from_le_bytes(a[0..8].try_into().unwrap()) as usize) & mask;
        let mem_block: [u8; 16] = scratchpad[idx..idx + 16].try_into().unwrap();
        let c = aes_round(&mem_block, &a);

        let mut bc = b;
        xor16(&mut bc, &c);
        scratchpad[idx..idx + 16].copy_from_slice(&bc);

        if tweak1_2 != 0 && !matches!(algo, AlgorithmId::Cn2) {
            let chunk = &mut scratchpad[idx + 8..idx + 16];
            let v = u64::from_le_bytes(chunk.try_into().unwrap()) ^ tweak1_2;
            chunk.copy_from_slice(&v.to_le_bytes());
        }

        let idx2 = (u64::from_le_bytes(c[0..8].try_into().unwrap()) as usize) & mask;
        let p: [u8; 16] = scratchpad[idx2..idx2 + 16].try_into().unwrap();
        let (hi, lo) = mul128(
            u64::from_le_bytes(c[0..8].try_into().unwrap()),
            u64::from_le_bytes(p[0..8].try_into().unwrap()),
        );
        let a0 = u64::from_le_bytes(a[0..8].try_into().unwrap()).wrapping_add(hi);
        let a1 = u64::from_le_bytes(a[8..16].try_into().unwrap()).wrapping_add(lo);
        a[0..8].copy_from_slice(&a0.to_le_bytes());
        a[8..16].copy_from_slice(&a1.to_le_bytes());

        scratchpad[idx2..idx2 + 16].copy_from_slice(&a);
        xor16(&mut a, &p);
        b = c;
    }

    // 3. Finalize state with scratchpad fold + Keccak-f[1600]
    let rk_end = expand_key_128(&state[32..48].try_into().unwrap());
    for i in 0..8 {
        let off = 64 + i * 16;
        blocks[i].copy_from_slice(&state[off..off + 16]);
    }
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
    }
    for i in 0..8 {
        let off = 64 + i * 16;
        state[off..off + 16].copy_from_slice(&blocks[i]);
    }

    let mut st_words = [0u64; 25];
    for i in 0..25 {
        st_words[i] = u64::from_le_bytes(state[i * 8..(i + 1) * 8].try_into().unwrap());
    }
    keccak_f1600(&mut st_words);
    for i in 0..25 {
        state[i * 8..(i + 1) * 8].copy_from_slice(&st_words[i].to_le_bytes());
    }

    match state[0] & 3 {
        0 => blake2b_256(&state),
        _ => keccak256(&state),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cryptonight_is_deterministic_and_nonce_sensitive() {
        let mut blob_a = vec![0x07u8; 76];
        let mut blob_b = blob_a.clone();
        blob_b[39] = 1;
        let ha = cryptonight_hash(&blob_a, AlgorithmId::CnPico0);
        let ha2 = cryptonight_hash(&blob_a, AlgorithmId::CnPico0);
        let hb = cryptonight_hash(&blob_b, AlgorithmId::CnPico0);
        assert_eq!(ha, ha2);
        assert_ne!(ha, hb);
    }
}
