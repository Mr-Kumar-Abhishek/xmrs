//! xmrs — Pure-Rust port of XMRig (16-bit to 64-bit CISC & RISC).

#![cfg_attr(not(feature = "std"), no_std)]

pub mod algorithm;
pub mod arch;
pub mod crypto;
pub mod gpu;

#[cfg(target_arch = "wasm32")]
pub mod wasm;

#[cfg(feature = "std")]
pub mod api;
#[cfg(feature = "std")]
pub mod bench;
#[cfg(feature = "std")]
pub mod config;
#[cfg(feature = "std")]
pub mod gpu_runtime;
#[cfg(feature = "std")]
pub mod job;
#[cfg(feature = "std")]
pub mod json;
#[cfg(feature = "std")]
pub mod stratum;
#[cfg(feature = "std")]
pub mod worker;
