//! Pure-Rust Keccak-f[1600] sponge and Keccak-256 (0x01 domain padding).

const RC: [u64; 24] = [
    0x0000_0000_0000_0001,
    0x0000_0000_0000_8082,
    0x8000_0000_0000_808a,
    0x8000_0000_8000_8000,
    0x0000_0000_0000_808b,
    0x0000_0000_8000_0001,
    0x8000_0000_8000_8081,
    0x8000_0000_0000_8009,
    0x0000_0000_0000_008a,
    0x0000_0000_0000_0088,
    0x0000_0000_8000_8009,
    0x0000_0000_8000_000a,
    0x0000_0000_8000_808b,
    0x8000_0000_0000_008b,
    0x8000_0000_0000_8089,
    0x8000_0000_0000_8003,
    0x8000_0000_0000_8002,
    0x8000_0000_0000_0080,
    0x0000_0000_0000_800a,
    0x8000_0000_8000_000a,
    0x8000_0000_8000_8081,
    0x8000_0000_0000_8080,
    0x0000_0000_8000_0001,
    0x8000_0000_8000_8008,
];

const RHO: [u32; 25] = [
    0, 1, 62, 28, 27, 36, 44, 6, 55, 20, 3, 10, 43, 25, 39, 41, 45, 15, 21, 8, 18, 2, 61, 56, 14,
];

const PI: [usize; 25] = [
    0, 10, 20, 5, 15, 16, 1, 11, 21, 6, 7, 17, 2, 12, 22, 23, 8, 18, 3, 13, 14, 24, 9, 19, 4,
];

pub fn keccak_f1600(st: &mut [u64; 25]) {
    for &rc in &RC {
        let mut c = [0u64; 5];
        for x in 0..5 {
            c[x] = st[x] ^ st[x + 5] ^ st[x + 10] ^ st[x + 15] ^ st[x + 20];
        }
        for x in 0..5 {
            let d = c[(x + 4) % 5] ^ c[(x + 1) % 5].rotate_left(1);
            for y in 0..5 {
                st[x + 5 * y] ^= d;
            }
        }
        let mut b = [0u64; 25];
        for i in 0..25 {
            b[PI[i]] = st[i].rotate_left(RHO[i]);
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

pub fn keccak_sponge(input: &[u8], rate: usize, out: &mut [u8]) {
    let mut state = [0u64; 25];
    let mut offset = 0;

    while offset + rate <= input.len() {
        for i in 0..(rate / 8) {
            let chunk = &input[offset + i * 8..offset + (i + 1) * 8];
            state[i] ^= u64::from_le_bytes(chunk.try_into().unwrap());
        }
        keccak_f1600(&mut state);
        offset += rate;
    }

    let mut block = [0u8; 200];
    let rem = input.len() - offset;
    block[..rem].copy_from_slice(&input[offset..]);
    block[rem] ^= 0x01;
    block[rate - 1] ^= 0x80;

    for i in 0..(rate / 8) {
        state[i] ^= u64::from_le_bytes(block[i * 8..(i + 1) * 8].try_into().unwrap());
    }
    keccak_f1600(&mut state);

    let mut out_pos = 0;
    while out_pos < out.len() {
        let mut bytes = [0u8; 200];
        for i in 0..(rate / 8) {
            bytes[i * 8..(i + 1) * 8].copy_from_slice(&state[i].to_le_bytes());
        }
        let take = (out.len() - out_pos).min(rate);
        out[out_pos..out_pos + take].copy_from_slice(&bytes[..take]);
        out_pos += take;
        if out_pos < out.len() {
            keccak_f1600(&mut state);
        }
    }
}

pub fn keccak256(input: &[u8]) -> [u8; 32] {
    let mut out = [0u8; 32];
    keccak_sponge(input, 136, &mut out);
    out
}

pub fn keccak1600_state(input: &[u8]) -> [u8; 200] {
    let rate = 136usize;
    let mut state = [0u64; 25];
    let mut offset = 0usize;

    while offset + rate <= input.len() {
        for i in 0..(rate / 8) {
            let chunk = &input[offset + i * 8..offset + (i + 1) * 8];
            state[i] ^= u64::from_le_bytes(chunk.try_into().unwrap());
        }
        keccak_f1600(&mut state);
        offset += rate;
    }

    let mut block = [0u8; 200];
    let rem = input.len() - offset;
    block[..rem].copy_from_slice(&input[offset..]);
    block[rem] ^= 0x01;
    block[rate - 1] ^= 0x80;

    for i in 0..(rate / 8) {
        state[i] ^= u64::from_le_bytes(block[i * 8..(i + 1) * 8].try_into().unwrap());
    }
    keccak_f1600(&mut state);

    let mut out = [0u8; 200];
    for i in 0..25 {
        out[i * 8..(i + 1) * 8].copy_from_slice(&state[i].to_le_bytes());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::job::encode_hex;

    #[test]
    fn matches_standard_keccak256_vectors() {
        assert_eq!(
            encode_hex(&keccak256(b"")),
            "c5d2460186f7233c927e7db2dcc703c0e500b653ca82273b7bfad8045d85a470"
        );
        assert_eq!(
            encode_hex(&keccak256(b"abc")),
            "4e03657aea45a94fc7d47ba826c8d667c0d1e6e33a64a036ec44f58fa12d6c45"
        );
    }
}
