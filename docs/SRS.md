# Software Requirements Specification (SRS) — `xmrs`

## 1. Purpose
`xmrs` is a pure-Rust (`std`-only) port of **XMRig (`v6.27.0`)** providing memory-safe algorithm registry, XMRig-compatible configuration, Stratum JSON-RPC 2.0 client, pure-Rust cryptographic primitives and PoW engines (`CryptoNight` family & `RandomX` VM), multi-threaded CPU worker pool, benchmark runner, and HTTP summary API.

## 2. Functional Requirements
- **`FR-1` Algorithm Registry:** Support XMRig `Algorithm::Id` hex identifiers (`CN_0` `0x63150000`, `CN_1`, `CN_2`, `CN_R`, `CN_LITE_0`, `CN_LITE_1`, `CN_HEAVY_0`, `CN_PICO_0`, `RX_0` `0x72151200`, `RX_V2`, `RX_WOW`, `RX_ARQ`, `AR2_CHUKWA`, `KAWPOW_RVN`, `GHOSTRIDER_RTM`, etc.), family classification, scratchpad sizing, and iteration counts.
- **`FR-2` Configuration & CLI:** Parse XMRig's `config.json` format (`pools`, `cpu`, `randomx`, `http`, `api`, `donate-level`) and standard CLI flags (`-c/--config`, `-o/--url`, `-u/--user`, `-p/--pass`, `-a/--algo`, `-t/--threads`, `--bench`, `--http-enabled`, `--http-host`, `--http-port`, `--http-access-token`, `--donate-level`, `-V/--version`, `-h/--help`).
- **`FR-3` Job & Difficulty Math:** Decode hex block blobs (up to `408` bytes), write 32-bit/64-bit nonces at `nonce_offset()` (`39`), expand 4-byte and 8-byte compact targets, compute `to_diff(target) = u64::MAX / target`, and verify `meets_target(hash)`.
- **`FR-4` Cryptographic Primitives:** Implement Keccak-f[1600] / Keccak-256, RFC 7693 Blake2b-256 / Blake2b-512, and FIPS 197 AES-128 key expansion + round encryption in safe Rust.
- **`FR-5` PoW Engines:** Implement CryptoNight (`cn/0`, `cn/1`, `cn/2`, `cn-lite/0`, `cn-pico`) and RandomX (`rx/0`, `rx/wow`, `rx/arq`) seed-keyed cache + deterministic 8-register VM interpreter.
- **`FR-6` Stratum JSON-RPC 2.0:** Implement `login`, `job` notification, `submit`, `keepalived`, and error parsing over TCP with newline-delimited JSON.
- **`FR-7` Multi-Threaded CPU Workers:** Partition nonces across `N` worker threads with atomic stop flags, atomic hash counters, and `mpsc` share submission channel.
- **`FR-8` Benchmark Mode:** Support `--bench=<N>` deterministic hash benchmarking reporting total hashes, elapsed seconds, and `H/s`.
- **`FR-9` HTTP Summary API:** Serve `GET /2/summary` and `GET /1/summary` JSON over TCP with optional `Authorization: Bearer <token>` enforcement.
- **`FR-10` Pool Failover:** Support multiple configured pools with sequential failover rotation and configurable retry pause.

## 3. Non-Functional Requirements
- **`NFR-1` Memory Safety:** Pure safe Rust (`#![forbid(unsafe_code)]` where practical, zero raw pointer arithmetic).
- **`NFR-2` Zero External Dependencies:** Standard library (`std`) only in `Cargo.toml`.
- **`NFR-3` Multi-Architecture & GPU Portability (2-bit to 64-bit CISC/RISC + Lowest-to-Flagship GPUs):** Support `2-bit`, `4-bit`, `8-bit`, `16-bit`, `32-bit`, and `64-bit` CISC & RISC CPUs (`84` CPU architectures spanning `2-bit` to `64-bit` CISC & RISC, historical CPUs such as `ENIAC`/`IBM System/360`/`DEC VAX`/`Alpha`/`Cray`/`Itanium`/`Amiga`/`Atari`/`HCL Legacy`, `Frontech` & `HCL` desktop hardware, IIT Madras `SHAKTI` RISC-V `E/C/I-Class`, and `15` smartphone/mobile SoCs including `MediaTek`, `ARM Cortex`, `Qualcomm Snapdragon`, `Apple A-Series`, `Samsung Exynos`, `Google Tensor`, `HiSilicon Kirin`, `UNISOC`, with `micro_pow_hash` for `2`/`4`/`8`-bit targets and `#![no_std]` core) plus `32` GPU profiles spanning all Intel & AMD integrated GPU generations (`Intel GMA` -> `Arc Xe2-LPG`, `ATI Xpress` -> `AMD RDNA 3.5`), `Amiga OCS/ECS/AGA`, `Atari TIA/GTIA/Shifter/VIDEL/Tom`, `Frontech`/`HCL` onboard GPUs, `ARM Mali`, `Qualcomm Adreno`, `Broadcom VideoCore` up to data-center flagships (`NVIDIA H100`, `NVIDIA H200`, `NVIDIA B200`, `AMD Instinct MI300X`), with a **4-second** default maximum run cap (`HOPPER_MAX_RUN_SECS = 4`, tightenable to **2 seconds** via `HOPPER_STRICT_MAX_RUN_SECS = 2` / `--hopper-2s` / `--max-run-secs=2`) enforced on `NVIDIA H100` and `NVIDIA H200` runs (`--gpu-model` or `/sys/class/drm` PCI detection).
- **`NFR-4` Determinism:** Crypto primitives match published NIST / RFC / Ethereum test vectors bit-for-bit.
- **`NFR-5` Observability:** Live hashrate (`10s`, `60s`, total) and share acceptance/rejection counters.
- **`NFR-6` Security Hygiene:** Zero hardcoded secrets; verified clean by `gitleaks`.
