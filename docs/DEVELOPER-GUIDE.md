# Developer Guide — `xmrs`

## 1. Architecture & Data Flow
`xmrs` is a pure-Rust (`edition = "2021"`, `std` + `#![no_std]` core) port of **XMRig (`v6.27.0`)** with **zero external crate dependencies** in `Cargo.toml`.

```text
  config.json / CLI flags
           │
           ▼
     Config::from_args ──► effective_max_run_secs() (H100/H200: 4s default / 2s strict)
           │
           ├──► --bench ──► run_benchmark_for_arch() ──► WorkerPool / micro_pow_hash_for_arch()
           │
           └──► StratumClient::connect_failover()
                     │
                     ├──► JobNotification ──► WorkerPool::start_with_options() ──► crypto::hash_blob()
                     │                                                                   │
                     └──◄ share_rx (mpsc) ◄──────────────────────────────────────────────┘
                     │
                     └──► ApiServer (/1/summary, /2/summary, /1/backends, /2/backends, /1/config)
```

---

## 2. Module-by-Module Reference

| File | Scope | Responsibility |
| :--- | :--- | :--- |
| `src/lib.rs` | `#![no_std]` + `std` | Crate root; gates `std`-only modules behind `#[cfg(feature = "std")]` |
| `src/arch.rs` | `#![no_std]` core + `std` `/proc/cpuinfo` | `126` `CpuArch` variants (incl. `42` legacy 4..64-bit CPUs, Historical, Smartphone, Amiga/Atari/Frontech/HCL, SHAKTI RISC-V), `LegacyExecProfile`, `CpuFeatures::detect()`, `CpuProfile::detect()` |
| `src/gpu.rs` | `#![no_std]` core + `std` `/sys/class/drm` | `32` `GpuModel` profiles, `GpuTier`, `GpuBackend`, `HOPPER_MAX_RUN_SECS = 4`, `HOPPER_STRICT_MAX_RUN_SECS = 2`, `effective_max_run_secs()`, `GpuDevice::detect_all()` |
| `src/gpu_runtime.rs` | `std` | Zero-dep `dlopen`/`LoadLibraryA` loader for `libOpenCL` and `libcuda`, embedded `XMRS_OPENCL_KERNEL_SRC`, `GpuRuntimeStatus` |
| `src/algorithm.rs` | `#![no_std]` | `37` `AlgorithmId` variants, family mapping, `effective_scratchpad(width)` |
| `src/crypto/micro.rs` | `#![no_std]` | Zero-allocation `micro_pow_hash` & `micro_pow_hash_for_arch` (2/4/8/16/32/64-bit endianness-aware mixing) |
| `src/crypto/keccak.rs` | `#![no_std]` | Keccak-f[1600], Keccak-256 & `keccak1600_state` |
| `src/crypto/blake2b.rs` | `#![no_std]` | RFC 7693 Blake2b-256 / Blake2b-512 |
| `src/crypto/aes.rs` | `#![no_std]` | FIPS 197 AES-128/256, `aes_round_dec`, `expand_key_256`, HW AES-NI (`x86_64`) & ARMv8 Crypto (`aarch64`) runtime dispatch |
| `src/crypto/extra_hashes.rs` | `#![no_std]` | NIST SHA-3 finalists: `blake256`, `groestl256`, `jh256`, `skein256` |
| `src/crypto/argon2.rs` | `std` | RFC 9106 Argon2d (`argon2/chukwa`, `chukwav2`, `wrkz`, RandomX 256 MiB cache) |
| `src/crypto/cryptonight.rs` | `std` | Real CryptoNight (`cn/0`, `cn/1` `tweak1_2`, `cn/2` `int_sqrt_v2`, `cn-heavy`, `cn-lite`, `cn-pico`) |
| `src/crypto/superscalar.rs` | `std` | `Blake2Generator`, `SuperscalarProgram`, `generate_superscalar`, `init_dataset_item`, `randomx_reciprocal` |
| `src/crypto/randomx.rs` | `std` | Real RandomX (`rx/0`, `rx/wow`, `rx/arq`): `AesGenerator1R4`/`4R4`, `AesHash1R4`, 256-instr VM |
| `src/crypto/kawpow.rs` | `std` | ProgPoW 0.9.4 / KawPow (`Keccak-f800`, `KISS99`, `FNV1a`) |
| `src/json.rs` | `std` | Recursive-descent JSON parser & serializer (`JsonValue`) |
| `src/config.rs` | `std` | XMRig `config.json` parser & CLI flag parser (`--cpu-arch`, `--gpu-model`, `--hopper-2s`, `--max-run-secs`) |
| `src/job.rs` | `std` | `Job`, `JobResult`, hex codec, nonce offsets, 4/8-byte target expansion, difficulty math |
| `src/stratum.rs` | `std` | Stratum JSON-RPC 2.0 codec, TCP client, failover pool rotation, `send_keepalive()` |
| `src/worker.rs` | `std` | Shared `Arc<RandomXCache>`, `ScratchpadBuf` (`MAP_HUGETLB`/`MADV_HUGEPAGE`), `WorkerPool::start_with_options`, `wait()`, `stop()` |
| `src/bench.rs` | `std` | Deterministic `run_benchmark`, `run_benchmark_with_limit`, & `run_benchmark_for_arch` |
| `src/api.rs` | `std` | HTTP/1.1 `/1/summary`, `/2/summary`, `/1/backends`, `/2/backends`, `/1/config` with optional Bearer auth |
| `src/main.rs` | `std` | CLI entry point, `--arch-info`, `--cpu-arch`, `--gpu-info`, benchmark & Stratum mining loop |
| `tests/integration.rs` | `std` | End-to-end TDD integration tests (mock Stratum, HTTP auth/backends, legacy CPUs, GPUs, 2s/4s Hopper limit) |

---

## 3. `#![no_std]` Core & Multi-Arch Cross-Checking
`src/lib.rs` compiles without `std` when `--no-default-features` is passed. Every core registry (`arch.rs`, `algorithm.rs`, `gpu.rs`) and primitive (`keccak.rs`, `blake2b.rs`, `aes.rs`, `micro.rs`) uses fixed stack buffers and `core` only.

CI (`multi-arch-check`) cross-checks:
- **7 Linux 32/64-bit CISC & RISC targets**: `aarch64-unknown-linux-gnu`, `riscv64gc-unknown-linux-gnu`, `powerpc64le-unknown-linux-gnu`, `loongarch64-unknown-linux-gnu`, `s390x-unknown-linux-gnu`, `i686-unknown-linux-gnu`, `armv7-unknown-linux-gnueabihf`.
- **2 `#![no_std]` embedded targets**: `thumbv6m-none-eabi`, `riscv32i-unknown-none-elf`.

---

## 4. Extending `xmrs`

### Adding a New CPU Architecture
1. Add the variant to `CpuArch` and `ALL_ARCHES` in `src/arch.rs` (update the array length).
2. Add arms in `CpuArch::parse`, `name`, `bit_width`, `isa_class`, `default_endian`, `category`, and `brands`.
3. Update the `CpuArch::all_supported().len()` assertions in `src/arch.rs` and `tests/integration.rs`.

### Adding a New GPU Profile & PCI ID
1. Add the variant to `GpuModel` and `ALL_GPUS` in `src/gpu.rs` (update the array length).
2. Add arms in `GpuModel::parse`, `name`, `vendor`, `tier`, `default_backend`, `vram_mb`, and `description`.
3. Optionally map PCI device IDs in `GpuDevice::inferred_model(&self)`.

### Runtime Limit Internals
- `WorkerPool::stop()` sets `stop = true` immediately; bounded runs (`--bench` or time-limited runs) **must** call `pool.wait()` so worker threads run until `max_hashes_per_thread` or `max_run_secs` is reached.
- `effective_max_run_secs(selected, detected, override_secs, strict_hopper)` computes the minimum across any Hopper limit (`4s` default or `2s` when `strict_hopper` is true) and any explicit `--max-run-secs` override.

---

## 5. CI/CD Testing, Sanitization & COCOMO Policy
- **CI/CD-Only Test Execution (TDD Pipeline)**: All TDD stages (`cargo test --lib --verbose`, `cargo test --test integration --verbose`, `cargo test --doc`), release builds, legacy CPU (`4-bit..64-bit`) & GPU CLI smoke checks, and multi-arch checks run exclusively in GitHub Actions (`.github/workflows/ci.yml`, `timeout-minutes: 4`).
- **Secret Hygiene**: Run `gitleaks detect --source . --no-git` before pushing (`0` leaks).
- **COCOMO Reporting**: `COCOMO_REPORT.md` and `docs/cocomo.html` track SLOC and **USD-only** COCOMO II.2000 & COCOMO 81 estimates without AI-tools calibration.
- **Text-Browser Verification**: Validate HTML pages with `lynx -dump`, `w3m -dump`, `links -dump`, and `elinks -dump`.
- **Unix Man Pages**: Maintain `man/xmrs.1` and `man/xmrs.5` alongside `docs/xmrs.1`, `docs/xmrs.5`, and `docs/man.html`; verify with `man -l` / `nroff -man`.
