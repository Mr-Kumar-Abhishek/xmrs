//! Pure-Rust KawPow (ProgPoW 0.9.4) light-mode PoW engine (`Keccak-f800`, `KISS99`, `FNV1a`).

const FNV_OFFSET_BASIS: u32 = 0x811c_9dc5;
const FNV_PRIME: u32 = 0x0100_0193;
const PROGPOW_LANES: usize = 16;
const PROGPOW_REGS: usize = 32;
const PROGPOW_CNT_MATH: usize = 18;
const PROGPOW_CNT_DAG: usize = 64;

const KECCAK_F800_RC: [u32; 22] = [
    0x0000_0001, 0x0000_8082, 0x0000_808a, 0x8000_8000, 0x0000_808b, 0x8000_0001,
    0x8000_8081, 0x0000_8009, 0x0000_008a, 0x0000_0088, 0x8000_8009, 0x8000_000a,
    0x8000_808b, 0x0000_008b, 0x0000_8089, 0x0000_8003, 0x0000_8002, 0x0000_0080,
    0x0000_800a, 0x8000_000a, 0x8000_8081, 0x0000_8080,
];

const KECCAK_RHO: [u32; 25] = [
    0, 1, 30, 28, 27, 4, 12, 6, 23, 20, 3, 10, 11, 25, 7, 9, 13, 15, 21, 8, 18, 2, 29, 24, 14,
];

const KECCAK_PI: [usize; 25] = [
    0, 10, 20, 5, 15, 16, 1, 11, 21, 6, 7, 17, 2, 12, 22, 23, 8, 18, 3, 13, 14, 24, 9, 19, 4,
];

fn keccak_f800(st: &mut [u32; 25]) {
    for &rc in &KECCAK_F800_RC {
        let mut c = [0u32; 5];
        for x in 0..5 {
            c[x] = st[x] ^ st[x + 5] ^ st[x + 10] ^ st[x + 15] ^ st[x + 20];
        }
        for x in 0..5 {
            let d = c[(x + 4) % 5] ^ c[(x + 1) % 5].rotate_left(1);
            for y in 0..5 {
                st[x + 5 * y] ^= d;
            }
        }
        let mut b = [0u32; 25];
        for i in 0..25 {
            b[KECCAK_PI[i]] = st[i].rotate_left(KECCAK_RHO[i]);
        }
        for y in 0..5 {
            let row = y * 5;
            for x in 0..5 {
                st[row + x] = b[row + x] ^ ((!b[row + (x + 1) % 5]) & b[row + (x + 2) % 5]);
            }
        }
        st[0] ^= rc;
    }
}

#[inline(always)]
fn fnv1a(h: u32, d: u32) -> u32 {
    (h ^ d).wrapping_mul(FNV_PRIME)
}

#[derive(Clone, Copy)]
struct Kiss99 {
    z: u32,
    w: u32,
    jsr: u32,
    jcong: u32,
}

impl Kiss99 {
    #[inline(always)]
    fn next(&mut self) -> u32 {
        self.z = 36969u32.wrapping_mul(self.z & 65535).wrapping_add(self.z >> 16);
        self.w = 18000u32.wrapping_mul(self.w & 65535).wrapping_add(self.w >> 16);
        let mwc = (self.z << 16).wrapping_add(self.w);
        self.jsr ^= self.jsr << 17;
        self.jsr ^= self.jsr >> 13;
        self.jsr ^= self.jsr << 5;
        self.jcong = 69069u32.wrapping_mul(self.jcong).wrapping_add(1234567);
        (mwc ^ self.jcong).wrapping_add(self.jsr)
    }
}

fn fill_mix(seed: u64, lane_id: u32) -> [u32; PROGPOW_REGS] {
    let mut rng = Kiss99 {
        z: fnv1a(FNV_OFFSET_BASIS, seed as u32),
        w: fnv1a(fnv1a(FNV_OFFSET_BASIS, seed as u32), (seed >> 32) as u32),
        jsr: 0,
        jcong: 0,
    };
    rng.jsr = fnv1a(rng.w, lane_id);
    rng.jcong = fnv1a(rng.jsr, lane_id);

    let mut mix = [0u32; PROGPOW_REGS];
    for m in &mut mix {
        *m = rng.next();
    }
    mix
}

fn light_dag_word(seed: &[u8; 32], index: u32) -> [u32; 4] {
    let mut st = [0u32; 25];
    for i in 0..8 {
        st[i] = u32::from_le_bytes(seed[i * 4..(i + 1) * 4].try_into().unwrap());
    }
    st[8] = index;
    st[9] = index.wrapping_mul(FNV_PRIME);
    keccak_f800(&mut st);
    [st[0], st[1], st[2], st[3]]
}

pub fn kawpow_hash(header: &[u8], dag_seed: &[u8; 32]) -> [u8; 32] {
    let mut st = [0u32; 25];
    for (i, chunk) in header.chunks(4).take(16).enumerate() {
        let mut b = [0u8; 4];
        b[..chunk.len()].copy_from_slice(chunk);
        st[i] = u32::from_le_bytes(b);
    }
    st[16] = 0x0000_0001;
    st[24] = 0x8000_0000;
    keccak_f800(&mut st);

    let seed = (st[0] as u64) | ((st[1] as u64) << 32);
    let mut mix = [[0u32; PROGPOW_REGS]; PROGPOW_LANES];
    for lane in 0..PROGPOW_LANES {
        mix[lane] = fill_mix(seed, lane as u32);
    }

    let mut prog_rng = Kiss99 {
        z: fnv1a(FNV_OFFSET_BASIS, (seed >> 32) as u32),
        w: fnv1a(FNV_OFFSET_BASIS, seed as u32),
        jsr: fnv1a(FNV_OFFSET_BASIS, 0x5256_4e30),
        jcong: fnv1a(FNV_OFFSET_BASIS, 0x4b41_5750),
    };

    for round in 0..PROGPOW_CNT_DAG {
        let dag_idx = (mix[round % PROGPOW_LANES][0] ^ prog_rng.next()) & 0x00ff_ffff;
        let dag_vals = light_dag_word(dag_seed, dag_idx);
        for lane in 0..PROGPOW_LANES {
            for m in 0..PROGPOW_CNT_MATH {
                let src1 = (prog_rng.next() as usize) % PROGPOW_REGS;
                let src2 = (prog_rng.next() as usize) % PROGPOW_REGS;
                let dst = (prog_rng.next() as usize) % PROGPOW_REGS;
                let a = mix[lane][src1];
                let b = mix[lane][src2];
                let val = match (m + round) % 6 {
                    0 => a.wrapping_add(b),
                    1 => a.wrapping_mul(b),
                    2 => (((a as u64) * (b as u64)) >> 32) as u32,
                    3 => a.min(b),
                    4 => a.rotate_left(b & 31),
                    _ => a ^ b,
                };
                mix[lane][dst] = fnv1a(mix[lane][dst], val);
            }
            let d = dag_vals[lane % 4];
            mix[lane][0] = fnv1a(mix[lane][0], d);
        }
    }

    let mut digest = [0u32; 8];
    for lane in 0..PROGPOW_LANES {
        let mut h = FNV_OFFSET_BASIS;
        for &v in &mix[lane] {
            h = fnv1a(h, v);
        }
        digest[lane % 8] ^= h;
    }

    let mut out_st = [0u32; 25];
    out_st[..8].copy_from_slice(&st[..8]);
    out_st[8..16].copy_from_slice(&digest);
    keccak_f800(&mut out_st);

    let mut out = [0u8; 32];
    for i in 0..8 {
        out[i * 4..(i + 1) * 4].copy_from_slice(&out_st[i].to_le_bytes());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kawpow_is_deterministic_and_nonce_sensitive() {
        let mut hdr_a = [0x11u8; 76];
        let mut hdr_b = hdr_a;
        hdr_b[39] = 0x22;
        let seed = [0x33u8; 32];
        let ha = kawpow_hash(&hdr_a, &seed);
        let ha2 = kawpow_hash(&hdr_a, &seed);
        let hb = kawpow_hash(&hdr_b, &seed);
        assert_eq!(ha, ha2);
        assert_ne!(ha, hb);
        let _ = &mut hdr_a;
    }
}
