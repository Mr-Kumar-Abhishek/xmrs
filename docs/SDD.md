# Software Design Document (SDD) — `xmrs`

## 1. Architecture Overview

```mermaid
flowchart TD
    CLI["main.rs (CLI & Config)"] --> CFG["config.rs + json.rs"]
    CLI --> ARCH["arch.rs (126 CPUs, CpuFeatures)"]
    CLI --> GPURT["gpu_runtime.rs (OpenCL / CUDA dlopen)"]
    CLI --> BENCH["bench.rs (--bench, --cpu-arch)"]
    CLI --> API["api.rs (HTTP /1 & /2 summary, backends, config)"]
    CLI --> STRATUM["stratum.rs (TCP JSON-RPC 2.0)"]
    CLI --> POOL["worker.rs (WorkerPool, HugePages, Arc<RandomXCache>)"]
    STRATUM --> JOB["job.rs (Job / JobResult)"]
    POOL --> JOB
    POOL --> CRYPTO["crypto/mod.rs"]
    BENCH --> CRYPTO
    CRYPTO --> CN["cryptonight.rs (AES-256 + extra_hashes.rs)"]
    CRYPTO --> RX["randomx.rs + superscalar.rs + argon2.rs"]
    CRYPTO --> KP["kawpow.rs (ProgPoW 0.9.4)"]
    CRYPTO --> MICRO["micro.rs (2/4/8/16/32/64-bit #![no_std])"]
    JOB --> ALGO["algorithm.rs (37 AlgorithmIds)"]
```

## 2. Module Responsibilities
- **`arch.rs`**: `126` `CpuArch` variants (2-bit to 64-bit, `42` legacy processors from 4-bit onwards, Historical, Smartphone, Amiga/Atari/Frontech/HCL, SHAKTI), `LegacyExecProfile`, and runtime `CpuFeatures::detect()`.
- **`gpu.rs` & `gpu_runtime.rs`**: `32` `GpuModel` profiles, 4s/2s Hopper cap, and dynamic `libOpenCL`/`libcuda` probing with embedded OpenCL kernel.
- **`algorithm.rs`**: `AlgorithmId` enum, `AlgorithmFamily`, name/alias parser, L2/L3 scratchpad sizes, and iteration counts.
- **`json.rs`**: Recursive-descent JSON parser & serializer (`JsonValue`) for `config.json`, Stratum RPC, and HTTP API output.
- **`config.rs`**: XMRig-compatible `Config` structs, JSON loader, defaults, and CLI argument overrides (`--cpu-arch`, `--gpu-model`, `--hopper-2s`).
- **`job.rs`**: `Job` (hex blob, seed hash, 4/8-byte target, difficulty, NiceHash mask) and `JobResult` (job ID, nonce, 32-byte result hash).
- **`crypto/`**: Pure-Rust `keccak.rs`, `blake2b.rs`, `aes.rs` (HW AES-NI / ARMv8 Crypto), `extra_hashes.rs`, `argon2.rs` (RFC 9106), `cryptonight.rs`, `superscalar.rs`, `randomx.rs`, `kawpow.rs`, `micro.rs` (`micro_pow_hash_for_arch`), and unified `hash_blob()` / `hash_blob_for_arch()` dispatchers.
- **`stratum.rs`**: Non-blocking/timeout TCP Stratum JSON-RPC 2.0 client, codec, `send_keepalive()`, and failover pool rotation.
- **`worker.rs`**: Multi-threaded `WorkerPool` with shared `Arc<RandomXCache>`, `ScratchpadBuf` (`MAP_HUGETLB`/`MADV_HUGEPAGE`), `Arc<AtomicU64>` hash counters, per-thread disjoint nonce strides, and `mpsc::Sender<JobResult>`.
- **`bench.rs`**: Deterministic `--bench` & `--cpu-arch` runner reporting hashes, elapsed time, and `H/s`.
- **`api.rs`**: Loopback HTTP/1.1 listener serving `/1/summary`, `/2/summary`, `/1/backends`, `/2/backends`, and `/1/config` with optional Bearer token auth.
