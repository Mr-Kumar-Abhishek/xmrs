# COCOMO II.2000 & COCOMO 81 Engineering Report — `xmrs`

## 1. Project Overview

| Attribute | Value |
| :--- | :--- |
| **Project** | `xmrs` (Pure-Rust port of XMRig `v6.27.0`) |
| **Repository** | https://github.com/Mr-Kumar-Abhishek/xmrs |
| **Web Portal** | https://mr-kumar-abhishek.github.io/xmrs/ |
| **Release** | `v0.2.0` (`20` OS/SHAKTI/embedded targets, `41` release assets) |
| **Language & Dependencies** | Rust (`edition = "2021"`, `std` + `#![no_std]` core, zero external crates) |
| **Currency** | **USD only** (`$11,257.20` per Person-Month, `152` hrs/PM) |

## 2. Source Lines of Code (SLOC) Breakdown

| Category | Files | Total Lines | Blank | Comments | SLOC |
| :--- | ---: | ---: | ---: | ---: | ---: |
| Rust Source & Tests (`src/**/*.rs`, `tests/*.rs`) | 20 | 5,368 | 368 | 51 | **4,949** |

## 3. COCOMO II.2000 & COCOMO 81 Estimates (`K = 4.949`, USD)

| Model | Effort $E$ (PM) | Hours (@152 h/PM) | Schedule $T$ (mo) | Team $P$ | Est. Cost (USD) |
| :--- | ---: | ---: | ---: | ---: | ---: |
| Basic COCOMO 81 — Organic | 12.87 | 1,955.7 | 6.60 | 1.95 | **$144,839** |
| Basic COCOMO 81 — Semi-Detached | 17.99 | 2,734.2 | 6.87 | 2.62 | **$202,494** |
| **COCOMO II.2000 — Nominal** | 17.07 | 2,593.9 | 9.04 | 1.89 | **$192,105** |
| **COCOMO II.2000 — Classical Calibrated** (`EAF = 0.464095`) | **7.92** | **1,203.8** | **7.09** | **1.12** | **$89,155** |

## 4. Supported Hardware & Multi-OS Release Matrix

### 4.1 CPU Architectures (`84` Profiles, `#![no_std]` Core)

| Category | Count | Supported Architectures & Vendors |
| :--- | ---: | :--- |
| **2/4/8/16/32/64-bit CISC & RISC** | 40 | `Intel 3002`, `BitSlice2`, `Risc2`, `Intel 4004`, `TMS1000`, `NEC uCOM-4`, `MARC4`, `HP Saturn`, `8080`, `Z80`, `6502`, `6800`, `8051`, `AVR`, `PIC`, `STM8`, `x86_16`, `MSP430`, `Z8000`, `PDP-11`, `x86`, `m68k`, `S390`, `ARM32`, `RISC-V 32/64`, `MIPS 32/64`, `PowerPC 32/64`, `SPARC 32/64`, `Xtensa`, `Wasm32`, `x86_64`, `S390x`, `AArch64`, `LoongArch64` |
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

### 4.3 Multi-OS & SHAKTI RISC-V CI/CD Release Targets (`v0.2.0` — `20` Targets)

- **Linux (`8`)**: `x86_64-unknown-linux-gnu`, `x86_64-unknown-linux-musl`, `i686-unknown-linux-gnu`, `aarch64-unknown-linux-gnu`, `armv7-unknown-linux-gnueabihf`, `riscv64gc-unknown-linux-gnu` (SHAKTI C/I-Class Linux), `powerpc64le-unknown-linux-gnu`, `s390x-unknown-linux-gnu`.
- **IIT Madras SHAKTI RISC-V Bare-Metal (`3`)**: `riscv32imac-unknown-none-elf` (E-Class), `riscv64imac-unknown-none-elf` (C-Class), `riscv64gc-unknown-none-elf` (I-Class).
- **macOS (`2`)**: `aarch64-apple-darwin`, `x86_64-apple-darwin`.
- **Windows (`3`)**: `x86_64-pc-windows-msvc`, `i686-pc-windows-msvc`, `aarch64-pc-windows-msvc`.
- **Bare-Metal / RTOS / WebAssembly `#![no_std]` (`4`)**: `thumbv6m-none-eabi`, `thumbv7em-none-eabihf`, `riscv32i-unknown-none-elf`, `wasm32-unknown-unknown`.
- *(Android, iOS, and HarmonyOS are excluded.)*

## 5. Sanitization & CI/CD Policy
- `gitleaks detect --no-git`: **0 leaks found** (`344.74 KB` scanned).
- All unit & integration tests (`cargo test --verbose`), release builds, `--arch-info`, `--gpu-info`, `--bench=16`, and multi-architecture cross-checks run exclusively in GitHub Actions CI/CD (`.github/workflows/ci.yml`, `timeout-minutes: 4`).
