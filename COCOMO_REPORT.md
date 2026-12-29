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
| Rust Source & Tests (`src/**/*.rs`, `tests/*.rs`) | 20 | 4,436 | 349 | 47 | **4,040** |

## 3. COCOMO II.2000 & COCOMO 81 Estimates (`K = 4.040`, USD)

| Model | Effort $E$ (PM) | Hours (@152 h/PM) | Schedule $T$ (mo) | Team $P$ | Est. Cost (USD) |
| :--- | ---: | ---: | ---: | ---: | ---: |
| Basic COCOMO 81 — Organic | 10.40 | 1,580.4 | 6.09 | 1.71 | **$117,042** |
| Basic COCOMO 81 — Semi-Detached | 14.33 | 2,178.3 | 6.35 | 2.26 | **$161,324** |
| **COCOMO II.2000 — Nominal** | 13.65 | 2,075.0 | 8.42 | 1.62 | **$153,679** |
| **COCOMO II.2000 — Classical Calibrated** (`EAF = 0.464095`) | **6.34** | **963.0** | **6.60** | **0.96** | **$71,322** |

## 4. Sanitization & CI/CD Policy
- `gitleaks detect --no-git`: **0 leaks found** (`203.86 KB` scanned).
- All unit & integration tests (`cargo test --verbose`), release builds, `--arch-info`, `--gpu-info`, `--bench=16`, and multi-architecture cross-checks run inside GitHub Actions CI/CD (`.github/workflows/ci.yml`, `timeout-minutes: 4`).
