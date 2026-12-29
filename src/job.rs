//! Mining job, hex blob, nonce, target, and difficulty math (XMRig Job.h port).

use crate::algorithm::{AlgorithmFamily, AlgorithmId};

pub const MAX_BLOB_SIZE: usize = 408;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Job {
    pub id: String,
    pub client_id: String,
    pub algo: AlgorithmId,
    pub blob: Vec<u8>,
    pub seed_hash: [u8; 32],
    pub has_seed: bool,
    pub target: u64,
    pub diff: u64,
    pub height: u64,
    pub nicehash: bool,
    pub extra_nonce: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JobResult {
    pub job_id: String,
    pub client_id: String,
    pub nonce: u32,
    pub result: [u8; 32],
    pub diff: u64,
    pub algo: AlgorithmId,
}

impl Job {
    pub fn new(id: impl Into<String>, algo: AlgorithmId) -> Self {
        Self {
            id: id.into(),
            client_id: String::new(),
            algo,
            blob: Vec::new(),
            seed_hash: [0u8; 32],
            has_seed: false,
            target: 0,
            diff: 0,
            height: 0,
            nicehash: false,
            extra_nonce: String::new(),
        }
    }

    pub fn set_blob_hex(&mut self, hex: &str) -> Result<(), String> {
        let bytes = decode_hex(hex)?;
        if bytes.is_empty() || bytes.len() > MAX_BLOB_SIZE {
            return Err(format!("invalid blob length {}", bytes.len()));
        }
        self.blob = bytes;
        Ok(())
    }

    pub fn set_seed_hex(&mut self, hex: &str) -> Result<(), String> {
        let bytes = decode_hex(hex)?;
        if bytes.len() != 32 {
            return Err(format!("seed hash must be 32 bytes, got {}", bytes.len()));
        }
        self.seed_hash.copy_from_slice(&bytes);
        self.has_seed = true;
        Ok(())
    }

    /// Mirrors XMRig Job::setTarget(): supports 4-byte (compact) or 8-byte little-endian hex target.
    pub fn set_target_hex(&mut self, hex: &str) -> Result<(), String> {
        let bytes = decode_hex(hex)?;
        match bytes.len() {
            4 => {
                let low = u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]);
                self.target = if low == 0 {
                    0
                } else {
                    0xFFFF_FFFF_FFFF_FFFFu64 / (0xFFFF_FFFFu64 / (low as u64))
                };
            }
            8 => {
                self.target = u64::from_le_bytes([
                    bytes[0], bytes[1], bytes[2], bytes[3], bytes[4], bytes[5], bytes[6], bytes[7],
                ]);
            }
            n => return Err(format!("invalid target length {} bytes", n)),
        }
        self.diff = Self::to_diff(self.target);
        Ok(())
    }

    pub fn set_diff(&mut self, diff: u64) {
        self.diff = diff;
        self.target = if diff == 0 { 0 } else { u64::MAX / diff };
    }

    pub const fn to_diff(target: u64) -> u64 {
        if target == 0 {
            0
        } else {
            u64::MAX / target
        }
    }

    pub fn nonce_offset(&self) -> usize {
        match self.algo.family() {
            AlgorithmFamily::KawPow => 32,
            _ => 39,
        }
    }

    pub fn nonce_mask(&self) -> u64 {
        if self.nicehash {
            0x00FF_FFFF
        } else {
            0xFFFF_FFFF
        }
    }

    pub fn write_nonce(blob: &mut [u8], offset: usize, nonce: u32) {
        if offset + 4 <= blob.len() {
            blob[offset..offset + 4].copy_from_slice(&nonce.to_le_bytes());
        }
    }

    /// Compare little-endian top 64 bits of 32-byte hash against 64-bit target.
    pub fn meets_target(&self, hash: &[u8; 32]) -> bool {
        if self.target == 0 {
            return false;
        }
        let val = u64::from_le_bytes([
            hash[24], hash[25], hash[26], hash[27], hash[28], hash[29], hash[30], hash[31],
        ]);
        val < self.target
    }

    pub fn is_valid(&self) -> bool {
        !self.blob.is_empty() && self.diff > 0 && self.nonce_offset() + 4 <= self.blob.len()
    }
}

pub fn decode_hex(hex: &str) -> Result<Vec<u8>, String> {
    let s = hex.trim();
    if s.len() % 2 != 0 {
        return Err("odd hex length".to_string());
    }
    let mut out = Vec::with_capacity(s.len() / 2);
    let bytes = s.as_bytes();
    for i in (0..bytes.len()).step_by(2) {
        let hi = hex_nibble(bytes[i])?;
        let lo = hex_nibble(bytes[i + 1])?;
        out.push((hi << 4) | lo);
    }
    Ok(out)
}

pub fn encode_hex(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        out.push(HEX[(b >> 4) as usize] as char);
        out.push(HEX[(b & 0x0f) as usize] as char);
    }
    out
}

fn hex_nibble(b: u8) -> Result<u8, String> {
    match b {
        b'0'..=b'9' => Ok(b - b'0'),
        b'a'..=b'f' => Ok(b - b'a' + 10),
        b'A'..=b'F' => Ok(b - b'A' + 10),
        _ => Err(format!("invalid hex char '{}'", b as char)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blob_nonce_and_target_math() {
        let mut job = Job::new("job1", AlgorithmId::Rx0);
        let blob_hex = "0e".repeat(76);
        job.set_blob_hex(&blob_hex).unwrap();
        job.set_target_hex("ffffff00").unwrap();
        assert!(job.is_valid());
        assert_eq!(job.nonce_offset(), 39);
        assert!(job.diff > 0);

        let mut b = job.blob.clone();
        Job::write_nonce(&mut b, job.nonce_offset(), 0x1234_5678);
        assert_eq!(&b[39..43], &[0x78, 0x56, 0x34, 0x12]);

        let mut easy = [0xffu8; 32];
        easy[31] = 0x00;
        easy[30] = 0x00;
        assert!(job.meets_target(&easy));
    }
}
