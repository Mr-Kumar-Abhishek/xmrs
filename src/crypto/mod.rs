//! Unified PoW hashing dispatcher (std & no_std core).

pub mod aes;
pub mod blake2b;
pub mod keccak;
pub mod micro;

#[cfg(feature = "std")]
pub mod cryptonight;
#[cfg(feature = "std")]
pub mod randomx;

#[cfg(feature = "std")]
use crate::algorithm::{AlgorithmFamily, AlgorithmId};

#[cfg(feature = "std")]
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
