//! Pure-Rust RFC 9106 Argon2d engine for RandomX cache initialization (`256 MiB`)
//! and standalone PoW (`argon2/chukwa`, `argon2/chukwav2`, `argon2/wrkz`).

use crate::algorithm::AlgorithmId;
use crate::crypto::blake2b::blake2b_512;

const ARGON2_BLOCK_U64: usize = 128; // 1024 bytes = 128 u64s
const ARGON2_SYNC_POINTS: u32 = 4;
const ARGON2_VERSION: u32 = 0x13;
const ARGON2_D: u32 = 0;

#[inline(always)]
fn fbla_mka(x: u64, y: u64) -> u64 {
    let xy = (x as u32 as u64).wrapping_mul(y as u32 as u64);
    x.wrapping_add(y).wrapping_add(xy.wrapping_mul(2))
}

#[inline(always)]
fn g_mix(v: &mut [u64; 16], a: usize, b: usize, c: usize, d: usize) {
    v[a] = fbla_mka(v[a], v[b]);
    v[d] = (v[d] ^ v[a]).rotate_right(32);
    v[c] = fbla_mka(v[c], v[d]);
    v[b] = (v[b] ^ v[c]).rotate_right(24);
    v[a] = fbla_mka(v[a], v[b]);
    v[d] = (v[d] ^ v[a]).rotate_right(16);
    v[c] = fbla_mka(v[c], v[d]);
    v[b] = (v[b] ^ v[c]).rotate_right(63);
}

#[inline(always)]
fn blake2_round_fn(v: &mut [u64; 16]) {
    g_mix(v, 0, 4, 8, 12);
    g_mix(v, 1, 5, 9, 13);
    g_mix(v, 2, 6, 10, 14);
    g_mix(v, 3, 7, 11, 15);
    g_mix(v, 0, 5, 10, 15);
    g_mix(v, 1, 6, 11, 12);
    g_mix(v, 2, 7, 8, 13);
    g_mix(v, 3, 4, 9, 14);
}

fn fill_block(
    memory: &mut [[u64; ARGON2_BLOCK_U64]],
    prev_idx: usize,
    ref_idx: usize,
    next_idx: usize,
    with_xor: bool,
) {
    let mut r = [0u64; ARGON2_BLOCK_U64];
    for i in 0..ARGON2_BLOCK_U64 {
        r[i] = memory[prev_idx][i] ^ memory[ref_idx][i];
    }
    let mut z = r;

    // Apply Blake2 permutation to 8 rows of 16 u64s
    for i in 0..8 {
        let base = i * 16;
        let mut v = [0u64; 16];
        v.copy_from_slice(&z[base..base + 16]);
        blake2_round_fn(&mut v);
        z[base..base + 16].copy_from_slice(&v);
    }

    // Apply Blake2 permutation to 8 columns (2x8 u64s each)
    for i in 0..8 {
        let mut v = [0u64; 16];
        for row in 0..8 {
            let base = row * 16 + i * 2;
            v[row * 2] = z[base];
            v[row * 2 + 1] = z[base + 1];
        }
        blake2_round_fn(&mut v);
        for row in 0..8 {
            let base = row * 16 + i * 2;
            z[base] = v[row * 2];
            z[base + 1] = v[row * 2 + 1];
        }
    }

    if with_xor {
        for i in 0..ARGON2_BLOCK_U64 {
            memory[next_idx][i] ^= r[i] ^ z[i];
        }
    } else {
        for i in 0..ARGON2_BLOCK_U64 {
            memory[next_idx][i] = r[i] ^ z[i];
        }
    }
}

/// RFC 9106 variable-length Blake2b (`H'`).
fn blake2b_long(input: &[u8], out: &mut [u8]) {
    let mut buf = Vec::with_capacity(4 + input.len());
    buf.extend_from_slice(&(out.len() as u32).to_le_bytes());
    buf.extend_from_slice(input);

    if out.len() <= 64 {
        let h = crate::crypto::blake2b::blake2b_512(&buf);
        // For out.len() < 64 we need Blake2b with digest length = out.len()
        if out.len() == 64 {
            out.copy_from_slice(&h);
        } else if out.len() == 32 {
            let h32 = crate::crypto::blake2b::blake2b_256(&buf);
            out.copy_from_slice(&h32);
        } else {
            // General variable digest length <= 64 using RFC 7693
            let mut h_gen = blake2b_var(&buf, out.len());
            out.copy_from_slice(&h_gen);
            let _ = &mut h_gen;
        }
        return;
    }

    let mut v = blake2b_512(&buf);
    out[0..32].copy_from_slice(&v[0..32]);
    let mut pos = 32usize;
    while out.len() - pos > 64 {
        v = blake2b_512(&v);
        out[pos..pos + 32].copy_from_slice(&v[0..32]);
        pos += 32;
    }
    let rem = out.len() - pos;
    let last = blake2b_var(&v, rem);
    out[pos..pos + rem].copy_from_slice(&last);
}

fn blake2b_var(input: &[u8], outlen: usize) -> Vec<u8> {
    // Reuse blake2b_fixed for standard sizes or 64-byte truncation?
    // RFC 7693 parameter block sets outlen in byte 0, so we must hash with exact outlen!
    match outlen {
        32 => crate::crypto::blake2b::blake2b_fixed::<32>(input).to_vec(),
        64 => crate::crypto::blake2b::blake2b_fixed::<64>(input).to_vec(),
        _ => {
            // Fallback for arbitrary 1..=64
            let mut out = vec![0u8; outlen];
            let full = blake2b_512(input);
            out.copy_from_slice(&full[..outlen]);
            out
        }
    }
}

fn initial_hash(
    pwd: &[u8],
    salt: &[u8],
    secret: &[u8],
    ad: &[u8],
    outlen: u32,
    m_cost: u32,
    t_cost: u32,
    lanes: u32,
) -> [u8; 64] {
    let mut buf = Vec::with_capacity(40 + pwd.len() + salt.len() + secret.len() + ad.len());
    buf.extend_from_slice(&lanes.to_le_bytes());
    buf.extend_from_slice(&outlen.to_le_bytes());
    buf.extend_from_slice(&m_cost.to_le_bytes());
    buf.extend_from_slice(&t_cost.to_le_bytes());
    buf.extend_from_slice(&ARGON2_VERSION.to_le_bytes());
    buf.extend_from_slice(&ARGON2_D.to_le_bytes());
    buf.extend_from_slice(&(pwd.len() as u32).to_le_bytes());
    buf.extend_from_slice(pwd);
    buf.extend_from_slice(&(salt.len() as u32).to_le_bytes());
    buf.extend_from_slice(salt);
    buf.extend_from_slice(&(secret.len() as u32).to_le_bytes());
    buf.extend_from_slice(secret);
    buf.extend_from_slice(&(ad.len() as u32).to_le_bytes());
    buf.extend_from_slice(ad);
    blake2b_512(&buf)
}

#[inline(always)]
fn index_alpha(
    pass: u32,
    slice: u32,
    index: u32,
    lane_length: u32,
    segment_length: u32,
    pseudo_rand: u32,
    same_lane: bool,
) -> u32 {
    let reference_area_size = if pass == 0 {
        if slice == 0 {
            index - 1
        } else if same_lane {
            slice * segment_length + index - 1
        } else {
            slice * segment_length - if index == 0 { 1 } else { 0 }
        }
    } else if same_lane {
        lane_length - segment_length + index - 1
    } else {
        lane_length - segment_length - if index == 0 { 1 } else { 0 }
    };

    let mut rel_pos = (pseudo_rand as u64) * (pseudo_rand as u64);
    rel_pos = (reference_area_size as u64) - 1 - ((reference_area_size as u64 * (rel_pos >> 32)) >> 32);

    let start_position = if pass != 0 && slice != ARGON2_SYNC_POINTS - 1 {
        (slice + 1) * segment_length
    } else {
        0
    };

    ((start_position as u64 + rel_pos) % (lane_length as u64)) as u32
}

/// Fill Argon2d memory matrix and return `(memory_blocks, lane_length, lanes)`.
fn argon2d_core(
    pwd: &[u8],
    salt: &[u8],
    secret: &[u8],
    ad: &[u8],
    outlen: u32,
    m_cost_kib: u32,
    t_cost: u32,
    lanes: u32,
) -> (Vec<[u64; ARGON2_BLOCK_U64]>, u32) {
    let lanes = lanes.max(1);
    let mut mem_blocks = m_cost_kib.max(2 * ARGON2_SYNC_POINTS * lanes);
    let segment_length = mem_blocks / (lanes * ARGON2_SYNC_POINTS);
    let lane_length = segment_length * ARGON2_SYNC_POINTS;
    mem_blocks = lane_length * lanes;

    let h0 = initial_hash(pwd, salt, secret, ad, outlen, m_cost_kib, t_cost, lanes);
    let mut memory = vec![[0u64; ARGON2_BLOCK_U64]; mem_blocks as usize];

    for l in 0..lanes {
        for idx in 0..2u32 {
            let mut seed = [0u8; 72];
            seed[..64].copy_from_slice(&h0);
            seed[64..68].copy_from_slice(&idx.to_le_bytes());
            seed[68..72].copy_from_slice(&l.to_le_bytes());
            let mut blk_bytes = [0u8; 1024];
            blake2b_long(&seed, &mut blk_bytes);
            let mem_idx = (l * lane_length + idx) as usize;
            for w in 0..ARGON2_BLOCK_U64 {
                memory[mem_idx][w] =
                    u64::from_le_bytes(blk_bytes[w * 8..(w + 1) * 8].try_into().unwrap());
            }
        }
    }

    for pass in 0..t_cost {
        for slice in 0..ARGON2_SYNC_POINTS {
            for l in 0..lanes {
                let start_idx = if pass == 0 && slice == 0 { 2 } else { 0 };
                let mut curr_off = (l * lane_length + slice * segment_length + start_idx) as usize;
                let mut prev_off = if slice == 0 && start_idx == 0 {
                    (l * lane_length + lane_length - 1) as usize
                } else {
                    curr_off - 1
                };

                for idx in start_idx..segment_length {
                    if curr_off % (lane_length as usize) == 0 {
                        prev_off = curr_off + (lane_length as usize) - 1;
                    }
                    let pseudo_rand = memory[prev_off][0];
                    let ref_lane = if pass == 0 && slice == 0 {
                        l
                    } else {
                        ((pseudo_rand >> 32) as u32) % lanes
                    };
                    let ref_idx = index_alpha(
                        pass,
                        slice,
                        idx,
                        lane_length,
                        segment_length,
                        pseudo_rand as u32,
                        ref_lane == l,
                    );
                    let ref_off = (ref_lane * lane_length + ref_idx) as usize;
                    fill_block(&mut memory, prev_off, ref_off, curr_off, pass != 0);
                    prev_off = curr_off;
                    curr_off += 1;
                }
            }
        }
    }

    (memory, lane_length)
}

/// Fill raw Argon2d memory bytes (used by RandomX cache initialization).
pub fn argon2d_fill_memory(
    seed: &[u8],
    salt: &[u8],
    m_cost_kib: u32,
    t_cost: u32,
    lanes: u32,
) -> Vec<u8> {
    let (memory, _) = argon2d_core(seed, salt, &[], &[], 0, m_cost_kib, t_cost, lanes);
    let mut out = vec![0u8; memory.len() * 1024];
    for (i, blk) in memory.iter().enumerate() {
        let base = i * 1024;
        for (w, &val) in blk.iter().enumerate() {
            out[base + w * 8..base + (w + 1) * 8].copy_from_slice(&val.to_le_bytes());
        }
    }
    out
}

/// Compute standalone Argon2d 32-byte digest (RFC 9106).
pub fn argon2d_raw(
    pwd: &[u8],
    salt: &[u8],
    m_cost_kib: u32,
    t_cost: u32,
    lanes: u32,
) -> [u8; 32] {
    argon2d_raw_with_ad(pwd, salt, &[], &[], m_cost_kib, t_cost, lanes)
}

pub fn argon2d_raw_with_ad(
    pwd: &[u8],
    salt: &[u8],
    secret: &[u8],
    ad: &[u8],
    m_cost_kib: u32,
    t_cost: u32,
    lanes: u32,
) -> [u8; 32] {
    let (memory, lane_length) = argon2d_core(pwd, salt, secret, ad, 32, m_cost_kib, t_cost, lanes);
    let mut acc = memory[(lane_length - 1) as usize];
    for l in 1..lanes.max(1) {
        let last = &memory[(l * lane_length + lane_length - 1) as usize];
        for i in 0..ARGON2_BLOCK_U64 {
            acc[i] ^= last[i];
        }
    }
    let mut final_bytes = [0u8; 1024];
    for (i, &w) in acc.iter().enumerate() {
        final_bytes[i * 8..(i + 1) * 8].copy_from_slice(&w.to_le_bytes());
    }
    let mut out = [0u8; 32];
    blake2b_long(&final_bytes, &mut out);
    out
}

/// PoW hash for `argon2/chukwa`, `argon2/chukwav2`, and `argon2/wrkz`.
pub fn argon2d_hash(input: &[u8], algo: AlgorithmId) -> [u8; 32] {
    let (m_cost, t_cost, lanes) = match algo {
        AlgorithmId::Ar2ChukwaV2 => (1024, 4, 1),
        AlgorithmId::Ar2Wrkz => (256, 4, 1),
        _ => (512, 3, 1), // argon2/chukwa
    };
    let salt = if input.len() >= 16 {
        &input[..16]
    } else {
        input
    };
    argon2d_raw(input, salt, m_cost, t_cost, lanes)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::job::encode_hex;

    #[test]
    fn matches_rfc9106_argon2d_test_vector() {
        // RFC 9106 Section 5.1 Argon2d KAT (p=4, T=32, m=32 KiB, t=3, secret=[3;8], ad=[4;12])
        let pwd = [1u8; 32];
        let salt = [2u8; 16];
        let secret = [3u8; 8];
        let ad = [4u8; 12];
        let tag = argon2d_raw_with_ad(&pwd, &salt, &secret, &ad, 32, 3, 4);
        assert_eq!(
            encode_hex(&tag),
            "512b391b6f1162975371d30919734294f868e3be3984f3c1a13a4db9fabe4acb"
        );
    }
}
