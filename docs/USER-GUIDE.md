# User Guide — `xmrs`

**`xmrs`** is a zero-dependency, pure-Rust (`edition = "2021"`, `std` + `#![no_std]` core) port of **XMRig (`v6.27.0`)** supporting **84 CPU architectures** (`2-bit` to `64-bit` CISC & RISC, historical mainframes, smartphone SoCs, Amiga, Atari, Frontech, HCL, IIT Madras SHAKTI RISC-V) and **32 GPU/chipset profiles** (all `14` Intel & AMD integrated GPU generations, Amiga/Atari chipsets, Frontech/HCL onboard GPUs, mobile GPUs, and NVIDIA H100/H200/B200).

---

## 1. Installation & Building

### Prerequisites
- Rust stable toolchain (`rustc` & `cargo`).

### Build Release Binary
```sh
git clone https://github.com/Mr-Kumar-Abhishek/xmrs.git
cd xmrs
cargo build --release
./target/release/xmrs --version
```

### Library (`#![no_std]`) Usage
Disable default `std` features in `Cargo.toml` when embedding `xmrs` core (`arch`, `algorithm`, `gpu`, `crypto::{keccak,blake2b,aes,micro}`) on bare-metal or microcontroller targets:
```toml
xmrs = { path = ".", default-features = false }
```

---

## 2. Complete CLI Flag Reference

| Flag | Argument | Description |
| :--- | :--- | :--- |
| `-o`, `--url` | `HOST:PORT` | Stratum pool URL (overrides first pool) |
| `-u`, `--user` | `USERNAME` | Wallet address or pool username |
| `-p`, `--pass` | `PASSWORD` | Pool password (default `x`) |
| `-a`, `--algo` | `ALGO` | PoW algorithm (`rx/0`, `rx/wow`, `rx/arq`, `cn/0`, `cn/1`, `cn/2`, `cn-lite/0`, `cn-pico`) |
| `-t`, `--threads` | `N` | Number of CPU worker threads (`>= 1`) |
| `-c`, `--config` | `FILE` | Load XMRig-compatible JSON configuration file |
| `--bench` / `--bench=N` | `[N]` | Run deterministic benchmark (`100` hashes default, or `N`) |
| `--arch-info` | — | Print host CPU profile and all `81` supported CPU architectures |
| `--gpu-info` | — | Print detected `/sys/class/drm` GPUs and all `32` GPU profiles |
| `--gpu-model` / `--gpu-model=` | `MODEL` | Select GPU profile (`h100`, `h200`, `intel-arc-igpu`, `amd-rdna35-igpu`, `amiga-aga`, `atari-gpu`, `frontech-gpu`, `hcl-gpu`, etc.) |
| `--hopper-2s` | — | Tighten NVIDIA H100/H200 runtime cap from `4s` to `2s` |
| `--max-run-secs` / `--max-run-secs=` | `N` | Override maximum run duration in seconds (`>= 1`; H100/H200 clamped to `<= 4s`) |
| `--opencl` | — | Enable OpenCL GPU backend |
| `--cuda` | — | Enable CUDA GPU backend |
| `--http-enabled` | — | Enable loopback HTTP summary API |
| `--http-host` | `HOST` | HTTP API bind host (default `127.0.0.1`) |
| `--http-port` | `PORT` | HTTP API bind port (`0` = ephemeral OS-assigned port) |
| `--http-access-token` | `TOKEN` | Require `Authorization: Bearer <TOKEN>` on HTTP API requests |
| `--donate-level` | `N` | Donate level percentage (default `1`) |
| `-h`, `--help` | — | Display CLI help and exit |
| `-V`, `--version` | — | Display version (`xmrs 0.1.0`) and exit |

---

## 3. Configuration File (`config.json`)

`xmrs` reads XMRig-compatible `config.json` files. CLI flags override values loaded from `-c config.json`.

```json
{
  "api": {
    "worker-id": "rig-01"
  },
  "http": {
    "enabled": true,
    "host": "127.0.0.1",
    "port": 8080,
    "access-token": "replace-with-strong-token",
    "restricted": true
  },
  "cpu": {
    "enabled": true,
    "threads": 4,
    "huge-pages": true,
    "yield": true,
    "priority": null
  },
  "opencl": {
    "enabled": false
  },
  "cuda": {
    "enabled": false,
    "model": "nvidia-h200"
  },
  "gpu-model": "nvidia-h200",
  "hopper-2s": true,
  "max-run-secs": 2,
  "donate-level": 1,
  "print-time": 60,
  "retries": 5,
  "retry-pause": 5,
  "pools": [
    {
      "url": "donate.v2.xmrig.com:3333",
      "user": "YOUR_WALLET_ADDRESS",
      "pass": "x",
      "algo": "rx/0",
      "tls": false,
      "keepalive": true,
      "enabled": true
    }
  ]
}
```

---

## 4. Supported Algorithms & Scratchpad Sizing

| Algorithm | CLI Name | Scratchpad (32/64-bit) | 16-bit | 8-bit | 4-bit | 2-bit |
| :--- | :--- | ---: | ---: | ---: | ---: | ---: |
| RandomX | `rx/0` | `2048` KiB | `4096` B | `256` B | `64` B | `16` B |
| RandomWOW | `rx/wow` | `1024` KiB | `4096` B | `256` B | `64` B | `16` B |
| RandomARQ | `rx/arq` | `256` KiB | `4096` B | `256` B | `64` B | `16` B |
| CryptoNight | `cn/0`, `cn/1`, `cn/2` | `2048` KiB | `4096` B | `256` B | `64` B | `16` B |
| CryptoNight-Lite | `cn-lite/0` | `1024` KiB | `4096` B | `256` B | `64` B | `16` B |
| CryptoNight-Pico | `cn-pico` | `256` KiB | `4096` B | `256` B | `64` B | `16` B |

For `2-bit`, `4-bit`, and `8-bit` targets, `micro_pow_hash(input, width)` runs in `#![no_std]` with zero heap allocation.

---

## 5. Hardware Compatibility (`81` CPUs & `32` GPUs)

### CPUs (`81` Architectures)
- **2-bit / 4-bit / 8-bit / 16-bit / 32-bit / 64-bit CISC & RISC**: `Intel 3002`, `BitSlice2`, `Risc2`, `Intel 4004`, `TMS1000`, `NEC uCOM-4`, `MARC4`, `HP Saturn`, `8080`, `Z80`, `6502`, `6800`, `8051`, `AVR`, `PIC`, `STM8`, `x86_16`, `MSP430`, `Z8000`, `PDP-11`, `x86`, `m68k`, `S390`, `ARM32`, `RISC-V 32/64`, `MIPS 32/64`, `PowerPC 32/64`, `SPARC 32/64`, `Xtensa`, `Wasm32`, `x86_64`, `S390x`, `AArch64`, `LoongArch64`.
- **20+ Historical CPUs**: `ENIAC`, `IBM 704`, `IBM System/360 & 370`, `DEC PDP-8`, `DEC VAX`, `DEC Alpha`, `HP PA-RISC`, `Intel Itanium (IA-64)`, `Intel i960`, `SuperH`, `RCA CDP1802`, `Fairchild F8`, `WDC 65C816`, `TI TMS9900`, `NS32000`, `Acorn ARM2`, `Transputer`, `Cray-1 Vector`, `Elbrus E2K`, `Cell BBE`.
- **15 Smartphone & Mobile SoCs**: `MediaTek Dimensity/Helio` (`mediatek`, `dimensity-9400`), `ARM Cortex-A32`, `ARM Cortex-A64` (`cortex-a53`..`cortex-x925`), `ARM Cortex-M`, `Qualcomm Snapdragon` (`snapdragon`, `sd8elite`, `oryon`), `Apple A-Series`, `Samsung Exynos`, `Google Tensor`, `HiSilicon Kirin`, `UNISOC Tiger`, `NVIDIA Tegra`, `Xiaomi Xring`, `TI OMAP`, `Marvell PXA/XScale`, `Intel Atom Mobile`.
- **Amiga, Atari, Frontech, HCL & SHAKTI**: `AmigaM68k` (`amiga`), `Atari8Bit` (`atari-8bit`, `atari-2600`), `AtariStFalcon` (`atari`, `atari-falcon`), `FrontechX86` (`frontech`), `HclHistorical` (`hcl-legacy`, `hcl-busybee`), `HclDesktop` (`hcl`, `hcl-infiniti`), `ShaktiEClass` (`shakti-e`, `pinaka`, `parashu`, `moushik`), `ShaktiCClass` (`shakti`, `vajra`, `risecreek`), `ShaktiIClass` (`shakti-i`).

### GPUs & Chipsets (`32` Profiles)
- **All 7 Intel Integrated GPUs**: `intel-gma` (`128` MiB), `intel-hd-legacy` (`256` MiB), `intel-hd` (`512` MiB), `intel-iris` (`256` MiB), `intel-uhd` (`512` MiB), `intel-iris-xe` (`1024` MiB), `intel-arc-igpu` (`2048` MiB, `oneAPI`).
- **All 7 AMD / ATI Integrated GPUs**: `ati-xpress` (`128` MiB), `amd-terascale-apu` (`256` MiB), `amd-gcn-apu` (`512` MiB), `amd-igpu` Vega (`512` MiB), `amd-rdna2-igpu` (`1024` MiB), `amd-rdna3-igpu` (`2048` MiB, `ROCm`), `amd-rdna35-igpu` (`4096` MiB, `ROCm`).
- **Amiga, Atari, Frontech & HCL**: `amiga-aga` (`2` MiB), `atari-gpu` (`4` MiB), `frontech-gpu` (`256` MiB), `hcl-gpu` (`256` MiB).
- **Mobile, Discrete & Data Center**: `arm-mali`, `qualcomm-adreno`, `broadcom-videocore`, `apple-gpu`, `intel-arc`, `nvidia-entry`, `amd-radeon`, `nvidia-rtx`, `nvidia-a100`, `intel-max`, `amd-instinct`, `nvidia-h100`, `nvidia-h200`, `nvidia-b200`.

---

## 6. NVIDIA H100 & H200 Runtime Cap (`4s` Default / `2s` Strict)

To prevent runaway compute on Hopper data-center GPUs, `xmrs` enforces:
- **Default cap (`4s`)**: Selecting `--gpu-model=h100` / `--gpu-model=h200` or detecting an NVIDIA H100/H200 PCI device ID in `/sys/class/drm` caps both `--bench` and Stratum mining runs at **4 seconds**. Any `--max-run-secs` value `> 4` is clamped down to `4s`.
- **Strict cap (`2s`)**: Pass `--hopper-2s` or `--max-run-secs=2` (or `"hopper-2s": true` in `config.json`) to tighten H100/H200 runs to **2 seconds**:
```sh
./target/release/xmrs --gpu-model=h200 --hopper-2s --bench=1000000 -a cn-pico -t 2
```

---

## 7. HTTP Summary API (`/1/summary` & `/2/summary`)

Start with `--http-enabled --http-host 127.0.0.1 --http-port 8080 --http-access-token mytoken`:
```sh
curl -H "Authorization: Bearer mytoken" http://127.0.0.1:8080/2/summary
```
Key JSON fields returned:
- `version`, `kind` (`"xmrs"`), `arch`, `isa_class`, `bit_width`, `endianness`, `cpu_brand`
- `gpu_devices_detected`, `gpu_profiles_supported`, `hopper_max_run_secs` (`4`), `hopper_strict_max_run_secs` (`2`)
- `worker_id`, `algo`, `threads`, `uptime`, `results.shares_good`, `results.shares_total`, `results.hashes_total`, `hashrate.total`

---

## 8. Unix Manual Pages (`xmrs(1)` & `xmrs(5)`)
View directly from the repository or install locally without `sudo`:
```sh
man -l man/xmrs.1
man -l man/xmrs.5
```

## 9. Troubleshooting
- **`--gpu-model` rejected**: Run `./target/release/xmrs --gpu-info` to list all `32` canonical names.
- **401 Unauthorized on HTTP API**: Ensure `Authorization: Bearer <token>` matches `--http-access-token`.
- **Stratum connection fails**: Check pool `url`, firewall rules, and failover pool entries in `config.json`.
