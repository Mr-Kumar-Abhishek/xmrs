# Software Development Life Cycle (SDLC) — `xmrs`

## 1. Methodology
`xmrs` follows an **Iterative TDD + Agile SDLC** to port core **XMRig (`v6.27.0`)** subsystems into safe, zero-dependency Rust (`std`-only, `edition = "2021"`).

## 2. Lifecycle Phases & Quality Gates

| Phase | Deliverables | Exit Gate |
|---|---|---|
| **1. Requirements (`SRS`)** | `docs/SRS.md` (`FR-1`..`FR-10`, `NFR-1`..`NFR-6`) | All XMRig interfaces & vectors specified |
| **2. Design (`SDD`)** | `docs/SDD.md` (architecture, module boundaries, wire protocol) | Zero-dependency module graph finalized |
| **3. Test Design (`TDD`)** | `docs/TDD.md` (Red-Green-Refactor test matrix) | Standard crypto vectors & mock I/O tests defined |
| **4. Sprint Implementation** | `src/*.rs`, `src/crypto/*.rs`, `tests/integration.rs` | TDD CI stages (`--lib`, `--test integration`, `--doc`) pass 100%, zero warnings |
| **5. Verification & Security** | `cargo build --release`, legacy 4–64-bit & GPU `--bench`, `gitleaks detect` | `0` leaks, release binary passes all CLI & multi-arch checks |
| **6. Documentation & Release** | `README.md`, `docs/DEVELOPER-GUIDE.md`, `COCOMO_REPORT.md`, CI | GitHub Actions CI green (`✓`) |

## 3. Requirements Traceability Matrix (RTM)

| Requirement | Module | Verification |
|---|---|---|
| `FR-1` Algorithm Registry | `src/algorithm.rs` | Unit tests for 37 IDs & aliases |
| `FR-2` JSON & `config.json` | `src/json.rs`, `src/config.rs` | Parse `xmrig/src/config.json` + CLI flags |
| `FR-3` Job / Target / Diff | `src/job.rs` | Hex blob, nonce offset, target expansion tests |
| `FR-4` Crypto Primitives | `src/crypto/{keccak,blake2b,aes,extra_hashes,argon2}.rs` | Keccak-256, RFC 7693, FIPS 197 + HW AES, SHA-3 finalists, RFC 9106 KAT |
| `FR-5` PoW Engines | `src/crypto/{cryptonight,randomx,superscalar,kawpow,micro}.rs` | Monero CN vectors, `rx/0` vector, KawPow & 2..64-bit legacy tests |
| `FR-6` Stratum Client | `src/stratum.rs` | Mock loopback TCP login/job/submit test |
| `FR-7` Multi-Thread Workers | `src/worker.rs` | Disjoint nonce search + share channel test |
| `FR-8` Benchmark Mode | `src/bench.rs` | `--bench=16` & `--cpu-arch=i4004..r4000` CLI tests |
| `FR-9` HTTP Summary & Backends API | `src/api.rs` | Live loopback `/2/summary`, `/2/backends`, `/1/config` & Bearer auth tests |
| `FR-10` Pool Failover | `src/stratum.rs`, `src/config.rs` | Pool rotation & backoff unit tests |
