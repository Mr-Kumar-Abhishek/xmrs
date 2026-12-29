# xmrs — Pure-Rust Port of XMRig (`v6.27.0`)

A zero-dependency, pure-Rust (`edition = "2021"`, `std` + `#![no_std]` core) port of **XMRig** supporting **16-bit, 32-bit, and 64-bit CISC & RISC** processors across all major vendors (`x86_16`, `MSP430`, `AVR`, `x86`, `m68k`, `ARMv7`, `RISC-V`, `MIPS`, `PowerPC`, `SPARC`, `x86_64`, `IBM s390x`, `AArch64`, `LoongArch64`). Features an algorithm registry, XMRig-compatible `config.json` & CLI (`--arch-info`), pure-Rust CryptoNight & RandomX engines, Stratum JSON-RPC 2.0 client with failover, multi-threaded CPU worker pool, `--bench` mode, and HTTP `/2/summary` API.

## Architecture & Engineering Docs
- [SDLC](docs/SDLC.md) · [SRS](docs/SRS.md) · [SDD](docs/SDD.md) · [TDD](docs/TDD.md) · [Agile Sprints](docs/AGILE-SPRINTS.md) · [Developer Guide](docs/DEVELOPER-GUIDE.md)
- [COCOMO II.2000 & COCOMO 81 Report (USD)](COCOMO_REPORT.md)

## Quick Start (CI/CD & CLI)
```sh
cargo build --release
./target/release/xmrs --version
./target/release/xmrs --bench=64 -a cn-pico -t 2
./target/release/xmrs -c config.json
```

All automated tests (`cargo test --verbose`) run in GitHub Actions CI/CD (`.github/workflows/ci.yml`).
