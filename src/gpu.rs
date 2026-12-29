//! Multi-tier GPU support: lowest iGPUs (Intel Iris/UHD, Mali, Adreno, VideoCore) to NVIDIA H200 / B200.

use core::fmt;

use crate::algorithm::AlgorithmId;

pub const HOPPER_MAX_RUN_SECS: u64 = 4;
pub const HOPPER_STRICT_MAX_RUN_SECS: u64 = 2;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GpuVendor {
    Intel,
    Nvidia,
    Amd,
    Apple,
    ArmMali,
    QualcommAdreno,
    BroadcomVideoCore,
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
    IntelIris,
    IntelArc,
    IntelDataCenterMax,
    ArmMali,
    QualcommAdreno,
    BroadcomVideoCore,
    AppleSiliconGpu,
    AmdRadeonIntegrated,
    AmdRadeonDiscrete,
    AmdInstinct,
    NvidiaGeForceEntry,
    NvidiaGeForceHigh,
    NvidiaAmpereDataCenter,
    NvidiaHopperH100,
    NvidiaHopperH200,
    NvidiaBlackwellB200,
}

const ALL_GPUS: [GpuModel; 16] = [
    GpuModel::IntelIris,
    GpuModel::ArmMali,
    GpuModel::QualcommAdreno,
    GpuModel::BroadcomVideoCore,
    GpuModel::AmdRadeonIntegrated,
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
            "intel-iris" | "iris" | "uhd" => Some(Self::IntelIris),
            "intel-arc" | "arc" => Some(Self::IntelArc),
            "intel-max" | "pvc" => Some(Self::IntelDataCenterMax),
            "arm-mali" | "mali" => Some(Self::ArmMali),
            "adreno" | "qualcomm-adreno" => Some(Self::QualcommAdreno),
            "videocore" | "broadcom-videocore" => Some(Self::BroadcomVideoCore),
            "apple-gpu" | "apple-silicon" => Some(Self::AppleSiliconGpu),
            "amd-igpu" | "radeon-igpu" => Some(Self::AmdRadeonIntegrated),
            "amd-radeon" | "radeon" => Some(Self::AmdRadeonDiscrete),
            "amd-instinct" | "mi300x" => Some(Self::AmdInstinct),
            "nvidia-entry" | "gt710" | "gtx1050" => Some(Self::NvidiaGeForceEntry),
            "nvidia-rtx" | "rtx4090" | "rtx5090" => Some(Self::NvidiaGeForceHigh),
            "nvidia-a100" | "a100" | "l40s" => Some(Self::NvidiaAmpereDataCenter),
            "nvidia-h100" | "h100" => Some(Self::NvidiaHopperH100),
            "nvidia-h200" | "h200" => Some(Self::NvidiaHopperH200),
            "nvidia-b200" | "b200" | "gb200" => Some(Self::NvidiaBlackwellB200),
            _ => None,
        }
    }

    pub const fn name(self) -> &'static str {
        match self {
            Self::IntelIris => "intel-iris",
            Self::IntelArc => "intel-arc",
            Self::IntelDataCenterMax => "intel-max",
            Self::ArmMali => "arm-mali",
            Self::QualcommAdreno => "qualcomm-adreno",
            Self::BroadcomVideoCore => "broadcom-videocore",
            Self::AppleSiliconGpu => "apple-gpu",
            Self::AmdRadeonIntegrated => "amd-igpu",
            Self::AmdRadeonDiscrete => "amd-radeon",
            Self::AmdInstinct => "amd-instinct",
            Self::NvidiaGeForceEntry => "nvidia-entry",
            Self::NvidiaGeForceHigh => "nvidia-rtx",
            Self::NvidiaAmpereDataCenter => "nvidia-a100",
            Self::NvidiaHopperH100 => "nvidia-h100",
            Self::NvidiaHopperH200 => "nvidia-h200",
            Self::NvidiaBlackwellB200 => "nvidia-b200",
        }
    }

    pub const fn vendor(self) -> GpuVendor {
        match self {
            Self::IntelIris | Self::IntelArc | Self::IntelDataCenterMax => GpuVendor::Intel,
            Self::ArmMali => GpuVendor::ArmMali,
            Self::QualcommAdreno => GpuVendor::QualcommAdreno,
            Self::BroadcomVideoCore => GpuVendor::BroadcomVideoCore,
            Self::AppleSiliconGpu => GpuVendor::Apple,
            Self::AmdRadeonIntegrated | Self::AmdRadeonDiscrete | Self::AmdInstinct => {
                GpuVendor::Amd
            }
            Self::NvidiaGeForceEntry
            | Self::NvidiaGeForceHigh
            | Self::NvidiaAmpereDataCenter
            | Self::NvidiaHopperH100
            | Self::NvidiaHopperH200
            | Self::NvidiaBlackwellB200 => GpuVendor::Nvidia,
        }
    }

    pub const fn tier(self) -> GpuTier {
        match self {
            Self::IntelIris | Self::ArmMali | Self::QualcommAdreno | Self::BroadcomVideoCore => {
                GpuTier::UltraLowIntegrated
            }
            Self::AmdRadeonIntegrated | Self::AppleSiliconGpu => GpuTier::MainstreamIntegrated,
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

    pub const fn default_backend(self) -> GpuBackend {
        match self {
            Self::IntelIris | Self::IntelArc => GpuBackend::OpenCl,
            Self::IntelDataCenterMax => GpuBackend::OneApi,
            Self::ArmMali | Self::QualcommAdreno | Self::BroadcomVideoCore => GpuBackend::Vulkan,
            Self::AppleSiliconGpu => GpuBackend::Metal,
            Self::AmdRadeonIntegrated | Self::AmdRadeonDiscrete => GpuBackend::OpenCl,
            Self::AmdInstinct => GpuBackend::Rocm,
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
            Self::IntelIris | Self::ArmMali | Self::QualcommAdreno | Self::BroadcomVideoCore => 256,
            Self::AmdRadeonIntegrated => 512,
            Self::NvidiaGeForceEntry => 2048,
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
            Self::IntelIris => "Intel HD / UHD / Iris / Iris Plus / Iris Xe iGPU",
            Self::IntelArc => "Intel Arc A380..A770 / B580 Discrete",
            Self::IntelDataCenterMax => "Intel Data Center GPU Max (Ponte Vecchio)",
            Self::ArmMali => "ARM Mali-G31..Immortalis-G925 Mobile/SBC GPU",
            Self::QualcommAdreno => "Qualcomm Adreno 505..830 Mobile GPU",
            Self::BroadcomVideoCore => "Broadcom VideoCore IV/VI/VII (Raspberry Pi)",
            Self::AppleSiliconGpu => "Apple M1..M4 Ultra Unified Metal GPU",
            Self::AmdRadeonIntegrated => "AMD Radeon Vega / RDNA2 / RDNA3 iGPU",
            Self::AmdRadeonDiscrete => "AMD Radeon RX 400..9000 Discrete",
            Self::AmdInstinct => "AMD Instinct MI100 / MI250X / MI300X / MI325X",
            Self::NvidiaGeForceEntry => "NVIDIA GT 710 / GTX 750 / GTX 1050 / RTX 3050",
            Self::NvidiaGeForceHigh => "NVIDIA RTX 3090 / 4090 / 5090",
            Self::NvidiaAmpereDataCenter => "NVIDIA T4 / L4 / L40S / A100",
            Self::NvidiaHopperH100 => "NVIDIA H100 SXM/PCIe (80 GiB HBM3, sm_90)",
            Self::NvidiaHopperH200 => "NVIDIA H200 SXM/NVL (141 GiB HBM3e, 4.8 TB/s, sm_90)",
            Self::NvidiaBlackwellB200 => "NVIDIA B200 / GB200 (192 GiB HBM3e, sm_100)",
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
        if self.vendor != GpuVendor::Nvidia {
            return None;
        }
        let id = self.device_id.trim().to_ascii_lowercase();
        match id.as_str() {
            "0x2330" | "0x2331" | "0x2322" | "0x2324" | "0x2339" | "0x233a" | "0x2321"
            | "0x2329" => Some(GpuModel::NvidiaHopperH100),
            "0x2335" | "0x233b" | "0x233d" => Some(GpuModel::NvidiaHopperH200),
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
            assert!(cfg.vram_budget_mb >= 256);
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
}
