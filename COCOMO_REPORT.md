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
| Rust Source & Tests (`src/**/*.rs`, `tests/*.rs`) | 20 | 4,087 | 327 | 47 | **3,713** |

## 3. COCOMO II.2000 & COCOMO 81 Estimates (`K = 3.713`, USD)

| Model | Effort $E$ (PM) | Hours (@152 h/PM) | Schedule $T$ (mo) | Team $P$ | Est. Cost (USD) |
| :--- | ---: | ---: | ---: | ---: | ---: |
| Basic COCOMO 81 — Organic | 9.52 | 1,446.3 | 5.88 | 1.62 | **$107,116** |
| Basic COCOMO 81 — Semi-Detached | 13.04 | 1,981.8 | 6.14 | 2.12 | **$146,772** |
| **COCOMO II.2000 — Nominal** | 12.44 | 1,891.1 | 8.18 | 1.52 | **$140,057** |
| **COCOMO II.2000 — Classical Calibrated** (`EAF = 0.464095`) | **5.24** | **796.4** | **6.06** | **0.86** | **$58,979** |

## 4. Sanitization & CI/CD Policy
- `gitleaks detect --no-git`: **0 leaks found** (`189.77 KB` scanned).
- All unit & integration tests (`cargo test --verbose`), release builds, `--arch-info`, `--gpu-info`, `--bench=16`, and multi-architecture cross-checks run inside GitHub Actions CI/CD (`.github/workflows/ci.yml`, `timeout-minutes: 4`).
