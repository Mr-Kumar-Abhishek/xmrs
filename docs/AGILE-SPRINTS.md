# Agile Sprint Plan — `xmrs`

## Sprint 0: Governance & Architecture
- **Stories:** Initialize `xmrs` repo, GPL-3.0 `LICENSE`, author `SDLC.md`, `SRS.md`, `SDD.md`, `TDD.md`, and `AGILE-SPRINTS.md`.
- **Acceptance:** All 5 engineering docs reviewed and committed before Rust implementation.

## Sprint 1: Core Domain & Configuration (`algorithm`, `json`, `config`, `job`)
- **Stories:** Port XMRig `Algorithm::Id` registry, implement recursive-descent JSON codec, parse XMRig `config.json` + CLI flags, implement `Job`/`JobResult` target & difficulty math.
- **Acceptance:** `T-01` through `T-04` pass.

## Sprint 2: Pure-Rust Cryptography & PoW Engines
- **Stories:** Implement Keccak-256, RFC 7693 Blake2b, FIPS 197 AES-128, CryptoNight variants, and RandomX VM interpreter.
- **Acceptance:** `T-05` through `T-09` pass against published vectors.

## Sprint 3: Networking & Worker Concurrency
- **Stories:** Implement Stratum JSON-RPC 2.0 TCP client with failover, multi-threaded CPU `WorkerPool` with atomic hashrate counters.
- **Acceptance:** `T-10` and `T-11` pass against loopback TCP mock pool.

## Sprint 4: Benchmark, HTTP API, CLI & Release
- **Stories:** Implement `--bench`, HTTP `/1/summary` & `/2/summary` API with Bearer auth, `xmrs` CLI, `DEVELOPER-GUIDE.md`, `COCOMO_REPORT.md`, CI workflow, and `Mr-Kumar-Abhishek/xmrs` GitHub release push.
- **Acceptance:** `cargo test` 100% pass, `gitleaks` 0 leaks, GitHub Actions CI green.

## Sprint 5: Real PoW Implementations, 126 CPUs (4-Bit..64-Bit Legacy) & TDD CI/CD
- **Stories:** Replace stub implementations with real HW AES-NI/ARMv8, NIST SHA-3 finalists, CryptoNight (`cn/0..2`, `cn-heavy`, `cn-lite`, `cn-pico`), RFC 9106 Argon2d, RandomX (`rx/0` VM + SuperscalarHash), KawPow, huge pages, dynamic OpenCL/CUDA runtime, `42` additional legacy processors from 4-bit onwards (`126` CPUs total) with `--cpu-arch` execution, explicit TDD CI stages (`--lib`, `--test integration`, `--doc`), and updated USD COCOMO (`9,664` SLOC / `$186,107`).
- **Acceptance:** `31/31` unit/KAT tests + `15/15` integration tests + `10` legacy CPU smoke benchmarks + `9` multi-arch targets + `3` SHAKTI RISC-V targets + `gitleaks` (`0` leaks) + GitHub Pages green.
