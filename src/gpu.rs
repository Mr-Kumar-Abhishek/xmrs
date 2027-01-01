//! Multi-tier GPU support: lowest iGPUs (Intel Iris/UHD, Mali, Adreno, VideoCore) to NVIDIA H200 / B200.

use core::fmt;

use crate::algorithm::AlgorithmId;

pub const HOPPER_MAX_RUN_SECS: u64 = 4;
pub const HOPPER_STRICT_MAX_RUN_SECS: u64 = 2;
pub const HOPPER_BENCH_MAX_RUN_NS: u64 = 1;
pub const DEFAULT_BENCH_MAX_RUN_SECS: u64 = 4;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GpuVendor {
    Intel,
    Nvidia,
    Amd,
    Apple,
    ArmMali,
    QualcommAdreno,
    BroadcomVideoCore,
    Commodore,
    Atari,
    Other,
}

impl GpuVendor {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Intel => "Intel",
            Self::Nvidia => "NVIDIA",
            Self::Amd => "AMD",
            Self::Apple => "Apple",
            Self::ArmMali => "ARM",
            Self::QualcommAdreno => "Qualcomm",
            Self::BroadcomVideoCore => "Broadcom",
            Self::Commodore => "Commodore/Amiga",
            Self::Atari => "Atari",
            Self::Other => "Other",
        }
    }
}

impl fmt::Display for GpuVendor {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GpuBackend {
    OpenCl,
    Cuda,
    Vulkan,
    Metal,
    Rocm,
    OneApi,
    CpuFallback,
}

impl GpuBackend {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::OpenCl => "OpenCL",
            Self::Cuda => "CUDA",
            Self::Vulkan => "Vulkan",
            Self::Metal => "Metal",
            Self::Rocm => "ROCm/HIP",
            Self::OneApi => "oneAPI/LevelZero",
            Self::CpuFallback => "CPU-Fallback",
        }
    }
}

impl fmt::Display for GpuBackend {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum GpuTier {
    UltraLowIntegrated,
    MainstreamIntegrated,
    DiscreteMainstream,
    HighEndWorkstation,
    DataCenterFlagship,
}

impl GpuTier {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::UltraLowIntegrated => "Ultra-Low iGPU",
            Self::MainstreamIntegrated => "Mainstream iGPU",
            Self::DiscreteMainstream => "Discrete Mainstream",
            Self::HighEndWorkstation => "High-End Workstation",
            Self::DataCenterFlagship => "Data-Center Flagship",
        }
    }
}

impl fmt::Display for GpuTier {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GpuModel {
    IntelGma,
    IntelHdLegacy,
    IntelHdModern,
    IntelIris,
    IntelUhd,
    IntelIrisXe,
    IntelArcIgpu,
    IntelArc,
    IntelDataCenterMax,
    ArmMali,
    QualcommAdreno,
    BroadcomVideoCore,
    AppleSiliconGpu,
    AtiRadeonXpress,
    AmdTeraScaleApu,
    AmdGcnApu,
    AmdRadeonIntegrated,
    AmdRdna2Igpu,
    AmdRdna3Igpu,
    AmdRdna35Igpu,
    AmdRadeonDiscrete,
    AmdInstinct,
    NvidiaGeForceEntry,
    NvidiaGeForceHigh,
    NvidiaAmpereDataCenter,
    NvidiaHopperH100,
    NvidiaHopperH200,
    NvidiaBlackwellB200,
    AmigaCustomChipset,
    AtariChipset,
    FrontechOnboardGpu,
    HclOnboardGpu,
}

const ALL_GPUS: [GpuModel; 32] = [
    GpuModel::IntelGma,
    GpuModel::IntelHdLegacy,
    GpuModel::IntelHdModern,
    GpuModel::IntelIris,
    GpuModel::IntelUhd,
    GpuModel::IntelIrisXe,
    GpuModel::IntelArcIgpu,
    GpuModel::AtiRadeonXpress,
    GpuModel::AmdTeraScaleApu,
    GpuModel::AmdGcnApu,
    GpuModel::AmdRadeonIntegrated,
    GpuModel::AmdRdna2Igpu,
    GpuModel::AmdRdna3Igpu,
    GpuModel::AmdRdna35Igpu,
    GpuModel::ArmMali,
    GpuModel::QualcommAdreno,
    GpuModel::BroadcomVideoCore,
    GpuModel::AppleSiliconGpu,
    GpuModel::IntelArc,
    GpuModel::NvidiaGeForceEntry,
    GpuModel::AmdRadeonDiscrete,
    GpuModel::NvidiaGeForceHigh,
    GpuModel::NvidiaAmpereDataCenter,
    GpuModel::IntelDataCenterMax,
    GpuModel::AmdInstinct,
    GpuModel::NvidiaHopperH100,
    GpuModel::NvidiaHopperH200,
    GpuModel::NvidiaBlackwellB200,
    GpuModel::AmigaCustomChipset,
    GpuModel::AtariChipset,
    GpuModel::FrontechOnboardGpu,
    GpuModel::HclOnboardGpu,
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GpuLaunchConfig {
    pub model: GpuModel,
    pub backend: GpuBackend,
    pub workgroup_size: u32,
    pub batch_size: u32,
    pub vram_budget_mb: u32,
    pub max_run_secs: Option<u64>,
}

impl GpuModel {
    pub const fn all_supported() -> &'static [GpuModel] {
        &ALL_GPUS
    }

    pub fn parse(name: &str) -> Option<Self> {
        let mut buf = [0u8; 32];
        let bytes = name.trim().as_bytes();
        if bytes.len() > buf.len() {
            return None;
        }
        for (i, &b) in bytes.iter().enumerate() {
            buf[i] = b.to_ascii_lowercase();
        }
        let s = core::str::from_utf8(&buf[..bytes.len()]).ok()?;
        match s {
            "intel-gma" | "gma" | "i810" | "i915" | "gma950" | "gma4500" => Some(Self::IntelGma),
            "intel-hd-legacy" | "hd-graphics" | "hd2000" | "hd3000" | "hd4000" | "hd4600"
            | "haswell" => Some(Self::IntelHdLegacy),
            "intel-hd" | "hd520" | "hd530" | "hd620" | "hd630" | "skylake" | "kabylake" => {
                Some(Self::IntelHdModern)
            }
            "intel-iris" | "iris" | "iris-pro" | "iris-plus" => Some(Self::IntelIris),
            "intel-uhd" | "uhd" | "uhd620" | "uhd630" | "uhd730" | "uhd770" => {
                Some(Self::IntelUhd)
            }
            "intel-iris-xe" | "iris-xe" | "xe-lp" | "tiger-lake" | "alder-lake" => {
                Some(Self::IntelIrisXe)
            }
            "intel-arc-igpu" | "arc-igpu" | "meteor-lake" | "xe-lpg" | "lunar-lake"
            | "xe2-lpg" | "arc-140v" | "arrow-lake" | "panther-lake" => Some(Self::IntelArcIgpu),
            "intel-arc" | "arc" => Some(Self::IntelArc),
            "intel-max" | "pvc" => Some(Self::IntelDataCenterMax),
            "arm-mali" | "mali" => Some(Self::ArmMali),
            "adreno" | "qualcomm-adreno" => Some(Self::QualcommAdreno),
            "videocore" | "broadcom-videocore" => Some(Self::BroadcomVideoCore),
            "apple-gpu" | "apple-silicon" => Some(Self::AppleSiliconGpu),
            "ati-xpress" | "radeon-xpress" | "xpress200" | "x1250" | "hd3200" | "hd4200" => {
                Some(Self::AtiRadeonXpress)
            }
            "amd-terascale-apu" | "terascale" | "llano" | "trinity" | "richland" | "brazos"
            | "hd7660d" => Some(Self::AmdTeraScaleApu),
            "amd-gcn-apu" | "kaveri" | "carrizo" | "bristol-ridge" | "kabini"
            | "stoney-ridge" => Some(Self::AmdGcnApu),
            "amd-igpu" | "radeon-igpu" | "vega-igpu" | "vega8" | "vega11" | "renoir"
            | "cezanne" => Some(Self::AmdRadeonIntegrated),
            "amd-rdna2-igpu" | "rdna2-igpu" | "radeon-680m" | "radeon-660m" | "rembrandt"
            | "raphael" | "vangogh" => Some(Self::AmdRdna2Igpu),
            "amd-rdna3-igpu" | "rdna3-igpu" | "radeon-780m" | "radeon-760m" | "radeon-740m"
            | "phoenix" | "hawk-point" | "z1-extreme" => Some(Self::AmdRdna3Igpu),
            "amd-rdna35-igpu" | "rdna3.5-igpu" | "radeon-890m" | "radeon-880m"
            | "radeon-8060s" | "strix-point" | "strix-halo" | "krackan-point" => {
                Some(Self::AmdRdna35Igpu)
            }
            "amd-radeon" | "radeon" => Some(Self::AmdRadeonDiscrete),
            "amd-instinct" | "mi300x" => Some(Self::AmdInstinct),
            "nvidia-entry" | "gt710" | "gtx1050" => Some(Self::NvidiaGeForceEntry),
            "nvidia-rtx" | "rtx2060" | "rtx2070" | "rtx2080" | "rtx2080ti" | "rtx3050"
            | "rtx3060" | "rtx3070" | "rtx3080" | "rtx3090" | "rtx4060" | "rtx4070"
            | "rtx4080" | "rtx4090" | "rtx5070" | "rtx5080" | "rtx5090" => {
                Some(Self::NvidiaGeForceHigh)
            }
            "nvidia-a100" | "a100" | "l40s" => Some(Self::NvidiaAmpereDataCenter),
            "nvidia-h100" | "h100" => Some(Self::NvidiaHopperH100),
            "nvidia-h200" | "h200" => Some(Self::NvidiaHopperH200),
            "nvidia-b200" | "b200" | "gb200" => Some(Self::NvidiaBlackwellB200),
            "amiga-aga" | "amiga-ocs" | "amiga-ecs" | "amiga-gpu" | "amiga-blitter" => {
                Some(Self::AmigaCustomChipset)
            }
            "atari-gpu" | "atari-tia" | "atari-gtia" | "atari-shifter" | "atari-videl"
            | "atari-tom" => Some(Self::AtariChipset),
            "frontech-gpu" | "frontech-igpu" | "frontech-g41" | "frontech-h61" => {
                Some(Self::FrontechOnboardGpu)
            }
            "hcl-gpu" | "hcl-igpu" | "hcl-infiniti-gpu" | "hcl-me-gpu" => {
                Some(Self::HclOnboardGpu)
            }
            _ => None,
        }
    }

    pub const fn name(self) -> &'static str {
        match self {
            Self::IntelGma => "intel-gma",
            Self::IntelHdLegacy => "intel-hd-legacy",
            Self::IntelHdModern => "intel-hd",
            Self::IntelIris => "intel-iris",
            Self::IntelUhd => "intel-uhd",
            Self::IntelIrisXe => "intel-iris-xe",
            Self::IntelArcIgpu => "intel-arc-igpu",
            Self::IntelArc => "intel-arc",
            Self::IntelDataCenterMax => "intel-max",
            Self::ArmMali => "arm-mali",
            Self::QualcommAdreno => "qualcomm-adreno",
            Self::BroadcomVideoCore => "broadcom-videocore",
            Self::AppleSiliconGpu => "apple-gpu",
            Self::AtiRadeonXpress => "ati-xpress",
            Self::AmdTeraScaleApu => "amd-terascale-apu",
            Self::AmdGcnApu => "amd-gcn-apu",
            Self::AmdRadeonIntegrated => "amd-igpu",
            Self::AmdRdna2Igpu => "amd-rdna2-igpu",
            Self::AmdRdna3Igpu => "amd-rdna3-igpu",
            Self::AmdRdna35Igpu => "amd-rdna35-igpu",
            Self::AmdRadeonDiscrete => "amd-radeon",
            Self::AmdInstinct => "amd-instinct",
            Self::NvidiaGeForceEntry => "nvidia-entry",
            Self::NvidiaGeForceHigh => "nvidia-rtx",
            Self::NvidiaAmpereDataCenter => "nvidia-a100",
            Self::NvidiaHopperH100 => "nvidia-h100",
            Self::NvidiaHopperH200 => "nvidia-h200",
            Self::NvidiaBlackwellB200 => "nvidia-b200",
            Self::AmigaCustomChipset => "amiga-aga",
            Self::AtariChipset => "atari-gpu",
            Self::FrontechOnboardGpu => "frontech-gpu",
            Self::HclOnboardGpu => "hcl-gpu",
        }
    }

    pub const fn vendor(self) -> GpuVendor {
        match self {
            Self::IntelGma
            | Self::IntelHdLegacy
            | Self::IntelHdModern
            | Self::IntelIris
            | Self::IntelUhd
            | Self::IntelIrisXe
            | Self::IntelArcIgpu
            | Self::IntelArc
            | Self::IntelDataCenterMax
            | Self::FrontechOnboardGpu
            | Self::HclOnboardGpu => GpuVendor::Intel,
            Self::ArmMali => GpuVendor::ArmMali,
            Self::QualcommAdreno => GpuVendor::QualcommAdreno,
            Self::BroadcomVideoCore => GpuVendor::BroadcomVideoCore,
            Self::AppleSiliconGpu => GpuVendor::Apple,
            Self::AtiRadeonXpress
            | Self::AmdTeraScaleApu
            | Self::AmdGcnApu
            | Self::AmdRadeonIntegrated
            | Self::AmdRdna2Igpu
            | Self::AmdRdna3Igpu
            | Self::AmdRdna35Igpu
            | Self::AmdRadeonDiscrete
            | Self::AmdInstinct => GpuVendor::Amd,
            Self::NvidiaGeForceEntry
            | Self::NvidiaGeForceHigh
            | Self::NvidiaAmpereDataCenter
            | Self::NvidiaHopperH100
            | Self::NvidiaHopperH200
            | Self::NvidiaBlackwellB200 => GpuVendor::Nvidia,
            Self::AmigaCustomChipset => GpuVendor::Commodore,
            Self::AtariChipset => GpuVendor::Atari,
        }
    }

    pub const fn tier(self) -> GpuTier {
        match self {
            Self::IntelGma
            | Self::IntelHdLegacy
            | Self::IntelHdModern
            | Self::IntelIris
            | Self::IntelUhd
            | Self::AtiRadeonXpress
            | Self::AmdTeraScaleApu
            | Self::AmdGcnApu
            | Self::ArmMali
            | Self::QualcommAdreno
            | Self::BroadcomVideoCore
            | Self::AmigaCustomChipset
            | Self::AtariChipset
            | Self::FrontechOnboardGpu
            | Self::HclOnboardGpu => GpuTier::UltraLowIntegrated,
            Self::IntelIrisXe
            | Self::IntelArcIgpu
            | Self::AmdRadeonIntegrated
            | Self::AmdRdna2Igpu
            | Self::AmdRdna3Igpu
            | Self::AmdRdna35Igpu
            | Self::AppleSiliconGpu => GpuTier::MainstreamIntegrated,
            Self::IntelArc | Self::NvidiaGeForceEntry | Self::AmdRadeonDiscrete => {
                GpuTier::DiscreteMainstream
            }
            Self::NvidiaGeForceHigh => GpuTier::HighEndWorkstation,
            Self::NvidiaAmpereDataCenter
            | Self::IntelDataCenterMax
            | Self::AmdInstinct
            | Self::NvidiaHopperH100
            | Self::NvidiaHopperH200
            | Self::NvidiaBlackwellB200 => GpuTier::DataCenterFlagship,
        }
    }

    pub const fn is_integrated(self) -> bool {
        matches!(
            self.tier(),
            GpuTier::UltraLowIntegrated | GpuTier::MainstreamIntegrated
        )
    }

    pub const fn default_backend(self) -> GpuBackend {
        match self {
            Self::IntelGma | Self::AtiRadeonXpress | Self::AmigaCustomChipset | Self::AtariChipset => {
                GpuBackend::CpuFallback
            }
            Self::IntelHdLegacy
            | Self::IntelHdModern
            | Self::IntelIris
            | Self::IntelUhd
            | Self::IntelIrisXe
            | Self::IntelArc
            | Self::FrontechOnboardGpu
            | Self::HclOnboardGpu => GpuBackend::OpenCl,
            Self::IntelArcIgpu | Self::IntelDataCenterMax => GpuBackend::OneApi,
            Self::ArmMali | Self::QualcommAdreno | Self::BroadcomVideoCore => GpuBackend::Vulkan,
            Self::AppleSiliconGpu => GpuBackend::Metal,
            Self::AmdTeraScaleApu
            | Self::AmdGcnApu
            | Self::AmdRadeonIntegrated
            | Self::AmdRdna2Igpu
            | Self::AmdRadeonDiscrete => GpuBackend::OpenCl,
            Self::AmdRdna3Igpu | Self::AmdRdna35Igpu | Self::AmdInstinct => GpuBackend::Rocm,
            Self::NvidiaGeForceEntry
            | Self::NvidiaGeForceHigh
            | Self::NvidiaAmpereDataCenter
            | Self::NvidiaHopperH100
            | Self::NvidiaHopperH200
            | Self::NvidiaBlackwellB200 => GpuBackend::Cuda,
        }
    }

    pub const fn vram_mb(self) -> u32 {
        match self {
            Self::AmigaCustomChipset => 2,
            Self::AtariChipset => 4,
            Self::IntelGma | Self::AtiRadeonXpress => 128,
            Self::IntelHdLegacy
            | Self::IntelIris
            | Self::AmdTeraScaleApu
            | Self::ArmMali
            | Self::QualcommAdreno
            | Self::BroadcomVideoCore
            | Self::FrontechOnboardGpu
            | Self::HclOnboardGpu => 256,
            Self::IntelHdModern
            | Self::IntelUhd
            | Self::AmdGcnApu
            | Self::AmdRadeonIntegrated => 512,
            Self::IntelIrisXe | Self::AmdRdna2Igpu => 1024,
            Self::IntelArcIgpu | Self::AmdRdna3Igpu | Self::NvidiaGeForceEntry => 2048,
            Self::AmdRdna35Igpu => 4096,
            Self::IntelArc | Self::AmdRadeonDiscrete | Self::AppleSiliconGpu => 8192,
            Self::NvidiaGeForceHigh => 24_576,
            Self::NvidiaAmpereDataCenter | Self::NvidiaHopperH100 => 81_920,
            Self::IntelDataCenterMax => 131_072,
            Self::NvidiaHopperH200 => 144_384, // 141 GiB HBM3e
            Self::AmdInstinct | Self::NvidiaBlackwellB200 => 196_608, // 192 GiB HBM3e
        }
    }

    pub const fn description(self) -> &'static str {
        match self {
            Self::IntelGma => "Intel Extreme Graphics / GMA 900..4500MHD (Gen1-Gen4)",
            Self::IntelHdLegacy => "Intel HD Graphics 1000..5000 (Gen5 Ironlake - Gen7.5 Haswell)",
            Self::IntelHdModern => "Intel HD Graphics 510..630 (Gen8 Broadwell - Gen9.5 Kaby Lake)",
            Self::IntelIris => "Intel Iris / Iris Pro / Iris Plus iGPU (Gen7.5-Gen11)",
            Self::IntelUhd => "Intel UHD Graphics 600..770 (Coffee Lake - Raptor Lake)",
            Self::IntelIrisXe => "Intel Iris Xe / Xe-LP iGPU (11th-13th Gen Core)",
            Self::IntelArcIgpu => {
                "Intel Arc Integrated Graphics (Xe-LPG Meteor/Arrow & Xe2-LPG Lunar/Panther Lake)"
            }
            Self::IntelArc => "Intel Arc A380..A770 / B580 Discrete",
            Self::IntelDataCenterMax => "Intel Data Center GPU Max (Ponte Vecchio)",
            Self::ArmMali => "ARM Mali-G31..Immortalis-G925 Mobile/SBC GPU",
            Self::QualcommAdreno => "Qualcomm Adreno 505..830 Mobile GPU",
            Self::BroadcomVideoCore => "Broadcom VideoCore IV/VI/VII (Raspberry Pi)",
            Self::AppleSiliconGpu => "Apple M1..M4 Ultra Unified Metal GPU",
            Self::AtiRadeonXpress => "ATI/AMD Radeon Xpress 200 / X1200 / HD 3000-4290 Chipset IGP",
            Self::AmdTeraScaleApu => {
                "AMD Radeon HD 6000D/7000D/8000D APU (TeraScale 2/3: Brazos/Llano/Trinity/Richland)"
            }
            Self::AmdGcnApu => {
                "AMD Radeon R2..R7 APU (GCN 1-3: Kabini/Kaveri/Carrizo/Bristol/Stoney Ridge)"
            }
            Self::AmdRadeonIntegrated => {
                "AMD Radeon Vega 3..11 iGPU (GCN 5: Ryzen 2000G-5000G / Athlon)"
            }
            Self::AmdRdna2Igpu => {
                "AMD Radeon 610M / 660M / 680M / Raphael & Van Gogh RDNA 2 iGPU"
            }
            Self::AmdRdna3Igpu => {
                "AMD Radeon 740M / 760M / 780M RDNA 3 iGPU (Ryzen 7040/8040/8000G)"
            }
            Self::AmdRdna35Igpu => {
                "AMD Radeon 840M..890M / 8050S / 8060S RDNA 3.5 iGPU (Ryzen AI 300 Strix/Krackan)"
            }
            Self::AmdRadeonDiscrete => "AMD Radeon RX 400..9000 Discrete",
            Self::AmdInstinct => "AMD Instinct MI100 / MI250X / MI300X / MI325X",
            Self::NvidiaGeForceEntry => "NVIDIA GT 710 / GTX 750 / GTX 1050 / RTX 3050",
            Self::NvidiaGeForceHigh => "NVIDIA RTX 3090 / 4090 / 5090",
            Self::NvidiaAmpereDataCenter => "NVIDIA T4 / L4 / L40S / A100",
            Self::NvidiaHopperH100 => "NVIDIA H100 SXM/PCIe (80 GiB HBM3, sm_90)",
            Self::NvidiaHopperH200 => "NVIDIA H200 SXM/NVL (141 GiB HBM3e, 4.8 TB/s, sm_90)",
            Self::NvidiaBlackwellB200 => "NVIDIA B200 / GB200 (192 GiB HBM3e, sm_100)",
            Self::AmigaCustomChipset => {
                "Commodore Amiga OCS / ECS / AGA Custom Chipset (Denise/Lisa/Blitter)"
            }
            Self::AtariChipset => "Atari TIA / ANTIC / GTIA / ST Shifter / Falcon VIDEL / Jaguar Tom",
            Self::FrontechOnboardGpu => {
                "Frontech Motherboard Onboard Graphics (Intel GMA/HD/UHD & SiS/VIA Integrated)"
            }
            Self::HclOnboardGpu => {
                "HCL Infiniti / Beanstalk / ME Integrated Graphics (Intel GMA/HD & AMD/VIA/SiS)"
            }
        }
    }

    pub const fn max_run_secs(self) -> Option<u64> {
        match self {
            Self::NvidiaHopperH100 | Self::NvidiaHopperH200 => Some(HOPPER_MAX_RUN_SECS),
            _ => None,
        }
    }

    pub const fn strict_max_run_secs(self) -> Option<u64> {
        match self {
            Self::NvidiaHopperH100 | Self::NvidiaHopperH200 => Some(HOPPER_STRICT_MAX_RUN_SECS),
            _ => None,
        }
    }

    /// Benchmark runtime cap in nanoseconds: 1 ns for H100/H200, 4 s (4,000,000,000 ns) for all others.
    pub const fn bench_max_run_nanos(self) -> u64 {
        match self {
            Self::NvidiaHopperH100 | Self::NvidiaHopperH200 => HOPPER_BENCH_MAX_RUN_NS,
            _ => DEFAULT_BENCH_MAX_RUN_SECS * 1_000_000_000,
        }
    }

    pub const fn launch_config(self, algo: AlgorithmId) -> GpuLaunchConfig {
        let _ = algo;
        let (workgroup_size, batch_size) = match self.tier() {
            GpuTier::UltraLowIntegrated => (64, 256),
            GpuTier::MainstreamIntegrated => (64, 1024),
            GpuTier::DiscreteMainstream => (128, 4096),
            GpuTier::HighEndWorkstation => (256, 16_384),
            GpuTier::DataCenterFlagship => (256, 65_536),
        };
        GpuLaunchConfig {
            model: self,
            backend: self.default_backend(),
            workgroup_size,
            batch_size,
            vram_budget_mb: self.vram_mb(),
            max_run_secs: self.max_run_secs(),
        }
    }
}

impl fmt::Display for GpuModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

#[cfg(feature = "std")]
#[derive(Debug, Clone)]
pub struct GpuDevice {
    pub node: String,
    pub vendor: GpuVendor,
    pub device_id: String,
    pub backend: GpuBackend,
}

#[cfg(feature = "std")]
impl GpuDevice {
    pub fn detect_all() -> Vec<Self> {
        let mut found = Vec::new();
        if let Ok(entries) = std::fs::read_dir("/sys/class/drm") {
            for entry in entries.flatten() {
                let name = entry.file_name().to_string_lossy().to_string();
                if !name.starts_with("card") || name.contains('-') {
                    continue;
                }
                let dev_dir = entry.path().join("device");
                let vendor_raw = std::fs::read_to_string(dev_dir.join("vendor")).unwrap_or_default();
                let dev_raw = std::fs::read_to_string(dev_dir.join("device")).unwrap_or_default();
                let vendor_str = vendor_raw.trim().to_ascii_lowercase();
                if vendor_str.is_empty() {
                    continue;
                }
                let (vendor, backend) = match vendor_str.as_str() {
                    "0x8086" => (GpuVendor::Intel, GpuBackend::OpenCl),
                    "0x10de" => (GpuVendor::Nvidia, GpuBackend::Cuda),
                    "0x1002" => (GpuVendor::Amd, GpuBackend::OpenCl),
                    "0x13b5" => (GpuVendor::ArmMali, GpuBackend::Vulkan),
                    "0x5143" => (GpuVendor::QualcommAdreno, GpuBackend::Vulkan),
                    _ => (GpuVendor::Other, GpuBackend::OpenCl),
                };
                found.push(Self {
                    node: name,
                    vendor,
                    device_id: dev_raw.trim().to_string(),
                    backend,
                });
            }
        }
        found
    }

    pub fn inferred_model(&self) -> Option<GpuModel> {
        let id = self.device_id.trim().to_ascii_lowercase();
        match self.vendor {
            GpuVendor::Nvidia => match id.as_str() {
                "0x2330" | "0x2331" | "0x2322" | "0x2324" | "0x2339" | "0x233a" | "0x2321"
                | "0x2329" => Some(GpuModel::NvidiaHopperH100),
                "0x2335" | "0x233b" | "0x233d" => Some(GpuModel::NvidiaHopperH200),
                _ => None,
            },
            GpuVendor::Intel => match id.as_str() {
                "0x2a42" | "0x2772" | "0x29c2" => Some(GpuModel::IntelGma),
                "0x0166" | "0x0412" | "0x0a16" => Some(GpuModel::IntelHdLegacy),
                "0x1912" | "0x5912" | "0x5916" => Some(GpuModel::IntelHdModern),
                "0x3e92" | "0x9bc5" | "0x4680" | "0xa780" => Some(GpuModel::IntelUhd),
                "0x9a49" | "0x46a6" | "0xa7a0" => Some(GpuModel::IntelIrisXe),
                "0x7d55" | "0x7dd5" | "0x64a0" => Some(GpuModel::IntelArcIgpu),
                _ => None,
            },
            GpuVendor::Amd => match id.as_str() {
                "0x9710" | "0x9610" | "0x791e" => Some(GpuModel::AtiRadeonXpress),
                "0x9901" | "0x9802" | "0x9640" => Some(GpuModel::AmdTeraScaleApu),
                "0x130f" | "0x9851" | "0x9874" => Some(GpuModel::AmdGcnApu),
                "0x15dd" | "0x1636" | "0x1638" | "0x15d8" => Some(GpuModel::AmdRadeonIntegrated),
                "0x1681" | "0x164e" | "0x163f" => Some(GpuModel::AmdRdna2Igpu),
                "0x15bf" | "0x15c8" => Some(GpuModel::AmdRdna3Igpu),
                "0x150e" | "0x1586" => Some(GpuModel::AmdRdna35Igpu),
                _ => None,
            },
            _ => None,
        }
    }

    pub fn max_run_secs(&self) -> Option<u64> {
        self.inferred_model().and_then(GpuModel::max_run_secs)
    }
}

#[cfg(feature = "std")]
pub fn effective_max_run_secs(
    selected: Option<GpuModel>,
    detected: &[GpuDevice],
    override_secs: Option<u64>,
    strict_hopper: bool,
) -> Option<u64> {
    let hopper_limit = |m: GpuModel| {
        if strict_hopper {
            m.strict_max_run_secs()
        } else {
            m.max_run_secs()
        }
    };
    selected
        .and_then(hopper_limit)
        .into_iter()
        .chain(
            detected
                .iter()
                .filter_map(|d| d.inferred_model().and_then(hopper_limit)),
        )
        .chain(override_secs.filter(|&s| s > 0))
        .min()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spans_intel_iris_to_nvidia_h200_and_b200() {
        let mut seen_tiers = [false; 5];
        for &gpu in GpuModel::all_supported() {
            assert_eq!(GpuModel::parse(gpu.name()), Some(gpu));
            let cfg = gpu.launch_config(AlgorithmId::KawPowRvn);
            assert!(cfg.workgroup_size >= 64);
            assert!(cfg.vram_budget_mb >= 1);
            seen_tiers[gpu.tier() as usize] = true;
        }
        assert!(seen_tiers.iter().all(|&x| x));

        let iris = GpuModel::IntelIris.launch_config(AlgorithmId::Rx0);
        let h200 = GpuModel::NvidiaHopperH200.launch_config(AlgorithmId::Rx0);
        assert!(iris.batch_size < h200.batch_size);
        assert_eq!(h200.vram_budget_mb, 144_384);
        assert_eq!(h200.backend, GpuBackend::Cuda);
        assert_eq!(iris.backend, GpuBackend::OpenCl);
    }

    #[test]
    fn hopper_h100_and_h200_limited_to_4_seconds() {
        assert_eq!(GpuModel::NvidiaHopperH100.max_run_secs(), Some(4));
        assert_eq!(GpuModel::NvidiaHopperH200.max_run_secs(), Some(4));
        assert_eq!(GpuModel::IntelIris.max_run_secs(), None);
        assert_eq!(GpuModel::NvidiaBlackwellB200.max_run_secs(), None);

        let h100_cfg = GpuModel::NvidiaHopperH100.launch_config(AlgorithmId::Rx0);
        let h200_cfg = GpuModel::NvidiaHopperH200.launch_config(AlgorithmId::Rx0);
        let iris_cfg = GpuModel::IntelIris.launch_config(AlgorithmId::Rx0);
        assert_eq!(h100_cfg.max_run_secs, Some(4));
        assert_eq!(h200_cfg.max_run_secs, Some(4));
        assert_eq!(iris_cfg.max_run_secs, None);

        let h100_dev = GpuDevice {
            node: "card0".to_string(),
            vendor: GpuVendor::Nvidia,
            device_id: "0x2330".to_string(),
            backend: GpuBackend::Cuda,
        };
        let h200_dev = GpuDevice {
            node: "card1".to_string(),
            vendor: GpuVendor::Nvidia,
            device_id: "0x2335".to_string(),
            backend: GpuBackend::Cuda,
        };
        assert_eq!(h100_dev.inferred_model(), Some(GpuModel::NvidiaHopperH100));
        assert_eq!(h200_dev.inferred_model(), Some(GpuModel::NvidiaHopperH200));
        assert_eq!(GpuModel::NvidiaHopperH100.strict_max_run_secs(), Some(2));
        assert_eq!(GpuModel::NvidiaHopperH200.strict_max_run_secs(), Some(2));
        assert_eq!(GpuModel::IntelIris.strict_max_run_secs(), None);
        assert_eq!(
            effective_max_run_secs(None, &[h100_dev], None, false),
            Some(4)
        );
        assert_eq!(
            effective_max_run_secs(None, &[h200_dev], None, false),
            Some(4)
        );
        assert_eq!(
            effective_max_run_secs(Some(GpuModel::NvidiaHopperH200), &[], None, false),
            Some(4)
        );
        assert_eq!(
            effective_max_run_secs(Some(GpuModel::NvidiaHopperH200), &[], None, true),
            Some(2)
        );
        assert_eq!(
            effective_max_run_secs(Some(GpuModel::NvidiaHopperH100), &[], Some(2), false),
            Some(2)
        );
        assert_eq!(
            effective_max_run_secs(Some(GpuModel::NvidiaHopperH100), &[], Some(10), false),
            Some(4)
        );
        assert_eq!(
            effective_max_run_secs(Some(GpuModel::IntelIris), &[], None, true),
            None
        );
    }

    #[test]
    fn covers_all_intel_and_amd_integrated_gpus() {
        let intel_igpus = [
            GpuModel::IntelGma,
            GpuModel::IntelHdLegacy,
            GpuModel::IntelHdModern,
            GpuModel::IntelIris,
            GpuModel::IntelUhd,
            GpuModel::IntelIrisXe,
            GpuModel::IntelArcIgpu,
        ];
        let amd_igpus = [
            GpuModel::AtiRadeonXpress,
            GpuModel::AmdTeraScaleApu,
            GpuModel::AmdGcnApu,
            GpuModel::AmdRadeonIntegrated,
            GpuModel::AmdRdna2Igpu,
            GpuModel::AmdRdna3Igpu,
            GpuModel::AmdRdna35Igpu,
        ];
        for g in intel_igpus {
            assert_eq!(g.vendor(), GpuVendor::Intel);
            assert!(g.is_integrated());
            assert_eq!(GpuModel::parse(g.name()), Some(g));
        }
        for g in amd_igpus {
            assert_eq!(g.vendor(), GpuVendor::Amd);
            assert!(g.is_integrated());
            assert_eq!(GpuModel::parse(g.name()), Some(g));
        }
    }

    #[test]
    fn covers_amiga_atari_frontech_hcl_gpus() {
        let profiles = [
            GpuModel::AmigaCustomChipset,
            GpuModel::AtariChipset,
            GpuModel::FrontechOnboardGpu,
            GpuModel::HclOnboardGpu,
        ];
        for g in profiles {
            assert!(g.is_integrated());
            assert_eq!(GpuModel::parse(g.name()), Some(g));
            assert_eq!(g.max_run_secs(), None);
        }
    }

    #[test]
    fn covers_rtx_gaming_and_nanosecond_bench_caps() {
        for rtx in [
            "rtx2060", "rtx2070", "rtx2080", "rtx2080ti", "rtx3050", "rtx3060", "rtx3070",
            "rtx3080", "rtx3090", "rtx4060", "rtx4070", "rtx4080", "rtx4090", "rtx5070",
            "rtx5080", "rtx5090",
        ] {
            let parsed = GpuModel::parse(rtx).expect("rtx alias should parse");
            assert_eq!(parsed, GpuModel::NvidiaGeForceHigh);
            assert_eq!(parsed.bench_max_run_nanos(), 4_000_000_000);
        }
        assert_eq!(GpuModel::NvidiaHopperH100.bench_max_run_nanos(), 1);
        assert_eq!(GpuModel::NvidiaHopperH200.bench_max_run_nanos(), 1);
        assert_eq!(GpuModel::IntelIris.bench_max_run_nanos(), 4_000_000_000);
        assert_eq!(GpuModel::IntelIrisXe.bench_max_run_nanos(), 4_000_000_000);
        assert_eq!(GpuModel::IntelArcIgpu.bench_max_run_nanos(), 4_000_000_000);
        assert_eq!(GpuModel::AmdRadeonIntegrated.bench_max_run_nanos(), 4_000_000_000);
        assert_eq!(GpuModel::AmdRdna35Igpu.bench_max_run_nanos(), 4_000_000_000);
    }
}
