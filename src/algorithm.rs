//! XMRig-compatible PoW algorithm registry and metadata (no_std compatible).

use core::fmt;

use crate::arch::BitWidth;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u32)]
pub enum AlgorithmId {
    Invalid = 0,
    Cn0 = 0x6315_0000,
    Cn1 = 0x6315_0100,
    Cn2 = 0x6315_0200,
    CnR = 0x6315_0272,
    CnFast = 0x6315_0166,
    CnHalf = 0x6315_0268,
    CnXao = 0x6315_0078,
    CnRto = 0x6315_0172,
    CnRwz = 0x6315_0277,
    CnZls = 0x6315_027a,
    CnDouble = 0x6315_0264,
    CnCcx = 0x6315_0063,
    CnLite0 = 0x6314_0000,
    CnLite1 = 0x6314_0100,
    CnHeavy0 = 0x6316_0000,
    CnHeavyTube = 0x6316_0172,
    CnHeavyXhv = 0x6316_0068,
    CnPico0 = 0x6312_0200,
    CnPicoTlo = 0x6312_0274,
    CnUpx2 = 0x6311_0200,
    CnGr0 = 0x6313_0100,
    CnGr1 = 0x6313_0101,
    CnGr2 = 0x6315_0102,
    CnGr3 = 0x6314_0103,
    CnGr4 = 0x6312_0104,
    CnGr5 = 0x6312_0105,
    GhostRiderRtm = 0x6c15_0000,
    Rx0 = 0x7215_1200,
    RxV2 = 0x7215_1202,
    RxWow = 0x7214_1177,
    RxArq = 0x7212_1061,
    RxGraft = 0x7215_1267,
    RxSfx = 0x7215_1273,
    RxYada = 0x7215_1279,
    Ar2Chukwa = 0x6113_0000,
    Ar2ChukwaV2 = 0x6114_0000,
    Ar2Wrkz = 0x6112_0000,
    KawPowRvn = 0x6b0f_0000,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AlgorithmFamily {
    Unknown,
    CryptoNight,
    CnLite,
    CnHeavy,
    CnPico,
    CnFemto,
    RandomX,
    Argon2,
    KawPow,
    GhostRider,
}

impl AlgorithmId {
    pub fn parse(name: &str) -> Self {
        let mut buf = [0u8; 32];
        let trimmed = name.trim();
        let bytes = trimmed.as_bytes();
        if bytes.len() > buf.len() {
            return Self::Invalid;
        }
        for (i, &b) in bytes.iter().enumerate() {
            buf[i] = b.to_ascii_lowercase();
        }
        let Ok(lower) = core::str::from_utf8(&buf[..bytes.len()]) else {
            return Self::Invalid;
        };
        match lower {
            "cn/0" | "cryptonight" => Self::Cn0,
            "cn/1" | "cryptonight/1" => Self::Cn1,
            "cn/2" | "cryptonight/2" => Self::Cn2,
            "cn/r" | "cryptonight/r" => Self::CnR,
            "cn/fast" | "cn/msr" => Self::CnFast,
            "cn/half" => Self::CnHalf,
            "cn/xao" => Self::CnXao,
            "cn/rto" => Self::CnRto,
            "cn/rwz" => Self::CnRwz,
            "cn/zls" => Self::CnZls,
            "cn/double" => Self::CnDouble,
            "cn/ccx" => Self::CnCcx,
            "cn-lite/0" => Self::CnLite0,
            "cn-lite/1" | "cn-lite" => Self::CnLite1,
            "cn-heavy/0" | "cn-heavy" => Self::CnHeavy0,
            "cn-heavy/tube" => Self::CnHeavyTube,
            "cn-heavy/xhv" => Self::CnHeavyXhv,
            "cn-pico" | "cn-pico/0" => Self::CnPico0,
            "cn-pico/tlo" => Self::CnPicoTlo,
            "cn/upx2" => Self::CnUpx2,
            "cn/dark" => Self::CnGr0,
            "cn/dark-lite" => Self::CnGr1,
            "cn/fast-gr" => Self::CnGr2,
            "cn/lite" => Self::CnGr3,
            "cn/turtle" => Self::CnGr4,
            "cn/turtle-lite" => Self::CnGr5,
            "ghostrider" | "gr" => Self::GhostRiderRtm,
            "rx/0" | "randomx" => Self::Rx0,
            "rx/2" => Self::RxV2,
            "rx/wow" => Self::RxWow,
            "rx/arq" => Self::RxArq,
            "rx/graft" => Self::RxGraft,
            "rx/sfx" => Self::RxSfx,
            "rx/yada" => Self::RxYada,
            "argon2/chukwa" => Self::Ar2Chukwa,
            "argon2/chukwav2" => Self::Ar2ChukwaV2,
            "argon2/wrkz" => Self::Ar2Wrkz,
            "kawpow" | "kawpow/rvn" => Self::KawPowRvn,
            _ => Self::Invalid,
        }
    }

    pub const fn name(self) -> &'static str {
        match self {
            Self::Invalid => "invalid",
            Self::Cn0 => "cn/0",
            Self::Cn1 => "cn/1",
            Self::Cn2 => "cn/2",
            Self::CnR => "cn/r",
            Self::CnFast => "cn/fast",
            Self::CnHalf => "cn/half",
            Self::CnXao => "cn/xao",
            Self::CnRto => "cn/rto",
            Self::CnRwz => "cn/rwz",
            Self::CnZls => "cn/zls",
            Self::CnDouble => "cn/double",
            Self::CnCcx => "cn/ccx",
            Self::CnLite0 => "cn-lite/0",
            Self::CnLite1 => "cn-lite/1",
            Self::CnHeavy0 => "cn-heavy/0",
            Self::CnHeavyTube => "cn-heavy/tube",
            Self::CnHeavyXhv => "cn-heavy/xhv",
            Self::CnPico0 => "cn-pico",
            Self::CnPicoTlo => "cn-pico/tlo",
            Self::CnUpx2 => "cn/upx2",
            Self::CnGr0 => "cn/dark",
            Self::CnGr1 => "cn/dark-lite",
            Self::CnGr2 => "cn/fast",
            Self::CnGr3 => "cn/lite",
            Self::CnGr4 => "cn/turtle",
            Self::CnGr5 => "cn/turtle-lite",
            Self::GhostRiderRtm => "ghostrider",
            Self::Rx0 => "rx/0",
            Self::RxV2 => "rx/2",
            Self::RxWow => "rx/wow",
            Self::RxArq => "rx/arq",
            Self::RxGraft => "rx/graft",
            Self::RxSfx => "rx/sfx",
            Self::RxYada => "rx/yada",
            Self::Ar2Chukwa => "argon2/chukwa",
            Self::Ar2ChukwaV2 => "argon2/chukwav2",
            Self::Ar2Wrkz => "argon2/wrkz",
            Self::KawPowRvn => "kawpow",
        }
    }

    pub const fn family(self) -> AlgorithmFamily {
        let id = self as u32;
        match id >> 24 {
            0x63 => match (id >> 16) & 0xff {
                0x14 => AlgorithmFamily::CnLite,
                0x16 => AlgorithmFamily::CnHeavy,
                0x12 => AlgorithmFamily::CnPico,
                0x11 => AlgorithmFamily::CnFemto,
                _ => AlgorithmFamily::CryptoNight,
            },
            0x72 => AlgorithmFamily::RandomX,
            0x61 => AlgorithmFamily::Argon2,
            0x6b => AlgorithmFamily::KawPow,
            0x6c => AlgorithmFamily::GhostRider,
            _ => AlgorithmFamily::Unknown,
        }
    }

    pub const fn l3_memory_u64(self) -> u64 {
        let pow = ((self as u32) >> 16) & 0xff;
        if pow == 0 || pow > 30 {
            0
        } else {
            1u64 << pow
        }
    }

    pub const fn l3_memory(self) -> usize {
        let pow = ((self as u32) >> 16) & 0xff;
        if pow == 0 || pow >= (usize::BITS as u32) {
            0
        } else {
            1usize << pow
        }
    }

    pub const fn l2_memory_u64(self) -> u64 {
        if matches!(self.family(), AlgorithmFamily::RandomX) {
            let pow = ((self as u32) >> 8) & 0xff;
            if pow > 0 && pow <= 30 {
                return 1u64 << pow;
            }
        }
        0
    }

    pub const fn l2_memory(self) -> usize {
        if matches!(self.family(), AlgorithmFamily::RandomX) {
            let pow = ((self as u32) >> 8) & 0xff;
            if pow > 0 && pow < (usize::BITS as u32) {
                return 1usize << pow;
            }
        }
        0
    }

    pub const fn effective_scratchpad(self, width: BitWidth) -> usize {
        match width {
            BitWidth::Bit2 => 16,
            BitWidth::Bit4 => 64,
            BitWidth::Bit8 => 256,
            BitWidth::Bit16 => 4096,
            BitWidth::Bit32 | BitWidth::Bit64 => self.l3_memory(),
        }
    }

    pub const fn cn_iterations(self) -> usize {
        match self {
            Self::CnFast
            | Self::CnHalf
            | Self::CnRwz
            | Self::CnZls
            | Self::CnLite0
            | Self::CnLite1 => 0x40000,
            Self::CnDouble => 0x100000,
            Self::CnPico0 | Self::CnPicoTlo => 0x10000,
            Self::CnUpx2 => 0x8000,
            Self::CnHeavy0 | Self::CnHeavyTube | Self::CnHeavyXhv => 0x40000,
            _ => 0x80000,
        }
    }

    pub const fn is_valid(self) -> bool {
        !matches!(self, Self::Invalid)
    }
}

impl fmt::Display for AlgorithmId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_canonical_and_alias_names() {
        assert_eq!(AlgorithmId::parse("rx/0"), AlgorithmId::Rx0);
        assert_eq!(AlgorithmId::parse("RandomX"), AlgorithmId::Rx0);
        assert_eq!(AlgorithmId::parse("cn/r"), AlgorithmId::CnR);
        assert_eq!(AlgorithmId::parse("cn-pico"), AlgorithmId::CnPico0);
        assert_eq!(AlgorithmId::parse("unknown"), AlgorithmId::Invalid);
    }

    #[test]
    fn verifies_family_and_memory_sizes() {
        assert_eq!(AlgorithmId::Rx0.family(), AlgorithmFamily::RandomX);
        assert_eq!(AlgorithmId::Rx0.l3_memory(), 2 * 1024 * 1024);
        assert_eq!(AlgorithmId::Rx0.l2_memory(), 256 * 1024);
        assert_eq!(AlgorithmId::Cn0.l3_memory(), 2 * 1024 * 1024);
        assert_eq!(AlgorithmId::CnLite0.l3_memory(), 1024 * 1024);
        assert_eq!(AlgorithmId::CnPico0.l3_memory(), 256 * 1024);
    }
}
