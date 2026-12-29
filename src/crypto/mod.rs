//! Unified PoW hashing dispatcher.

pub mod aes;
pub mod blake2b;
pub mod cryptonight;
pub mod keccak;
pub mod randomx;

use crate::algorithm::{AlgorithmFamily, AlgorithmId};

pub fn hash_blob(algo: AlgorithmId, blob: &[u8], seed: &[u8; 32]) -> [u8; 32] {
    match algo.family() {
        AlgorithmFamily::RandomX => randomx::randomx_hash(blob, seed, algo),
        AlgorithmFamily::CryptoNight
        | AlgorithmFamily::CnLite
        | AlgorithmFamily::CnHeavy
        | AlgorithmFamily::CnPico
        | AlgorithmFamily::CnFemto => cryptonight::cryptonight_hash(blob, algo),
        _ => blake2b::blake2b_256(blob),
    }
}
