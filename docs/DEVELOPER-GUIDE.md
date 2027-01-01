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

## 2. Module-by-Module Reference (`25` Rust Files, `9,664` SLOC)

| File | Scope | Responsibility |
| :--- | :--- | :--- |
| `src/lib.rs` | `#![no_std]` + `std` | Crate root; gates `std`-only modules behind `#[cfg(feature = "std")]` |
| `src/arch.rs` | `#![no_std]` core + `std` `/proc/cpuinfo` | `126` `CpuArch` variants (incl. `42` legacy 4..64-bit CPUs, Historical, Smartphone, Amiga/Atari/Frontech/HCL, SHAKTI RISC-V), `LegacyExecProfile`, `CpuFeatures::detect()`, `CpuProfile::detect()` |
| `src/gpu.rs` | `#![no_std]` core + `std` `/sys/class/drm` | `32` `GpuModel` profiles, `GpuTier`, `GpuBackend`, `HOPPER_MAX_RUN_SECS = 4`, `HOPPER_STRICT_MAX_RUN_SECS = 2`, `effective_max_run_secs()`, `GpuDevice::detect_all()` |
| `src/gpu_runtime.rs` | `std` | Zero-dep `dlopen`/`LoadLibraryA` loader for `libOpenCL` and `libcuda`, embedded `XMRS_OPENCL_KERNEL_SRC`, `GpuRuntimeStatus` |
| `src/algorithm.rs` | `#![no_std]` | `37` `AlgorithmId` variants, family mapping, `effective_scratchpad(width)` |
| `src/crypto/micro.rs` | `#![no_std]` | Zero-allocation `micro_pow_hash` & `micro_pow_hash_for_arch` (2/4/8/16/32/64-bit endianness-aware mixing) |
| `src/crypto/keccak.rs` | `#![no_std]` | Keccak-f[1600], Keccak-256 & `keccak1600_state` (200-byte full state) |
| `src/crypto/blake2b.rs` | `#![no_std]` | RFC 7693 Blake2b-256 / Blake2b-512 |
| `src/crypto/aes.rs` | `#![no_std]` | FIPS 197 AES-128/256, `aes_round_dec`, `expand_key_256`, HW AES-NI (`x86_64`) & ARMv8 Crypto (`aarch64`) runtime dispatch |
| `src/crypto/extra_hashes.rs` | `#![no_std]` | NIST SHA-3 finalists: `blake256`, `groestl256`, `jh256`, `skein256` (72-round Threefish-256) |
| `src/crypto/argon2.rs` | `std` | RFC 9106 Argon2d (`argon2/chukwa`, `chukwav2`, `wrkz`, RandomX 256 MiB cache) |
| `src/crypto/cryptonight.rs` | `std` | Real CryptoNight (`cn/0`, `cn/1` `tweak1_2`, `cn/2` `int_sqrt_v2`, `cn-heavy`, `cn-lite`, `cn-pico`) |
| `src/crypto/superscalar.rs` | `std` | `Blake2Generator`, `SuperscalarProgram`, `generate_superscalar`, `init_dataset_item`, `randomx_reciprocal` |
| `src/crypto/randomx.rs` | `std` | Real RandomX (`rx/0`, `rx/wow`, `rx/arq`): `AesGenerator1R4`/`4R4`, `AesHash1R4`, 256-instruction VM |
| `src/crypto/kawpow.rs` | `std` | ProgPoW 0.9.4 / KawPow (`Keccak-f800`, `KISS99`, `FNV1a`) |
| `src/crypto/mod.rs` | `#![no_std]` + `std` | Unified `hash_blob()` and `hash_blob_for_arch()` dispatchers |
| `src/json.rs` | `std` | Recursive-descent JSON parser & serializer (`JsonValue`) |
| `src/config.rs` | `std` | XMRig `config.json` parser & CLI flag parser (`--cpu-arch`, `--gpu-model`, `--hopper-2s`, `--max-run-secs`) |
| `src/job.rs` | `std` | `Job`, `JobResult`, hex codec, nonce offsets, 4/8-byte target expansion, difficulty math |
| `src/stratum.rs` | `std` | Stratum JSON-RPC 2.0 codec, TCP client, failover pool rotation, `send_keepalive()` |
| `src/worker.rs` | `std` | Shared `Arc<RandomXCache>`, `ScratchpadBuf` (`MAP_HUGETLB`/`MADV_HUGEPAGE`), `WorkerPool::start_with_options`, `wait()`, `stop()` |
| `src/bench.rs` | `std` | Deterministic `run_benchmark`, `run_benchmark_with_limit`, & `run_benchmark_for_arch` |
| `src/api.rs` | `std` | HTTP/1.1 `/1/summary`, `/2/summary`, `/1/backends`, `/2/backends`, `/1/config` with optional Bearer auth |
| `src/main.rs` | `std` | CLI entry point, `--arch-info`, `--cpu-arch`, `--gpu-info`, benchmark & Stratum mining loop |
| `tests/integration.rs` | `std` | End-to-end TDD integration suite (`15` tests: mock Stratum, HTTP auth/backends, legacy CPUs, GPUs, 2s/4s Hopper limit) |

---

## 3. Cryptographic & PoW Implementation Internals

### 3.1 Runtime-Dispatched Hardware AES (`src/crypto/aes.rs`)
- **Dual-ISA Hardware Acceleration + Portable Fallback**:
  - `x86_64`: Runtime check via `std::is_x86_feature_detected!("aes")` dispatches to `#[target_feature(enable = "aes")]` wrappers around `_mm_aesenc_si128` (`aes_round`) and `_mm_aesdec_si128` (`aes_round_dec`).
  - `aarch64`: Runtime check via `std::arch::is_aarch64_feature_detected!("aes")` dispatches to `vaeseq_u8` + `vaesmcq_u8` (encryption) and `vaesdq_u8` + `vaesimcq_u8` (decryption) with round-key XOR ordering matching x86 `AESENC`/`AESDEC`.
  - Other targets (`#![no_std]` RISC-V, ARMv7, PowerPC, s390x, WASM): Portable T-table/S-box software implementation (`SubBytes` + `ShiftRows` + `MixColumns` + `AddRoundKey` and inverse).
- **CryptoNight Key Schedule (`expand_key_256`)**: Expands a 32-byte key into 10 16-byte round keys (`[u8; 16]; 10`) using `sub_word`, `rot_word`, and `RCON` for scratchpad explode/implode.
- **Verification**: `crypto::aes::tests::hw_aes_matches_software_round_for_round` verifies bit-identical output between hardware AES and software fallback across both forward and inverse rounds.

### 3.2 CryptoNight Engine & NIST SHA-3 Finalists (`src/crypto/cryptonight.rs`, `extra_hashes.rs`, `keccak.rs`)
Every CryptoNight variant runs the full 5-stage pipeline without external crates:
1. **Keccak-1600 Sponge (`keccak1600_state`)**: Absorbs input at rate `136` bytes (`0x01` / `0x80` padding), executes `keccak_f1600` once, and returns the full `200`-byte state.
2. **Scratchpad Explode**: Expands `state[0..32]` via `expand_key_256` and encrypts `state[64..192]` in 10-round AES-256 chains across the scratchpad (`2 MiB` for `cn/0..2`, `1 MiB` for `cn-lite`, `256 KiB` for `cn-pico`, `4 MiB` for `cn-heavy`).
3. **Memory-Hard Main Loop**:
   - `cn/0`: `0x80000` (`524,288`) iterations, `mask = 0x1FFFF0`, AES round + 64-bit multiply (`mul128`).
   - `cn/1` (Monero v7): Adds `tweak1_2 = state[192..200] ^ input[35..43]` and `TWEAK1_TABLE` XOR on writeback.
   - `cn/2` (Monero v8): Adds `div_r` / `int_sqrt_v2` (integer square root) + `shuffle_add` (`chunk1`/`chunk2`/`chunk3` cross-lane updates).
   - `cn-heavy`: `0x40000` iterations, `4 MiB` scratchpad, `mix_and_propagate` across `state[64..192]`.
   - `cn-lite/0` & `cn-lite/1`: `0x40000` iterations, `1 MiB` scratchpad (`mask = 0xFFFF0`).
   - `cn-pico/0`: `0x10000` iterations, `256 KiB` (`half_mem`, `mask = 0x1FFF0`).
4. **Scratchpad Implode**: Runs `expand_key_256(&state[32..64])`, XOR-folds the scratchpad with 10-round AES-256, and writes back to `state[64..192]`.
5. **Finalization**: Permutes `state` with `keccak_f1600` and dispatches on `state[0] & 3` to `blake256` (`0`), `groestl256` (`1`), `jh256` (`2`), or 72-round Threefish-256 `skein256` (`3`).

### 3.3 RFC 9106 Argon2d & RandomX VM (`src/crypto/argon2.rs`, `superscalar.rs`, `randomx.rs`)
- **Argon2d (`argon2.rs`)**: Full RFC 9106 implementation (`H0` 64-byte Blake2b-512, variable-length `H'`, `1024`-byte blocks, `G` compression with `blaMka` 64-bit multiplication, 4 sync-point slices). Supports `argon2/chukwa`, `argon2/chukwav2`, `argon2/wrkz`, and RandomX `256 MiB` (`262,144` KiB, `3` passes, `1` lane, salt `"RandomX\x03"`).
- **SuperscalarHash (`superscalar.rs`)**:
  - `Blake2Generator`: Deterministic 64-byte Blake2b-512 PRNG seeded with `key[..60] || nonce_le`.
  - `generate_superscalar`: Models x86 decoder windows (`BUF_484`, `BUF_7333`, `BUF_3733`, `BUF_493`, `BUF_4444`, `BUF_3310`) and execution port scheduling (`P0`, `P1`, `P5`) for `SUPERSCALAR_LATENCY = 170` cycles across `8` programs (`CACHE_ACCESSES = 8`).
  - `init_dataset_item`: Executes the `8` Superscalar programs against the `256 MiB` Argon2d cache on demand in light mode, using exact `randomx_reciprocal(divisor)` (`2^63 / divisor` + `bsr` refinement).
- **RandomX VM (`randomx.rs`)**:
  - `fill_aes_1rx4` initializes the `2 MiB` (`rx/0`), `1 MiB` (`rx/wow`), or `256 KiB` (`rx/arq`) scratchpad from `blake2b_512(input)`.
  - `fill_aes_4rx4` generates `8` chains (`16` for `rx/wow`, `4` for `rx/arq`), each with `128`-byte entropy + `256` 8-byte instructions (`2,176` bytes total), masking `dst` and `src` bytes (`& 7`).
  - `compile_program` decodes cumulative opcode frequencies (`freqs: [u32; 30]`) into `DecodedInstr` (`IaddRs`, `IaddM`, `IsubR`, `IsubM`, `ImulR`, `ImulM`, `ImulhR`, `ImulhM`, `IsmulhR`, `IsmulhM`, `InegR`, `IxorR`, `IxorM`, `IrorR`, `IrolR`, `IswapR`, `FswapR`, `FaddR`, `FaddM`, `FsubR`, `FsubM`, `FscalR`, `FmulR`, `FdivM`, `FsqrtR`, `Cbranch`, `Cfround`, `Istore`, `Nop`).
  - Executes `2,048` iterations per chain across `r0..r7` (64-bit integer), `f0..f3` & `e0..e3` & `a0..a3` (dual `f64` IEEE-754 SIMD-equivalent lanes), using `DYNAMIC_MANTISSA_MASK = (1u64 << 56) - 1`, `0x7FF` 11-bit exponent mask in `get_small_positive_float_bits`, hardware IEEE-754 rounding modes (`_mm_setcsr(0x9FC0 | ((mode & 3) << 13))` on `x86_64`, `FPCR` RMode on `aarch64`), and `hash_aes_1rx4` → `blake2b_256(&reg_file)` final digest.

### 3.4 KawPow & GhostRider (`src/crypto/kawpow.rs`, `src/crypto/mod.rs`)
- **`kawpow.rs`**: Implements ProgPoW 0.9.4 / KawPow (`Keccak-f800` header+nonce absorb, `KISS99` PRNG, `FNV1a` lane/DAG mixing, and final `Keccak-f800` digest).
- **`crypto/mod.rs`**: `GhostRider` executes `cryptonight_hash(blob, AlgorithmId::CnGr0)` followed by `keccak256`.

### 3.5 Legacy Processors (`4-Bit` Onwards) & `#![no_std]` Execution (`src/arch.rs`, `src/crypto/micro.rs`)
- **`src/arch.rs`**: Defines `126` `CpuArch` variants spanning `2-bit` to `64-bit` CISC & RISC, including **42 dedicated legacy processors from 4-bit onwards** (`i4040`, `pps4`, `cop400`, `hmcs40`, `tlcs47`, `sm4`, `mb8840`, `am2901`, `i8008`, `i8085`, `m6809`, `scmp`, `s2650`, `i8048`, `z8`, `sm83`, `nec78k0`, `hc08`, `pace16`, `cp1600`, `necv20`, `i8096`, `c166`, `h8`, `dgnova`, `h316`, `hc16`, `m88k`, `am29k`, `clipper`, `i860`, `i432`, `we32000`, `necv60`, `rx32`, `tricore`, `or1k`, `coldfire`, `r4000`, `ultrasparc`, `power-legacy`, `nec-sx`), `20` historical mainframes/workstations, `15` smartphone SoCs, retro/OEM hardware (`Amiga`, `Atari`, `Frontech`, `HCL`), and IIT Madras `SHAKTI` RISC-V (`E/C/I-Class`).
- **`LegacyExecProfile` (`CpuArch::exec_profile()`)**: Reports `bit_width`, `isa_class`, `endianness`, `word_bytes`, `scratchpad_bytes`, `rounds`, `supports_full_cn`, and `supports_randomx`.
- **`micro_pow_hash_for_arch(input, arch)` (`#![no_std]`)**: Zero-heap-allocation PoW mixer using fixed stack buffers (`16 B` for 2-bit / 8 rounds, `64 B` for 4-bit / 16 rounds, `256 B` for 8-bit / 32 rounds, `4,096 B` for 16/32/64-bit / 64 rounds) with native word-width (`u16`/`u32`/`u64`) and endianness (`LE`/`BE`) ARX mixing before `blake2b_256`.
- **`hash_blob_for_arch`**: Dispatches `2/4/8/16-bit` architectures to `micro_pow_hash_for_arch` and `32/64-bit` architectures to full `hash_blob`.

---

## 4. Memory, Concurrency, Dynamic GPU Runtime & Networking

- **Huge Pages & Shared Cache (`src/worker.rs`)**:
  - `RandomXCache` is wrapped in `Arc<RandomXCache>` and shared across all worker threads instead of rebuilding the `256 MiB` Argon2d cache per thread.
  - `ScratchpadBuf` on Linux tries `mmap(..., MAP_HUGETLB)` first, falls back to `mmap` + `madvise(MADV_HUGEPAGE)` (transparent huge pages), and falls back to `Vec<u8>`, unmapping cleanly in `Drop`.
  - `WorkerPool::wait()` blocks until `max_hashes_per_thread` or `max_run_secs` completes; `WorkerPool::stop()` sets the atomic stop flag immediately.
- **Dynamic OpenCL & CUDA Loader (`src/gpu_runtime.rs`)**:
  - Loads `libOpenCL.so.1`/`libOpenCL.so` and `libcuda.so.1`/`libcuda.so` (or `OpenCL.dll`/`nvcuda.dll` on Windows) at runtime via `dlopen`/`dlsym` (`core::ffi::c_char` for cross-arch `aarch64`/`armv7`/`powerpc64le` compatibility) with zero compile-time SDK dependencies.
  - Probes OpenCL platforms/devices (`clGetPlatformIDs`, `clGetDeviceIDs`, `clGetDeviceInfo`) and CUDA devices (`cuInit`, `cuDeviceGetCount`, `cuDeviceGetName`), embeds `XMRS_OPENCL_KERNEL_SRC`, and reports honest `GpuRuntimeStatus` (`Active`, `DriverUnavailable`, `Disabled`).
- **Stratum & HTTP API (`src/stratum.rs`, `src/api.rs`, `src/main.rs`)**:
  - `StratumClient::connect_failover` returns `Result<(Self, Option<Job>), String>` so the initial login job starts mining immediately; supports 60s `send_keepalive()`, `retries`/`retry_pause` failover reconnect, and explicit TLS error reporting when `pool.tls == true`.
  - `ApiServer` serves `/1/summary`, `/2/summary` (with `hw_aes`, `huge_pages`, `cpu_features`), `/1/backends`, `/2/backends` (CPU + GPU runtime status), and `/1/config` (`403` when `http.restricted == true`), with `Authorization: Bearer <token>` enforcement (`401`/`200`).

---

## 5. Verified Known-Answer Test (KAT) Vectors

All vectors below are verified in `cargo test --lib --verbose`:

| Algorithm / Primitive | Test Name | Verified Output / Result |
| :--- | :--- | :--- |
| HW AES vs SW AES | `crypto::aes::tests::hw_aes_matches_software_round_for_round` | Bit-identical forward & inverse AES rounds |
| FIPS 197 AES-128 | `crypto::aes::tests::fips_197_appendix_b` | `3925841d02dc09fbdc118597196a0b32` |
| Keccak-256 (`""`) | `crypto::keccak::tests::keccak256_empty` | `c5d2460186f7233c927e7db2dcc703c0e500b653ca82273b7bfad8045d85a470` |
| RFC 7693 Blake2b-512 (`""`) | `crypto::blake2b::tests::blake2b_512_empty` | `786a02f742015903c6c6fd852552d272912f4740e15847618a86e217f71f5419...` |
| Blake-256 (`"abc"`) | `crypto::extra_hashes::tests::matches_nist_sha3_finalists_abc_vectors` | `05cf6125c799ee395b2b94ff8657f3d16e54b1f0f5785d3d00e1bc37e6fd740c` |
| Groestl-256 (`"abc"`) | `crypto::extra_hashes::tests::matches_nist_sha3_finalists_abc_vectors` | `f3c1bb19c048801326a7efbcf16e3d7887446249829c379e1840d1a3a1e7d4d2` |
| JH-256 (`"abc"`) | `crypto::extra_hashes::tests::matches_nist_sha3_finalists_abc_vectors` | `0977b339c3c85927071805584d5460d8f20da8389bbe97c59b1cfac291fe9527` |
| Skein-256 (`"abc"`, 72 rounds) | `crypto::extra_hashes::tests::matches_nist_sha3_finalists_abc_vectors` | `716f6e863f744b9ac22c97ec7b76ea5f5908bc5b2f67c61510bfc4751384ea7a` |
| RFC 9106 Argon2d KAT (3.1) | `crypto::argon2::tests::matches_rfc_9106_argon2d_kat` | `512b391b6f1162975371d30919734294f868e3be3984f3c1a13a4db9fabe4acb` |
| Monero `cn/0` (`"This is a test"`) | `crypto::cryptonight::tests::matches_official_monero_test_vectors` | `a084f01d1437a09c6985401b60d43554ae105802c5f5d8a9b3253649c0be6605` |
| Monero `cn/1` | `crypto::cryptonight::tests::matches_official_monero_test_vectors` | `5086a2f879cfec1d79d29ef24d67c63a192a498f8872d7fb06b95b7010f54608` |
| Monero `cn/2` | `crypto::cryptonight::tests::matches_official_monero_test_vectors` | `d28b836ba66c818d1cf4b698a61be5f41225d491c11258e9aa5550f491a7bb9d` |
| Monero `cn-lite/1` | `crypto::cryptonight::tests::matches_official_monero_test_vectors` | `3a1a35d1fb839523295d62196f86c25b1644e597920791c827df41eb0d4f894b` |
| Monero `cn-pico` | `crypto::cryptonight::tests::matches_official_monero_test_vectors` | `ea8eb7a3a65f17c11bf036d2d57c8f11e5c82850be2d0318b98b70c713c4749c` |
| RandomX `rx/0` Light Mode | `crypto::randomx::tests::matches_official_randomx_rx0_light_test_vector` | `639183aae1bf4c9a35884cb46b09cad9175f04efd7684e7262a0ac1c2f0b4e3f` |
| KawPow (ProgPoW 0.9.4) | `crypto::kawpow::tests::kawpow_is_deterministic_and_nonce_sensitive` | Deterministic & nonce-sensitive 32-byte digest |

---

## 6. Real CI/CD Benchmark Results (`--release`, `-t 2`, `--bench=16`)

Measured on GitHub Actions `ubuntu-latest` (`rustc 1.101.0`, `cargo 1.101.0`) in CI Run `53067942723`:

### 6.1 Legacy & Modern CPU Profiles (`--cpu-arch=<ARCH> --bench=16 -a cn-pico -t 2`)

| CPU Profile (`--cpu-arch`) | Bit Width | Endianness | Execution Path | Elapsed (s) | Speed (`H/s`) |
| :--- | :--- | :--- | :--- | ---: | ---: |
| `intel4004` | 4-bit | little-endian | `micro_pow_hash_for_arch` (64 B, 16 rounds) | 0.0002s | **95,501.86 H/s** |
| `i4040` | 4-bit | little-endian | `micro_pow_hash_for_arch` (64 B, 16 rounds) | 0.0002s | **91,212.79 H/s** |
| `pps4` | 4-bit | little-endian | `micro_pow_hash_for_arch` (64 B, 16 rounds) | 0.0002s | **73,623.81 H/s** |
| `am2901` | 4-bit | little-endian | `micro_pow_hash_for_arch` (64 B, 16 rounds) | 0.0002s | **105,313.74 H/s** |
| `i8008` | 8-bit | little-endian | `micro_pow_hash_for_arch` (256 B, 32 rounds) | 0.0003s | **55,622.57 H/s** |
| `m6809` | 8-bit | big-endian | `micro_pow_hash_for_arch` (256 B, 32 rounds) | 0.0003s | **49,463.78 H/s** |
| `pdp11` | 16-bit | little-endian | `micro_pow_hash_for_arch` (4,096 B, 64 rounds) | 0.0028s | **5,651.89 H/s** |
| `h8` | 16-bit | big-endian | `micro_pow_hash_for_arch` (4,096 B, 64 rounds) | 0.0034s | **4,706.83 H/s** |
| `m88k` | 32-bit | big-endian | Full `WorkerPool` (`cn-pico`, 256 KiB) | 0.0258s | **621.34 H/s** |
| `r4000` | 64-bit | big-endian | Full `WorkerPool` (`cn-pico`, 256 KiB) | 0.0300s | **534.13 H/s** |

### 6.2 GPU Profile Benchmarks (`--gpu-model=<MODEL> --bench=16 -a cn-pico -t 2`)

| GPU Profile | Runtime Cap | Elapsed (s) | Speed (`H/s`) |
| :--- | :--- | ---: | ---: |
| `h100` (`nvidia-h100`) | `max_run=4s` | 0.0294s | **543.60 H/s** |
| `h200` (`nvidia-h200`) | `max_run=4s` | 0.0256s | **624.94 H/s** |
| `h200 --hopper-2s` | `max_run=2s` | 0.0258s | **620.69 H/s** |
| `intel-arc-igpu` | unlimited | 0.0260s | **615.75 H/s** |
| `amd-rdna35-igpu` | unlimited | 0.0259s | **617.46 H/s** |
| `amiga-aga` | unlimited | 0.0260s | **614.76 H/s** |
| `atari-gpu` | unlimited | 0.0257s | **622.31 H/s** |
| `frontech-gpu` | unlimited | 0.0255s | **626.60 H/s** |
| `hcl-gpu` | unlimited | 0.0255s | **627.29 H/s** |

### 6.3 Latest CI/CD Benchmarks — Native LLVM ASM, WASM, `1 ns` H100/H200 & `4 s` CPU/GPU Caps (CI Run `53077254489`, commit `d6de0d2`)

Measured on GitHub Actions `ubuntu-latest` (`rustc 1.101.0`, `cargo 1.101.0`, `--bench=16 -a cn-pico -t 2`):
- **Native LLVM ASM (`--emit=asm`)**: `xmrs-9c1367cf6ba76d64.s` (`2.3 MB`, `90,551` lines).
- **GitHub Pages WASM (`wasm32-unknown-unknown` `cdylib`)**: `xmrs.wasm` (`8.4 KB`; `cpus=126`, `gpus=32`, `keccak_ok=1`, `blake2b_ok=1`, `micro4bit=840349215`).

#### CPU Profiles (`--max-run-secs=4`)

| CPU Profile (`--cpu-arch`) | Bit Width | Endianness / Path | Elapsed (s) | Speed (`H/s`) |
| :--- | :--- | :--- | ---: | ---: |
| Host default | 64-bit | Full `WorkerPool` (`cn-pico`, `max_run=4s`) | 0.0169s | **947.98 H/s** |
| `intel4004` | 4-bit | little-endian (`64 B`, 16r, `max_run=4s`) | 0.0001s | **138,116.78 H/s** |
| `i4040` | 4-bit | little-endian (`64 B`, 16r, `max_run=4s`) | 0.0001s | **119,214.38 H/s** |
| `pps4` | 4-bit | little-endian (`64 B`, 16r, `max_run=4s`) | 0.0001s | **138,427.46 H/s** |
| `am2901` | 4-bit | little-endian (`64 B`, 16r, `max_run=4s`) | 0.0001s | **121,498.38 H/s** |
| `i8008` | 8-bit | little-endian (`256 B`, 32r, `max_run=4s`) | 0.0001s | **109,853.14 H/s** |
| `m6809` | 8-bit | big-endian (`256 B`, 32r, `max_run=4s`) | 0.0001s | **115,107.91 H/s** |
| `pdp11` | 16-bit | little-endian (`4,096 B`, 64r, `max_run=4s`) | 0.0008s | **19,135.30 H/s** |
| `h8` | 16-bit | big-endian (`4,096 B`, 64r, `max_run=4s`) | 0.0027s | **5,915.70 H/s** |
| `m88k` | 32-bit | big-endian (`cn-pico`, `max_run=4s`) | 0.0168s | **954.51 H/s** |
| `r4000` | 64-bit | big-endian (`cn-pico`, `max_run=4s`) | 0.0167s | **956.44 H/s** |

#### GPU Profiles (NVIDIA Hopper `1 ns` Cap vs RTX / Intel Iris / AMD Radeon iGPUs / Retro `4 s` Cap)

| GPU Profile (`--gpu-model`) | Family | Time Limit | Elapsed (s) | Speed (`H/s`) |
| :--- | :--- | :--- | ---: | ---: |
| `h100` (`nvidia-h100`) | NVIDIA Hopper | `max_run=1ns` (`hashes=0`) | 0.000105s | **0.00 H/s** (immediate `1 ns` cutoff) |
| `h200` (`nvidia-h200`) | NVIDIA Hopper | `max_run=1ns` (`hashes=0`) | 0.000126s | **0.00 H/s** (immediate `1 ns` cutoff) |
| `rtx2080ti` | NVIDIA RTX 20 (Turing) | `max_run=4s` | 0.0174s | **922.11 H/s** |
| `rtx3090` | NVIDIA RTX 30 (Ampere) | `max_run=4s` | 0.0167s | **956.78 H/s** |
| `rtx4090` | NVIDIA RTX 40 (Ada) | `max_run=4s` | 0.0168s | **952.99 H/s** |
| `rtx5090` | NVIDIA RTX 50 (Blackwell) | `max_run=4s` | 0.0168s | **954.75 H/s** |
| `intel-iris` | Intel Iris iGPU | `max_run=4s` | 0.0169s | **946.17 H/s** |
| `intel-iris-xe` | Intel Iris Xe iGPU | `max_run=4s` | 0.0168s | **954.59 H/s** |
| `intel-uhd` | Intel UHD iGPU | `max_run=4s` | 0.0168s | **955.12 H/s** |
| `intel-arc-igpu` | Intel Arc iGPU | `max_run=4s` | 0.0168s | **954.95 H/s** |
| `amd-igpu` | AMD Radeon Vega iGPU | `max_run=4s` | 0.0168s | **953.45 H/s** |
| `amd-rdna2-igpu` | AMD Radeon RDNA 2 iGPU | `max_run=4s` | 0.0167s | **955.28 H/s** |
| `amd-rdna3-igpu` | AMD Radeon RDNA 3 iGPU | `max_run=4s` | 0.0169s | **945.85 H/s** |
| `amd-rdna35-igpu` | AMD Radeon RDNA 3.5 iGPU | `max_run=4s` | 0.0188s | **848.84 H/s** |
| `amiga-aga` | Commodore/Amiga AGA | `max_run=4s` | 0.0168s | **954.76 H/s** |
| `atari-gpu` | Atari Chipset | `max_run=4s` | 0.0167s | **956.07 H/s** |
| `frontech-gpu` | Frontech Onboard | `max_run=4s` | 0.0168s | **954.78 H/s** |
| `hcl-gpu` | HCL Onboard | `max_run=4s` | 0.0167s | **957.93 H/s** |

### 6.4 Multi-Arch LLVM ASM Verification & Performance Comparison (`opt-level=0` vs `opt-level=3` & `v0.3.0` vs `main`, CI Run `53079247262`)

#### Multi-Arch LLVM ASM & IR Emission (`--emit=asm,llvm-ir`)

| Target | Scope | Emitted Artifact | Lines | Size (bytes) |
| :--- | :--- | :--- | ---: | ---: |
| `x86_64-unknown-linux-gnu` | `std` lib | `.s` ASM (`aesni_insns=2`) | 90,551 | 2,304,067 |
| `x86_64-unknown-linux-gnu` | `std` lib | `.ll` LLVM IR | 94,020 | 6,401,218 |
| `aarch64-unknown-linux-gnu` | `#![no_std]` | `.s` ASM | 19,146 | 523,863 |
| `riscv64gc-unknown-linux-gnu` | `#![no_std]` | `.s` ASM | 26,111 | 655,038 |
| `riscv32imac-unknown-none-elf` | `#![no_std]` (SHAKTI E) | `.s` ASM | 24,690 | 626,061 |
| `thumbv6m-none-eabi` | `#![no_std]` (Cortex-M0+) | `.s` ASM | 32,238 | 724,490 |

#### LLVM Optimization Speedup (`opt-level=0` vs `opt-level=3`) & Previous `v0.3.0` Release Parity

| Build / Version | Workload (`-a cn-pico -t 2`) | Elapsed (s) | Measured Speed (`H/s`) | Notes |
| :--- | :--- | ---: | ---: | :--- |
| Debug (`opt-level=0`, `main`) | `--bench=16` (`WorkerPool`) | 0.6221s | **25.72 H/s** | Unoptimized baseline |
| Release (`opt-level=3`, `main`) | `--bench=16` (`WorkerPool`, `4s` cap) | 0.0199s | **803.82 H/s** | **31.25× LLVM speedup** |
| Previous `v0.3.0` (`x86_64` ELF) | `--bench=16` (`aesni_insns=2` via `objdump`) | 0.0199s | **803.95 H/s** | Parity with `main` |
| Debug (`opt-level=0`, `main`) | `--cpu-arch=intel4004 --bench=64` | 0.0005s | **140,423.55 H/s** | 4-bit `#![no_std]` |
| Release (`opt-level=3`, `main`) | `--cpu-arch=intel4004 --bench=64` (`4s` cap) | 0.0002s | **273,368.76 H/s** | **1.95× LLVM speedup** |
| Previous `v0.3.0` (`x86_64` ELF) | `--cpu-arch=intel4004 --bench=64` | 0.0002s | **286,917.03 H/s** | Parity with `main` |

---

## 7. Verified CI/CD Run Results & Test Execution Ledger

- **CI/CD-Only Testing Policy**: All unit, KAT, integration, doc-test, release build, multi-arch cross-check, and SHAKTI RISC-V build jobs run in GitHub Actions (`.github/workflows/ci.yml`, `timeout-minutes: 4`).
- **`[profile.test] opt-level = 2`** in `Cargo.toml`: Ensures the `256 MiB` Argon2d + RandomX `rx/0` light-mode KAT test executes in **`1.32s`** instead of timing out under unoptimized debug builds.
- **Cross-Arch & `#![no_std]` Targets Verified (`multi-arch-check` & `shakti-riscv-build`)**:
  - 7 Linux 32/64-bit targets: `aarch64-unknown-linux-gnu`, `riscv64gc-unknown-linux-gnu`, `powerpc64le-unknown-linux-gnu`, `loongarch64-unknown-linux-gnu`, `s390x-unknown-linux-gnu`, `i686-unknown-linux-gnu`, `armv7-unknown-linux-gnueabihf`.
  - 2 `#![no_std]` constrained targets: `thumbv6m-none-eabi`, `riscv32i-unknown-none-elf`.
  - 3 IIT Madras SHAKTI RISC-V bare-metal targets: `riscv32imac-unknown-none-elf` (E-Class), `riscv64imac-unknown-none-elf` (C-Class), `riscv64gc-unknown-none-elf` (I-Class).

| Run ID | Workflow | Commit | Outcome | Details |
| :--- | :--- | :--- | :--- | :--- |
| `53079247262` | `CI` | `0d1eef2` | **success** | All 6 jobs (`llvm-asm-perf-check` `39s`, `test-and-build` `32s`, `multi-arch-check` `30s`, `wasm-gh-pages-build` `21s`, `shakti-riscv-build` `20s`, `scss-build` `8s`) |
| `53078830005` | `CI` | `80508c5` | **success** | Verified `wasm.html` + all 5 CI jobs (`29s` max) |
| `53078829985` | `Deploy GitHub Pages` | `80508c5` | **success** | Deployed interactive `wasm.html` (`HTTP/2 200`, live `WASM Loaded`) |
| `53077254489` | `CI` | `d6de0d2` | **success** | `test-and-build` (26s: `32/32` unit, `15/15` integration, LLVM ASM `90,551` lines, `1ns` H100/H200, `4s` CPU/RTX/Intel Iris/AMD Radeon iGPU), `wasm-gh-pages-build` (20s), `shakti-riscv-build` (19s), `multi-arch-check` (37s), `scss-build` (8s) |
| `53077254448` | `Deploy GitHub Pages` | `d6de0d2` | **success** | Built `docs/wasm/xmrs.wasm` (`8.4 KB`), transpiled SCSS (`sass` + `nvm.sh`), deployed `v0.3.0` portal |
| `53075583134` | `CI` | `1617cfc` | **success** | `scss-build` (`9s`), `test-and-build` (`24s`), `shakti-riscv-build` (`19s`), `multi-arch-check` (`36s`) |
| `53075583060` | `Deploy GitHub Pages` | `1617cfc` | **success** | Deployed `nvm.sh` + `sass` SCSS pipeline (`style.css` `HTTP/2 200`) |
| `53067942723` | `CI` | `fd5bffb` | **success** | `test-and-build` (34s), `multi-arch-check` (33s), `shakti-riscv-build` (21s) |
| `53067942794` | `Deploy GitHub Pages` | `fd5bffb` | **success** | Deployed updated docs & HTML portal (`11s`) |
| `53067278308` | `CI` | `c51cca9` | **success** | `31/31` unit/KAT (`1.32s`), `15/15` integration (`2.01s`), 10 legacy CPU + 9 GPU smoke benchmarks |
| `53067278287` | `Deploy GitHub Pages` | `c51cca9` | **success** | Deployed updated COCOMO (`$186,107 USD` / `9,664` SLOC) & TDD docs |
| `53066239766` | `CI` | `4af1fb6` | **success** | `test-and-build` (22s), `multi-arch-check` (32s), `shakti-riscv-build` (20s) |
| `53065545583` | `CI` | `38c8d24` | **success** | Verified RandomX `rx/0` light-mode KAT fix (`30/30` unit + `13/13` integration) |

- **Secret Hygiene**: `gitleaks detect --source /home/userland/projects/xmrs --no-git` — **`0` leaks found** (`581.15 KB` scanned).

---

## 8. Extending `xmrs`

### Adding a New CPU Architecture
1. Add the variant to `CpuArch` and `ALL_ARCHES` in `src/arch.rs` (update the array length).
2. Add arms in `CpuArch::parse`, `name`, `bit_width`, `isa_class`, `default_endian`, `category`, and `brands`.
3. Update the `CpuArch::all_supported().len()` assertions in `src/arch.rs` and `tests/integration.rs`.

### Adding a New GPU Profile & PCI ID
1. Add the variant to `GpuModel` and `ALL_GPUS` in `src/gpu.rs` (update the array length).
2. Add arms in `GpuModel::parse`, `name`, `vendor`, `tier`, `default_backend`, `vram_mb`, and `description`.
3. Optionally map PCI device IDs in `GpuDevice::inferred_model(&self)`.

### Runtime Limit & Policy Notes
- `WorkerPool::stop()` sets `stop = true` immediately; bounded runs (`--bench` or time-limited runs) **must** call `pool.wait()` so worker threads run until `max_hashes_per_thread` or `max_run_secs` is reached.
- `effective_max_run_secs(selected, detected, override_secs, strict_hopper)` computes the minimum across any Hopper limit (`4s` default or `2s` when `strict_hopper` is true) and any explicit `--max-run-secs` override.
- **COCOMO Reporting**: `COCOMO_REPORT.md` and `docs/cocomo.html` track SLOC and **USD-only** COCOMO II.2000 & COCOMO 81 estimates without AI-tools calibration.
- **Text-Browser & Man Page Verification**: Validate HTML pages with `lynx -dump`, `w3m -dump`, `links -dump`, and `elinks -dump`; keep `man/xmrs.1` and `man/xmrs.5` identical to `docs/xmrs.1` and `docs/xmrs.5`.

---

## 9. SCSS & Web Portal Development Workflow

The `docs/` GitHub Pages portal uses **Dart Sass** (`sass` npm package, configured as a `private: true` Node.js toolchain in `package.json` with `.nvmrc` pinned to **Node 24**) to transpile modular SCSS partials into `docs/style.css`, while keeping `Cargo.toml` 100% dependency-free.

### 9.1 SCSS Module Graph (`docs/scss/`)

| File | Role |
| :--- | :--- |
| `docs/scss/style.scss` | Entrypoint composing all partials with `@use` |
| `docs/scss/_variables.scss` | Breakpoint variables (`$bp-tablet: 768px`, `$bp-mobile: 640px`, `$bp-tiny: 320px`) & `:root` CSS custom properties |
| `docs/scss/_base.scss` | Box-sizing reset, `overflow-x: clip`, fluid `clamp()` typography, word wrapping, link focus/hover states |
| `docs/scss/_layout.scss` | `.wrap`, `header`, `nav` / `nav a`, `.grid`, `.card`, and `footer` |
| `docs/scss/_components.scss` | `.stat`, `.badge`, `.ok`, `pre`, `table`, and `th`/`td` |
| `docs/scss/_responsive.scss` | `@media` breakpoints (`$bp-tablet`, `$bp-mobile`, `$bp-tiny`) & `@media print` |
| `docs/style.css` | Transpiled compressed output linked by all 11 HTML5 documentation pages |

### 9.2 Local Development Commands (`nvm.sh`)

```bash
export NVM_DIR="${NVM_DIR:-$HOME/.nvm}"
. "$NVM_DIR/nvm.sh"
nvm install && nvm use   # activates Node 24 from .nvmrc
npm ci                   # installs dart-sass from package-lock.json
npm run watch:css        # live-recompiles docs/scss/style.scss -> docs/style.css + source map
npm run build:css:dev    # one-shot expanded CSS + source map for debugging
npm run build:css        # one-shot compressed CSS (--no-source-map) for production/Pages
```

### 9.3 CI/CD & GitHub Pages Transpilation Pipeline

- **GitHub Pages (`.github/workflows/pages.yml`)**: Before `actions/upload-pages-artifact@v5`, the workflow sources `$NVM_DIR/nvm.sh` (installing `nvm-sh/nvm` `v0.40.3` if absent), runs `nvm install && nvm use` (Node 24 from `.nvmrc`), `npm ci`, and `npm run build:css` so the deployed `style.css` is always freshly transpiled from `docs/scss/`.
- **CI Validation (`.github/workflows/ci.yml`)**: The `scss-build` job sources `nvm.sh`, activates Node 24 from `.nvmrc`, runs `npm ci`, validates both `npm run build:css:dev` (with source map) and `npm run build:css` (`--style=compressed`), and verifies `test -s docs/style.css` on every push and PR (`timeout-minutes: 4`, zero Node 20 deprecation warnings).
- **Responsive & Legacy Matrix**: Verified across 15 HTML pages × 6 viewports (`240px`, `320px`, `375px`, `768px`, `1280px`, `1920px` = 90 headless Chromium checks, `0` horizontal overflow), legacy HTML 1.0–4.01 (`html1.html`–`html4.html`), and WML 1.1 (`index.wml` validated with `xmllint --noout`).

---

## 10. WASM (GitHub Pages Only) vs Native ASM/LLVM Builds & Benchmark Caps

`xmrs` strictly separates **browser-only WebAssembly** from **native LLVM ASM** compilation:

| Build Target | Compiler Pipeline | Scope & Purpose | Hardware & Runtime Limits |
| :--- | :--- | :--- | :--- |
| **WASM (`wasm32-unknown-unknown`)** | `cargo rustc --release --lib --no-default-features --target wasm32-unknown-unknown --crate-type cdylib` (`src/wasm.rs`) | **GitHub Pages browser portal ONLY** (`docs/wasm/xmrs.wasm`). Exposes `#![no_std]` self-tests (`xmrs_wasm_cpu_count`, `xmrs_wasm_gpu_count`, `xmrs_wasm_keccak256_selftest`, `xmrs_wasm_blake2b256_selftest`, `xmrs_wasm_micro_hash_4bit`). | Browser sandbox only; no native ISA intrinsics, huge pages, or CUDA/OpenCL drivers. |
| **Native ASM / LLVM** | `cargo build --release` & `cargo rustc --release --lib -- --emit=asm` | **All native CPU & GPU execution**: all **126 CPU architectures** (`84` core/historical/smartphone/SHAKTI + `42` legacy 4-bit..64-bit CPUs) and all **32 GPU profiles**. | **NVIDIA H100 & H200**: **`1 ns` benchmark cap** (`--max-run-ns=1`, `HOPPER_BENCH_MAX_RUN_NS = 1`; runtime cap `4s` / `--hopper-2s`). **All other GPUs & CPUs**: **`4 s` benchmark cap** (`--max-run-secs=4`). |

### Covered GPU Families in CI Benchmarks
- **NVIDIA Hopper (`1 ns` cap)**: `h100`, `h200` (`--max-run-ns=1`).
- **NVIDIA RTX Gaming GPUs (`4 s` cap)**: Turing (`rtx2060`..`rtx2080ti`), Ampere (`rtx3050`..`rtx3090`), Ada Lovelace (`rtx4060`..`rtx4090`), Blackwell (`rtx5070`..`rtx5090`).
- **Intel Integrated GPUs (`4 s` cap)**: `intel-gma`, `intel-hd-legacy`, `intel-hd`, `intel-iris`, `intel-uhd`, `intel-iris-xe`, `intel-arc-igpu`.
- **AMD Radeon Integrated GPUs (`4 s` cap)**: `ati-xpress`, `amd-terascale-apu`, `amd-gcn-apu`, `amd-igpu` (`vega8`/`vega11`), `amd-rdna2-igpu` (`radeon-680m`), `amd-rdna3-igpu` (`radeon-780m`), `amd-rdna35-igpu` (`radeon-890m`).
- **Retro / OEM Onboard GPUs (`4 s` cap)**: `amiga-aga`, `atari-gpu`, `frontech-gpu`, `hcl-gpu`.

### CI/CD Verification Jobs (`.github/workflows/ci.yml` & `.github/workflows/pages.yml`)
- `test-and-build`: Runs TDD unit/KAT/integration/doc-tests, release build, **`--emit=asm` LLVM assembly verification**, `1 ns` H100/H200 benchmarks, and `4 s` legacy CPU + RTX + Intel Iris/Arc + AMD Radeon iGPU + Retro/OEM GPU benchmarks.
- `wasm-gh-pages-build` (CI) & `pages.yml` (CD): Compiles `docs/wasm/xmrs.wasm` (`wasm32-unknown-unknown` `cdylib`), verifies exported WASM functions via Node 24 (`nvm.sh` + `WebAssembly.instantiate`), transpiles `docs/scss/style.scss` via `sass`, and deploys to GitHub Pages.
