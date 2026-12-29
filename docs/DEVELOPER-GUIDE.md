# Developer Guide — `xmrs`

## 1. Overview
`xmrs` is a pure-Rust (`std`-only, `edition = "2021"`) port of **XMRig (`v6.27.0`)** with zero external crate dependencies.

## 2. Module Map
- `src/arch.rs` — 2-bit, 4-bit, 8-bit, 16-bit, 32-bit, and 64-bit CISC & RISC architecture registry (`81` CPUs including historical CPUs, `Amiga`, `Atari`, `Frontech`, `HCL`, and `15` smartphone SoCs: `MediaTek`, `ARM Cortex`, `Snapdragon`, `Exynos`, `Tensor`, `Kirin`, `UNISOC`, `Apple A-Series`), host `/proc/cpuinfo` brand detection, and `no_std` scratchpad sizing.
- `src/gpu.rs` — GPU registry & adaptive launch planner (`32` profiles including all `14` Intel & AMD integrated GPU generations from `GMA` / `ATI Xpress` to `Arc Xe2-LPG` / `RDNA 3.5`, `Amiga OCS/ECS/AGA`, `Atari` chipsets, `Frontech`/`HCL` onboard GPUs, plus `ARM Mali`, `Adreno`, `VideoCore`, `NVIDIA H200` / `B200`, `AMD Instinct`), `HOPPER_MAX_RUN_SECS = 4` / `HOPPER_STRICT_MAX_RUN_SECS = 2` runtime cap for `H100`/`H200`, and Linux `/sys/class/drm` PCI detection.
- `src/crypto/micro.rs` — Zero-allocation `2`/`4`/`8`-bit microcontroller PoW mixer (`micro_pow_hash`).
- `src/algorithm.rs` — 37 `AlgorithmId` variants, family mapping, L2/L3 memory sizing, iteration counts.
- `src/json.rs` — Recursive-descent JSON parser and serializer (`JsonValue`).
- `src/config.rs` — XMRig `config.json` loader and CLI argument parser.
- `src/job.rs` — `Job`, `JobResult`, hex codec, nonce offsets, 4/8-byte target expansion, difficulty math.
- `src/crypto/{keccak,blake2b,aes,cryptonight,randomx,mod}.rs` — Pure-Rust cryptographic primitives and PoW engines.
- `src/stratum.rs` — Stratum JSON-RPC 2.0 codec, TCP client, and failover pool rotation.
- `src/worker.rs` — Multi-threaded CPU `WorkerPool` with atomic hash counters and `mpsc` share channel.
- `src/bench.rs` — Deterministic `--bench` runner.
- `src/api.rs` — HTTP/1.1 `/1/summary` & `/2/summary` server with optional Bearer auth.
- `tests/integration.rs` — End-to-end integration tests.

## 3. CI/CD Testing Policy
All unit and integration tests (`cargo test --verbose`), release builds (`cargo build --release`), and CLI benchmark smoke checks run inside GitHub Actions CI/CD (`.github/workflows/ci.yml`) on the latest stable Rust/Cargo toolchain.
