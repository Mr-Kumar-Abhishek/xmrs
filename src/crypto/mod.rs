//! Unified PoW hashing dispatcher (std & no_std core).

pub mod aes;
pub mod blake2b;
pub mod extra_hashes;
pub mod keccak;
pub mod micro;

#[cfg(feature = "std")]
pub mod argon2;
#[cfg(feature = "std")]
pub mod cryptonight;
#[cfg(feature = "std")]
pub mod kawpow;
#[cfg(feature = "std")]
pub mod randomx;
#[cfg(feature = "std")]
pub mod superscalar;

pub use micro::{micro_pow_hash, micro_pow_hash_for_arch};

#[cfg(feature = "std")]
use crate::algorithm::{AlgorithmFamily, AlgorithmId};
#[cfg(feature = "std")]
use crate::arch::CpuArch;

#[cfg(feature = "std")]
pub fn hash_blob_for_arch(
    algo: AlgorithmId,
    blob: &[u8],
    seed: &[u8; 32],
    arch: CpuArch,
) -> [u8; 32] {
    if arch.exec_profile().supports_full_cn {
        hash_blob(algo, blob, seed)
    } else {
        micro_pow_hash_for_arch(blob, arch)
    }
}

#[cfg(feature = "std")]
pub fn hash_blob(algo: AlgorithmId, blob: &[u8], seed: &[u8; 32]) -> [u8; 32] {
    match algo.family() {
        AlgorithmFamily::RandomX => randomx::randomx_hash(blob, seed, algo),
        AlgorithmFamily::CryptoNight
        | AlgorithmFamily::CnLite
        | AlgorithmFamily::CnHeavy
        | AlgorithmFamily::CnPico
        | AlgorithmFamily::CnFemto => cryptonight::cryptonight_hash(blob, algo),
        AlgorithmFamily::Argon2 => argon2::argon2d_hash(blob, algo),
        AlgorithmFamily::KawPow => kawpow::kawpow_hash(blob, seed),
        AlgorithmFamily::GhostRider => {
            // GhostRider mixes CryptoNight + Blake2b/Keccak rounds
            let cn = cryptonight::cryptonight_hash(blob, AlgorithmId::CnGr0);
            keccak::keccak256(&cn)
        }
        AlgorithmFamily::Unknown => blake2b::blake2b_256(blob),
    }
}
