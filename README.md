# xmrs — Pure-Rust Port of XMRig (`v6.27.0`)

A zero-dependency, pure-Rust (`edition = "2021"`, `std` + `#![no_std]` core) port of **XMRig** supporting **2-bit, 4-bit, 8-bit, 16-bit, 32-bit, and 64-bit CISC & RISC** CPUs (`126` CPUs: `2-bit` to `64-bit` CISC & RISC, `42` legacy processors from 4-bit onwards incl. `i4040`/`PPS-4`/`Am2901`/`8008`/`8085`/`6809`/`SM83`/`PACE`/`H8`/`Nova`/`M88k`/`Am29k`/`TriCore`/`R4000`/`UltraSPARC`, historical CPUs including `ENIAC`/`IBM 360`/`VAX`/`Alpha`/`Cray`/`Itanium`/`Amiga`/`Atari`/`HCL Legacy`, desktop OEMs `Frontech` & `HCL`, IIT Madras `SHAKTI` RISC-V `E/C/I-Class`, and `15` smartphone SoCs including `MediaTek Dimensity/Helio`, `ARM Cortex-A/X/M`, `Qualcomm Snapdragon`, `Apple A-Series`, `Samsung Exynos`, `Google Tensor`, `HiSilicon Kirin`, `UNISOC`, `NVIDIA Tegra`, `Xiaomi Xring`) plus **32 GPU profiles** covering all Intel & AMD integrated GPU generations (`Intel GMA`, `HD Legacy/Modern`, `Iris`, `UHD`, `Iris Xe`, `Arc Xe-LPG/Xe2-LPG`; `ATI Xpress`, `AMD TeraScale`, `GCN`, `Vega`, `RDNA 2`, `RDNA 3`, `RDNA 3.5`), `Amiga OCS/ECS/AGA`, `Atari TIA/GTIA/Shifter/VIDEL/Tom`, `Frontech`/`HCL` onboard GPUs, `ARM Mali`, `Adreno`, `VideoCore`, up to `NVIDIA H200 / B200` & `AMD Instinct MI300X` (with a **4-second** maximum run cap (or **2 seconds** when tightened with `--hopper-2s` / `--max-run-secs=2`) enforced on `NVIDIA H100` and `NVIDIA H200` runs). Features `--arch-info`, `--cpu-arch`, `--gpu-info`, `--gpu-model`, `--hopper-2s`, `--max-run-secs`, pure-Rust CryptoNight, RandomX & 2-to-64-bit legacy `micro_pow_hash_for_arch`, Stratum JSON-RPC 2.0 client with failover, multi-threaded CPU worker pool, `--bench` mode, and HTTP `/2/summary` API.

## Architecture & Engineering Docs
- **Releases & Downloads (Linux, macOS, Windows, `#![no_std]` Embedded/WASM; excluding Android/iOS/HarmonyOS):** https://mr-kumar-abhishek.github.io/xmrs/releases.html · https://github.com/Mr-Kumar-Abhishek/xmrs/releases/latest
- **GitHub Pages (HTML 1–5, WASM & WML 1.1):** https://mr-kumar-abhishek.github.io/xmrs/ ([HTML5 + WASM Live](https://mr-kumar-abhishek.github.io/xmrs/wasm.html) · [User Guide](https://mr-kumar-abhishek.github.io/xmrs/user-guide.html) · [Developer Guide](https://mr-kumar-abhishek.github.io/xmrs/developer-guide.html) · [SDLC](https://mr-kumar-abhishek.github.io/xmrs/sdlc.html) · [SRS](https://mr-kumar-abhishek.github.io/xmrs/srs.html) · [SDD](https://mr-kumar-abhishek.github.io/xmrs/sdd.html) · [TDD](https://mr-kumar-abhishek.github.io/xmrs/tdd.html) · [Agile Sprints](https://mr-kumar-abhishek.github.io/xmrs/agile-sprints.html) · [Man Pages](https://mr-kumar-abhishek.github.io/xmrs/man.html) · [COCOMO](https://mr-kumar-abhishek.github.io/xmrs/cocomo.html))
- **Markdown & Man Pages:** [User Guide](docs/USER-GUIDE.md) · [Developer Guide](docs/DEVELOPER-GUIDE.md) · [`xmrs(1)`](man/xmrs.1) · [`xmrs(5)`](man/xmrs.5) · [SDLC](docs/SDLC.md) · [SRS](docs/SRS.md) · [SDD](docs/SDD.md) · [TDD](docs/TDD.md) · [Agile Sprints](docs/AGILE-SPRINTS.md)
- [COCOMO II.2000 & COCOMO 81 Report (USD)](COCOMO_REPORT.md)

## Quick Start (Native LLVM ASM vs HTML5 + WASM on GitHub Pages)
```sh
# 1. Native Rust/LLVM ASM build & benchmarks (1 ns H100/H200 cap, 4 s RTX/iGPU/CPU cap)
cargo build --release
./target/release/xmrs --version
./target/release/xmrs --gpu-model=h200 --bench=16 -a cn-pico -t 2 --max-run-ns=1
./target/release/xmrs --gpu-model=rtx4090 --bench=16 -a cn-pico -t 2 --max-run-secs=4
./target/release/xmrs -c config.json

# 2. GitHub Pages HTML5 + WASM module (browser-only, not for native OS/GPU)
rustup target add wasm32-unknown-unknown
cargo rustc --release --lib --no-default-features --target wasm32-unknown-unknown --crate-type cdylib

# 3. GitHub Pages SCSS transpilation (Node 24 via nvm.sh + sass)
. "$HOME/.nvm/nvm.sh" && nvm use && npm ci && npm run build:css
```

All automated tests (`cargo test --verbose`, LLVM ASM `--emit=asm`, WASM export checks, SCSS build, and CPU/GPU benchmarks) run in GitHub Actions CI/CD (`.github/workflows/ci.yml`).
