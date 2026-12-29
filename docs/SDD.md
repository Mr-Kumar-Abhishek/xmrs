# Software Design Document (SDD) — `xmrs`

## 1. Architecture Overview

```mermaid
flowchart TD
    CLI["main.rs (CLI & Config)"] --> CFG["config.rs + json.rs"]
    CLI --> BENCH["bench.rs (--bench)"]
    CLI --> API["api.rs (HTTP /2/summary)"]
    CLI --> STRATUM["stratum.rs (TCP JSON-RPC 2.0)"]
    CLI --> POOL["worker.rs (WorkerPool)"]
    STRATUM --> JOB["job.rs (Job / JobResult)"]
    POOL --> JOB
    POOL --> CRYPTO["crypto/mod.rs"]
    BENCH --> CRYPTO
    CRYPTO --> CN["cryptonight.rs (Keccak + AES-128)"]
    CRYPTO --> RX["randomx.rs (Blake2b + 8-Reg VM)"]
    JOB --> ALGO["algorithm.rs (37 AlgorithmIds)"]
```

## 2. Module Responsibilities
- **`algorithm.rs`**: `AlgorithmId` enum, `AlgorithmFamily`, name/alias parser, L2/L3 scratchpad sizes, and iteration counts.
- **`json.rs`**: Recursive-descent JSON parser & serializer (`JsonValue`) for `config.json`, Stratum RPC, and HTTP API output.
- **`config.rs`**: XMRig-compatible `Config` structs, JSON loader, defaults, and CLI argument overrides.
- **`job.rs`**: `Job` (hex blob, seed hash, 4/8-byte target, difficulty, NiceHash mask) and `JobResult` (job ID, nonce, 32-byte result hash).
- **`crypto/`**: Pure-Rust `keccak.rs`, `blake2b.rs`, `aes.rs`, `cryptonight.rs`, `randomx.rs`, and unified `hash_blob()` dispatcher.
- **`stratum.rs`**: Non-blocking/timeout TCP Stratum JSON-RPC 2.0 client, codec, and failover pool rotation.
- **`worker.rs`**: Multi-threaded `WorkerPool` with `Arc<AtomicU64>` hash counters, per-thread disjoint nonce strides, and `mpsc::Sender<JobResult>`.
- **`bench.rs`**: Deterministic `--bench` runner reporting hashes, elapsed time, and `H/s`.
- **`api.rs`**: Loopback HTTP/1.1 listener serving `/1/summary` and `/2/summary` with optional Bearer token auth.
