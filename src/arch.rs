//! Multi-architecture registry & detection (16-bit, 32-bit, 64-bit CISC & RISC).

use core::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BitWidth {
    Bit2,
    Bit4,
    Bit8,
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
            Self::Bit2 => 2,
            Self::Bit4 => 4,
            Self::Bit8 => 8,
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
pub enum CpuCategory {
    Historical,
    Smartphone,
    Embedded,
    DesktopServer,
}

impl CpuCategory {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Historical => "Historical",
            Self::Smartphone => "Smartphone/Mobile",
            Self::Embedded => "Embedded/MCU",
            Self::DesktopServer => "Desktop/Server",
        }
    }
}

impl fmt::Display for CpuCategory {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CpuArch {
    // 2-bit CISC & RISC
    Intel3002,
    BitSlice2,
    Risc2,
    // 4-bit CISC & RISC
    Intel4004,
    Intel4040,
    Tms1000,
    NecUcom4,
    Marc4,
    Saturn4,
    RockwellPps4,
    NationalCop400,
    HitachiHmcs40,
    ToshibaTlcs47,
    SharpSm4,
    FujitsuMb8840,
    AmdAm2901,
    // 8-bit CISC & RISC
    Intel8008,
    Intel8080,
    Intel8085,
    Z80,
    Mos6502,
    M6800,
    Motorola6809,
    Intel8051,
    Intel8048,
    Avr8,
    Pic8,
    Stm8,
    NationalScmp,
    Signetics2650,
    ZilogZ8,
    SharpSm83,
    Nec78k0,
    Freescale68hc08,
    // 16-bit CISC
    X86_16,
    Msp430,
    Z8000,
    Pdp11,
    NationalPace,
    GiCp1600,
    NecV20,
    Intel8096,
    InfineonC166,
    RenesasH8,
    Honeywell316,
    Freescale68hc16,
    // 16-bit RISC
    Avr,
    Risc16,
    DataGeneralNova,
    // 32-bit CISC
    X86,
    M68k,
    S390,
    IntelI432,
    AtntWe32000,
    NecV60,
    RenesasRx,
    ColdFire,
    // 32-bit RISC
    Arm32,
    RiscV32,
    Mips32,
    PowerPc32,
    Sparc32,
    Xtensa,
    Wasm32,
    Motorola88k,
    Amd29k,
    FairchildClipper,
    IntelI860,
    InfineonTriCore,
    OpenRisc,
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
    MipsR4000,
    SunUltraSparc,
    IbmPower64,
    FujitsuVpp,
    // Historical CPUs (Mainframe, Minicomputer, Early Micro, Vector, Workstation)
    EniacVacuum,
    Ibm704,
    IbmSystem360,
    DecPdp8,
    DecVax,
    DecAlpha,
    HpPaRisc,
    IntelItanium,
    IntelI960,
    SuperH,
    Rca1802,
    FairchildF8,
    Wdc65816,
    TiTms9900,
    Ns32000,
    AcornArm2,
    Transputer,
    CrayVector,
    Elbrus,
    CellBbe,
    // Smartphone & Mobile SoC CPUs (MediaTek, Cortex, Snapdragon, Exynos, Tensor, Kirin, Apple A, etc.)
    ArmCortexA32,
    ArmCortexA64,
    ArmCortexM,
    QualcommSnapdragon,
    MediaTekDimensity,
    AppleASeries,
    SamsungExynos,
    GoogleTensor,
    HiSiliconKirin,
    UnisocTiger,
    NvidiaTegra,
    XiaomiXring,
    TiOmap,
    MarvellPxa,
    IntelAtomMobile,
    // Retro & Regional OEM Hardware (Amiga, Atari, Frontech, HCL)
    AmigaM68k,
    Atari8Bit,
    AtariStFalcon,
    FrontechX86,
    HclHistorical,
    HclDesktop,
    // IIT Madras SHAKTI RISC-V Processors (E-Class, C-Class, I/M/S/H/T-Class)
    ShaktiEClass,
    ShaktiCClass,
    ShaktiIClass,
}

const ALL_ARCHES: [CpuArch; 126] = [
    CpuArch::Intel3002,
    CpuArch::BitSlice2,
    CpuArch::Risc2,
    CpuArch::Intel4004,
    CpuArch::Intel4040,
    CpuArch::Tms1000,
    CpuArch::NecUcom4,
    CpuArch::Marc4,
    CpuArch::Saturn4,
    CpuArch::RockwellPps4,
    CpuArch::NationalCop400,
    CpuArch::HitachiHmcs40,
    CpuArch::ToshibaTlcs47,
    CpuArch::SharpSm4,
    CpuArch::FujitsuMb8840,
    CpuArch::AmdAm2901,
    CpuArch::Intel8008,
    CpuArch::Intel8080,
    CpuArch::Intel8085,
    CpuArch::Z80,
    CpuArch::Mos6502,
    CpuArch::M6800,
    CpuArch::Motorola6809,
    CpuArch::Intel8051,
    CpuArch::Intel8048,
    CpuArch::Avr8,
    CpuArch::Pic8,
    CpuArch::Stm8,
    CpuArch::NationalScmp,
    CpuArch::Signetics2650,
    CpuArch::ZilogZ8,
    CpuArch::SharpSm83,
    CpuArch::Nec78k0,
    CpuArch::Freescale68hc08,
    CpuArch::X86_16,
    CpuArch::Msp430,
    CpuArch::Z8000,
    CpuArch::Pdp11,
    CpuArch::NationalPace,
    CpuArch::GiCp1600,
    CpuArch::NecV20,
    CpuArch::Intel8096,
    CpuArch::InfineonC166,
    CpuArch::RenesasH8,
    CpuArch::Honeywell316,
    CpuArch::Freescale68hc16,
    CpuArch::Avr,
    CpuArch::Risc16,
    CpuArch::DataGeneralNova,
    CpuArch::X86,
    CpuArch::M68k,
    CpuArch::S390,
    CpuArch::IntelI432,
    CpuArch::AtntWe32000,
    CpuArch::NecV60,
    CpuArch::RenesasRx,
    CpuArch::ColdFire,
    CpuArch::Arm32,
    CpuArch::RiscV32,
    CpuArch::Mips32,
    CpuArch::PowerPc32,
    CpuArch::Sparc32,
    CpuArch::Xtensa,
    CpuArch::Wasm32,
    CpuArch::Motorola88k,
    CpuArch::Amd29k,
    CpuArch::FairchildClipper,
    CpuArch::IntelI860,
    CpuArch::InfineonTriCore,
    CpuArch::OpenRisc,
    CpuArch::X86_64,
    CpuArch::S390x,
    CpuArch::Aarch64,
    CpuArch::RiscV64,
    CpuArch::PowerPc64,
    CpuArch::Sparc64,
    CpuArch::Mips64,
    CpuArch::LoongArch64,
    CpuArch::MipsR4000,
    CpuArch::SunUltraSparc,
    CpuArch::IbmPower64,
    CpuArch::FujitsuVpp,
    CpuArch::EniacVacuum,
    CpuArch::Ibm704,
    CpuArch::IbmSystem360,
    CpuArch::DecPdp8,
    CpuArch::DecVax,
    CpuArch::DecAlpha,
    CpuArch::HpPaRisc,
    CpuArch::IntelItanium,
    CpuArch::IntelI960,
    CpuArch::SuperH,
    CpuArch::Rca1802,
    CpuArch::FairchildF8,
    CpuArch::Wdc65816,
    CpuArch::TiTms9900,
    CpuArch::Ns32000,
    CpuArch::AcornArm2,
    CpuArch::Transputer,
    CpuArch::CrayVector,
    CpuArch::Elbrus,
    CpuArch::CellBbe,
    CpuArch::ArmCortexA32,
    CpuArch::ArmCortexA64,
    CpuArch::ArmCortexM,
    CpuArch::QualcommSnapdragon,
    CpuArch::MediaTekDimensity,
    CpuArch::AppleASeries,
    CpuArch::SamsungExynos,
    CpuArch::GoogleTensor,
    CpuArch::HiSiliconKirin,
    CpuArch::UnisocTiger,
    CpuArch::NvidiaTegra,
    CpuArch::XiaomiXring,
    CpuArch::TiOmap,
    CpuArch::MarvellPxa,
    CpuArch::IntelAtomMobile,
    CpuArch::AmigaM68k,
    CpuArch::Atari8Bit,
    CpuArch::AtariStFalcon,
    CpuArch::FrontechX86,
    CpuArch::HclHistorical,
    CpuArch::HclDesktop,
    CpuArch::ShaktiEClass,
    CpuArch::ShaktiCClass,
    CpuArch::ShaktiIClass,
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
            "intel3002" | "3002" => Some(Self::Intel3002),
            "bitslice2" | "slice2" => Some(Self::BitSlice2),
            "risc2" => Some(Self::Risc2),
            "intel4004" | "i4004" | "4004" => Some(Self::Intel4004),
            "i4040" | "4040" | "intel4040" => Some(Self::Intel4040),
            "tms1000" => Some(Self::Tms1000),
            "necucom4" | "ucom4" => Some(Self::NecUcom4),
            "marc4" => Some(Self::Marc4),
            "saturn4" | "saturn" => Some(Self::Saturn4),
            "pps4" | "pps-4" | "rockwell-pps4" => Some(Self::RockwellPps4),
            "cop400" | "cop420" | "ns-cop400" => Some(Self::NationalCop400),
            "hmcs40" | "hd44790" | "hitachi-4bit" => Some(Self::HitachiHmcs40),
            "tlcs47" | "tmp47c" | "toshiba-4bit" => Some(Self::ToshibaTlcs47),
            "sm4" | "sm5xx" | "sm510" | "sharp-4bit" => Some(Self::SharpSm4),
            "mb8840" | "mb8850" | "fujitsu-4bit" => Some(Self::FujitsuMb8840),
            "am2901" | "am2903" | "am2900-4bit" => Some(Self::AmdAm2901),
            "i8008" | "8008" | "intel8008" => Some(Self::Intel8008),
            "intel8080" | "8080" => Some(Self::Intel8080),
            "i8085" | "8085" | "8085a" => Some(Self::Intel8085),
            "z80" | "ez80" => Some(Self::Z80),
            "mos6502" | "6502" | "65c02" => Some(Self::Mos6502),
            "m6800" | "6800" => Some(Self::M6800),
            "m6809" | "6809" | "mc6809" | "hd6309" => Some(Self::Motorola6809),
            "intel8051" | "8051" | "mcs51" => Some(Self::Intel8051),
            "i8048" | "8048" | "8049" | "mcs48" | "mcs-48" => Some(Self::Intel8048),
            "avr8" => Some(Self::Avr8),
            "pic8" | "pic16" | "pic18" => Some(Self::Pic8),
            "stm8" => Some(Self::Stm8),
            "scmp" | "ins8060" | "sc/mp" => Some(Self::NationalScmp),
            "s2650" | "2650" | "signetics-2650" => Some(Self::Signetics2650),
            "z8" | "ez8" | "zilog-z8" => Some(Self::ZilogZ8),
            "sm83" | "lr35902" | "gameboy" => Some(Self::SharpSm83),
            "nec78k0" | "78k0" | "rl78" => Some(Self::Nec78k0),
            "hc08" | "68hc05" | "68hc08" | "68hc11" | "68hc12" => Some(Self::Freescale68hc08),
            "x86_16" | "8086" | "80286" | "i8086" => Some(Self::X86_16),
            "msp430" => Some(Self::Msp430),
            "z8000" => Some(Self::Z8000),
            "pdp11" | "pdp-11" => Some(Self::Pdp11),
            "pace16" | "pace" | "imp16" | "ins8900" => Some(Self::NationalPace),
            "cp1600" | "cp1610" | "intellivision" => Some(Self::GiCp1600),
            "necv20" | "v20" | "v30" | "v33" | "nec-v20" => Some(Self::NecV20),
            "i8096" | "8096" | "80196" | "mcs96" | "mcs-96" => Some(Self::Intel8096),
            "c166" | "c167" | "xc166" | "st10" => Some(Self::InfineonC166),
            "h8" | "h8s" | "h8sx" | "m16c" | "r8c" => Some(Self::RenesasH8),
            "h316" | "ddp116" | "h516" | "honeywell-316" => Some(Self::Honeywell316),
            "hc16" | "68hc16" | "s12x" | "star12" => Some(Self::Freescale68hc16),
            "avr" => Some(Self::Avr),
            "risc16" | "thumb16" => Some(Self::Risc16),
            "dgnova" | "nova" | "dg-nova" | "eclipse" => Some(Self::DataGeneralNova),
            "x86" | "i386" | "i686" | "ia32" => Some(Self::X86),
            "m68k" | "68000" => Some(Self::M68k),
            "s390" => Some(Self::S390),
            "i432" | "iapx432" | "iapx-432" => Some(Self::IntelI432),
            "we32000" | "we32100" | "bellmac32" => Some(Self::AtntWe32000),
            "necv60" | "v60" | "v70" | "v80" | "v850" => Some(Self::NecV60),
            "rx32" | "renesas-rx" | "rx600" | "rx700" => Some(Self::RenesasRx),
            "coldfire" | "mcf5200" | "mcf5400" => Some(Self::ColdFire),
            "arm" | "arm32" | "armv7" | "armv7l" => Some(Self::Arm32),
            "riscv32" | "rv32" => Some(Self::RiscV32),
            "mips" | "mips32" => Some(Self::Mips32),
            "powerpc" | "powerpc32" | "ppc" | "ppc32" => Some(Self::PowerPc32),
            "sparc" | "sparc32" => Some(Self::Sparc32),
            "xtensa" => Some(Self::Xtensa),
            "wasm32" => Some(Self::Wasm32),
            "m88k" | "88000" | "88100" | "88110" => Some(Self::Motorola88k),
            "am29k" | "am29000" | "am29050" | "29k" => Some(Self::Amd29k),
            "clipper" | "c100" | "c300" | "c400" => Some(Self::FairchildClipper),
            "i860" | "860" | "intel-i860" => Some(Self::IntelI860),
            "tricore" | "aurix" | "tc1796" | "tc397" => Some(Self::InfineonTriCore),
            "or1k" | "openrisc" | "or1200" => Some(Self::OpenRisc),
            "x86_64" | "amd64" | "x64" => Some(Self::X86_64),
            "s390x" => Some(Self::S390x),
            "aarch64" | "arm64" => Some(Self::Aarch64),
            "riscv64" | "rv64" => Some(Self::RiscV64),
            "powerpc64" | "ppc64" | "ppc64le" => Some(Self::PowerPc64),
            "sparc64" => Some(Self::Sparc64),
            "mips64" | "mips64el" => Some(Self::Mips64),
            "loongarch64" => Some(Self::LoongArch64),
            "r4000" | "r4400" | "r10000" | "mips-r4000" => Some(Self::MipsR4000),
            "ultrasparc" | "niagara" | "sparc-t1" => Some(Self::SunUltraSparc),
            "power-legacy" | "power3" | "power4" | "power5" | "power6" | "power7" => {
                Some(Self::IbmPower64)
            }
            "nec-sx" | "vpp500" | "sx-aurora" | "sx4" => Some(Self::FujitsuVpp),
            "eniac" => Some(Self::EniacVacuum),
            "ibm704" => Some(Self::Ibm704),
            "s360" | "s370" | "ibm360" => Some(Self::IbmSystem360),
            "pdp8" | "pdp-8" => Some(Self::DecPdp8),
            "vax" | "vax11" => Some(Self::DecVax),
            "alpha" | "alpha64" => Some(Self::DecAlpha),
            "parisc" | "hppa" => Some(Self::HpPaRisc),
            "ia64" | "itanium" => Some(Self::IntelItanium),
            "i960" => Some(Self::IntelI960),
            "sh" | "superh" | "sh4" => Some(Self::SuperH),
            "cdp1802" | "1802" | "cosmac" => Some(Self::Rca1802),
            "f8" | "2650" => Some(Self::FairchildF8),
            "65816" | "65c816" => Some(Self::Wdc65816),
            "tms9900" => Some(Self::TiTms9900),
            "ns32k" | "ns32032" => Some(Self::Ns32000),
            "arm2" | "arm1" | "strongarm" => Some(Self::AcornArm2),
            "transputer" | "t800" => Some(Self::Transputer),
            "cray" | "cray1" => Some(Self::CrayVector),
            "e2k" | "elbrus" => Some(Self::Elbrus),
            "cell" | "cell-bbe" => Some(Self::CellBbe),
            "cortex-a32" | "cortex-a7" | "cortex-a9" | "cortex-a15" => Some(Self::ArmCortexA32),
            "cortex-a64" | "cortex-a53" | "cortex-a55" | "cortex-a76" | "cortex-a78"
            | "cortex-a720" | "cortex-x4" | "cortex-x925" => Some(Self::ArmCortexA64),
            "cortex-m" | "cortex-m0" | "cortex-m4" | "cortex-m33" | "cortex-m85" => {
                Some(Self::ArmCortexM)
            }
            "snapdragon" | "qualcomm-snapdragon" | "sd8gen3" | "sd8elite" | "oryon" | "kryo" => {
                Some(Self::QualcommSnapdragon)
            }
            "mediatek" | "dimensity" | "helio" | "mtk" | "dimensity-9400" | "helio-g99" => {
                Some(Self::MediaTekDimensity)
            }
            "apple-a" | "a18" | "a17" | "a16" | "a15" | "apple-bionic" => Some(Self::AppleASeries),
            "exynos" | "samsung-exynos" | "exynos2400" | "exynos2500" => {
                Some(Self::SamsungExynos)
            }
            "tensor" | "google-tensor" | "tensor-g4" | "tensor-g5" => Some(Self::GoogleTensor),
            "kirin" | "hisilicon" | "kirin9000" | "kirin9010" => Some(Self::HiSiliconKirin),
            "unisoc" | "spreadtrum" | "unisoc-t820" => Some(Self::UnisocTiger),
            "tegra" | "nvidia-tegra" | "tegra-x1" | "orin" => Some(Self::NvidiaTegra),
            "xring" | "xiaomi-xring" | "surge-s1" => Some(Self::XiaomiXring),
            "omap" | "ti-omap" | "omap4" => Some(Self::TiOmap),
            "pxa" | "xscale" | "marvell-pxa" => Some(Self::MarvellPxa),
            "atom-mobile" | "medfield" | "moorefield" => Some(Self::IntelAtomMobile),
            "amiga" | "amiga-500" | "amiga-1200" | "amiga-4000" | "amiga-m68k" | "amigaone" => {
                Some(Self::AmigaM68k)
            }
            "atari-8bit" | "atari-2600" | "atari-800" | "atari-xl" | "atari-xe"
            | "sally-6502" => Some(Self::Atari8Bit),
            "atari" | "atari-st" | "atari-ste" | "atari-tt" | "atari-falcon"
            | "atari-jaguar" => Some(Self::AtariStFalcon),
            "frontech" | "frontech-pc" | "frontech-x86" | "frontech-h61" | "frontech-h81"
            | "frontech-h110" => Some(Self::FrontechX86),
            "hcl-legacy" | "hcl-8c" | "hcl-busybee" | "hcl-horizon" | "hcl-magnum" => {
                Some(Self::HclHistorical)
            }
            "hcl" | "hcl-infiniti" | "hcl-beanstalk" | "hcl-ezeebee" | "hcl-me" => {
                Some(Self::HclDesktop)
            }
            "shakti-e" | "shakti-eclass" | "pinaka" | "parashu" | "moushik" => {
                Some(Self::ShaktiEClass)
            }
            "shakti" | "shakti-c" | "shakti-cclass" | "vajra" | "risecreek" | "shakti-iris" => {
                Some(Self::ShaktiCClass)
            }
            "shakti-i" | "shakti-iclass" | "shakti-s" | "shakti-m" | "shakti-h"
            | "shakti-t" => Some(Self::ShaktiIClass),
            _ => None,
        }
    }

    pub const fn name(self) -> &'static str {
        match self {
            Self::Intel3002 => "intel3002",
            Self::BitSlice2 => "bitslice2",
            Self::Risc2 => "risc2",
            Self::Intel4004 => "intel4004",
            Self::Intel4040 => "i4040",
            Self::Tms1000 => "tms1000",
            Self::NecUcom4 => "necucom4",
            Self::Marc4 => "marc4",
            Self::Saturn4 => "saturn4",
            Self::RockwellPps4 => "pps4",
            Self::NationalCop400 => "cop400",
            Self::HitachiHmcs40 => "hmcs40",
            Self::ToshibaTlcs47 => "tlcs47",
            Self::SharpSm4 => "sm4",
            Self::FujitsuMb8840 => "mb8840",
            Self::AmdAm2901 => "am2901",
            Self::Intel8008 => "i8008",
            Self::Intel8080 => "intel8080",
            Self::Intel8085 => "i8085",
            Self::Z80 => "z80",
            Self::Mos6502 => "mos6502",
            Self::M6800 => "m6800",
            Self::Motorola6809 => "m6809",
            Self::Intel8051 => "intel8051",
            Self::Intel8048 => "i8048",
            Self::Avr8 => "avr8",
            Self::Pic8 => "pic8",
            Self::Stm8 => "stm8",
            Self::NationalScmp => "scmp",
            Self::Signetics2650 => "s2650",
            Self::ZilogZ8 => "z8",
            Self::SharpSm83 => "sm83",
            Self::Nec78k0 => "nec78k0",
            Self::Freescale68hc08 => "hc08",
            Self::X86_16 => "x86_16",
            Self::Msp430 => "msp430",
            Self::Z8000 => "z8000",
            Self::Pdp11 => "pdp11",
            Self::NationalPace => "pace16",
            Self::GiCp1600 => "cp1600",
            Self::NecV20 => "necv20",
            Self::Intel8096 => "i8096",
            Self::InfineonC166 => "c166",
            Self::RenesasH8 => "h8",
            Self::Honeywell316 => "h316",
            Self::Freescale68hc16 => "hc16",
            Self::Avr => "avr",
            Self::Risc16 => "risc16",
            Self::DataGeneralNova => "dgnova",
            Self::X86 => "x86",
            Self::M68k => "m68k",
            Self::S390 => "s390",
            Self::IntelI432 => "i432",
            Self::AtntWe32000 => "we32000",
            Self::NecV60 => "necv60",
            Self::RenesasRx => "rx32",
            Self::ColdFire => "coldfire",
            Self::Arm32 => "arm32",
            Self::RiscV32 => "riscv32",
            Self::Mips32 => "mips32",
            Self::PowerPc32 => "powerpc32",
            Self::Sparc32 => "sparc32",
            Self::Xtensa => "xtensa",
            Self::Wasm32 => "wasm32",
            Self::Motorola88k => "m88k",
            Self::Amd29k => "am29k",
            Self::FairchildClipper => "clipper",
            Self::IntelI860 => "i860",
            Self::InfineonTriCore => "tricore",
            Self::OpenRisc => "or1k",
            Self::X86_64 => "x86_64",
            Self::S390x => "s390x",
            Self::Aarch64 => "aarch64",
            Self::RiscV64 => "riscv64",
            Self::PowerPc64 => "powerpc64",
            Self::Sparc64 => "sparc64",
            Self::Mips64 => "mips64",
            Self::LoongArch64 => "loongarch64",
            Self::MipsR4000 => "r4000",
            Self::SunUltraSparc => "ultrasparc",
            Self::IbmPower64 => "power-legacy",
            Self::FujitsuVpp => "nec-sx",
            Self::EniacVacuum => "eniac",
            Self::Ibm704 => "ibm704",
            Self::IbmSystem360 => "s360",
            Self::DecPdp8 => "pdp8",
            Self::DecVax => "vax",
            Self::DecAlpha => "alpha",
            Self::HpPaRisc => "parisc",
            Self::IntelItanium => "ia64",
            Self::IntelI960 => "i960",
            Self::SuperH => "sh",
            Self::Rca1802 => "cdp1802",
            Self::FairchildF8 => "f8",
            Self::Wdc65816 => "65816",
            Self::TiTms9900 => "tms9900",
            Self::Ns32000 => "ns32k",
            Self::AcornArm2 => "arm2",
            Self::Transputer => "transputer",
            Self::CrayVector => "cray",
            Self::Elbrus => "e2k",
            Self::CellBbe => "cell",
            Self::ArmCortexA32 => "cortex-a32",
            Self::ArmCortexA64 => "cortex-a64",
            Self::ArmCortexM => "cortex-m",
            Self::QualcommSnapdragon => "snapdragon",
            Self::MediaTekDimensity => "mediatek",
            Self::AppleASeries => "apple-a",
            Self::SamsungExynos => "exynos",
            Self::GoogleTensor => "tensor",
            Self::HiSiliconKirin => "kirin",
            Self::UnisocTiger => "unisoc",
            Self::NvidiaTegra => "tegra",
            Self::XiaomiXring => "xring",
            Self::TiOmap => "omap",
            Self::MarvellPxa => "pxa",
            Self::IntelAtomMobile => "atom-mobile",
            Self::AmigaM68k => "amiga",
            Self::Atari8Bit => "atari-8bit",
            Self::AtariStFalcon => "atari",
            Self::FrontechX86 => "frontech",
            Self::HclHistorical => "hcl-legacy",
            Self::HclDesktop => "hcl",
            Self::ShaktiEClass => "shakti-e",
            Self::ShaktiCClass => "shakti",
            Self::ShaktiIClass => "shakti-i",
        }
    }

    pub const fn bit_width(self) -> BitWidth {
        match self {
            Self::Intel3002 | Self::BitSlice2 | Self::Risc2 => BitWidth::Bit2,
            Self::Intel4004
            | Self::Intel4040
            | Self::Tms1000
            | Self::NecUcom4
            | Self::Marc4
            | Self::Saturn4
            | Self::RockwellPps4
            | Self::NationalCop400
            | Self::HitachiHmcs40
            | Self::ToshibaTlcs47
            | Self::SharpSm4
            | Self::FujitsuMb8840
            | Self::AmdAm2901
            | Self::EniacVacuum => BitWidth::Bit4,
            Self::Intel8008
            | Self::Intel8080
            | Self::Intel8085
            | Self::Z80
            | Self::Mos6502
            | Self::M6800
            | Self::Motorola6809
            | Self::Intel8051
            | Self::Intel8048
            | Self::Avr8
            | Self::Pic8
            | Self::Stm8
            | Self::NationalScmp
            | Self::Signetics2650
            | Self::ZilogZ8
            | Self::SharpSm83
            | Self::Nec78k0
            | Self::Freescale68hc08
            | Self::Rca1802
            | Self::FairchildF8
            | Self::Atari8Bit => BitWidth::Bit8,
            Self::X86_16
            | Self::Msp430
            | Self::Z8000
            | Self::Pdp11
            | Self::NationalPace
            | Self::GiCp1600
            | Self::NecV20
            | Self::Intel8096
            | Self::InfineonC166
            | Self::RenesasH8
            | Self::Honeywell316
            | Self::Freescale68hc16
            | Self::Avr
            | Self::Risc16
            | Self::DataGeneralNova
            | Self::DecPdp8
            | Self::Wdc65816
            | Self::TiTms9900
            | Self::HclHistorical => BitWidth::Bit16,
            Self::X86
            | Self::M68k
            | Self::S390
            | Self::IntelI432
            | Self::AtntWe32000
            | Self::NecV60
            | Self::RenesasRx
            | Self::ColdFire
            | Self::Arm32
            | Self::RiscV32
            | Self::Mips32
            | Self::PowerPc32
            | Self::Sparc32
            | Self::Xtensa
            | Self::Wasm32
            | Self::Motorola88k
            | Self::Amd29k
            | Self::FairchildClipper
            | Self::IntelI860
            | Self::InfineonTriCore
            | Self::OpenRisc
            | Self::Ibm704
            | Self::IbmSystem360
            | Self::DecVax
            | Self::IntelI960
            | Self::SuperH
            | Self::Ns32000
            | Self::AcornArm2
            | Self::Transputer
            | Self::ArmCortexA32
            | Self::ArmCortexM
            | Self::TiOmap
            | Self::MarvellPxa
            | Self::IntelAtomMobile
            | Self::AmigaM68k
            | Self::AtariStFalcon
            | Self::ShaktiEClass => BitWidth::Bit32,
            Self::X86_64
            | Self::S390x
            | Self::Aarch64
            | Self::RiscV64
            | Self::PowerPc64
            | Self::Sparc64
            | Self::Mips64
            | Self::LoongArch64
            | Self::MipsR4000
            | Self::SunUltraSparc
            | Self::IbmPower64
            | Self::FujitsuVpp
            | Self::DecAlpha
            | Self::HpPaRisc
            | Self::IntelItanium
            | Self::CrayVector
            | Self::Elbrus
            | Self::CellBbe
            | Self::ArmCortexA64
            | Self::QualcommSnapdragon
            | Self::MediaTekDimensity
            | Self::AppleASeries
            | Self::SamsungExynos
            | Self::GoogleTensor
            | Self::HiSiliconKirin
            | Self::UnisocTiger
            | Self::NvidiaTegra
            | Self::XiaomiXring
            | Self::FrontechX86
            | Self::HclDesktop
            | Self::ShaktiCClass
            | Self::ShaktiIClass => BitWidth::Bit64,
        }
    }

    pub const fn isa_class(self) -> IsaClass {
        match self {
            Self::Intel3002
            | Self::BitSlice2
            | Self::Intel4004
            | Self::Intel4040
            | Self::Tms1000
            | Self::Saturn4
            | Self::RockwellPps4
            | Self::NationalCop400
            | Self::HitachiHmcs40
            | Self::ToshibaTlcs47
            | Self::SharpSm4
            | Self::FujitsuMb8840
            | Self::Intel8008
            | Self::Intel8080
            | Self::Intel8085
            | Self::Z80
            | Self::Mos6502
            | Self::M6800
            | Self::Motorola6809
            | Self::Intel8051
            | Self::Intel8048
            | Self::Stm8
            | Self::NationalScmp
            | Self::Signetics2650
            | Self::ZilogZ8
            | Self::SharpSm83
            | Self::Nec78k0
            | Self::Freescale68hc08
            | Self::X86_16
            | Self::Msp430
            | Self::Z8000
            | Self::Pdp11
            | Self::NationalPace
            | Self::GiCp1600
            | Self::NecV20
            | Self::Intel8096
            | Self::InfineonC166
            | Self::RenesasH8
            | Self::Honeywell316
            | Self::Freescale68hc16
            | Self::X86
            | Self::M68k
            | Self::S390
            | Self::IntelI432
            | Self::AtntWe32000
            | Self::NecV60
            | Self::RenesasRx
            | Self::ColdFire
            | Self::X86_64
            | Self::S390x
            | Self::EniacVacuum
            | Self::Ibm704
            | Self::IbmSystem360
            | Self::DecVax
            | Self::IntelItanium
            | Self::Rca1802
            | Self::FairchildF8
            | Self::Wdc65816
            | Self::TiTms9900
            | Self::Ns32000
            | Self::IntelAtomMobile
            | Self::AmigaM68k
            | Self::Atari8Bit
            | Self::AtariStFalcon
            | Self::FrontechX86
            | Self::HclHistorical
            | Self::HclDesktop => IsaClass::Cisc,
            Self::Risc2
            | Self::NecUcom4
            | Self::Marc4
            | Self::AmdAm2901
            | Self::Avr8
            | Self::Pic8
            | Self::Avr
            | Self::Risc16
            | Self::DataGeneralNova
            | Self::Arm32
            | Self::RiscV32
            | Self::Mips32
            | Self::PowerPc32
            | Self::Sparc32
            | Self::Xtensa
            | Self::Wasm32
            | Self::Motorola88k
            | Self::Amd29k
            | Self::FairchildClipper
            | Self::IntelI860
            | Self::InfineonTriCore
            | Self::OpenRisc
            | Self::Aarch64
            | Self::RiscV64
            | Self::PowerPc64
            | Self::Sparc64
            | Self::Mips64
            | Self::LoongArch64
            | Self::MipsR4000
            | Self::SunUltraSparc
            | Self::IbmPower64
            | Self::FujitsuVpp
            | Self::DecPdp8
            | Self::DecAlpha
            | Self::HpPaRisc
            | Self::IntelI960
            | Self::SuperH
            | Self::AcornArm2
            | Self::Transputer
            | Self::CrayVector
            | Self::Elbrus
            | Self::CellBbe
            | Self::ArmCortexA32
            | Self::ArmCortexA64
            | Self::ArmCortexM
            | Self::QualcommSnapdragon
            | Self::MediaTekDimensity
            | Self::AppleASeries
            | Self::SamsungExynos
            | Self::GoogleTensor
            | Self::HiSiliconKirin
            | Self::UnisocTiger
            | Self::NvidiaTegra
            | Self::XiaomiXring
            | Self::TiOmap
            | Self::MarvellPxa
            | Self::ShaktiEClass
            | Self::ShaktiCClass
            | Self::ShaktiIClass => IsaClass::Risc,
        }
    }

    pub const fn default_endian(self) -> Endianness {
        match self {
            Self::M6800
            | Self::Motorola6809
            | Self::Signetics2650
            | Self::ZilogZ8
            | Self::Freescale68hc08
            | Self::RenesasH8
            | Self::DataGeneralNova
            | Self::Honeywell316
            | Self::Freescale68hc16
            | Self::M68k
            | Self::S390
            | Self::S390x
            | Self::Sparc32
            | Self::Sparc64
            | Self::AtntWe32000
            | Self::ColdFire
            | Self::Motorola88k
            | Self::Amd29k
            | Self::OpenRisc
            | Self::MipsR4000
            | Self::SunUltraSparc
            | Self::IbmPower64
            | Self::FujitsuVpp
            | Self::Ibm704
            | Self::IbmSystem360
            | Self::HpPaRisc
            | Self::Rca1802
            | Self::TiTms9900
            | Self::CrayVector
            | Self::CellBbe
            | Self::AmigaM68k
            | Self::AtariStFalcon => Endianness::Big,
            _ => Endianness::Little,
        }
    }

    pub const fn category(self) -> CpuCategory {
        match self {
            Self::Intel3002
            | Self::BitSlice2
            | Self::Intel4004
            | Self::Intel4040
            | Self::Tms1000
            | Self::NecUcom4
            | Self::Marc4
            | Self::Saturn4
            | Self::RockwellPps4
            | Self::AmdAm2901
            | Self::Intel8008
            | Self::Intel8080
            | Self::Intel8085
            | Self::Z80
            | Self::Mos6502
            | Self::M6800
            | Self::Motorola6809
            | Self::NationalScmp
            | Self::Signetics2650
            | Self::SharpSm83
            | Self::X86_16
            | Self::Z8000
            | Self::Pdp11
            | Self::NationalPace
            | Self::GiCp1600
            | Self::NecV20
            | Self::DataGeneralNova
            | Self::Honeywell316
            | Self::IntelI432
            | Self::AtntWe32000
            | Self::NecV60
            | Self::Motorola88k
            | Self::Amd29k
            | Self::FairchildClipper
            | Self::IntelI860
            | Self::MipsR4000
            | Self::SunUltraSparc
            | Self::IbmPower64
            | Self::FujitsuVpp
            | Self::EniacVacuum
            | Self::Ibm704
            | Self::IbmSystem360
            | Self::DecPdp8
            | Self::DecVax
            | Self::DecAlpha
            | Self::HpPaRisc
            | Self::IntelItanium
            | Self::IntelI960
            | Self::SuperH
            | Self::Rca1802
            | Self::FairchildF8
            | Self::Wdc65816
            | Self::TiTms9900
            | Self::Ns32000
            | Self::AcornArm2
            | Self::Transputer
            | Self::CrayVector
            | Self::Elbrus
            | Self::CellBbe
            | Self::AmigaM68k
            | Self::Atari8Bit
            | Self::AtariStFalcon
            | Self::HclHistorical => CpuCategory::Historical,
            Self::ArmCortexA32
            | Self::ArmCortexA64
            | Self::ArmCortexM
            | Self::QualcommSnapdragon
            | Self::MediaTekDimensity
            | Self::AppleASeries
            | Self::SamsungExynos
            | Self::GoogleTensor
            | Self::HiSiliconKirin
            | Self::UnisocTiger
            | Self::NvidiaTegra
            | Self::XiaomiXring
            | Self::TiOmap
            | Self::MarvellPxa
            | Self::IntelAtomMobile => CpuCategory::Smartphone,
            Self::Risc2
            | Self::NationalCop400
            | Self::HitachiHmcs40
            | Self::ToshibaTlcs47
            | Self::SharpSm4
            | Self::FujitsuMb8840
            | Self::Intel8051
            | Self::Intel8048
            | Self::Avr8
            | Self::Pic8
            | Self::Stm8
            | Self::ZilogZ8
            | Self::Nec78k0
            | Self::Freescale68hc08
            | Self::Msp430
            | Self::Intel8096
            | Self::InfineonC166
            | Self::RenesasH8
            | Self::Freescale68hc16
            | Self::Avr
            | Self::Risc16
            | Self::RenesasRx
            | Self::ColdFire
            | Self::RiscV32
            | Self::Xtensa
            | Self::InfineonTriCore
            | Self::OpenRisc
            | Self::ShaktiEClass => CpuCategory::Embedded,
            Self::X86
            | Self::M68k
            | Self::S390
            | Self::Arm32
            | Self::Mips32
            | Self::PowerPc32
            | Self::Sparc32
            | Self::Wasm32
            | Self::X86_64
            | Self::S390x
            | Self::Aarch64
            | Self::RiscV64
            | Self::PowerPc64
            | Self::Sparc64
            | Self::Mips64
            | Self::LoongArch64
            | Self::FrontechX86
            | Self::HclDesktop
            | Self::ShaktiCClass
            | Self::ShaktiIClass => CpuCategory::DesktopServer,
        }
    }

    pub const fn brands(self) -> &'static str {
        match self {
            Self::Intel3002 => "Intel (3000 Series 2-bit Bit-Slice)",
            Self::BitSlice2 => "AMD (Am2900-2bit), Signetics, TI 2-bit Bit-Slice",
            Self::Risc2 => "Minimal 2-bit RISC / Subleq-RISC Microcore",
            Self::Intel4004 => "Intel (4004)",
            Self::Intel4040 => "Intel (4040 Enhanced 4-bit)",
            Self::Tms1000 => "Texas Instruments (TMS1000 / TMS1100)",
            Self::NecUcom4 => "NEC (uCOM-4 / uPD75x)",
            Self::Marc4 => "Atmel / Temic (MARC4), Epson (S1C6x 4-bit RISC)",
            Self::Saturn4 => "Hewlett-Packard (Saturn 4-bit Nibble CPU)",
            Self::RockwellPps4 => "Rockwell (PPS-4 / PPS-4/2 4-bit)",
            Self::NationalCop400 => "National Semiconductor (COP400 / COP420 4-bit)",
            Self::HitachiHmcs40 => "Hitachi (HMCS40 / HD44790 4-bit MCU)",
            Self::ToshibaTlcs47 => "Toshiba (TLCS-47 / TMP47C 4-bit MCU)",
            Self::SharpSm4 => "Sharp (SM4 / SM510 / SM5xx 4-bit LCD MCU)",
            Self::FujitsuMb8840 => "Fujitsu (MB8840 / MB8850 4-bit MCU)",
            Self::AmdAm2901 => "AMD (Am2901 / Am2903 4-bit Bit-Slice ALU)",
            Self::Intel8008 => "Intel (8008 First 8-bit Microprocessor)",
            Self::Intel8080 => "Intel (8080 / 8080A), NEC, Siemens",
            Self::Intel8085 => "Intel (8085 / 8085A), Oki, Toshiba",
            Self::Z80 => "Zilog (Z80 / Z180 / eZ80)",
            Self::Mos6502 => "MOS Technology (6502), WDC (65C02), Ricoh (2A03)",
            Self::M6800 => "Motorola (6800 / 6802 / 6808)",
            Self::Motorola6809 => "Motorola (MC6809), Hitachi (HD6309)",
            Self::Intel8051 => "Intel (MCS-51 / 8051), Silicon Labs, NXP, STC",
            Self::Intel8048 => "Intel (MCS-48 / 8048 / 8049), NEC, Signetics",
            Self::Avr8 => "Microchip / Atmel (AVR 8-bit ATmega / ATtiny)",
            Self::Pic8 => "Microchip (PIC10 / PIC12 / PIC16 / PIC18)",
            Self::Stm8 => "STMicroelectronics (STM8S / STM8L)",
            Self::NationalScmp => "National Semiconductor (SC/MP / INS8060)",
            Self::Signetics2650 => "Signetics (2650 / 2650A 8-bit)",
            Self::ZilogZ8 => "Zilog (Z8 / eZ8 8-bit MCU)",
            Self::SharpSm83 => "Sharp (SM83 / LR35902 Game Boy CPU)",
            Self::Nec78k0 => "NEC / Renesas (78K0 / RL78 8-bit/16-bit MCU)",
            Self::Freescale68hc08 => "Motorola / Freescale (68HC05 / 68HC08 / 68HC11 / 68HC12)",
            Self::X86_16 => "Intel (8086/80286), AMD, Cyrix, Harris",
            Self::Msp430 => "Texas Instruments (MSP430)",
            Self::Z8000 => "Zilog (Z8001/Z8002), AMD",
            Self::Pdp11 => "DEC (PDP-11/LSI-11)",
            Self::NationalPace => "National Semiconductor (PACE / IMP-16 / INS8900)",
            Self::GiCp1600 => "General Instrument (CP1600 / CP1610)",
            Self::NecV20 => "NEC (V20 / V30 / V33 16-bit)",
            Self::Intel8096 => "Intel (MCS-96 / 8096 / 80196 16-bit MCU)",
            Self::InfineonC166 => "Siemens / Infineon (C166 / C167 / XC166), ST (ST10)",
            Self::RenesasH8 => "Hitachi / Renesas (H8 / H8S / H8SX / M16C)",
            Self::Honeywell316 => "Honeywell (DDP-116 / H316 / H516 16-bit)",
            Self::Freescale68hc16 => "Motorola / Freescale (68HC16 / Star12 S12X)",
            Self::Avr => "Microchip / Atmel (AVR ATmega/ATtiny)",
            Self::Risc16 => "ARM Thumb-16, Microchip PIC24/dsPIC, OpenRISC-16",
            Self::DataGeneralNova => "Data General (Nova / Eclipse 16-bit)",
            Self::X86 => "Intel, AMD, VIA, Cyrix, Transmeta, DM&P Vortex86",
            Self::M68k => "Motorola / Freescale / NXP (68000..68060)",
            Self::S390 => "IBM (ESA/390)",
            Self::IntelI432 => "Intel (iAPX 432 Capability 32-bit)",
            Self::AtntWe32000 => "AT&T Bell Labs (WE 32000 / WE 32100 / BELLMAC-32)",
            Self::NecV60 => "NEC (V60 / V70 / V80 / V850 32-bit)",
            Self::RenesasRx => "Renesas (RX200 / RX600 / RX700 32-bit)",
            Self::ColdFire => "Freescale / NXP (ColdFire MCF52xx..MCF54xx)",
            Self::Arm32 => "ARM, Qualcomm, Broadcom, TI, NXP, Apple, STMicro",
            Self::RiscV32 => "SiFive, Espressif (ESP32-C3/C6), WCH, Andes",
            Self::Mips32 => "MIPS, Broadcom, MediaTek, Ingenic, Microchip PIC32",
            Self::PowerPc32 => "IBM, Motorola / Freescale / NXP (PowerPC G3/G4/e500)",
            Self::Sparc32 => "Sun Microsystems, Cobham Gaisler (LEON)",
            Self::Xtensa => "Cadence Tensilica, Espressif (ESP32/ESP32-S3)",
            Self::Wasm32 => "WebAssembly 32-bit Portable Virtual ISA",
            Self::Motorola88k => "Motorola (88000 / MC88100 / MC88110 RISC)",
            Self::Amd29k => "AMD (Am29000 / Am29050 32-bit RISC)",
            Self::FairchildClipper => "Fairchild / Intergraph (Clipper C100 / C300 / C400)",
            Self::IntelI860 => "Intel (i860 XR / XP 32/64-bit VLIW RISC)",
            Self::InfineonTriCore => "Infineon (TriCore / AURIX TC17xx..TC39x)",
            Self::OpenRisc => "OpenCores (OpenRISC OR1K / OR1200)",
            Self::X86_64 => "Intel, AMD, VIA / Centaur, Zhaoxin, Hygon",
            Self::S390x => "IBM (z/Architecture, IBM Z, LinuxONE)",
            Self::Aarch64 => "ARM, Apple Silicon, AWS Graviton, Ampere, Qualcomm, Huawei Kunpeng, Fujitsu A64FX, Nvidia Grace, Rockchip, MediaTek",
            Self::RiscV64 => "SiFive, StarFive, T-Head, SpacemiT, Ventana, Tenstorrent",
            Self::PowerPc64 => "IBM (POWER8 / POWER9 / POWER10 / POWER11), Raptor",
            Self::Sparc64 => "Oracle (SPARC M/T), Fujitsu (SPARC64)",
            Self::Mips64 => "Loongson (2F/3A), Cavium Octeon, Broadcom XLP",
            Self::LoongArch64 => "Loongson (3A5000 / 3A6000 / 3C5000)",
            Self::MipsR4000 => "MIPS / SGI (R4000 / R4400 / R8000 / R10000 64-bit)",
            Self::SunUltraSparc => "Sun Microsystems (UltraSPARC I..IV / T1 Niagara)",
            Self::IbmPower64 => "IBM (POWER3 / POWER4 / POWER5 / POWER6 / POWER7)",
            Self::FujitsuVpp => "Fujitsu (VPP500 / VPP5000) & NEC (SX-4..SX-Aurora Vector)",
            Self::EniacVacuum => "ENIAC / EDVAC / UNIVAC I Vacuum-Tube BCD (1945-1955)",
            Self::Ibm704 => "IBM 704 / 709 / 7090 Mainframe (1954)",
            Self::IbmSystem360 => "IBM System/360 & System/370 Mainframe (1964)",
            Self::DecPdp8 => "DEC PDP-8 / Harris 6100 12-bit Minicomputer (1965)",
            Self::DecVax => "DEC VAX-11 / MicroVAX / NVAX (1977)",
            Self::DecAlpha => "DEC / Compaq / HP Alpha AXP 21064..21364 (1992)",
            Self::HpPaRisc => "Hewlett-Packard PA-RISC PA-7000..PA-8900 (1986)",
            Self::IntelItanium => "Intel / HP Itanium IA-64 EPIC (2001)",
            Self::IntelI960 => "Intel i960 / i860 Embedded & Workstation RISC (1988)",
            Self::SuperH => "Hitachi / Renesas SuperH SH-1..SH-4 (1992)",
            Self::Rca1802 => "RCA CDP1802 COSMAC Radiation-Hardened 8-bit (1976)",
            Self::FairchildF8 => "Fairchild F8 / Signetics 2650 Early Microprocessor (1975)",
            Self::Wdc65816 => "WDC W65C816S 16-bit (Apple IIGS / SNES, 1983)",
            Self::TiTms9900 => "Texas Instruments TMS9900 (TI-99/4A, 1976)",
            Self::Ns32000 => "National Semiconductor NS32016 / NS32032 (1982)",
            Self::AcornArm2 => "Acorn ARM1 / ARM2 / ARM3 / DEC StrongARM (1985)",
            Self::Transputer => "Inmos T414 / T800 / T9000 Transputer (1985)",
            Self::CrayVector => "Cray-1 / Cray X-MP / Cray Y-MP Vector Supercomputer (1975)",
            Self::Elbrus => "MCST Elbrus E2K VLIW/EPIC (2007)",
            Self::CellBbe => "Sony / Toshiba / IBM Cell Broadband Engine (2006)",
            Self::ArmCortexA32 => "ARM Cortex-A5 / A7 / A8 / A9 / A15 / A17 (32-bit Mobile)",
            Self::ArmCortexA64 => "ARM Cortex-A53 / A55 / A520 / A76 / A78 / A720 / X1..X925",
            Self::ArmCortexM => "ARM Cortex-M0 / M3 / M4 / M7 / M33 / M55 / M85 (Mobile Sensor Hub)",
            Self::QualcommSnapdragon => "Qualcomm Snapdragon S1..8 Gen 3 / 8 Elite (Scorpion, Krait, Kryo, Oryon)",
            Self::MediaTekDimensity => "MediaTek MT65xx / Helio P/G / Dimensity 700..9400+",
            Self::AppleASeries => "Apple A4..A18 Pro (Swift, Cyclone, Lightning, Avalanche, Everest)",
            Self::SamsungExynos => "Samsung Exynos 3..2500 (Mongoose & ARM Cortex/Xclipse)",
            Self::GoogleTensor => "Google Tensor G1..G5 (Pixel Smartphone SoC)",
            Self::HiSiliconKirin => "HiSilicon Kirin 620..9020 (TaiShan / ARM Cortex)",
            Self::UnisocTiger => "UNISOC / Spreadtrum SC9863A / Tiger T606..T820",
            Self::NvidiaTegra => "NVIDIA Tegra 2..X1 / Orin (Denver, Carmel, ARM Cortex)",
            Self::XiaomiXring => "Xiaomi Surge S1 / Xring Smartphone SoC",
            Self::TiOmap => "Texas Instruments OMAP 1..5 (Smartphone & PDA SoC)",
            Self::MarvellPxa => "Intel XScale / Marvell PXA255..PXA1908 (Early Smartphones)",
            Self::IntelAtomMobile => "Intel Atom Z2460..Z3580 (Medfield / Merrifield / Moorefield)",
            Self::AmigaM68k => "Commodore Amiga (500/600/1200/2000/3000/4000 M68k & AmigaOne PowerPC)",
            Self::Atari8Bit => "Atari 2600 / 5200 / 7800 / 400 / 800 / XL / XE (6507 / 6502C Sally)",
            Self::AtariStFalcon => "Atari ST / STE / TT030 / Falcon030 (M68k) & Jaguar (Tom/Jerry RISC)",
            Self::FrontechX86 => "Frontech Desktop/Motherboard Hardware (G41 / H61 / H81 / H110 / H310 / H510 / A320 x86 & x86_64)",
            Self::HclHistorical => "HCL 8C (8080/Z80), Busybee (8086/80286), Horizon & Magnum (M68k/MIPS UNIX)",
            Self::HclDesktop => "HCL Infiniti / Beanstalk / Ezeebee / ME Desktops & Laptops (x86 / x86_64)",
            Self::ShaktiEClass => "IIT Madras SHAKTI E-Class (RV32IMAC: Pinaka / Parashu / Moushik)",
            Self::ShaktiCClass => "IIT Madras SHAKTI C-Class (RV64GC: Vajra / RIMO / RISECREEK / IRIS)",
            Self::ShaktiIClass => "IIT Madras SHAKTI I/M/S/H/T-Class (RV64GC Superscalar / Multi-Core / Security)",
        }
    }

    pub const fn recommended_scratchpad_bytes(self) -> usize {
        match self.bit_width() {
            BitWidth::Bit2 => 16,
            BitWidth::Bit4 => 64,
            BitWidth::Bit8 => 256,
            BitWidth::Bit16 => 4096,
            BitWidth::Bit32 | BitWidth::Bit64 => 262_144,
        }
    }

    pub const fn exec_profile(self) -> LegacyExecProfile {
        let width = self.bit_width();
        let word_bytes = match width {
            BitWidth::Bit2 | BitWidth::Bit4 | BitWidth::Bit8 => 1,
            BitWidth::Bit16 => 2,
            BitWidth::Bit32 => 4,
            BitWidth::Bit64 => 8,
        };
        let rounds = match width {
            BitWidth::Bit2 => 8,
            BitWidth::Bit4 => 16,
            BitWidth::Bit8 => 32,
            BitWidth::Bit16 | BitWidth::Bit32 | BitWidth::Bit64 => 64,
        };
        let (supports_full_cn, supports_randomx) = match width {
            BitWidth::Bit32 | BitWidth::Bit64 => (true, true),
            _ => (false, false),
        };
        LegacyExecProfile {
            bit_width: width,
            isa_class: self.isa_class(),
            endianness: self.default_endian(),
            word_bytes,
            scratchpad_bytes: self.recommended_scratchpad_bytes(),
            rounds,
            supports_full_cn,
            supports_randomx,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LegacyExecProfile {
    pub bit_width: BitWidth,
    pub isa_class: IsaClass,
    pub endianness: Endianness,
    pub word_bytes: u8,
    pub scratchpad_bytes: usize,
    pub rounds: u8,
    pub supports_full_cn: bool,
    pub supports_randomx: bool,
}

impl fmt::Display for CpuArch {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

#[cfg(feature = "std")]
#[derive(Debug, Clone, Copy, Default)]
pub struct CpuFeatures {
    pub aes: bool,
    pub avx2: bool,
    pub sse41: bool,
    pub neon: bool,
    pub pmull: bool,
    pub sha2: bool,
    pub rvv: bool,
    pub zkn: bool,
}

#[cfg(feature = "std")]
impl CpuFeatures {
    pub fn detect() -> Self {
        let mut f = Self::default();
        #[cfg(target_arch = "x86_64")]
        {
            f.aes = std::is_x86_feature_detected!("aes");
            f.avx2 = std::is_x86_feature_detected!("avx2");
            f.sse41 = std::is_x86_feature_detected!("sse4.1");
            f.sha2 = std::is_x86_feature_detected!("sha");
        }
        #[cfg(target_arch = "aarch64")]
        {
            f.aes = std::arch::is_aarch64_feature_detected!("aes");
            f.neon = std::arch::is_aarch64_feature_detected!("neon");
            f.pmull = std::arch::is_aarch64_feature_detected!("pmull");
            f.sha2 = std::arch::is_aarch64_feature_detected!("sha2");
        }
        if let Ok(raw) = std::fs::read_to_string("/proc/cpuinfo") {
            let lower = raw.to_ascii_lowercase();
            for line in lower.lines() {
                if line.starts_with("flags") || line.starts_with("features") || line.starts_with("isa") {
                    if line.contains("aes") {
                        f.aes = true;
                    }
                    if line.contains("avx2") {
                        f.avx2 = true;
                    }
                    if line.contains("sse4_1") {
                        f.sse41 = true;
                    }
                    if line.contains("asimd") || line.contains("neon") {
                        f.neon = true;
                    }
                    if line.contains("pmull") {
                        f.pmull = true;
                    }
                    if line.contains("sha2") || line.contains("sha_ni") {
                        f.sha2 = true;
                    }
                    if line.contains("rvv") || line.contains("_v") {
                        f.rvv = true;
                    }
                    if line.contains("zkn") {
                        f.zkn = true;
                    }
                }
            }
        }
        f
    }

    pub fn summary_list(self) -> Vec<&'static str> {
        let mut out = Vec::new();
        if self.aes { out.push("aes"); }
        if self.avx2 { out.push("avx2"); }
        if self.sse41 { out.push("sse4.1"); }
        if self.neon { out.push("neon"); }
        if self.pmull { out.push("pmull"); }
        if self.sha2 { out.push("sha2"); }
        if self.rvv { out.push("rvv"); }
        if self.zkn { out.push("zkn"); }
        out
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
    pub features: CpuFeatures,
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
            features: CpuFeatures::detect(),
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
    fn covers_2_to_64_bit_cisc_and_risc() {
        let mut seen = [[false; 2]; 6]; // [2,4,8,16,32,64] x [CISC, RISC]

        for &arch in CpuArch::all_supported() {
            assert_eq!(CpuArch::parse(arch.name()), Some(arch));
            assert!(!arch.brands().is_empty());
            let w_idx = match arch.bit_width() {
                BitWidth::Bit2 => 0,
                BitWidth::Bit4 => 1,
                BitWidth::Bit8 => 2,
                BitWidth::Bit16 => 3,
                BitWidth::Bit32 => 4,
                BitWidth::Bit64 => 5,
            };
            let i_idx = match arch.isa_class() {
                IsaClass::Cisc => 0,
                IsaClass::Risc => 1,
            };
            seen[w_idx][i_idx] = true;
        }

        for row in seen {
            assert!(row[0] && row[1], "missing CISC or RISC coverage");
        }
    }

    #[test]
    fn detects_current_host_profile() {
        let profile = CpuProfile::detect();
        assert!(!profile.brand.is_empty());
        assert!(!profile.supported_brands.is_empty());
    }

    #[test]
    fn covers_historical_and_smartphone_cpus() {
        assert_eq!(CpuArch::all_supported().len(), 126);
        assert_eq!(CpuArch::parse("mediatek"), Some(CpuArch::MediaTekDimensity));
        assert_eq!(CpuArch::parse("dimensity-9400"), Some(CpuArch::MediaTekDimensity));
        assert_eq!(CpuArch::parse("snapdragon"), Some(CpuArch::QualcommSnapdragon));
        assert_eq!(CpuArch::parse("sd8elite"), Some(CpuArch::QualcommSnapdragon));
        assert_eq!(CpuArch::parse("cortex-x925"), Some(CpuArch::ArmCortexA64));
        assert_eq!(CpuArch::parse("exynos2400"), Some(CpuArch::SamsungExynos));
        assert_eq!(CpuArch::parse("tensor-g4"), Some(CpuArch::GoogleTensor));
        assert_eq!(CpuArch::parse("kirin9000"), Some(CpuArch::HiSiliconKirin));
        assert_eq!(CpuArch::parse("unisoc"), Some(CpuArch::UnisocTiger));
        assert_eq!(CpuArch::parse("apple-a"), Some(CpuArch::AppleASeries));
        assert_eq!(CpuArch::MediaTekDimensity.category(), CpuCategory::Smartphone);

        assert_eq!(CpuArch::parse("eniac"), Some(CpuArch::EniacVacuum));
        assert_eq!(CpuArch::parse("s360"), Some(CpuArch::IbmSystem360));
        assert_eq!(CpuArch::parse("vax"), Some(CpuArch::DecVax));
        assert_eq!(CpuArch::parse("alpha"), Some(CpuArch::DecAlpha));
        assert_eq!(CpuArch::parse("ia64"), Some(CpuArch::IntelItanium));
        assert_eq!(CpuArch::parse("cdp1802"), Some(CpuArch::Rca1802));
        assert_eq!(CpuArch::parse("cray"), Some(CpuArch::CrayVector));
        assert_eq!(CpuArch::DecVax.category(), CpuCategory::Historical);

        assert_eq!(CpuArch::parse("amiga"), Some(CpuArch::AmigaM68k));
        assert_eq!(CpuArch::parse("atari"), Some(CpuArch::AtariStFalcon));
        assert_eq!(CpuArch::parse("atari-2600"), Some(CpuArch::Atari8Bit));
        assert_eq!(CpuArch::parse("frontech"), Some(CpuArch::FrontechX86));
        assert_eq!(CpuArch::parse("hcl"), Some(CpuArch::HclDesktop));
        assert_eq!(CpuArch::parse("hcl-busybee"), Some(CpuArch::HclHistorical));
        assert_eq!(CpuArch::FrontechX86.category(), CpuCategory::DesktopServer);
        assert_eq!(CpuArch::HclDesktop.category(), CpuCategory::DesktopServer);

        assert_eq!(CpuArch::parse("shakti-e"), Some(CpuArch::ShaktiEClass));
        assert_eq!(CpuArch::parse("pinaka"), Some(CpuArch::ShaktiEClass));
        assert_eq!(CpuArch::parse("shakti"), Some(CpuArch::ShaktiCClass));
        assert_eq!(CpuArch::parse("vajra"), Some(CpuArch::ShaktiCClass));
        assert_eq!(CpuArch::parse("shakti-i"), Some(CpuArch::ShaktiIClass));
        assert_eq!(CpuArch::ShaktiEClass.category(), CpuCategory::Embedded);
        assert_eq!(CpuArch::ShaktiCClass.category(), CpuCategory::DesktopServer);

        let legacy_checks = [
            ("i4040", CpuArch::Intel4040, BitWidth::Bit4, false),
            ("pps4", CpuArch::RockwellPps4, BitWidth::Bit4, false),
            ("am2901", CpuArch::AmdAm2901, BitWidth::Bit4, false),
            ("i8008", CpuArch::Intel8008, BitWidth::Bit8, false),
            ("m6809", CpuArch::Motorola6809, BitWidth::Bit8, false),
            ("sm83", CpuArch::SharpSm83, BitWidth::Bit8, false),
            ("pace16", CpuArch::NationalPace, BitWidth::Bit16, false),
            ("h8", CpuArch::RenesasH8, BitWidth::Bit16, false),
            ("dgnova", CpuArch::DataGeneralNova, BitWidth::Bit16, false),
            ("m88k", CpuArch::Motorola88k, BitWidth::Bit32, true),
            ("am29k", CpuArch::Amd29k, BitWidth::Bit32, true),
            ("tricore", CpuArch::InfineonTriCore, BitWidth::Bit32, true),
            ("r4000", CpuArch::MipsR4000, BitWidth::Bit64, true),
            ("ultrasparc", CpuArch::SunUltraSparc, BitWidth::Bit64, true),
        ];
        for (alias, arch, width, full_cn) in legacy_checks {
            assert_eq!(CpuArch::parse(alias), Some(arch));
            let prof = arch.exec_profile();
            assert_eq!(prof.bit_width, width);
            assert_eq!(prof.supports_full_cn, full_cn);
        }
    }
}
