//! Ultra-low-memory PoW mixer for 2-bit to 64-bit legacy & embedded processors (no_std).

use crate::arch::{BitWidth, CpuArch, Endianness};
use crate::crypto::blake2b::blake2b_256;

/// Deterministic, zero-allocation PoW hash tuned for 2-bit, 4-bit, and 8-bit CPUs.
pub fn micro_pow_hash(input: &[u8], width: BitWidth) -> [u8; 32] {
    micro_pow_hash_with_endian(input, width, Endianness::Little)
}

/// Deterministic, zero-allocation PoW hash tuned to a specific `CpuArch` bit width & endianness.
pub fn micro_pow_hash_for_arch(input: &[u8], arch: CpuArch) -> [u8; 32] {
    micro_pow_hash_with_endian(input, arch.bit_width(), arch.default_endian())
}

fn micro_pow_hash_with_endian(input: &[u8], width: BitWidth, endian: Endianness) -> [u8; 32] {
    let mut state = [0u8; 4096];
    let active_len = match width {
        BitWidth::Bit2 => 16,
        BitWidth::Bit4 => 64,
        BitWidth::Bit8 => 256,
        BitWidth::Bit16 | BitWidth::Bit32 | BitWidth::Bit64 => 4096,
    };

    let endian_tag: u8 = match endian {
        Endianness::Little => 0x5A,
        Endianness::Big => 0xA5,
    };
    state[0] = endian_tag;
    for (i, &b) in input.iter().enumerate() {
        let idx = i % active_len;
        state[idx] ^= b.wrapping_add(i as u8);
    }

    let rounds = match width {
        BitWidth::Bit2 => 8,
        BitWidth::Bit4 => 16,
        BitWidth::Bit8 => 32,
        BitWidth::Bit16 | BitWidth::Bit32 | BitWidth::Bit64 => 64,
    };

    match width {
        BitWidth::Bit2 | BitWidth::Bit4 | BitWidth::Bit8 => {
            for r in 0..rounds {
                for i in 0..active_len {
                    let prev = state[(i + active_len - 1) % active_len];
                    let mixed = match width {
                        BitWidth::Bit2 => {
                            let p0 = (state[i] & 0x03).wrapping_add(prev & 0x03).wrapping_add(r as u8) & 0x03;
                            let p1 = (((state[i] >> 2) ^ (prev >> 2)) & 0x03) << 2;
                            let p2 = (((state[i] >> 4).wrapping_add(1)) & 0x03) << 4;
                            let p3 = (((state[i] >> 6) ^ (r as u8)) & 0x03) << 6;
                            p0 | p1 | p2 | p3
                        }
                        BitWidth::Bit4 => {
                            let lo = (state[i] & 0x0f)
                                .wrapping_add(prev & 0x0f)
                                .wrapping_add(r as u8)
                                & 0x0f;
                            let hi = (((state[i] >> 4) ^ (prev >> 4).wrapping_add(i as u8)) & 0x0f) << 4;
                            lo | hi
                        }
                        _ => state[i]
                            .rotate_left(3)
                            .wrapping_add(prev)
                            ^ (r as u8).wrapping_mul(0x9e)
                            ^ endian_tag,
                    };
                    state[i] = mixed;
                }
            }
        }
        BitWidth::Bit16 => {
            let words = active_len / 2;
            for r in 0..rounds {
                for w in 0..words {
                    let off = w * 2;
                    let prev_off = ((w + words - 1) % words) * 2;
                    let cur = match endian {
                        Endianness::Little => u16::from_le_bytes([state[off], state[off + 1]]),
                        Endianness::Big => u16::from_be_bytes([state[off], state[off + 1]]),
                    };
                    let prev = match endian {
                        Endianness::Little => u16::from_le_bytes([state[prev_off], state[prev_off + 1]]),
                        Endianness::Big => u16::from_be_bytes([state[prev_off], state[prev_off + 1]]),
                    };
                    let mixed = cur
                        .rotate_left(5)
                        .wrapping_add(prev)
                        ^ ((r as u16).wrapping_mul(0x9E37));
                    let out = match endian {
                        Endianness::Little => mixed.to_le_bytes(),
                        Endianness::Big => mixed.to_be_bytes(),
                    };
                    state[off..off + 2].copy_from_slice(&out);
                }
            }
        }
        BitWidth::Bit32 => {
            let words = active_len / 4;
            for r in 0..rounds {
                for w in 0..words {
                    let off = w * 4;
                    let prev_off = ((w + words - 1) % words) * 4;
                    let cur_b: [u8; 4] = state[off..off + 4].try_into().unwrap();
                    let prev_b: [u8; 4] = state[prev_off..prev_off + 4].try_into().unwrap();
                    let cur = match endian {
                        Endianness::Little => u32::from_le_bytes(cur_b),
                        Endianness::Big => u32::from_be_bytes(cur_b),
                    };
                    let prev = match endian {
                        Endianness::Little => u32::from_le_bytes(prev_b),
                        Endianness::Big => u32::from_be_bytes(prev_b),
                    };
                    let mixed = cur
                        .rotate_left(7)
                        .wrapping_add(prev)
                        ^ ((r as u32).wrapping_mul(0x9E37_79B9));
                    let out = match endian {
                        Endianness::Little => mixed.to_le_bytes(),
                        Endianness::Big => mixed.to_be_bytes(),
                    };
                    state[off..off + 4].copy_from_slice(&out);
                }
            }
        }
        BitWidth::Bit64 => {
            let words = active_len / 8;
            for r in 0..rounds {
                for w in 0..words {
                    let off = w * 8;
                    let prev_off = ((w + words - 1) % words) * 8;
                    let cur_b: [u8; 8] = state[off..off + 8].try_into().unwrap();
                    let prev_b: [u8; 8] = state[prev_off..prev_off + 8].try_into().unwrap();
                    let cur = match endian {
                        Endianness::Little => u64::from_le_bytes(cur_b),
                        Endianness::Big => u64::from_be_bytes(cur_b),
                    };
                    let prev = match endian {
                        Endianness::Little => u64::from_le_bytes(prev_b),
                        Endianness::Big => u64::from_be_bytes(prev_b),
                    };
                    let mixed = cur
                        .rotate_left(13)
                        .wrapping_add(prev)
                        ^ ((r as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15));
                    let out = match endian {
                        Endianness::Little => mixed.to_le_bytes(),
                        Endianness::Big => mixed.to_be_bytes(),
                    };
                    state[off..off + 8].copy_from_slice(&out);
                }
            }
        }
    }

    blake2b_256(&state[..active_len])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn micro_pow_differs_across_2_4_8_bit_widths() {
        let msg = b"xmrs-micro-block";
        let h2 = micro_pow_hash(msg, BitWidth::Bit2);
        let h4 = micro_pow_hash(msg, BitWidth::Bit4);
        let h8 = micro_pow_hash(msg, BitWidth::Bit8);
        assert_eq!(h2, micro_pow_hash(msg, BitWidth::Bit2));
        assert_ne!(h2, h4);
        assert_ne!(h4, h8);
        assert_ne!(h2, h8);
    }

    #[test]
    fn legacy_arch_pow_differs_by_width_and_endianness() {
        let msg = b"xmrs-legacy-block";
        let h4 = micro_pow_hash_for_arch(msg, CpuArch::Intel4040);
        let h8_le = micro_pow_hash_for_arch(msg, CpuArch::Intel8008);
        let h8_be = micro_pow_hash_for_arch(msg, CpuArch::Motorola6809);
        let h16_le = micro_pow_hash_for_arch(msg, CpuArch::Pdp11);
        let h16_be = micro_pow_hash_for_arch(msg, CpuArch::RenesasH8);
        let h32_be = micro_pow_hash_for_arch(msg, CpuArch::Motorola88k);
        let h32_le = micro_pow_hash_for_arch(msg, CpuArch::IntelI860);
        let h64_be = micro_pow_hash_for_arch(msg, CpuArch::MipsR4000);
        let h64_le = micro_pow_hash_for_arch(msg, CpuArch::X86_64);

        assert_eq!(h4, micro_pow_hash_for_arch(msg, CpuArch::Intel4040));
        assert_ne!(h4, h8_le);
        assert_ne!(h8_le, h8_be);
        assert_ne!(h16_le, h16_be);
        assert_ne!(h32_be, h32_le);
        assert_ne!(h64_be, h64_le);
        assert_ne!(h16_le, h32_le);
        assert_ne!(h32_le, h64_le);
    }
}
