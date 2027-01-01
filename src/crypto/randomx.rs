//! Pure-Rust RandomX VM & cache engine (`rx/0`, `rx/wow`, `rx/arq`)
//! implementing RFC 9106 Argon2d cache, SuperscalarHash, AesGenerator1R/4R,
//! AesHash1R4, and the full 256-instruction RandomX integer/FP VM.

use crate::algorithm::AlgorithmId;
use crate::crypto::aes::{aes_round, aes_round_dec};
use crate::crypto::argon2::argon2d_fill_memory;
use crate::crypto::blake2b::{blake2b_256, blake2b_512};
use crate::crypto::superscalar::{
    generate_superscalar, init_dataset_item, is_zero_or_power_of_2, randomx_reciprocal,
    Blake2Generator, SuperscalarProgram,
};

const ARGON_MEMORY_KIB: u32 = 262_144; // 256 MiB
const CACHE_ACCESSES: usize = 8;
const SUPERSCALAR_LATENCY: usize = 170;
const DATASET_BASE_SIZE: u64 = 2_147_483_648;
const DATASET_EXTRA_SIZE: u64 = 33_554_368;
const DATASET_ITEM_SIZE: u64 = 64;
const CACHE_LINE_ALIGN_MASK: u64 = (DATASET_BASE_SIZE - 1) & !(DATASET_ITEM_SIZE - 1);
const DATASET_EXTRA_ITEMS: u64 = DATASET_EXTRA_SIZE / DATASET_ITEM_SIZE;
const CONDITION_MASK: u64 = ((1u64 << 8) - 1) << 8;
const DYNAMIC_MANTISSA_MASK: u64 = (1u64 << 56) - 1;
const STORE_L3_CONDITION: u8 = 14;

#[inline(always)]
const fn u32x4(a: u32, b: u32, c: u32, d: u32) -> [u8; 16] {
    let db = d.to_le_bytes();
    let cb = c.to_le_bytes();
    let bb = b.to_le_bytes();
    let ab = a.to_le_bytes();
    [
        db[0], db[1], db[2], db[3], cb[0], cb[1], cb[2], cb[3], bb[0], bb[1], bb[2], bb[3],
        ab[0], ab[1], ab[2], ab[3],
    ]
}

const AES_HASH_1R_STATE: [[u8; 16]; 4] = [
    u32x4(0xd798_3aad, 0xcc82_db47, 0x9fa8_56de, 0x92b5_2c0d),
    u32x4(0xace7_8057, 0xf59e_125a, 0x15c7_b798, 0x338d_996e),
    u32x4(0xe8a0_7ce4, 0x5079_506b, 0xae62_c7d0, 0x6a77_0017),
    u32x4(0x7e99_4948, 0x79a1_0005, 0x07ad_828d, 0x630a_240c),
];

const AES_HASH_1R_XKEY: [[u8; 16]; 2] = [
    u32x4(0x0689_0201, 0x90dc_56bf, 0x8b24_949f, 0xf6fa_8389),
    u32x4(0xed18_f99b, 0xee10_43c6, 0x51f4_e03c, 0x61b2_63d1),
];

const AES_GEN_1R_KEY: [[u8; 16]; 4] = [
    u32x4(0xb4f4_4917, 0xdbb5_552b, 0x6271_6609, 0x6dac_a553),
    u32x4(0x0da1_dc4e, 0x1725_d378, 0x846a_710d, 0x6d7c_af07),
    u32x4(0x3e20_e345, 0xf4c0_794f, 0x9f94_7ec6, 0x3f12_62f1),
    u32x4(0x4916_9154, 0x1631_4c88, 0xb1ba_317c, 0x6aef_8135),
];

const AES_GEN_4R_KEY_DEFAULT: [[u8; 16]; 8] = [
    u32x4(0x99e5_d23f, 0x2f54_6d2b, 0xd183_3ddb, 0x6421_aadd),
    u32x4(0xa5df_cde5, 0x06f7_9d53, 0xb691_3f55, 0xb20e_3450),
    u32x4(0x171c_02bf, 0x0aa4_679f, 0x515e_7baf, 0x5c3e_d904),
    u32x4(0xd8de_d291, 0xcd67_3785, 0xe78f_5d08, 0x8562_3763),
    u32x4(0x229e_ffb4, 0x3d51_8b6d, 0xe3d6_a7a6, 0xb582_6f73),
    u32x4(0xb272_b7d2, 0xe902_4d4e, 0x9c10_b3d9, 0xc756_6bf3),
    u32x4(0xf63b_efa7, 0x2ba9_660a, 0xf765_a38b, 0xf273_c9e7),
    u32x4(0xc0b0_762d, 0x0c06_d1fd, 0x9158_39de, 0x7a7c_d609),
];

const AES_GEN_4R_KEY_WOW: [[u8; 16]; 8] = [
    u32x4(0xcf35_9e95, 0x141f_82b7, 0x7ffb_e4a6, 0xf890_465d),
    u32x4(0x6741_ffdc, 0xbd5c_5ac3, 0xfee8_278a, 0x6a55_c450),
    u32x4(0x3d32_4aac, 0xa727_9ad2, 0xd524_fde4, 0x114c_47a4),
    u32x4(0x76f6_db08, 0x42d3_dbd9, 0x99a9_aeff, 0x810c_3a2a),
    u32x4(0xcf35_9e95, 0x141f_82b7, 0x7ffb_e4a6, 0xf890_465d),
    u32x4(0x6741_ffdc, 0xbd5c_5ac3, 0xfee8_278a, 0x6a55_c450),
    u32x4(0x3d32_4aac, 0xa727_9ad2, 0xd524_fde4, 0x114c_47a4),
    u32x4(0x76f6_db08, 0x42d3_dbd9, 0x99a9_aeff, 0x810c_3a2a),
];

#[derive(Clone)]
struct RxVariant {
    argon_salt: &'static [u8],
    argon_iters: u32,
    l1_size: usize,
    l2_size: usize,
    l3_size: usize,
    prog_size: usize,
    prog_iters: usize,
    prog_count: usize,
    fill4_keys: [[u8; 16]; 8],
    freqs: [u32; 30],
}

impl RxVariant {
    fn for_algo(algo: AlgorithmId) -> Self {
        let mut freqs = [
            16, 7, 16, 7, 16, 4, 4, 1, 4, 1, 8, 2, 15, 5, 8, 2, 4, 4, 16, 5, 16, 5, 6, 32, 4, 6,
            25, 1, 16, 0,
        ];
        match algo {
            AlgorithmId::RxWow => {
                freqs[0] = 25; // IADD_RS
                freqs[14] = 10; // IROR_R
                freqs[15] = 0; // IROL_R
                freqs[17] = 8; // FSWAP_R
                freqs[18] = 20; // FADD_R
                freqs[20] = 20; // FSUB_R
                freqs[23] = 20; // FMUL_R
                freqs[26] = 16; // CBRANCH
                Self {
                    argon_salt: b"RandomWOW\x01",
                    argon_iters: 3,
                    l1_size: 16_384,
                    l2_size: 131_072,
                    l3_size: 1_048_576,
                    prog_size: 256,
                    prog_iters: 1024,
                    prog_count: 16,
                    fill4_keys: AES_GEN_4R_KEY_WOW,
                    freqs,
                }
            }
            AlgorithmId::RxArq => Self {
                argon_salt: b"RandomARQ\x01",
                argon_iters: 1,
                l1_size: 16_384,
                l2_size: 131_072,
                l3_size: 262_144,
                prog_size: 256,
                prog_iters: 1024,
                prog_count: 4,
                fill4_keys: AES_GEN_4R_KEY_DEFAULT,
                freqs,
            },
            _ => Self {
                argon_salt: b"RandomX\x03",
                argon_iters: 3,
                l1_size: 16_384,
                l2_size: 262_144,
                l3_size: 2_097_152,
                prog_size: 256,
                prog_iters: 2048,
                prog_count: 8,
                fill4_keys: AES_GEN_4R_KEY_DEFAULT,
                freqs,
            },
        }
    }
}

pub struct RandomXCache {
    pub seed: Vec<u8>,
    pub mem: Vec<u8>,
    pub programs: Vec<SuperscalarProgram>,
}

impl RandomXCache {
    pub fn new(seed: &[u8], algo: AlgorithmId) -> Self {
        let cfg = RxVariant::for_algo(algo);
        let mem = argon2d_fill_memory(seed, cfg.argon_salt, ARGON_MEMORY_KIB, cfg.argon_iters, 1);
        let mut gen = Blake2Generator::new(seed, 0);
        let mut programs = Vec::with_capacity(CACHE_ACCESSES);
        for _ in 0..CACHE_ACCESSES {
            programs.push(generate_superscalar(&mut gen, SUPERSCALAR_LATENCY));
        }
        Self {
            seed: seed.to_vec(),
            mem,
            programs,
        }
    }
}

fn fill_aes_1rx4(state: &mut [u8; 64], out: &mut [u8]) {
    let mut s0: [u8; 16] = state[0..16].try_into().unwrap();
    let mut s1: [u8; 16] = state[16..32].try_into().unwrap();
    let mut s2: [u8; 16] = state[32..48].try_into().unwrap();
    let mut s3: [u8; 16] = state[48..64].try_into().unwrap();
    for chunk in out.chunks_exact_mut(64) {
        s0 = aes_round_dec(&s0, &AES_GEN_1R_KEY[0]);
        s1 = aes_round(&s1, &AES_GEN_1R_KEY[1]);
        s2 = aes_round_dec(&s2, &AES_GEN_1R_KEY[2]);
        s3 = aes_round(&s3, &AES_GEN_1R_KEY[3]);
        chunk[0..16].copy_from_slice(&s0);
        chunk[16..32].copy_from_slice(&s1);
        chunk[32..48].copy_from_slice(&s2);
        chunk[48..64].copy_from_slice(&s3);
    }
    state[0..16].copy_from_slice(&s0);
    state[16..32].copy_from_slice(&s1);
    state[32..48].copy_from_slice(&s2);
    state[48..64].copy_from_slice(&s3);
}

fn fill_aes_4rx4(state: &mut [u8; 64], keys: &[[u8; 16]; 8], out: &mut [u8]) {
    let mut s0: [u8; 16] = state[0..16].try_into().unwrap();
    let mut s1: [u8; 16] = state[16..32].try_into().unwrap();
    let mut s2: [u8; 16] = state[32..48].try_into().unwrap();
    let mut s3: [u8; 16] = state[48..64].try_into().unwrap();

    for (idx, chunk) in out.chunks_exact_mut(64).enumerate() {
        for r in 0..4 {
            s0 = aes_round_dec(&s0, &keys[r]);
            s1 = aes_round(&s1, &keys[r]);
            s2 = aes_round_dec(&s2, &keys[4 + r]);
            s3 = aes_round(&s3, &keys[4 + r]);
        }
        if idx < 2 {
            chunk[0..16].copy_from_slice(&s0);
            chunk[16..32].copy_from_slice(&s1);
            chunk[32..48].copy_from_slice(&s2);
            chunk[48..64].copy_from_slice(&s3);
        } else {
            // Mask instruction bytes (dst & 7, src & 7) per RandomX spec
            for i in 0..2 {
                let mut b0 = s0;
                let mut b1 = s1;
                let mut b2 = s2;
                let mut b3 = s3;
                let off = i * 8;
                b0[off + 1] &= 7;
                b0[off + 2] &= 7;
                b1[off + 1] &= 7;
                b1[off + 2] &= 7;
                b2[off + 1] &= 7;
                b2[off + 2] &= 7;
                b3[off + 1] &= 7;
                b3[off + 2] &= 7;
                chunk[off..off + 8].copy_from_slice(&b0[off..off + 8]);
                chunk[16 + off..16 + off + 8].copy_from_slice(&b1[off..off + 8]);
                chunk[32 + off..32 + off + 8].copy_from_slice(&b2[off..off + 8]);
                chunk[48 + off..48 + off + 8].copy_from_slice(&b3[off..off + 8]);
            }
        }
    }
    state[0..16].copy_from_slice(&s0);
    state[16..32].copy_from_slice(&s1);
    state[32..48].copy_from_slice(&s2);
    state[48..64].copy_from_slice(&s3);
}

fn hash_aes_1rx4(input: &[u8]) -> [u8; 64] {
    let mut s0 = AES_HASH_1R_STATE[0];
    let mut s1 = AES_HASH_1R_STATE[1];
    let mut s2 = AES_HASH_1R_STATE[2];
    let mut s3 = AES_HASH_1R_STATE[3];
    for chunk in input.chunks_exact(64) {
        s0 = aes_round(&s0, chunk[0..16].try_into().unwrap());
        s1 = aes_round_dec(&s1, chunk[16..32].try_into().unwrap());
        s2 = aes_round(&s2, chunk[32..48].try_into().unwrap());
        s3 = aes_round_dec(&s3, chunk[48..64].try_into().unwrap());
    }
    for k in &AES_HASH_1R_XKEY {
        s0 = aes_round(&s0, k);
        s1 = aes_round_dec(&s1, k);
        s2 = aes_round(&s2, k);
        s3 = aes_round_dec(&s3, k);
    }
    let mut out = [0u8; 64];
    out[0..16].copy_from_slice(&s0);
    out[16..32].copy_from_slice(&s1);
    out[32..48].copy_from_slice(&s2);
    out[48..64].copy_from_slice(&s3);
    out
}

#[allow(deprecated)]
#[inline(always)]
fn set_rounding_mode(mode: u32) {
    #[cfg(target_arch = "x86_64")]
    unsafe {
        core::arch::x86_64::_mm_setcsr(0x9FC0 | ((mode & 3) << 13));
    }
    #[cfg(target_arch = "aarch64")]
    unsafe {
        // ARM64 FPCR RMode [23:22]: 00=RN, 01=RP(+inf), 10=RM(-inf), 11=RZ
        let arm_mode: u64 = match mode & 3 {
            0 => 0,
            1 => 2,
            2 => 1,
            _ => 3,
        };
        let mut fpcr: u64;
        core::arch::asm!("mrs {}, fpcr", out(reg) fpcr);
        fpcr = (fpcr & !(3 << 22)) | (arm_mode << 22) | (1 << 24); // FZ=1
        core::arch::asm!("msr fpcr, {}", in(reg) fpcr);
    }
    #[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64")))]
    {
        let _ = mode;
    }
}

#[inline(always)]
fn reset_rounding_mode() {
    set_rounding_mode(0);
}

#[inline(always)]
fn get_small_positive_float_bits(entropy: u64) -> f64 {
    let mut exp = entropy >> 59;
    let mant = entropy & ((1u64 << 52) - 1);
    exp += 1023;
    exp &= 0x7FF;
    exp <<= 52;
    f64::from_bits(exp | mant)
}

#[inline(always)]
fn get_float_mask(entropy: u64) -> u64 {
    let mut exp = 0x300u64;
    exp |= (entropy >> 60) << 4;
    exp <<= 52;
    (entropy & ((1u64 << 22) - 1)) | exp
}

#[inline(always)]
fn mask_reg_exp_mant(x: f64, e_mask: u64) -> f64 {
    let bits = (x.to_bits() & DYNAMIC_MANTISSA_MASK) | e_mask;
    f64::from_bits(bits)
}

#[derive(Clone, Copy)]
enum Op {
    IaddRs,
    IaddM,
    IsubR,
    IsubM,
    ImulR,
    ImulM,
    ImulhR,
    ImulhM,
    IsmulhR,
    IsmulhM,
    InegR,
    IxorR,
    IxorM,
    IrorR,
    IrolR,
    IswapR,
    FswapR,
    FaddR,
    FaddM,
    FsubR,
    FsubM,
    FscalR,
    FmulR,
    FdivM,
    FsqrtR,
    Cbranch,
    Cfround,
    Istore,
    Nop,
}

#[derive(Clone, Copy)]
struct DecodedInstr {
    op: Op,
    dst: usize,
    src: usize,
    use_imm: bool,
    imm: u64,
    shift: u32,
    mem_mask: usize,
    target: isize,
}

fn compile_program(prog_bytes: &[u8], cfg: &RxVariant) -> ([u64; 16], Vec<DecodedInstr>) {
    let mut entropy = [0u64; 16];
    for i in 0..16 {
        entropy[i] = u64::from_le_bytes(prog_bytes[i * 8..(i + 1) * 8].try_into().unwrap());
    }

    let l1_mask = ((cfg.l1_size / 8) - 1) * 8;
    let l2_mask = ((cfg.l2_size / 8) - 1) * 8;
    let l3_mask = ((cfg.l3_size / 8) - 1) * 8;
    let addr_masks = [l2_mask, l1_mask, l1_mask, l1_mask];

    let mut reg_usage = [-1isize; 8];
    let mut decoded = Vec::with_capacity(cfg.prog_size);

    for i in 0..cfg.prog_size {
        let base = 128 + i * 8;
        let mut opcode = prog_bytes[base] as u32;
        let dst = (prog_bytes[base + 1] & 7) as usize;
        let src = (prog_bytes[base + 2] & 7) as usize;
        let mod_b = prog_bytes[base + 3];
        let imm32 = u32::from_le_bytes(prog_bytes[base + 4..base + 8].try_into().unwrap());
        let simm = (imm32 as i32 as i64) as u64;
        let mod_mem = (mod_b & 3) as usize;
        let mod_shift = ((mod_b >> 2) & 3) as u32;
        let mod_cond = mod_b >> 4;

        let mut ins = DecodedInstr {
            op: Op::Nop,
            dst,
            src,
            use_imm: false,
            imm: simm,
            shift: mod_shift,
            mem_mask: addr_masks[mod_mem],
            target: -1,
        };

        // Decode by cumulative frequency table (256 slots)
        let f = &cfg.freqs;
        let mut idx = 0usize;
        while idx < 29 && opcode >= f[idx] {
            opcode -= f[idx];
            idx += 1;
        }

        match idx {
            0 => {
                ins.op = Op::IaddRs;
                if dst != 5 {
                    ins.imm = 0;
                }
                reg_usage[dst] = i as isize;
            }
            1 => {
                ins.op = Op::IaddM;
                if src == dst {
                    ins.use_imm = true;
                    ins.mem_mask = l3_mask;
                }
                reg_usage[dst] = i as isize;
            }
            2 => {
                ins.op = Op::IsubR;
                ins.use_imm = src == dst;
                reg_usage[dst] = i as isize;
            }
            3 => {
                ins.op = Op::IsubM;
                if src == dst {
                    ins.use_imm = true;
                    ins.mem_mask = l3_mask;
                }
                reg_usage[dst] = i as isize;
            }
            4 => {
                ins.op = Op::ImulR;
                ins.use_imm = src == dst;
                reg_usage[dst] = i as isize;
            }
            5 => {
                ins.op = Op::ImulM;
                if src == dst {
                    ins.use_imm = true;
                    ins.mem_mask = l3_mask;
                }
                reg_usage[dst] = i as isize;
            }
            6 => {
                ins.op = Op::ImulhR;
                reg_usage[dst] = i as isize;
            }
            7 => {
                ins.op = Op::ImulhM;
                if src == dst {
                    ins.use_imm = true;
                    ins.mem_mask = l3_mask;
                }
                reg_usage[dst] = i as isize;
            }
            8 => {
                ins.op = Op::IsmulhR;
                reg_usage[dst] = i as isize;
            }
            9 => {
                ins.op = Op::IsmulhM;
                if src == dst {
                    ins.use_imm = true;
                    ins.mem_mask = l3_mask;
                }
                reg_usage[dst] = i as isize;
            }
            10 => {
                let divisor = imm32 as u64;
                if !is_zero_or_power_of_2(divisor) {
                    ins.op = Op::ImulR;
                    ins.use_imm = true;
                    ins.imm = randomx_reciprocal(divisor);
                    reg_usage[dst] = i as isize;
                } else {
                    ins.op = Op::Nop;
                }
            }
            11 => {
                ins.op = Op::InegR;
                reg_usage[dst] = i as isize;
            }
            12 => {
                ins.op = Op::IxorR;
                ins.use_imm = src == dst;
                reg_usage[dst] = i as isize;
            }
            13 => {
                ins.op = Op::IxorM;
                if src == dst {
                    ins.use_imm = true;
                    ins.mem_mask = l3_mask;
                }
                reg_usage[dst] = i as isize;
            }
            14 => {
                ins.op = Op::IrorR;
                ins.use_imm = src == dst;
                if ins.use_imm {
                    ins.imm = imm32 as u64;
                }
                reg_usage[dst] = i as isize;
            }
            15 => {
                ins.op = Op::IrolR;
                ins.use_imm = src == dst;
                if ins.use_imm {
                    ins.imm = imm32 as u64;
                }
                reg_usage[dst] = i as isize;
            }
            16 => {
                if src != dst {
                    ins.op = Op::IswapR;
                    reg_usage[dst] = i as isize;
                    reg_usage[src] = i as isize;
                } else {
                    ins.op = Op::Nop;
                }
            }
            17 => {
                ins.op = Op::FswapR;
            }
            18 => {
                ins.op = Op::FaddR;
                ins.dst %= 4;
                ins.src %= 4;
            }
            19 => {
                ins.op = Op::FaddM;
                ins.dst %= 4;
            }
            20 => {
                ins.op = Op::FsubR;
                ins.dst %= 4;
                ins.src %= 4;
            }
            21 => {
                ins.op = Op::FsubM;
                ins.dst %= 4;
            }
            22 => {
                ins.op = Op::FscalR;
                ins.dst %= 4;
            }
            23 => {
                ins.op = Op::FmulR;
                ins.dst %= 4;
                ins.src %= 4;
            }
            24 => {
                ins.op = Op::FdivM;
                ins.dst %= 4;
            }
            25 => {
                ins.op = Op::FsqrtR;
                ins.dst %= 4;
            }
            26 => {
                ins.op = Op::Cbranch;
                ins.target = reg_usage[dst];
                let sh = mod_cond as u32;
                let mut cimm = simm | (1u64 << (8 + sh));
                cimm &= !(1u64 << (7 + sh));
                ins.imm = cimm;
                ins.mem_mask = (CONDITION_MASK << sh) as usize;
                for ru in &mut reg_usage {
                    *ru = i as isize;
                }
            }
            27 => {
                ins.op = Op::Cfround;
                ins.imm = (imm32 & 63) as u64;
            }
            28 => {
                ins.op = Op::Istore;
                if mod_cond >= STORE_L3_CONDITION {
                    ins.mem_mask = l3_mask;
                }
            }
            _ => ins.op = Op::Nop,
        }

        decoded.push(ins);
    }

    (entropy, decoded)
}

#[inline(always)]
fn read_u64_le(buf: &[u8]) -> u64 {
    u64::from_le_bytes(buf[..8].try_into().unwrap())
}

#[inline(always)]
fn read_i32_pair_f64(buf: &[u8]) -> [f64; 2] {
    let lo = i32::from_le_bytes(buf[0..4].try_into().unwrap()) as f64;
    let hi = i32::from_le_bytes(buf[4..8].try_into().unwrap()) as f64;
    [lo, hi]
}

pub fn randomx_hash(input: &[u8], seed: &[u8; 32], algo: AlgorithmId) -> [u8; 32] {
    let cache = RandomXCache::new(seed, algo);
    randomx_hash_with_cache(input, &cache, algo)
}

pub fn randomx_hash_with_cache(input: &[u8], cache: &RandomXCache, algo: AlgorithmId) -> [u8; 32] {
    let cfg = RxVariant::for_algo(algo);
    let mut scratchpad = vec![0u8; cfg.l3_size];
    randomx_hash_with_scratchpad(input, cache, algo, &mut scratchpad)
}

pub fn randomx_hash_with_scratchpad(
    input: &[u8],
    cache: &RandomXCache,
    algo: AlgorithmId,
    scratchpad: &mut [u8],
) -> [u8; 32] {
    let cfg = RxVariant::for_algo(algo);
    let l3_mask64 = ((cfg.l3_size / 8) / 8 - 1) * 64;

    let mut temp_hash = blake2b_512(input);
    fill_aes_1rx4(&mut temp_hash, &mut scratchpad[..cfg.l3_size]);
    reset_rounding_mode();

    let mut reg_r = [0u64; 8];
    let mut reg_f = [[0.0f64; 2]; 4];
    let mut reg_e = [[0.0f64; 2]; 4];
    let mut reg_a = [[0.0f64; 2]; 4];

    let mut prog_buf = vec![0u8; 128 + cfg.prog_size * 8];

    for chain in 0..cfg.prog_count {
        reg_r = [0u64; 8];
        fill_aes_4rx4(&mut temp_hash, &cfg.fill4_keys, &mut prog_buf);
        let (entropy, bytecode) = compile_program(&prog_buf, &cfg);

        for i in 0..4 {
            reg_a[i][0] = get_small_positive_float_bits(entropy[i * 2]);
            reg_a[i][1] = get_small_positive_float_bits(entropy[i * 2 + 1]);
        }

        let mut ma = (entropy[8] & CACHE_LINE_ALIGN_MASK) as u32;
        let mut mx = entropy[10] as u32;
        let mut addr_regs = entropy[12];
        let read_reg0 = (addr_regs & 1) as usize;
        addr_regs >>= 1;
        let read_reg1 = 2 + (addr_regs & 1) as usize;
        addr_regs >>= 1;
        let read_reg2 = 4 + (addr_regs & 1) as usize;
        addr_regs >>= 1;
        let read_reg3 = 6 + (addr_regs & 1) as usize;
        let dataset_offset = (entropy[13] % (DATASET_EXTRA_ITEMS + 1)) * DATASET_ITEM_SIZE;
        let e_mask = [get_float_mask(entropy[14]), get_float_mask(entropy[15])];

        let mut sp_addr0 = mx as usize;
        let mut sp_addr1 = ma as usize;

        for _ic in 0..cfg.prog_iters {
            let sp_mix = reg_r[read_reg0] ^ reg_r[read_reg1];
            sp_addr0 ^= sp_mix as usize;
            sp_addr0 &= l3_mask64;
            sp_addr1 ^= (sp_mix >> 32) as usize;
            sp_addr1 &= l3_mask64;

            for i in 0..8 {
                reg_r[i] ^= read_u64_le(&scratchpad[sp_addr0 + i * 8..]);
            }
            for i in 0..4 {
                reg_f[i] = read_i32_pair_f64(&scratchpad[sp_addr1 + i * 8..]);
            }
            for i in 0..4 {
                let raw = read_i32_pair_f64(&scratchpad[sp_addr1 + (4 + i) * 8..]);
                reg_e[i][0] = mask_reg_exp_mant(raw[0], e_mask[0]);
                reg_e[i][1] = mask_reg_exp_mant(raw[1], e_mask[1]);
            }

            let mut pc: isize = 0;
            while (pc as usize) < bytecode.len() {
                let ins = bytecode[pc as usize];
                match ins.op {
                    Op::IaddRs => {
                        reg_r[ins.dst] = reg_r[ins.dst]
                            .wrapping_add(reg_r[ins.src] << ins.shift)
                            .wrapping_add(ins.imm);
                    }
                    Op::IaddM => {
                        let base = if ins.use_imm { 0 } else { reg_r[ins.src] };
                        let addr = ((base.wrapping_add(ins.imm)) as usize) & ins.mem_mask;
                        reg_r[ins.dst] = reg_r[ins.dst].wrapping_add(read_u64_le(&scratchpad[addr..]));
                    }
                    Op::IsubR => {
                        let rhs = if ins.use_imm { ins.imm } else { reg_r[ins.src] };
                        reg_r[ins.dst] = reg_r[ins.dst].wrapping_sub(rhs);
                    }
                    Op::IsubM => {
                        let base = if ins.use_imm { 0 } else { reg_r[ins.src] };
                        let addr = ((base.wrapping_add(ins.imm)) as usize) & ins.mem_mask;
                        reg_r[ins.dst] = reg_r[ins.dst].wrapping_sub(read_u64_le(&scratchpad[addr..]));
                    }
                    Op::ImulR => {
                        let rhs = if ins.use_imm { ins.imm } else { reg_r[ins.src] };
                        reg_r[ins.dst] = reg_r[ins.dst].wrapping_mul(rhs);
                    }
                    Op::ImulM => {
                        let base = if ins.use_imm { 0 } else { reg_r[ins.src] };
                        let addr = ((base.wrapping_add(ins.imm)) as usize) & ins.mem_mask;
                        reg_r[ins.dst] = reg_r[ins.dst].wrapping_mul(read_u64_le(&scratchpad[addr..]));
                    }
                    Op::ImulhR => {
                        reg_r[ins.dst] = (((reg_r[ins.dst] as u128) * (reg_r[ins.src] as u128)) >> 64) as u64;
                    }
                    Op::ImulhM => {
                        let base = if ins.use_imm { 0 } else { reg_r[ins.src] };
                        let addr = ((base.wrapping_add(ins.imm)) as usize) & ins.mem_mask;
                        let val = read_u64_le(&scratchpad[addr..]);
                        reg_r[ins.dst] = (((reg_r[ins.dst] as u128) * (val as u128)) >> 64) as u64;
                    }
                    Op::IsmulhR => {
                        reg_r[ins.dst] =
                            (((reg_r[ins.dst] as i64 as i128) * (reg_r[ins.src] as i64 as i128)) >> 64) as u64;
                    }
                    Op::IsmulhM => {
                        let base = if ins.use_imm { 0 } else { reg_r[ins.src] };
                        let addr = ((base.wrapping_add(ins.imm)) as usize) & ins.mem_mask;
                        let val = read_u64_le(&scratchpad[addr..]);
                        reg_r[ins.dst] = (((reg_r[ins.dst] as i64 as i128) * (val as i64 as i128)) >> 64) as u64;
                    }
                    Op::InegR => {
                        reg_r[ins.dst] = (!reg_r[ins.dst]).wrapping_add(1);
                    }
                    Op::IxorR => {
                        let rhs = if ins.use_imm { ins.imm } else { reg_r[ins.src] };
                        reg_r[ins.dst] ^= rhs;
                    }
                    Op::IxorM => {
                        let base = if ins.use_imm { 0 } else { reg_r[ins.src] };
                        let addr = ((base.wrapping_add(ins.imm)) as usize) & ins.mem_mask;
                        reg_r[ins.dst] ^= read_u64_le(&scratchpad[addr..]);
                    }
                    Op::IrorR => {
                        let rhs = if ins.use_imm { ins.imm } else { reg_r[ins.src] };
                        reg_r[ins.dst] = reg_r[ins.dst].rotate_right((rhs & 63) as u32);
                    }
                    Op::IrolR => {
                        let rhs = if ins.use_imm { ins.imm } else { reg_r[ins.src] };
                        reg_r[ins.dst] = reg_r[ins.dst].rotate_left((rhs & 63) as u32);
                    }
                    Op::IswapR => {
                        reg_r.swap(ins.dst, ins.src);
                    }
                    Op::FswapR => {
                        if ins.dst < 4 {
                            reg_f[ins.dst].swap(0, 1);
                        } else {
                            reg_e[ins.dst - 4].swap(0, 1);
                        }
                    }
                    Op::FaddR => {
                        reg_f[ins.dst][0] += reg_a[ins.src][0];
                        reg_f[ins.dst][1] += reg_a[ins.src][1];
                    }
                    Op::FaddM => {
                        let addr = ((reg_r[ins.src].wrapping_add(ins.imm)) as usize) & ins.mem_mask;
                        let fsrc = read_i32_pair_f64(&scratchpad[addr..]);
                        reg_f[ins.dst][0] += fsrc[0];
                        reg_f[ins.dst][1] += fsrc[1];
                    }
                    Op::FsubR => {
                        reg_f[ins.dst][0] -= reg_a[ins.src][0];
                        reg_f[ins.dst][1] -= reg_a[ins.src][1];
                    }
                    Op::FsubM => {
                        let addr = ((reg_r[ins.src].wrapping_add(ins.imm)) as usize) & ins.mem_mask;
                        let fsrc = read_i32_pair_f64(&scratchpad[addr..]);
                        reg_f[ins.dst][0] -= fsrc[0];
                        reg_f[ins.dst][1] -= fsrc[1];
                    }
                    Op::FscalR => {
                        reg_f[ins.dst][0] = f64::from_bits(reg_f[ins.dst][0].to_bits() ^ 0x80F0_0000_0000_0000);
                        reg_f[ins.dst][1] = f64::from_bits(reg_f[ins.dst][1].to_bits() ^ 0x80F0_0000_0000_0000);
                    }
                    Op::FmulR => {
                        reg_e[ins.dst][0] *= reg_a[ins.src][0];
                        reg_e[ins.dst][1] *= reg_a[ins.src][1];
                    }
                    Op::FdivM => {
                        let addr = ((reg_r[ins.src].wrapping_add(ins.imm)) as usize) & ins.mem_mask;
                        let raw = read_i32_pair_f64(&scratchpad[addr..]);
                        let d0 = mask_reg_exp_mant(raw[0], e_mask[0]);
                        let d1 = mask_reg_exp_mant(raw[1], e_mask[1]);
                        reg_e[ins.dst][0] /= d0;
                        reg_e[ins.dst][1] /= d1;
                    }
                    Op::FsqrtR => {
                        reg_e[ins.dst][0] = reg_e[ins.dst][0].sqrt();
                        reg_e[ins.dst][1] = reg_e[ins.dst][1].sqrt();
                    }
                    Op::Cbranch => {
                        reg_r[ins.dst] = reg_r[ins.dst].wrapping_add(ins.imm);
                        if (reg_r[ins.dst] & (ins.mem_mask as u64)) == 0 {
                            pc = ins.target;
                        }
                    }
                    Op::Cfround => {
                        let r = reg_r[ins.src].rotate_right((ins.imm & 63) as u32);
                        set_rounding_mode((r % 4) as u32);
                    }
                    Op::Istore => {
                        let addr = ((reg_r[ins.dst].wrapping_add(ins.imm)) as usize) & ins.mem_mask;
                        scratchpad[addr..addr + 8].copy_from_slice(&reg_r[ins.src].to_le_bytes());
                    }
                    Op::Nop => {}
                }
                pc += 1;
            }

            let read_ptr = dataset_offset + ((ma as u64) & CACHE_LINE_ALIGN_MASK);
            mx ^= (reg_r[read_reg2] ^ reg_r[read_reg3]) as u32;
            let item = init_dataset_item(&cache.mem, &cache.programs, read_ptr / 64, ARGON_MEMORY_KIB as usize);
            for q in 0..8 {
                reg_r[q] ^= item[q];
            }
            core::mem::swap(&mut mx, &mut ma);

            for i in 0..8 {
                scratchpad[sp_addr1 + i * 8..sp_addr1 + (i + 1) * 8]
                    .copy_from_slice(&reg_r[i].to_le_bytes());
            }
            for i in 0..4 {
                let b0 = reg_f[i][0].to_bits() ^ reg_e[i][0].to_bits();
                let b1 = reg_f[i][1].to_bits() ^ reg_e[i][1].to_bits();
                reg_f[i][0] = f64::from_bits(b0);
                reg_f[i][1] = f64::from_bits(b1);
                scratchpad[sp_addr0 + i * 16..sp_addr0 + i * 16 + 8]
                    .copy_from_slice(&b0.to_le_bytes());
                scratchpad[sp_addr0 + i * 16 + 8..sp_addr0 + i * 16 + 16]
                    .copy_from_slice(&b1.to_le_bytes());
            }

            sp_addr0 = 0;
            sp_addr1 = 0;
        }

        if chain + 1 < cfg.prog_count {
            let reg_bytes = serialize_register_file(&reg_r, &reg_f, &reg_e, &reg_a);
            temp_hash = blake2b_512(&reg_bytes);
        }
    }

    reset_rounding_mode();
    let aes_hash = hash_aes_1rx4(&scratchpad[..cfg.l3_size]);
    for i in 0..4 {
        reg_a[i][0] = f64::from_bits(u64::from_le_bytes(aes_hash[i * 16..i * 16 + 8].try_into().unwrap()));
        reg_a[i][1] = f64::from_bits(u64::from_le_bytes(aes_hash[i * 16 + 8..i * 16 + 16].try_into().unwrap()));
    }
    let reg_bytes = serialize_register_file(&reg_r, &reg_f, &reg_e, &reg_a);
    blake2b_256(&reg_bytes)
}

fn serialize_register_file(
    r: &[u64; 8],
    f: &[[f64; 2]; 4],
    e: &[[f64; 2]; 4],
    a: &[[f64; 2]; 4],
) -> [u8; 256] {
    let mut out = [0u8; 256];
    for i in 0..8 {
        out[i * 8..(i + 1) * 8].copy_from_slice(&r[i].to_le_bytes());
    }
    for i in 0..4 {
        let base = 64 + i * 16;
        out[base..base + 8].copy_from_slice(&f[i][0].to_bits().to_le_bytes());
        out[base + 8..base + 16].copy_from_slice(&f[i][1].to_bits().to_le_bytes());
    }
    for i in 0..4 {
        let base = 128 + i * 16;
        out[base..base + 8].copy_from_slice(&e[i][0].to_bits().to_le_bytes());
        out[base + 8..base + 16].copy_from_slice(&e[i][1].to_bits().to_le_bytes());
    }
    for i in 0..4 {
        let base = 192 + i * 16;
        out[base..base + 8].copy_from_slice(&a[i][0].to_bits().to_le_bytes());
        out[base + 8..base + 16].copy_from_slice(&a[i][1].to_bits().to_le_bytes());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::job::encode_hex;

    #[test]
    fn matches_official_randomx_rx0_light_test_vector() {
        let cache = RandomXCache::new(b"test key 000", AlgorithmId::Rx0);
        let h = randomx_hash_with_cache(b"This is a test", &cache, AlgorithmId::Rx0);
        assert_eq!(
            encode_hex(&h),
            "639183aae1bf4c9a35884cb46b09cad9175f04efd7684e7262a0ac1c2f0b4e3f"
        );
    }
}
