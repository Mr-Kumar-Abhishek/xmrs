# COCOMO II.2000 & COCOMO 81 Engineering Report — `xmrs`

## 1. Project Overview

| Attribute | Value |
| :--- | :--- |
| **Project** | `xmrs` (Pure-Rust port of XMRig `v6.27.0`, 16-bit to 64-bit CISC & RISC) |
| **Repository** | https://github.com/Mr-Kumar-Abhishek/xmrs |
| **Language & Dependencies** | Rust (`edition = "2021"`, `std` + `#![no_std]` core, zero external crates) |
| **Currency** | **USD only** (`$11,257.20` per Person-Month, `152` hrs/PM) |

## 2. Source Lines of Code (SLOC) Breakdown

| Category | Files | Total Lines | Blank | Comments | SLOC |
| :--- | ---: | ---: | ---: | ---: | ---: |
| Rust Source & Tests (`src/**/*.rs`, `tests/*.rs`) | 18 | 3,403 | 286 | 39 | **3,078** |

## 3. COCOMO II.2000 & COCOMO 81 Estimates (`K = 3.078`, USD)

| Model | Effort $E$ (PM) | Hours (@152 h/PM) | Schedule $T$ (mo) | Team $P$ | Est. Cost (USD) |
| :--- | ---: | ---: | ---: | ---: | ---: |
| Basic COCOMO 81 — Organic | 7.81 | 1,187.8 | 5.46 | 1.43 | **$87,968** |
| Basic COCOMO 81 — Semi-Detached | 10.57 | 1,606.3 | 5.71 | 1.85 | **$118,963** |
| **COCOMO II.2000 — Nominal** | 10.12 | 1,538.7 | 7.66 | 1.32 | **$113,953** |
| **COCOMO II.2000 — Classical Calibrated** (`EAF = 0.464095`) | **4.32** | **657.0** | **5.72** | **0.76** | **$48,658** |

## 4. Sanitization & CI/CD Policy
- `gitleaks detect --no-git`: **0 leaks found** (`164.39 KB` scanned).
- All unit & integration tests (`cargo test --verbose`), release builds, `--arch-info`, `--bench=16`, and multi-architecture cross-checks (16-bit/embedded `no_std` + 32-bit + 64-bit CISC/RISC) run inside GitHub Actions CI/CD (`.github/workflows/ci.yml`, `timeout-minutes: 4`).
