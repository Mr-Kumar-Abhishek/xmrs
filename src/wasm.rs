//! Pure-Rust `#![no_std]` WebAssembly exports for the GitHub Pages browser portal ONLY.
//! Native CPU/GPU targets use LLVM ASM compilation (`--emit=asm`) and never use WASM.

use crate::arch::CpuArch;
use crate::crypto::blake2b::blake2b_256;
use crate::crypto::keccak::keccak256;
use crate::crypto::micro_pow_hash_for_arch;
use crate::gpu::GpuModel;

#[cfg(not(feature = "std"))]
#[panic_handler]
fn wasm_panic(_info: &core::panic::PanicInfo) -> ! {
    core::arch::wasm32::unreachable()
}

#[no_mangle]
pub extern "C" fn xmrs_wasm_cpu_count() -> u32 {
    CpuArch::all_supported().len() as u32
}

#[no_mangle]
pub extern "C" fn xmrs_wasm_gpu_count() -> u32 {
    GpuModel::all_supported().len() as u32
}

#[no_mangle]
pub extern "C" fn xmrs_wasm_keccak256_selftest() -> u32 {
    let d = keccak256(b"");
    if d[0] == 0xc5 && d[1] == 0xd2 && d[2] == 0x46 && d[3] == 0x01 {
        1
    } else {
        0
    }
}

#[no_mangle]
pub extern "C" fn xmrs_wasm_blake2b256_selftest() -> u32 {
    let d = blake2b_256(b"");
    if d[0] == 0x0e && d[1] == 0x57 && d[2] == 0x51 && d[3] == 0xc0 {
        1
    } else {
        0
    }
}

#[no_mangle]
pub extern "C" fn xmrs_wasm_micro_hash_4bit(nonce: u32) -> u32 {
    let mut blob = [0x0eu8; 76];
    blob[39..43].copy_from_slice(&nonce.to_le_bytes());
    let d = micro_pow_hash_for_arch(&blob, CpuArch::Intel4004);
    u32::from_le_bytes([d[0], d[1], d[2], d[3]])
}
