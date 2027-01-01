//! XMRig-compatible configuration file and CLI flag parser.

use std::fs;
use std::thread;

use crate::algorithm::AlgorithmId;
use crate::arch::CpuArch;
use crate::gpu::GpuModel;
use crate::json::JsonValue;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PoolConfig {
    pub url: String,
    pub user: String,
    pub pass: String,
    pub rig_id: Option<String>,
    pub algo: Option<AlgorithmId>,
    pub coin: Option<String>,
    pub tls: bool,
    pub keepalive: bool,
    pub nicehash: bool,
    pub enabled: bool,
}

impl Default for PoolConfig {
    fn default() -> Self {
        Self {
            url: "127.0.0.1:3333".to_string(),
            user: "x".to_string(),
            pass: "x".to_string(),
            rig_id: None,
            algo: None,
            coin: None,
            tls: false,
            keepalive: false,
            nicehash: false,
            enabled: true,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CpuConfig {
    pub enabled: bool,
    pub threads: usize,
    pub huge_pages: bool,
    pub yield_cpu: bool,
    pub priority: Option<i32>,
}

impl Default for CpuConfig {
    fn default() -> Self {
        let threads = thread::available_parallelism()
            .map(|n| n.get())
            .unwrap_or(1);
        Self {
            enabled: true,
            threads,
            huge_pages: true,
            yield_cpu: true,
            priority: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HttpConfig {
    pub enabled: bool,
    pub host: String,
    pub port: u16,
    pub access_token: Option<String>,
    pub restricted: bool,
}

impl Default for HttpConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            host: "127.0.0.1".to_string(),
            port: 0,
            access_token: None,
            restricted: true,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    pub pools: Vec<PoolConfig>,
    pub cpu: CpuConfig,
    pub http: HttpConfig,
    pub worker_id: Option<String>,
    pub donate_level: u8,
    pub print_time: u64,
    pub retries: u32,
    pub retry_pause: u64,
    pub algo: AlgorithmId,
    pub bench_hashes: Option<u64>,
    pub opencl_enabled: bool,
    pub cuda_enabled: bool,
    pub cpu_arch: Option<CpuArch>,
    pub gpu_model: Option<GpuModel>,
    pub max_run_secs: Option<u64>,
    pub max_run_nanos: Option<u64>,
    pub hopper_strict_2s: bool,
    pub show_arch_info: bool,
    pub show_gpu_info: bool,
    pub show_help: bool,
    pub show_version: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            pools: vec![PoolConfig::default()],
            cpu: CpuConfig::default(),
            http: HttpConfig::default(),
            worker_id: None,
            donate_level: 1,
            print_time: 60,
            retries: 5,
            retry_pause: 5,
            algo: AlgorithmId::Rx0,
            bench_hashes: None,
            opencl_enabled: false,
            cuda_enabled: false,
            cpu_arch: None,
            gpu_model: None,
            max_run_secs: None,
            max_run_nanos: None,
            hopper_strict_2s: false,
            show_arch_info: false,
            show_gpu_info: false,
            show_help: false,
            show_version: false,
        }
    }
}

impl Config {
    pub fn from_json_str(raw: &str) -> Result<Self, String> {
        let root = JsonValue::parse(raw)?;
        let mut cfg = Self::default();

        if let Some(arch_name) = root.get("cpu-arch").and_then(|v| v.as_str()) {
            if let Some(arch) = CpuArch::parse(arch_name) {
                cfg.cpu_arch = Some(arch);
            }
        }
        if let Some(api) = root.get("api") {
            if let Some(wid) = api.get("worker-id").and_then(|v| v.as_str()) {
                cfg.worker_id = Some(wid.to_string());
            }
        }
        if let Some(http) = root.get("http") {
            if let Some(b) = http.get("enabled").and_then(|v| v.as_bool()) {
                cfg.http.enabled = b;
            }
            if let Some(h) = http.get("host").and_then(|v| v.as_str()) {
                cfg.http.host = h.to_string();
            }
            if let Some(p) = http.get("port").and_then(|v| v.as_u64()) {
                cfg.http.port = p as u16;
            }
            if let Some(tok) = http.get("access-token").and_then(|v| v.as_str()) {
                cfg.http.access_token = Some(tok.to_string());
            }
            if let Some(r) = http.get("restricted").and_then(|v| v.as_bool()) {
                cfg.http.restricted = r;
            }
        }
        if let Some(cpu) = root.get("cpu") {
            if let Some(b) = cpu.get("enabled").and_then(|v| v.as_bool()) {
                cfg.cpu.enabled = b;
            }
            if let Some(b) = cpu.get("huge-pages").and_then(|v| v.as_bool()) {
                cfg.cpu.huge_pages = b;
            }
            if let Some(b) = cpu.get("yield").and_then(|v| v.as_bool()) {
                cfg.cpu.yield_cpu = b;
            }
            if let Some(p) = cpu.get("priority").and_then(|v| v.as_i64()) {
                cfg.cpu.priority = Some(p as i32);
            }
            if let Some(t) = cpu.get("threads").and_then(|v| v.as_u64()) {
                if t > 0 {
                    cfg.cpu.threads = t as usize;
                }
            }
        }
        if let Some(ocl) = root.get("opencl") {
            if let Some(b) = ocl.get("enabled").and_then(|v| v.as_bool()) {
                cfg.opencl_enabled = b;
            }
        }
        if let Some(cuda) = root.get("cuda") {
            if let Some(b) = cuda.get("enabled").and_then(|v| v.as_bool()) {
                cfg.cuda_enabled = b;
            }
            if let Some(m) = cuda.get("model").and_then(|v| v.as_str()) {
                if let Some(model) = GpuModel::parse(m) {
                    cfg.gpu_model = Some(model);
                }
            }
        }
        if let Some(m) = root.get("gpu-model").and_then(|v| v.as_str()) {
            if let Some(model) = GpuModel::parse(m) {
                cfg.gpu_model = Some(model);
            }
        }
        if let Some(secs) = root.get("max-run-secs").and_then(|v| v.as_u64()) {
            if secs > 0 {
                cfg.max_run_secs = Some(secs);
            }
        }
        if let Some(ns) = root.get("max-run-ns").and_then(|v| v.as_u64()) {
            if ns > 0 {
                cfg.max_run_nanos = Some(ns);
            }
        }
        if let Some(strict) = root.get("hopper-2s").and_then(|v| v.as_bool()) {
            cfg.hopper_strict_2s = strict;
        }
        if let Some(d) = root.get("donate-level").and_then(|v| v.as_u64()) {
            cfg.donate_level = d as u8;
        }
        if let Some(pt) = root.get("print-time").and_then(|v| v.as_u64()) {
            cfg.print_time = pt;
        }
        if let Some(r) = root.get("retries").and_then(|v| v.as_u64()) {
            cfg.retries = r as u32;
        }
        if let Some(rp) = root.get("retry-pause").and_then(|v| v.as_u64()) {
            cfg.retry_pause = rp;
        }

        if let Some(pools) = root.get("pools").and_then(|v| v.as_array()) {
            let mut parsed = Vec::new();
            for item in pools {
                let mut p = PoolConfig::default();
                if let Some(u) = item.get("url").and_then(|v| v.as_str()) {
                    p.url = u.to_string();
                }
                if let Some(u) = item.get("user").and_then(|v| v.as_str()) {
                    p.user = u.to_string();
                }
                if let Some(pw) = item.get("pass").and_then(|v| v.as_str()) {
                    p.pass = pw.to_string();
                }
                if let Some(rid) = item.get("rig-id").and_then(|v| v.as_str()) {
                    p.rig_id = Some(rid.to_string());
                }
                if let Some(a) = item.get("algo").and_then(|v| v.as_str()) {
                    let id = AlgorithmId::parse(a);
                    if id.is_valid() {
                        p.algo = Some(id);
                    }
                }
                if let Some(c) = item.get("coin").and_then(|v| v.as_str()) {
                    p.coin = Some(c.to_string());
                }
                if let Some(b) = item.get("tls").and_then(|v| v.as_bool()) {
                    p.tls = b;
                }
                if let Some(b) = item.get("keepalive").and_then(|v| v.as_bool()) {
                    p.keepalive = b;
                }
                if let Some(b) = item.get("nicehash").and_then(|v| v.as_bool()) {
                    p.nicehash = b;
                }
                if let Some(b) = item.get("enabled").and_then(|v| v.as_bool()) {
                    p.enabled = b;
                }
                parsed.push(p);
            }
            if !parsed.is_empty() {
                cfg.pools = parsed;
            }
        }
        Ok(cfg)
    }

    pub fn from_args(args: &[String]) -> Result<Self, String> {
        let mut cfg = Self::default();
        let mut config_path: Option<String> = None;

        // Pass 1: check for -c / --config
        let mut i = 1;
        while i < args.len() {
            if (args[i] == "-c" || args[i] == "--config") && i + 1 < args.len() {
                config_path = Some(args[i + 1].clone());
                break;
            }
            i += 1;
        }
        if let Some(path) = config_path {
            let content = fs::read_to_string(&path)
                .map_err(|e| format!("failed to read config '{}': {}", path, e))?;
            cfg = Self::from_json_str(&content)?;
        }

        // Pass 2: CLI overrides
        let mut idx = 1;
        while idx < args.len() {
            let arg = args[idx].as_str();
            match arg {
                "-h" | "--help" => cfg.show_help = true,
                "-V" | "--version" => cfg.show_version = true,
                "--arch-info" => cfg.show_arch_info = true,
                "--gpu-info" => cfg.show_gpu_info = true,
                "--opencl" => cfg.opencl_enabled = true,
                "--cuda" => cfg.cuda_enabled = true,
                "--cpu-arch" => {
                    idx += 1;
                    let val = args.get(idx).ok_or("--cpu-arch requires a value")?;
                    let arch = CpuArch::parse(val)
                        .ok_or_else(|| format!("unsupported cpu arch '{}'", val))?;
                    cfg.cpu_arch = Some(arch);
                }
                s if s.starts_with("--cpu-arch=") => {
                    let val = &s["--cpu-arch=".len()..];
                    let arch = CpuArch::parse(val)
                        .ok_or_else(|| format!("unsupported cpu arch '{}'", val))?;
                    cfg.cpu_arch = Some(arch);
                }
                "--gpu-model" => {
                    idx += 1;
                    let val = args.get(idx).ok_or("--gpu-model requires a value")?;
                    let model = GpuModel::parse(val)
                        .ok_or_else(|| format!("unsupported gpu model '{}'", val))?;
                    cfg.gpu_model = Some(model);
                }
                s if s.starts_with("--gpu-model=") => {
                    let val = &s["--gpu-model=".len()..];
                    let model = GpuModel::parse(val)
                        .ok_or_else(|| format!("unsupported gpu model '{}'", val))?;
                    cfg.gpu_model = Some(model);
                }
                "--hopper-2s" => cfg.hopper_strict_2s = true,
                "--max-run-secs" => {
                    idx += 1;
                    let val = args.get(idx).ok_or("--max-run-secs requires a value")?;
                    let secs: u64 = val.parse().map_err(|_| "invalid --max-run-secs")?;
                    if secs == 0 {
                        return Err("--max-run-secs must be >= 1".to_string());
                    }
                    cfg.max_run_secs = Some(secs);
                }
                s if s.starts_with("--max-run-secs=") => {
                    let secs: u64 = s["--max-run-secs=".len()..]
                        .parse()
                        .map_err(|_| "invalid --max-run-secs")?;
                    if secs == 0 {
                        return Err("--max-run-secs must be >= 1".to_string());
                    }
                    cfg.max_run_secs = Some(secs);
                }
                "--max-run-ns" => {
                    idx += 1;
                    let val = args.get(idx).ok_or("--max-run-ns requires a value")?;
                    let ns: u64 = val.parse().map_err(|_| "invalid --max-run-ns")?;
                    if ns == 0 {
                        return Err("--max-run-ns must be >= 1".to_string());
                    }
                    cfg.max_run_nanos = Some(ns);
                }
                s if s.starts_with("--max-run-ns=") => {
                    let ns: u64 = s["--max-run-ns=".len()..]
                        .parse()
                        .map_err(|_| "invalid --max-run-ns")?;
                    if ns == 0 {
                        return Err("--max-run-ns must be >= 1".to_string());
                    }
                    cfg.max_run_nanos = Some(ns);
                }
                "-c" | "--config" => idx += 1,
                "-o" | "--url" => {
                    idx += 1;
                    let val = args.get(idx).ok_or("--url requires a value")?;
                    cfg.pools[0].url = val.clone();
                }
                "-u" | "--user" => {
                    idx += 1;
                    let val = args.get(idx).ok_or("--user requires a value")?;
                    cfg.pools[0].user = val.clone();
                }
                "-p" | "--pass" => {
                    idx += 1;
                    let val = args.get(idx).ok_or("--pass requires a value")?;
                    cfg.pools[0].pass = val.clone();
                }
                "-a" | "--algo" => {
                    idx += 1;
                    let val = args.get(idx).ok_or("--algo requires a value")?;
                    let id = AlgorithmId::parse(val);
                    if !id.is_valid() {
                        return Err(format!("unsupported algorithm '{}'", val));
                    }
                    cfg.algo = id;
                    cfg.pools[0].algo = Some(id);
                }
                "-t" | "--threads" => {
                    idx += 1;
                    let val = args.get(idx).ok_or("--threads requires a value")?;
                    let t: usize = val.parse().map_err(|_| "invalid thread count")?;
                    if t == 0 {
                        return Err("threads must be >= 1".to_string());
                    }
                    cfg.cpu.threads = t;
                }
                "--donate-level" => {
                    idx += 1;
                    let val = args.get(idx).ok_or("--donate-level requires a value")?;
                    cfg.donate_level = val.parse().map_err(|_| "invalid donate-level")?;
                }
                "--http-enabled" => cfg.http.enabled = true,
                "--http-host" => {
                    idx += 1;
                    cfg.http.host = args.get(idx).ok_or("--http-host requires a value")?.clone();
                }
                "--http-port" => {
                    idx += 1;
                    let val = args.get(idx).ok_or("--http-port requires a value")?;
                    cfg.http.port = val.parse().map_err(|_| "invalid http port")?;
                }
                "--http-access-token" => {
                    idx += 1;
                    cfg.http.access_token = Some(
                        args.get(idx)
                            .ok_or("--http-access-token requires a value")?
                            .clone(),
                    );
                }
                "--bench" => cfg.bench_hashes = Some(100),
                s if s.starts_with("--bench=") => {
                    let n: u64 = s["--bench=".len()..]
                        .parse()
                        .map_err(|_| "invalid --bench count")?;
                    cfg.bench_hashes = Some(n);
                }
                other => return Err(format!("unknown option '{}'", other)),
            }
            idx += 1;
        }
        Ok(cfg)
    }

    pub fn effective_max_run_secs(&self) -> Option<u64> {
        crate::gpu::effective_max_run_secs(
            self.gpu_model,
            &crate::gpu::GpuDevice::detect_all(),
            self.max_run_secs,
            self.hopper_strict_2s,
        )
    }

    pub fn effective_max_run_duration(&self) -> Option<std::time::Duration> {
        let secs_dur = self.effective_max_run_secs().map(std::time::Duration::from_secs);
        let ns_dur = self.max_run_nanos.map(std::time::Duration::from_nanos);
        match (secs_dur, ns_dur) {
            (Some(a), Some(b)) => Some(a.min(b)),
            (Some(a), None) => Some(a),
            (None, Some(b)) => Some(b),
            (None, None) => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_xmrig_default_config() {
        let json = include_str!("../config.json");
        let cfg = Config::from_json_str(json).unwrap();
        assert_eq!(cfg.pools.len(), 1);
        assert_eq!(cfg.pools[0].url, "donate.v2.xmrig.com:3333");
        assert_eq!(cfg.donate_level, 1);
        assert_eq!(cfg.http.host, "127.0.0.1");
        assert!(cfg.cpu.enabled);
    }

    #[test]
    fn parses_cli_flags() {
        let args: Vec<String> = vec![
            "xmrs", "-a", "cn-pico", "-t", "4", "--bench=64", "--http-enabled", "--http-port", "8080",
        ]
        .into_iter()
        .map(String::from)
        .collect();
        let cfg = Config::from_args(&args).unwrap();
        assert_eq!(cfg.algo, AlgorithmId::CnPico0);
        assert_eq!(cfg.cpu.threads, 4);
        assert_eq!(cfg.bench_hashes, Some(64));
        assert!(cfg.http.enabled);
        assert_eq!(cfg.http.port, 8080);
    }

    #[test]
    fn parses_gpu_model_and_enforces_hopper_4s_limit() {
        let h100_args: Vec<String> = vec!["xmrs", "--gpu-model=h100"]
            .into_iter()
            .map(String::from)
            .collect();
        let h100_cfg = Config::from_args(&h100_args).unwrap();
        assert_eq!(h100_cfg.gpu_model, Some(GpuModel::NvidiaHopperH100));
        assert_eq!(h100_cfg.effective_max_run_secs(), Some(4));

        let h200_args: Vec<String> = vec!["xmrs", "--gpu-model", "nvidia-h200"]
            .into_iter()
            .map(String::from)
            .collect();
        let h200_cfg = Config::from_args(&h200_args).unwrap();
        assert_eq!(h200_cfg.gpu_model, Some(GpuModel::NvidiaHopperH200));
        assert_eq!(h200_cfg.effective_max_run_secs(), Some(4));

        let strict_args: Vec<String> = vec!["xmrs", "--gpu-model=h200", "--hopper-2s"]
            .into_iter()
            .map(String::from)
            .collect();
        let strict_cfg = Config::from_args(&strict_args).unwrap();
        assert_eq!(strict_cfg.effective_max_run_secs(), Some(2));

        let override_args: Vec<String> = vec!["xmrs", "--gpu-model=h100", "--max-run-secs=2"]
            .into_iter()
            .map(String::from)
            .collect();
        let override_cfg = Config::from_args(&override_args).unwrap();
        assert_eq!(override_cfg.effective_max_run_secs(), Some(2));
    }
}
