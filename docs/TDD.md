# Test-Driven Development (TDD) Specification — `xmrs`

## 1. Red-Green-Refactor Workflow
Every module is developed test-first: unit tests and standard test vectors are written alongside each module, followed by end-to-end integration tests in `tests/integration.rs`.

## 2. Test Matrix

| ID | Suite / Module | Test Cases |
|---|---|---|
| `T-01` | `algorithm.rs` | Canonical names, aliases (`rx/0`, `cn/r`, `cn-pico`), invalid names, L3 sizes |
| `T-02` | `json.rs` | Object/array/number/string/escape parsing and round-trip serialization |
| `T-03` | `config.rs` | Parse `xmrig/src/config.json`, CLI flag overrides (`--cpu-arch`, `--gpu-model`, `--hopper-2s`), pool failover list |
| `T-04` | `job.rs` | 4-byte & 8-byte target expansion, `to_diff`, nonce write at offset `39`, `meets_target` |
| `T-05` | `crypto/keccak.rs` | `keccak256("")` and `keccak256("abc")` reference vectors |
| `T-06` | `crypto/blake2b.rs` | RFC 7693 `blake2b-512("")` and `blake2b-256("abc")` reference vectors |
| `T-07` | `crypto/aes.rs` | FIPS 197 Appendix B AES-128, HW AES-NI / ARMv8 Crypto vs software round-for-round parity |
| `T-08` | `crypto/cryptonight.rs` | Official Monero/XMRig vectors (`cn/0`, `cn/1`, `cn/2`, `cn-lite/1`, `cn-pico`) & nonce sensitivity |
| `T-09` | `crypto/randomx.rs` | Official `rx/0` light-mode test vector (`639183aa...`), cache determinism, VM determinism |
| `T-10` | `stratum.rs` | Mock loopback TCP pool: `login` -> `job` -> `submit` -> `OK` ack, failover & keepalive |
| `T-11` | `worker.rs` | Multi-threaded worker pool finds valid share below easy target, huge-pages & shared `RandomXCache` |
| `T-12` | `api.rs` | Loopback HTTP `GET /2/summary`, `/2/backends`, `/1/config` (open, restricted `403`, Bearer `401`/`200`) |
| `T-13` | `xmrs` CLI & Legacy CPUs | `--version`, `--help`, `--arch-info` (`126` CPUs), `--gpu-info` (`32` GPUs), `--cpu-arch=i4004..r4000 --bench=16` |
| `T-14` | `crypto/extra_hashes.rs` | NIST SHA-3 finalist vectors: `blake256`, `groestl256`, `jh256`, `skein256` |
| `T-15` | `crypto/argon2.rs` | RFC 9106 Section 5.1 Argon2d KAT vector & `chukwa`/`chukwav2`/`wrkz` hashing |
| `T-16` | `crypto/kawpow.rs` | ProgPoW 0.9.4 / KawPow deterministic hash & nonce sensitivity |
| `T-17` | `crypto/micro.rs` & `arch.rs` | `#![no_std]` width/endian-aware hashing across `126` CPUs (2/4/8/16/32/64-bit) & `CpuFeatures` |
| `T-18` | `gpu_runtime.rs` & CI/CD | Dynamic `libOpenCL`/`libcuda` probing, `cargo test --lib`, `--test integration`, `--doc`, `multi-arch-check`, `shakti-riscv-build` |
