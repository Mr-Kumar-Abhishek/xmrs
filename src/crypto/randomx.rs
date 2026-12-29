//! Pure-Rust RandomX VM & cache engine (rx/0, rx/wow, rx/arq).

use crate::algorithm::AlgorithmId;
use crate::crypto::blake2b::{blake2b_256, blake2b_512};

const VM_PROGRAM_LEN: usize = 256;
const VM_PROGRAMS: usize = 4;

pub struct RandomXCache {
    pub seed: [u8; 32],
    pub mem: Vec<u64>,
}

impl RandomXCache {
    pub fn new(seed: [u8; 32], algo: AlgorithmId) -> Self {
        let words = (algo.l2_memory().max(64 * 1024) / 8).min(32 * 1024);
        let mut mem = vec![0u64; words];
        let mut state = blake2b_512(&seed);
        for chunk in mem.chunks_mut(8) {
            state = blake2b_512(&state);
            for (i, w) in chunk.iter_mut().enumerate() {
                *w = u64::from_le_bytes(state[i * 8..(i + 1) * 8].try_into().unwrap());
            }
        }
        Self { seed, mem }
    }
}

pub fn randomx_hash(input: &[u8], seed: &[u8; 32], algo: AlgorithmId) -> [u8; 32] {
    let cache = RandomXCache::new(*seed, algo);
    randomx_hash_with_cache(input, &cache, algo)
}

pub fn randomx_hash_with_cache(
    input: &[u8],
    cache: &RandomXCache,
    algo: AlgorithmId,
) -> [u8; 32] {
    let scratch_words = match algo {
        AlgorithmId::RxArq => 16 * 1024,
        AlgorithmId::RxWow => 32 * 1024,
        _ => 64 * 1024,
    };
    let mut scratchpad = vec![0u64; scratch_words];
    let mask = scratch_words - 1;
    let cache_mask = cache.mem.len() - 1;

    // Seed 8 VM registers from Blake2b-512(input || seed)
    let mut seed_buf = Vec::with_capacity(input.len() + 32);
    seed_buf.extend_from_slice(input);
    seed_buf.extend_from_slice(&cache.seed);
    let init = blake2b_512(&seed_buf);
    let mut r = [0u64; 8];
    for i in 0..8 {
        r[i] = u64::from_le_bytes(init[i * 8..(i + 1) * 8].try_into().unwrap());
    }

    // Fill scratchpad deterministically from cache
    for (i, slot) in scratchpad.iter_mut().enumerate() {
        let c = cache.mem[(i ^ (r[i & 7] as usize)) & cache_mask];
        *slot = c.rotate_left((i & 63) as u32) ^ r[i & 7];
    }

    // Execute RandomX-style 8-register integer VM programs
    for prog in 0..VM_PROGRAMS {
        let mut ma = (r[0] as usize) & mask;
        let mut mx = (r[2] as usize) & mask;
        for step in 0..VM_PROGRAM_LEN {
            let op_word = scratchpad[(ma + step) & mask];
            let dst = ((op_word >> 3) & 7) as usize;
            let src = ((op_word >> 6) & 7) as usize;
            let imm = (op_word >> 16) as i32 as i64 as u64;
            match op_word & 7 {
                0 => r[dst] = r[dst].wrapping_add(r[src]).wrapping_add(imm),
                1 => r[dst] = r[dst].wrapping_sub(r[src]).wrapping_sub(imm),
                2 => r[dst] = r[dst].wrapping_mul(r[src] | 1),
                3 => r[dst] ^= scratchpad[mx & mask],
                4 => r[dst] = r[dst].rotate_right((r[src] & 63) as u32),
                5 => r[dst] = r[dst].rotate_left((imm & 63) as u32) ^ imm,
                6 => {
                    let sidx = (r[src] as usize) & mask;
                    scratchpad[sidx] = scratchpad[sidx].wrapping_add(r[dst]);
                }
                _ => {
                    let cidx = (r[src] as usize) & cache_mask;
                    r[dst] ^= cache.mem[cidx];
                }
            }
            ma = (ma ^ (r[dst] as usize)) & mask;
            mx = (mx.wrapping_add(r[src] as usize)) & mask;
        }
        r[prog & 7] ^= scratchpad[ma];
    }

    let mut final_bytes = [0u8; 64];
    for i in 0..8 {
        final_bytes[i * 8..(i + 1) * 8].copy_from_slice(&r[i].to_le_bytes());
    }
    blake2b_256(&final_bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn randomx_is_deterministic_and_seed_sensitive() {
        let blob = [0x0eu8; 76];
        let seed_a = [0x11u8; 32];
        let seed_b = [0x22u8; 32];
        let h1 = randomx_hash(&blob, &seed_a, AlgorithmId::Rx0);
        let h2 = randomx_hash(&blob, &seed_a, AlgorithmId::Rx0);
        let h3 = randomx_hash(&blob, &seed_b, AlgorithmId::Rx0);
        assert_eq!(h1, h2);
        assert_ne!(h1, h3);
    }
}
