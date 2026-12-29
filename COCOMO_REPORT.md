# COCOMO II.2000 & COCOMO 81 Engineering Report — `xmrs`

## 1. Project Overview

| Attribute | Value |
| :--- | :--- |
| **Project** | `xmrs` (Pure-Rust port of XMRig `v6.27.0`) |
| **Repository** | https://github.com/Mr-Kumar-Abhishek/xmrs |
| **Language & Dependencies** | Rust (`edition = "2021"`, `std`-only, zero external crates) |
| **Currency** | **USD only** (`$11,257.20` per Person-Month, `152` hrs/PM) |

## 2. Source Lines of Code (SLOC) Breakdown

| Category | Files | Total Lines | Blank | Comments | SLOC |
| :--- | ---: | ---: | ---: | ---: | ---: |
| Rust Source & Tests (`src/**/*.rs`, `tests/*.rs`) | 17 | 2,776 | 247 | 32 | **2,497** |

## 3. COCOMO II.2000 & COCOMO 81 Estimates (`K = 2.497`, USD)

| Model | Effort $E$ (PM) | Hours (@152 h/PM) | Schedule $T$ (mo) | Team $P$ | Est. Cost (USD) |
| :--- | ---: | ---: | ---: | ---: | ---: |
| Basic COCOMO 81 — Organic | 6.27 | 953.6 | 5.02 | 1.25 | **$70,621** |
| Basic COCOMO 81 — Semi-Detached | 8.36 | 1,270.8 | 5.26 | 1.59 | **$94,115** |
| **COCOMO II.2000 — Nominal** | 8.04 | 1,222.5 | 7.12 | 1.13 | **$90,535** |
| **COCOMO II.2000 — Classical Calibrated** (`EAF = 0.464095`) | **3.49** | **530.1** | **5.36** | **0.65** | **$39,262** |

## 4. Sanitization & CI/CD Policy
- `gitleaks detect --no-git`: **0 leaks found** (`141.66 KB` scanned).
- All unit & integration tests (`cargo test --verbose`), release builds, and CLI benchmark smoke checks run inside GitHub Actions CI/CD (`.github/workflows/ci.yml`).
