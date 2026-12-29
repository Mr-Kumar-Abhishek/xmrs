# COCOMO II.2000 & COCOMO 81 Engineering Report — `xmrs`

## 1. Project Overview

| Attribute | Value |
| :--- | :--- |
| **Project** | `xmrs` (Pure-Rust port of XMRig `v6.27.0`, 2-bit to 64-bit CISC & RISC + Intel Iris to NVIDIA H200/B200 GPUs) |
| **Repository** | https://github.com/Mr-Kumar-Abhishek/xmrs |
| **Language & Dependencies** | Rust (`edition = "2021"`, `std` + `#![no_std]` core, zero external crates) |
| **Currency** | **USD only** (`$11,257.20` per Person-Month, `152` hrs/PM) |

## 2. Source Lines of Code (SLOC) Breakdown

| Category | Files | Total Lines | Blank | Comments | SLOC |
| :--- | ---: | ---: | ---: | ---: | ---: |
| Rust Source & Tests (`src/**/*.rs`, `tests/*.rs`) | 20 | 5,135 | 362 | 49 | **4,724** |

## 3. COCOMO II.2000 & COCOMO 81 Estimates (`K = 4.724`, USD)

| Model | Effort $E$ (PM) | Hours (@152 h/PM) | Schedule $T$ (mo) | Team $P$ | Est. Cost (USD) |
| :--- | ---: | ---: | ---: | ---: | ---: |
| Basic COCOMO 81 — Organic | 12.25 | 1,862.4 | 6.48 | 1.89 | **$137,933** |
| Basic COCOMO 81 — Semi-Detached | 17.07 | 2,595.3 | 6.75 | 2.53 | **$192,211** |
| **COCOMO II.2000 — Nominal** | 16.21 | 2,464.5 | 8.90 | 1.82 | **$182,522** |
| **COCOMO II.2000 — Classical Calibrated** (`EAF = 0.464095`) | **7.52** | **1,143.8** | **6.97** | **1.08** | **$84,708** |

## 4. Sanitization & CI/CD Policy
- `gitleaks detect --no-git`: **0 leaks found** (`233.03 KB` scanned).
- All unit & integration tests (`cargo test --verbose`), release builds, `--arch-info`, `--gpu-info`, `--bench=16`, and multi-architecture cross-checks run inside GitHub Actions CI/CD (`.github/workflows/ci.yml`, `timeout-minutes: 4`).
