# Test-Driven Development (TDD) Specification — `xmrs`

## 1. Red-Green-Refactor Workflow
Every module is developed test-first: unit tests and standard test vectors are written alongside each module, followed by end-to-end integration tests in `tests/integration.rs`.

## 2. Test Matrix

| ID | Suite / Module | Test Cases |
|---|---|---|
| `T-01` | `algorithm.rs` | Canonical names, aliases (`rx/0`, `cn/r`, `cn-pico`), invalid names, L3 sizes |
| `T-02` | `json.rs` | Object/array/number/string/escape parsing and round-trip serialization |
| `T-03` | `config.rs` | Parse `xmrig/src/config.json`, CLI flag overrides, pool failover list |
| `T-04` | `job.rs` | 4-byte & 8-byte target expansion, `to_diff`, nonce write at offset `39`, `meets_target` |
| `T-05` | `crypto/keccak.rs` | `keccak256("")` and `keccak256("abc")` reference vectors |
| `T-06` | `crypto/blake2b.rs` | RFC 7693 `blake2b-512("")` and `blake2b-256("abc")` reference vectors |
| `T-07` | `crypto/aes.rs` | FIPS 197 Appendix B AES-128 encryption vector |
| `T-08` | `crypto/cryptonight.rs` | `cn/0`, `cn/1`, `cn/2`, `cn-pico` determinism & nonce sensitivity |
| `T-09` | `crypto/randomx.rs` | `rx/0` seed cache determinism, seed sensitivity, VM determinism |
| `T-10` | `stratum.rs` | Mock loopback TCP pool: `login` -> `job` -> `submit` -> `OK` ack |
| `T-11` | `worker.rs` | Multi-threaded worker pool finds valid share below easy target |
| `T-12` | `api.rs` | Loopback HTTP `GET /2/summary` (open & Bearer token `401`/`200`) |
| `T-13` | `xmrs` CLI | `--version`, `--help`, and `--bench=32 -a cn-pico -t 2` |
