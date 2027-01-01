# COCOMO II.2000 & COCOMO 81 Engineering Report — `xmrs`

## 1. Project Overview

| Attribute | Value |
| :--- | :--- |
| **Project** | `xmrs` (Pure-Rust port of XMRig `v6.27.0`) |
| **Repository** | https://github.com/Mr-Kumar-Abhishek/xmrs |
| **Web Portal** | https://mr-kumar-abhishek.github.io/xmrs/ |
| **Release** | `v0.3.0` (`20` OS/SHAKTI/embedded targets, `41` release assets) |
| **Language & Dependencies** | Rust (`edition = "2021"`, `std` + `#![no_std]` core, zero external crates) |
| **Currency** | **USD only** (`$11,257.20` per Person-Month, `152` hrs/PM) |

## 2. Source Lines of Code (SLOC) Breakdown

| Category | Files | Total Lines | Blank | Comments | SLOC |
| :--- | ---: | ---: | ---: | ---: | ---: |
| Previous Baseline (`v0.2.0` stubs) | 20 | 5,368 | 368 | 51 | 4,949 |
| **Added Real Implementations, Legacy 4–64-bit, WASM & `1ns`/`4s` Caps** | **+6** | **+5,284** | **+342** | **+53** | **+4,889** |
| **Rust Source & Tests (`src/**/*.rs`, `tests/*.rs`)** | **26** | **10,652** | **710** | **104** | **9,838** |
| Node 24 CI/CD Workflows (`.github/workflows/*.yml`, 6 CI jobs) | 3 | 627 | 55 | 2 | 570 |
| SCSS & `nvm.sh`/Node Toolchain (`docs/scss/*.scss`, `package.json`, `.nvmrc`) | 8 | 255 | 26 | 1 | 228 |
| Engineering Docs & Man Pages (`README.md`, `docs/*.md`, `man/xmrs.*`) | 10 | 878 | 118 | 0 | 760 |
| Web Portal (`docs/*.html` incl. `wasm.html` & `releases.html`, `docs/*.wml`) | 17 | 1,251 | 60 | 0 | 1,191 |
| **Combined Full Engineering Deliverable** | **64** | **13,663** | **969** | **107** | **12,587** |

## 3. COCOMO II.2000 & COCOMO 81 Estimates (USD)

### 3.1 Core Rust Implementation (`K = 9.838`, USD)

| Model | Effort $E$ (PM) | Hours (@152 h/PM) | Schedule $T$ (mo) | Team $P$ | Est. Cost (USD) | Cost Added (vs. `K = 4.949`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: |
| Basic COCOMO 81 — Organic | 26.47 | 4,023.5 | 8.68 | 3.05 | **$297,985** | **+$153,146** |
| Basic COCOMO 81 — Semi-Detached | 38.83 | 5,902.3 | 9.00 | 4.32 | **$437,127** | **+$234,633** |
| **COCOMO II.2000 — Nominal** | 36.33 | 5,521.9 | 11.50 | 3.16 | **$408,957** | **+$216,852** |
| **COCOMO II.2000 — Classical Calibrated** (`EAF = 0.464095`) | **16.86** | **2,562.7** | **9.01** | **1.87** | **$189,795** | **+$100,640** |

### 3.2 Full Engineering Deliverable (`Rust + CI/CD + SCSS/nvm.sh + Docs/Man + Web/WASM`, `K = 12.587`, USD)

| Model | Effort $E$ (PM) | Hours (@152 h/PM) | Schedule $T$ (mo) | Team $P$ | Est. Cost (USD) | Added (vs. `K = 11.902`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: |
| Basic COCOMO 81 — Organic | 34.29 | 5,211.6 | 9.58 | 3.58 | **$385,976** | +$22,025 |
| Basic COCOMO 81 — Semi-Detached | 51.17 | 7,778.2 | 9.91 | 5.16 | **$576,056** | +$34,995 |
| **COCOMO II.2000 — Nominal** | 47.64 | 7,240.6 | 12.53 | 3.80 | **$536,244** | +$32,004 |
| **COCOMO II.2000 — Classical Calibrated** (`EAF = 0.464095`) | **22.11** | **3,360.3** | **9.82** | **2.25** | **$248,868** | **+$14,853** |

## 4. Supported Hardware & Multi-OS Release Matrix

### 4.1 CPU Architectures (`126` Profiles, `#![no_std]` Core)

| Category | Count | Supported Architectures & Vendors |
| :--- | ---: | :--- |
| **2/4/8/16/32/64-bit CISC & RISC (+Legacy 4–64-bit)** | 82 | `Intel 3002`, `BitSlice2`, `Risc2`, `4004`/`4040`, `TMS1000`, `NEC uCOM-4`, `MARC4`, `HP Saturn`, `PPS-4`, `COP400`, `HMCS40`, `TLCS-47`, `SM4`, `MB8840`, `Am2901`, `8008`/`8080`/`8085`, `Z80`, `6502`, `6800`/`6809`, `8048`/`8051`, `AVR`, `PIC`, `STM8`, `SC/MP`, `2650`, `Z8`, `SM83`, `78K0`, `68HC08`, `x86_16`, `MSP430`, `Z8000`, `PDP-11`, `PACE`, `CP1600`, `NEC V20`, `8096`, `C166`, `H8`, `DG Nova`, `H316`, `68HC16`, `x86`, `m68k`, `S390`, `ARM32`, `RISC-V 32/64`, `MIPS 32/64`, `PowerPC 32/64`, `SPARC 32/64`, `Xtensa`, `Wasm32`, `M88k`, `Am29k`, `Clipper`, `i860`, `i432`, `WE32000`, `V60`, `RX32`, `TriCore`, `OR1K`, `ColdFire`, `x86_64`, `S390x`, `AArch64`, `LoongArch64`, `R4000`, `UltraSPARC`, `POWER3–7`, `VPP500/SX` |
| **Historical Mainframes & Micros** | 20 | `ENIAC`, `IBM 704`, `IBM System/360 & 370`, `DEC PDP-8`, `DEC VAX`, `DEC Alpha`, `HP PA-RISC`, `Intel Itanium (IA-64)`, `Intel i960`, `SuperH`, `RCA CDP1802`, `Fairchild F8`, `WDC 65C816`, `TI TMS9900`, `NS32000`, `Acorn ARM2`, `Transputer`, `Cray-1 Vector`, `Elbrus E2K`, `Cell BBE` |
| **Smartphone & Mobile SoCs** | 15 | `MediaTek Dimensity/Helio`, `ARM Cortex-A32`, `ARM Cortex-A64 (A53..X925)`, `ARM Cortex-M`, `Qualcomm Snapdragon (Kryo/Oryon)`, `Apple A-Series`, `Samsung Exynos`, `Google Tensor`, `HiSilicon Kirin`, `UNISOC Tiger`, `NVIDIA Tegra`, `Xiaomi Xring`, `TI OMAP`, `Marvell PXA/XScale`, `Intel Atom Mobile` |
| **Retro, OEMs & SHAKTI RISC-V** | 9 | `AmigaM68k` (`amiga`), `Atari8Bit` (`atari-2600`..`xe`), `AtariStFalcon` (`atari-st`..`jaguar`), `FrontechX86` (`frontech`), `HclHistorical` (`hcl-8c`/`busybee`/`horizon`/`magnum`), `HclDesktop` (`hcl-infiniti`/`beanstalk`/`me`), `ShaktiEClass` (`shakti-e`/`pinaka`/`parashu`/`moushik`), `ShaktiCClass` (`shakti`/`vajra`/`risecreek`), `ShaktiIClass` (`shakti-i`) |

### 4.2 GPU & Chipset Profiles (`32` Profiles)

| Category | Count | Supported Models & Caps |
| :--- | ---: | :--- |
| **Intel Integrated GPUs** | 7 | `intel-gma` (`128` MiB), `intel-hd-legacy` (`256` MiB), `intel-hd` (`512` MiB), `intel-iris` (`256` MiB), `intel-uhd` (`512` MiB), `intel-iris-xe` (`1024` MiB), `intel-arc-igpu` (`2048` MiB, `oneAPI`) |
| **AMD / ATI Integrated GPUs** | 7 | `ati-xpress` (`128` MiB), `amd-terascale-apu` (`256` MiB), `amd-gcn-apu` (`512` MiB), `amd-igpu` Vega (`512` MiB), `amd-rdna2-igpu` (`1024` MiB), `amd-rdna3-igpu` (`2048` MiB, `ROCm`), `amd-rdna35-igpu` (`4096` MiB, `ROCm`) |
| **Retro & OEM Chipsets** | 4 | `amiga-aga` (OCS/ECS/AGA, `2` MiB), `atari-gpu` (TIA/GTIA/Shifter/VIDEL/Tom, `4` MiB), `frontech-gpu` (`256` MiB), `hcl-gpu` (`256` MiB) |
| **Mobile, Discrete & Data Center** | 14 | `arm-mali`, `qualcomm-adreno`, `broadcom-videocore`, `apple-gpu`, `intel-arc`, `nvidia-entry`, `amd-radeon`, `nvidia-rtx` (`rtx2060`..`rtx5090`), `nvidia-a100`, `intel-max`, `amd-instinct`, `nvidia-h100` (**1ns bench / 4s–2s run**), `nvidia-h200` (**1ns bench / 4s–2s run**), `nvidia-b200` |

### 4.3 Multi-OS & SHAKTI RISC-V CI/CD Release Targets (`v0.3.0` — `20` Targets)

- **Linux (`8`)**: `x86_64-unknown-linux-gnu`, `x86_64-unknown-linux-musl`, `i686-unknown-linux-gnu`, `aarch64-unknown-linux-gnu`, `armv7-unknown-linux-gnueabihf`, `riscv64gc-unknown-linux-gnu` (SHAKTI C/I-Class Linux), `powerpc64le-unknown-linux-gnu`, `s390x-unknown-linux-gnu`.
- **IIT Madras SHAKTI RISC-V Bare-Metal (`3`)**: `riscv32imac-unknown-none-elf` (E-Class), `riscv64imac-unknown-none-elf` (C-Class), `riscv64gc-unknown-none-elf` (I-Class).
- **macOS (`2`)**: `aarch64-apple-darwin`, `x86_64-apple-darwin`.
- **Windows (`3`)**: `x86_64-pc-windows-msvc`, `i686-pc-windows-msvc`, `aarch64-pc-windows-msvc`.
- **Bare-Metal / RTOS / WebAssembly `#![no_std]` (`4`)**: `thumbv6m-none-eabi`, `thumbv7em-none-eabihf`, `riscv32i-unknown-none-elf`, `wasm32-unknown-unknown`.
- *(Android, iOS, and HarmonyOS are excluded.)*

## 5. Sanitization & Node 24 CI/CD Policy
- `gitleaks detect --no-git`: **0 leaks found** (`601.69 KB` scanned).
- All unit & KAT tests (`cargo test --lib --verbose`), integration tests (`cargo test --test integration --verbose`), doc-tests, release builds, `--arch-info`, `--gpu-info`, 10 legacy CPU (`4-bit..64-bit`) & 9 GPU `--bench=16` checks, and 12 cross-arch/SHAKTI RISC-V builds run exclusively in GitHub Actions CI/CD (`.github/workflows/ci.yml`, `timeout-minutes: 4`).
- **Node 24 (`nvm.sh`), SCSS, HTML5 + WASM & Multi-Arch LLVM ASM Verification**:
  - `docs/scss/` modular Dart Sass (`sass` + `nvm.sh` Node 24) compiled to `docs/style.css`; verified **`96/96`** headless Chromium viewport checks (`240px`..`1920px`, HTML 1.0–5 + `wasm.html`, `0` overflow).
  - **HTML5 + WASM GitHub Pages Build (`src/wasm.rs` → `docs/wasm/xmrs.wasm`, `docs/wasm.html`)** vs **Native Rust/LLVM ASM** (`llvm-asm-perf-check`: `90,551`-line `x86_64` ASM, `31.25×` `opt-level=0→3` speedup, `v0.3.0` ELF parity, `1 ns` H100/H200 & `4 s` RTX/iGPU/CPU caps) verified in CI Run `53079509108` (`6/6` jobs green) and Pages Run `53079509198`.
