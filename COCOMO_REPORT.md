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
| **Added Real Implementations + Legacy 4–64-bit CPUs** | **+5** | **+5,094** | **+329** | **+50** | **+4,715** |
| **Rust Source & Tests (`src/**/*.rs`, `tests/*.rs`)** | **25** | **10,462** | **697** | **101** | **9,664** |
| Node 24 CI/CD Workflows (`.github/workflows/*.yml`) | 3 | 433 | 37 | 2 | 394 |
| Engineering Docs & Man Pages (`README.md`, `docs/*.md`, `man/xmrs.*`) | 11 | 808 | 107 | 0 | 701 |
| Web Portal (`docs/*.html`, `docs/*.wml` incl. `releases.html`) | 16 | 1,191 | 48 | 0 | 1,143 |
| **Combined Full Engineering Deliverable** | **55** | **12,894** | **889** | **103** | **11,902** |

## 3. COCOMO II.2000 & COCOMO 81 Estimates (USD)

### 3.1 Core Rust Implementation (`K = 9.664`, USD)

| Model | Effort $E$ (PM) | Hours (@152 h/PM) | Schedule $T$ (mo) | Team $P$ | Est. Cost (USD) | Cost Added (vs. `K = 4.949`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: |
| Basic COCOMO 81 — Organic | 25.98 | 3,948.8 | 8.62 | 3.01 | **$292,453** | **+$147,614** |
| Basic COCOMO 81 — Semi-Detached | 38.06 | 5,785.5 | 8.94 | 4.26 | **$428,477** | **+$225,983** |
| **COCOMO II.2000 — Nominal** | 35.62 | 5,414.6 | 11.43 | 3.12 | **$401,010** | **+$208,905** |
| **COCOMO II.2000 — Classical Calibrated** (`EAF = 0.464095`) | **16.53** | **2,512.9** | **8.95** | **1.85** | **$186,107** | **+$96,952** |

### 3.2 Full Engineering Deliverable (`Rust + Node 24 CI/CD + Docs/Man + Web/Releases`, `K = 11.902`, USD)

| Model | Effort $E$ (PM) | Hours (@152 h/PM) | Schedule $T$ (mo) | Team $P$ | Est. Cost (USD) | Added (vs. `K = 11.758`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: |
| Basic COCOMO 81 — Organic | 32.33 | 4,914.2 | 9.37 | 3.45 | **$363,951** | +$4,622 |
| Basic COCOMO 81 — Semi-Detached | 48.06 | 7,305.7 | 9.70 | 4.96 | **$541,061** | +$7,327 |
| **COCOMO II.2000 — Nominal** | 44.79 | 6,808.5 | 12.29 | 3.64 | **$504,240** | +$6,705 |
| **COCOMO II.2000 — Classical Calibrated** (`EAF = 0.464095`) | **20.79** | **3,159.8** | **9.63** | **2.16** | **$234,015** | **+$3,112** |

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
| **Mobile, Discrete & Data Center** | 14 | `arm-mali`, `qualcomm-adreno`, `broadcom-videocore`, `apple-gpu`, `intel-arc`, `nvidia-entry`, `amd-radeon`, `nvidia-rtx`, `nvidia-a100`, `intel-max`, `amd-instinct`, `nvidia-h100` (**4s default / 2s strict**), `nvidia-h200` (**4s default / 2s strict**), `nvidia-b200` |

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
- **Node 24-Native Workflows, `v0.3.0` Release & Man Pages (Zero Deprecation Warnings)**: Upgraded `actions/checkout@v7`, `actions/configure-pages@v6`, `actions/upload-pages-artifact@v5`, `actions/deploy-pages@v5`, `actions/upload-artifact@v7`, and `actions/download-artifact@v8` (`dtolnay/rust-toolchain@stable` is a pure `composite` shell action with no Node.js runtime, requiring no `nvm`). Verified **0 annotations / 0 Node 20 warnings** across `v0.3.0` Release (`53070890216`, `41` assets), `releases.html`, updated `xmrs(1)`/`xmrs(5)` (`nroff -man` clean), CI Run `53072614825`, and Pages Run `53072614837`.
