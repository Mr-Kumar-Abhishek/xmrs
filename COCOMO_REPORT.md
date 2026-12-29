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
| Rust Source & Tests (`src/**/*.rs`, `tests/*.rs`) | 20 | 5,311 | 366 | 50 | **4,895** |

## 3. COCOMO II.2000 & COCOMO 81 Estimates (`K = 4.895`, USD)

| Model | Effort $E$ (PM) | Hours (@152 h/PM) | Schedule $T$ (mo) | Team $P$ | Est. Cost (USD) |
| :--- | ---: | ---: | ---: | ---: | ---: |
| Basic COCOMO 81 — Organic | 12.72 | 1,933.3 | 6.57 | 1.94 | **$143,180** |
| Basic COCOMO 81 — Semi-Detached | 17.77 | 2,700.8 | 6.84 | 2.60 | **$200,021** |
| **COCOMO II.2000 — Nominal** | 16.86 | 2,562.8 | 9.01 | 1.87 | **$189,801** |
| **COCOMO II.2000 — Classical Calibrated** (`EAF = 0.464095`) | **7.82** | **1,189.4** | **7.06** | **1.11** | **$88,086** |

## 4. Sanitization & CI/CD Policy
- `gitleaks detect --no-git`: **0 leaks found** (`241.63 KB` scanned).
- All unit & integration tests (`cargo test --verbose`), release builds, `--arch-info`, `--gpu-info`, `--bench=16`, and multi-architecture cross-checks run inside GitHub Actions CI/CD (`.github/workflows/ci.yml`, `timeout-minutes: 4`).
