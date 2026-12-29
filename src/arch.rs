//! Multi-architecture registry & detection (16-bit, 32-bit, 64-bit CISC & RISC).

use core::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BitWidth {
    Bit16,
    Bit32,
    Bit64,
}

impl BitWidth {
    pub const fn current() -> Self {
        #[cfg(target_pointer_width = "16")]
        {
            Self::Bit16
        }
        #[cfg(target_pointer_width = "32")]
        {
            Self::Bit32
        }
        #[cfg(target_pointer_width = "64")]
        {
            Self::Bit64
        }
    }

    pub const fn bits(self) -> u8 {
        match self {
            Self::Bit16 => 16,
            Self::Bit32 => 32,
            Self::Bit64 => 64,
        }
    }
}

impl fmt::Display for BitWidth {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}-bit", self.bits())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum IsaClass {
    Cisc,
    Risc,
}

impl IsaClass {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Cisc => "CISC",
            Self::Risc => "RISC",
        }
    }
}

impl fmt::Display for IsaClass {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Endianness {
    Little,
    Big,
}

impl Endianness {
    pub const fn current() -> Self {
        #[cfg(target_endian = "little")]
        {
            Self::Little
        }
        #[cfg(target_endian = "big")]
        {
            Self::Big
        }
    }

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Little => "little-endian",
            Self::Big => "big-endian",
        }
    }
}

impl fmt::Display for Endianness {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CpuArch {
    // 16-bit CISC
    X86_16,
    Msp430,
    Z8000,
    Pdp11,
    // 16-bit RISC
    Avr,
    Risc16,
    // 32-bit CISC
    X86,
    M68k,
    S390,
    // 32-bit RISC
    Arm32,
    RiscV32,
    Mips32,
    PowerPc32,
    Sparc32,
    Xtensa,
    Wasm32,
    // 64-bit CISC
    X86_64,
    S390x,
    // 64-bit RISC
    Aarch64,
    RiscV64,
    PowerPc64,
    Sparc64,
    Mips64,
    LoongArch64,
}

const ALL_ARCHES: [CpuArch; 24] = [
    CpuArch::X86_16,
    CpuArch::Msp430,
    CpuArch::Z8000,
    CpuArch::Pdp11,
    CpuArch::Avr,
    CpuArch::Risc16,
    CpuArch::X86,
    CpuArch::M68k,
    CpuArch::S390,
    CpuArch::Arm32,
    CpuArch::RiscV32,
    CpuArch::Mips32,
    CpuArch::PowerPc32,
    CpuArch::Sparc32,
    CpuArch::Xtensa,
    CpuArch::Wasm32,
    CpuArch::X86_64,
    CpuArch::S390x,
    CpuArch::Aarch64,
    CpuArch::RiscV64,
    CpuArch::PowerPc64,
    CpuArch::Sparc64,
    CpuArch::Mips64,
    CpuArch::LoongArch64,
];

impl CpuArch {
    pub const fn all_supported() -> &'static [CpuArch] {
        &ALL_ARCHES
    }

    pub const fn current() -> Self {
        #[cfg(target_arch = "x86_64")]
        {
            Self::X86_64
        }
        #[cfg(target_arch = "x86")]
        {
            Self::X86
        }
        #[cfg(target_arch = "aarch64")]
        {
            Self::Aarch64
        }
        #[cfg(target_arch = "arm")]
        {
            Self::Arm32
        }
        #[cfg(target_arch = "riscv64")]
        {
            Self::RiscV64
        }
        #[cfg(target_arch = "riscv32")]
        {
            Self::RiscV32
        }
        #[cfg(target_arch = "powerpc64")]
        {
            Self::PowerPc64
        }
        #[cfg(target_arch = "powerpc")]
        {
            Self::PowerPc32
        }
        #[cfg(target_arch = "s390x")]
        {
            Self::S390x
        }
        #[cfg(target_arch = "loongarch64")]
        {
            Self::LoongArch64
        }
        #[cfg(target_arch = "mips64")]
        {
            Self::Mips64
        }
        #[cfg(target_arch = "mips")]
        {
            Self::Mips32
        }
        #[cfg(target_arch = "sparc64")]
        {
            Self::Sparc64
        }
        #[cfg(target_arch = "sparc")]
        {
            Self::Sparc32
        }
        #[cfg(target_arch = "m68k")]
        {
            Self::M68k
        }
        #[cfg(target_arch = "msp430")]
        {
            Self::Msp430
        }
        #[cfg(target_arch = "avr")]
        {
            Self::Avr
        }
        #[cfg(target_arch = "wasm32")]
        {
            Self::Wasm32
        }
        #[cfg(not(any(
            target_arch = "x86_64",
            target_arch = "x86",
            target_arch = "aarch64",
            target_arch = "arm",
            target_arch = "riscv64",
            target_arch = "riscv32",
            target_arch = "powerpc64",
            target_arch = "powerpc",
            target_arch = "s390x",
            target_arch = "loongarch64",
            target_arch = "mips64",
            target_arch = "mips",
            target_arch = "sparc64",
            target_arch = "sparc",
            target_arch = "m68k",
            target_arch = "msp430",
            target_arch = "avr",
            target_arch = "wasm32"
        )))]
        {
            Self::Risc16
        }
    }

    pub fn parse(name: &str) -> Option<Self> {
        let mut buf = [0u8; 32];
        let bytes = name.as_bytes();
        if bytes.len() > buf.len() {
            return None;
        }
        for (i, &b) in bytes.iter().enumerate() {
            buf[i] = b.to_ascii_lowercase();
        }
        let s = core::str::from_utf8(&buf[..bytes.len()]).ok()?;
        match s.trim() {
            "x86_16" | "8086" | "80286" | "i8086" => Some(Self::X86_16),
            "msp430" => Some(Self::Msp430),
            "z8000" => Some(Self::Z8000),
            "pdp11" | "pdp-11" => Some(Self::Pdp11),
            "avr" => Some(Self::Avr),
            "risc16" | "thumb16" => Some(Self::Risc16),
            "x86" | "i386" | "i686" | "ia32" => Some(Self::X86),
            "m68k" | "68000" => Some(Self::M68k),
            "s390" => Some(Self::S390),
            "arm" | "arm32" | "armv7" | "armv7l" => Some(Self::Arm32),
            "riscv32" | "rv32" => Some(Self::RiscV32),
            "mips" | "mips32" => Some(Self::Mips32),
            "powerpc" | "powerpc32" | "ppc" | "ppc32" => Some(Self::PowerPc32),
            "sparc" | "sparc32" => Some(Self::Sparc32),
            "xtensa" => Some(Self::Xtensa),
            "wasm32" => Some(Self::Wasm32),
            "x86_64" | "amd64" | "x64" => Some(Self::X86_64),
            "s390x" => Some(Self::S390x),
            "aarch64" | "arm64" => Some(Self::Aarch64),
            "riscv64" | "rv64" => Some(Self::RiscV64),
            "powerpc64" | "ppc64" | "ppc64le" => Some(Self::PowerPc64),
            "sparc64" => Some(Self::Sparc64),
            "mips64" | "mips64el" => Some(Self::Mips64),
            "loongarch64" => Some(Self::LoongArch64),
            _ => None,
        }
    }

    pub const fn name(self) -> &'static str {
        match self {
            Self::X86_16 => "x86_16",
            Self::Msp430 => "msp430",
            Self::Z8000 => "z8000",
            Self::Pdp11 => "pdp11",
            Self::Avr => "avr",
            Self::Risc16 => "risc16",
            Self::X86 => "x86",
            Self::M68k => "m68k",
            Self::S390 => "s390",
            Self::Arm32 => "arm32",
            Self::RiscV32 => "riscv32",
            Self::Mips32 => "mips32",
            Self::PowerPc32 => "powerpc32",
            Self::Sparc32 => "sparc32",
            Self::Xtensa => "xtensa",
            Self::Wasm32 => "wasm32",
            Self::X86_64 => "x86_64",
            Self::S390x => "s390x",
            Self::Aarch64 => "aarch64",
            Self::RiscV64 => "riscv64",
            Self::PowerPc64 => "powerpc64",
            Self::Sparc64 => "sparc64",
            Self::Mips64 => "mips64",
            Self::LoongArch64 => "loongarch64",
        }
    }

    pub const fn bit_width(self) -> BitWidth {
        match self {
            Self::X86_16 | Self::Msp430 | Self::Z8000 | Self::Pdp11 | Self::Avr | Self::Risc16 => {
                BitWidth::Bit16
            }
            Self::X86
            | Self::M68k
            | Self::S390
            | Self::Arm32
            | Self::RiscV32
            | Self::Mips32
            | Self::PowerPc32
            | Self::Sparc32
            | Self::Xtensa
            | Self::Wasm32 => BitWidth::Bit32,
            Self::X86_64
            | Self::S390x
            | Self::Aarch64
            | Self::RiscV64
            | Self::PowerPc64
            | Self::Sparc64
            | Self::Mips64
            | Self::LoongArch64 => BitWidth::Bit64,
        }
    }

    pub const fn isa_class(self) -> IsaClass {
        match self {
            Self::X86_16
            | Self::Msp430
            | Self::Z8000
            | Self::Pdp11
            | Self::X86
            | Self::M68k
            | Self::S390
            | Self::X86_64
            | Self::S390x => IsaClass::Cisc,
            Self::Avr
            | Self::Risc16
            | Self::Arm32
            | Self::RiscV32
            | Self::Mips32
            | Self::PowerPc32
            | Self::Sparc32
            | Self::Xtensa
            | Self::Wasm32
            | Self::Aarch64
            | Self::RiscV64
            | Self::PowerPc64
            | Self::Sparc64
            | Self::Mips64
            | Self::LoongArch64 => IsaClass::Risc,
        }
    }

    pub const fn default_endian(self) -> Endianness {
        match self {
            Self::M68k | Self::S390 | Self::S390x | Self::Sparc32 | Self::Sparc64 => Endianness::Big,
            _ => Endianness::Little,
        }
    }

    pub const fn brands(self) -> &'static str {
        match self {
            Self::X86_16 => "Intel (8086/80286), AMD, NEC (V20/V30), Cyrix, Harris",
            Self::Msp430 => "Texas Instruments (MSP430)",
            Self::Z8000 => "Zilog (Z8001/Z8002), AMD",
            Self::Pdp11 => "DEC (PDP-11/LSI-11)",
            Self::Avr => "Microchip / Atmel (AVR ATmega/ATtiny)",
            Self::Risc16 => "ARM Thumb-16, Microchip PIC24/dsPIC, OpenRISC-16",
            Self::X86 => "Intel, AMD, VIA, Cyrix, Transmeta, DM&P Vortex86",
            Self::M68k => "Motorola / Freescale / NXP (68000..68060, ColdFire)",
            Self::S390 => "IBM (ESA/390)",
            Self::Arm32 => "ARM, Qualcomm, Broadcom, TI, NXP, Apple, STMicro",
            Self::RiscV32 => "SiFive, Espressif (ESP32-C3/C6), WCH, Andes",
            Self::Mips32 => "MIPS, Broadcom, MediaTek, Ingenic, Microchip PIC32",
            Self::PowerPc32 => "IBM, Motorola / Freescale / NXP (PowerPC G3/G4/e500)",
            Self::Sparc32 => "Sun Microsystems, Cobham Gaisler (LEON)",
            Self::Xtensa => "Cadence Tensilica, Espressif (ESP32/ESP32-S3)",
            Self::Wasm32 => "WebAssembly 32-bit Portable Virtual ISA",
            Self::X86_64 => "Intel, AMD, VIA / Centaur, Zhaoxin, Hygon",
            Self::S390x => "IBM (z/Architecture, IBM Z, LinuxONE)",
            Self::Aarch64 => "ARM, Apple Silicon, AWS Graviton, Ampere, Qualcomm, Huawei Kunpeng, Fujitsu A64FX, Nvidia Grace, Rockchip, MediaTek",
            Self::RiscV64 => "SiFive, StarFive, T-Head, SpacemiT, Ventana, Tenstorrent",
            Self::PowerPc64 => "IBM (POWER8 / POWER9 / POWER10 / POWER11), Raptor",
            Self::Sparc64 => "Oracle (SPARC M/T), Fujitsu (SPARC64)",
            Self::Mips64 => "Loongson (2F/3A), Cavium Octeon, Broadcom XLP",
            Self::LoongArch64 => "Loongson (3A5000 / 3A6000 / 3C5000)",
        }
    }

    pub const fn recommended_scratchpad_bytes(self) -> usize {
        match self.bit_width() {
            BitWidth::Bit16 => 4096,
            BitWidth::Bit32 | BitWidth::Bit64 => 262_144,
        }
    }
}

impl fmt::Display for CpuArch {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

#[cfg(feature = "std")]
#[derive(Debug, Clone)]
pub struct CpuProfile {
    pub arch: CpuArch,
    pub bit_width: BitWidth,
    pub isa_class: IsaClass,
    pub endianness: Endianness,
    pub brand: String,
    pub supported_brands: &'static str,
}

#[cfg(feature = "std")]
impl CpuProfile {
    pub fn detect() -> Self {
        let arch = CpuArch::current();
        let brand = detect_host_brand().unwrap_or_else(|| arch.brands().to_string());
        Self {
            arch,
            bit_width: BitWidth::current(),
            isa_class: arch.isa_class(),
            endianness: Endianness::current(),
            brand,
            supported_brands: arch.brands(),
        }
    }
}

#[cfg(feature = "std")]
fn detect_host_brand() -> Option<String> {
    let raw = std::fs::read_to_string("/proc/cpuinfo").ok()?;
    for prefix in ["model name", "Hardware", "Processor", "cpu", "CPU implementer"] {
        for line in raw.lines() {
            if let Some((k, v)) = line.split_once(':') {
                if k.trim().eq_ignore_ascii_case(prefix) {
                    let val = v.trim();
                    if !val.is_empty() {
                        return Some(val.to_string());
                    }
                }
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn covers_16_to_64_bit_cisc_and_risc() {
        let mut has_16_cisc = false;
        let mut has_16_risc = false;
        let mut has_32_cisc = false;
        let mut has_32_risc = false;
        let mut has_64_cisc = false;
        let mut has_64_risc = false;

        for &arch in CpuArch::all_supported() {
            assert_eq!(CpuArch::parse(arch.name()), Some(arch));
            assert!(!arch.brands().is_empty());
            match (arch.bit_width(), arch.isa_class()) {
                (BitWidth::Bit16, IsaClass::Cisc) => {
                    has_16_cisc = true;
                    assert!(arch.recommended_scratchpad_bytes() <= 8192);
                }
                (BitWidth::Bit16, IsaClass::Risc) => {
                    has_16_risc = true;
                    assert!(arch.recommended_scratchpad_bytes() <= 8192);
                }
                (BitWidth::Bit32, IsaClass::Cisc) => has_32_cisc = true,
                (BitWidth::Bit32, IsaClass::Risc) => has_32_risc = true,
                (BitWidth::Bit64, IsaClass::Cisc) => has_64_cisc = true,
                (BitWidth::Bit64, IsaClass::Risc) => has_64_risc = true,
            }
        }

        assert!(has_16_cisc && has_16_risc);
        assert!(has_32_cisc && has_32_risc);
        assert!(has_64_cisc && has_64_risc);
    }

    #[test]
    fn detects_current_host_profile() {
        let profile = CpuProfile::detect();
        assert!(!profile.brand.is_empty());
        assert!(!profile.supported_brands.is_empty());
    }
}
