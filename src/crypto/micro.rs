//! Ultra-low-memory PoW mixer for 2-bit, 4-bit, and 8-bit microcontrollers (no_std).

use crate::arch::BitWidth;
use crate::crypto::blake2b::blake2b_256;

/// Deterministic, zero-allocation PoW hash tuned for 2-bit, 4-bit, and 8-bit CPUs.
pub fn micro_pow_hash(input: &[u8], width: BitWidth) -> [u8; 32] {
    let mut state = [0u8; 256];
    let active_len = match width {
        BitWidth::Bit2 => 16,
        BitWidth::Bit4 => 64,
        _ => 256,
    };

    for (i, &b) in input.iter().enumerate() {
        let idx = i % active_len;
        state[idx] ^= b.wrapping_add(i as u8);
    }

    let rounds = match width {
        BitWidth::Bit2 => 8,
        BitWidth::Bit4 => 16,
        _ => 32,
    };

    for r in 0..rounds {
        for i in 0..active_len {
            let prev = state[(i + active_len - 1) % active_len];
            let mixed = match width {
                BitWidth::Bit2 => {
                    // 2-bit pair arithmetic (& 0x03) packed into bytes
                    let p0 = (state[i] & 0x03).wrapping_add(prev & 0x03).wrapping_add(r as u8) & 0x03;
                    let p1 = (((state[i] >> 2) ^ (prev >> 2)) & 0x03) << 2;
                    let p2 = (((state[i] >> 4).wrapping_add(1)) & 0x03) << 4;
                    let p3 = (((state[i] >> 6) ^ (r as u8)) & 0x03) << 6;
                    p0 | p1 | p2 | p3
                }
                BitWidth::Bit4 => {
                    // 4-bit nibble arithmetic (& 0x0F)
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
                    ^ (r as u8).wrapping_mul(0x9e),
            };
            state[i] = mixed;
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
}
