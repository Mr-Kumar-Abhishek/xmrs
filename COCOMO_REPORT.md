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
| Rust Source & Tests (`src/**/*.rs`, `tests/*.rs`) | 20 | 4,678 | 353 | 47 | **4,278** |

## 3. COCOMO II.2000 & COCOMO 81 Estimates (`K = 4.278`, USD)

| Model | Effort $E$ (PM) | Hours (@152 h/PM) | Schedule $T$ (mo) | Team $P$ | Est. Cost (USD) |
| :--- | ---: | ---: | ---: | ---: | ---: |
| Basic COCOMO 81 — Organic | 11.04 | 1,678.3 | 6.23 | 1.77 | **$124,292** |
| Basic COCOMO 81 — Semi-Detached | 15.28 | 2,322.5 | 6.49 | 2.35 | **$172,005** |
| **COCOMO II.2000 — Nominal** | 14.54 | 2,209.9 | 8.59 | 1.69 | **$163,664** |
| **COCOMO II.2000 — Classical Calibrated** (`EAF = 0.464095`) | **6.75** | **1,025.6** | **6.73** | **1.00** | **$75,956** |

## 4. Sanitization & CI/CD Policy
- `gitleaks detect --no-git`: **0 leaks found** (`214.41 KB` scanned).
- All unit & integration tests (`cargo test --verbose`), release builds, `--arch-info`, `--gpu-info`, `--bench=16`, and multi-architecture cross-checks run inside GitHub Actions CI/CD (`.github/workflows/ci.yml`, `timeout-minutes: 4`).
