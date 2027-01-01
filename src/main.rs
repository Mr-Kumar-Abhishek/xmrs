//! xmrs CLI entry point (XMRig-compatible flags, benchmark, HTTP API & Stratum loop).

use std::env;
use std::process;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{mpsc, Arc};
use std::time::{Duration, Instant};

use xmrs::api::{ApiMetrics, ApiServer};
use xmrs::arch::{CpuArch, CpuProfile};
use xmrs::bench::run_benchmark_for_arch_with_duration;
use xmrs::config::Config;
use xmrs::crypto::aes::has_hw_aes;
use xmrs::crypto::randomx::RandomXCache;
use xmrs::gpu::{GpuDevice, GpuModel};
use xmrs::gpu_runtime::{init_gpu_backends, GpuRuntimeStatus};
use xmrs::stratum::{ServerMessage, StratumClient};
use xmrs::worker::WorkerPool;

fn print_version() {
    println!(
        "xmrs {} (pure-Rust port of XMRig 6.27.0)",
        env!("CARGO_PKG_VERSION")
    );
}

fn print_help() {
    println!(
        "Usage: xmrs [OPTIONS]\n\n\
         Options:\n\
           -o, --url=URL                Pool URL (host:port)\n\
           -u, --user=USERNAME          Wallet / pool username\n\
           -p, --pass=PASSWORD          Pool password\n\
           -a, --algo=ALGO              PoW algorithm (rx/0, cn/0, cn/1, cn/2, cn-lite/0, cn-pico)\n\
           -t, --threads=N              Number of CPU worker threads\n\
           -c, --config=FILE            Load XMRig-compatible JSON configuration\n\
               --bench[=N]              Run deterministic hash benchmark for N hashes\n\
               --arch-info              Print host CPU & 2/4/8/16/32/64-bit CISC/RISC support\n\
               --cpu-arch=ARCH          Target a specific legacy/host CPU profile for --bench\n\
               --gpu-info               Print detected GPUs & Intel Iris -> NVIDIA H200 profiles\n\
               --gpu-model=MODEL        Select GPU profile (h100/h200 capped at 4s, or 2s with --hopper-2s)\n\
               --hopper-2s              Tighten NVIDIA H100/H200 run cap to 2 seconds\n\
               --max-run-secs=N         Override maximum run duration in seconds\n\
               --max-run-ns=N           Override maximum run duration in nanoseconds (e.g. 1ns H100/H200 bench)\n\
               --opencl                 Enable OpenCL GPU backend\n\
               --cuda                   Enable CUDA GPU backend\n\
               --http-enabled           Enable HTTP summary API\n\
               --http-host=HOST         HTTP API bind host (default 127.0.0.1)\n\
               --http-port=PORT         HTTP API bind port\n\
               --http-access-token=TOK  Bearer token for HTTP API\n\
               --donate-level=N         Donate level percentage (default 1)\n\
           -h, --help                   Display this help and exit\n\
           -V, --version                Display version information and exit"
    );
}

fn print_arch_info() {
    let p = CpuProfile::detect();
    let feats = p.features.summary_list();
    let feats_str = if feats.is_empty() {
        "none".to_string()
    } else {
        feats.join(",")
    };
    println!(
        "Host CPU: arch={} width={} isa={} endian={} hw_aes={} features=[{}] brand={}",
        p.arch,
        p.bit_width,
        p.isa_class,
        p.endianness,
        has_hw_aes(),
        feats_str,
        p.brand
    );
    println!(
        "Supported architectures ({} CPUs: 2-bit to 64-bit CISC/RISC, Legacy 4-bit..64-bit, Historical, Smartphone, Amiga/Atari/Frontech/HCL, SHAKTI):",
        CpuArch::all_supported().len()
    );
    for &arch in CpuArch::all_supported() {
        println!(
            "  {:<12} {:<6} {:<4} {:<13} {:<17} {}",
            arch.name(),
            arch.bit_width(),
            arch.isa_class(),
            arch.default_endian(),
            arch.category(),
            arch.brands()
        );
    }
}

fn print_gpu_info(algo: xmrs::algorithm::AlgorithmId) {
    let devs = GpuDevice::detect_all();
    println!("Detected host DRM/PCI GPUs: {}", devs.len());
    for d in &devs {
        println!(
            "  {} vendor={} device={} backend={}",
            d.node, d.vendor, d.device_id, d.backend
        );
    }
    println!("Supported GPU profiles (lowest Intel Iris/Mali/VideoCore -> NVIDIA H200/B200):");
    for &gpu in GpuModel::all_supported() {
        let cfg = gpu.launch_config(algo);
        let limit = match cfg.max_run_secs {
            Some(s) => format!("{}s", s),
            None => "unlimited".to_string(),
        };
        println!(
            "  {:<18} {:<20} {:<16} wg={:<3} batch={:<5} vram={}MiB max_run={:<9} {}",
            gpu.name(),
            gpu.tier(),
            cfg.backend,
            cfg.workgroup_size,
            cfg.batch_size,
            cfg.vram_budget_mb,
            limit,
            gpu.description()
        );
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let cfg = match Config::from_args(&args) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("xmrs error: {}", e);
            process::exit(1);
        }
    };

    if cfg.show_version {
        print_version();
        return;
    }
    if cfg.show_help {
        print_help();
        return;
    }
    if cfg.show_arch_info {
        print_arch_info();
        return;
    }
    if cfg.show_gpu_info {
        print_gpu_info(cfg.algo);
        return;
    }

    let max_run_secs = cfg.effective_max_run_secs();
    let gpu_statuses = init_gpu_backends(cfg.opencl_enabled, cfg.cuda_enabled);
    for st in &gpu_statuses {
        match st {
            GpuRuntimeStatus::Active { backend, devices, .. } => {
                println!("gpu: {} active ({} device(s): {:?})", backend, devices.len(), devices);
            }
            GpuRuntimeStatus::DriverUnavailable { backend, reason } => {
                eprintln!("gpu: {} unavailable ({}); falling back to CPU", backend, reason);
            }
            GpuRuntimeStatus::Disabled => {}
        }
    }

    if let Some(n) = cfg.bench_hashes {
        let bench_limit = cfg.effective_max_run_duration();
        let res = run_benchmark_for_arch_with_duration(
            cfg.algo,
            cfg.cpu.threads,
            n,
            bench_limit,
            cfg.cpu_arch,
        );
        let arch_suffix = match res.cpu_arch {
            Some(a) => format!(" arch={}", a),
            None => String::new(),
        };
        if let Some(ns) = cfg.max_run_nanos {
            println!(
                "xmrs bench: algo={}{} threads={} hashes={} elapsed={:.6}s speed={:.2} H/s max_run={}ns",
                res.algo, arch_suffix, res.threads, res.hashes, res.elapsed_secs, res.hashrate_hps, ns
            );
        } else if let Some(limit) = res.max_run_secs {
            println!(
                "xmrs bench: algo={}{} threads={} hashes={} elapsed={:.4}s speed={:.2} H/s max_run={}s",
                res.algo, arch_suffix, res.threads, res.hashes, res.elapsed_secs, res.hashrate_hps, limit
            );
        } else {
            println!(
                "xmrs bench: algo={}{} threads={} hashes={} elapsed={:.4}s speed={:.2} H/s",
                res.algo, arch_suffix, res.threads, res.hashes, res.elapsed_secs, res.hashrate_hps
            );
        }
        return;
    }

    let accepted = Arc::new(AtomicU64::new(0));
    let rejected = Arc::new(AtomicU64::new(0));
    let total_hashes = Arc::new(AtomicU64::new(0));

    let config_summary_json = format!(
        r#"{{"algo":"{}","threads":{},"donate_level":{},"opencl":{},"cuda":{}}}"#,
        cfg.algo, cfg.cpu.threads, cfg.donate_level, cfg.opencl_enabled, cfg.cuda_enabled
    );

    let _api = if cfg.http.enabled {
        let metrics = ApiMetrics {
            worker_id: cfg.worker_id.clone().unwrap_or_else(|| "xmrs".to_string()),
            algo: cfg.algo,
            threads: cfg.cpu.threads,
            huge_pages: cfg.cpu.huge_pages,
            restricted: cfg.http.restricted,
            gpu_statuses: gpu_statuses.clone(),
            config_summary_json,
            accepted: Arc::clone(&accepted),
            rejected: Arc::clone(&rejected),
            total_hashes: Arc::clone(&total_hashes),
            started_at: Instant::now(),
        };
        match ApiServer::start(
            &cfg.http.host,
            cfg.http.port,
            cfg.http.access_token.clone(),
            metrics,
        ) {
            Ok(srv) => {
                println!("http: listening on http://{}", srv.addr);
                Some(srv)
            }
            Err(e) => {
                eprintln!("http error: {}", e);
                process::exit(1);
            }
        }
    } else {
        None
    };

    let (mut client, initial_job) = match StratumClient::connect_failover(&cfg.pools, cfg.algo) {
        Ok(res) => res,
        Err(e) => {
            eprintln!("stratum error: {}", e);
            process::exit(1);
        }
    };

    let (share_tx, share_rx) = mpsc::channel();
    let run_start = Instant::now();
    let mut last_keepalive = Instant::now();
    let mut last_print = Instant::now();
    let mut cached_rx: Option<Arc<RandomXCache>> = None;
    let mut active_pool: Option<WorkerPool> = None;

    if let Some(job) = initial_job {
        println!("initial job {} algo={} diff={}", job.id, job.algo, job.diff);
        let remaining = max_run_secs.map(|l| l.saturating_sub(run_start.elapsed().as_secs()));
        let pool = WorkerPool::start_with_options(
            cfg.cpu.threads,
            job,
            share_tx.clone(),
            None,
            remaining,
            cached_rx.clone(),
            cfg.cpu.huge_pages,
            cfg.cpu.yield_cpu,
        );
        cached_rx = pool.rx_cache.clone();
        active_pool = Some(pool);
    }

    let mut reconnect_attempts = 0u32;

    loop {
        if let Some(limit) = max_run_secs {
            if run_start.elapsed() >= Duration::from_secs(limit) {
                if let Some(old) = active_pool.take() {
                    let _ = old.stop();
                }
                println!("xmrs: Hopper H100/H200 max_run={}s reached; stopping cleanly", limit);
                return;
            }
        }

        while let Ok(share) = share_rx.try_recv() {
            match client.submit(&share) {
                Ok(status) => {
                    accepted.fetch_add(1, Ordering::Relaxed);
                    println!("share accepted ({}) diff={}", status, share.diff);
                }
                Err(e) => {
                    rejected.fetch_add(1, Ordering::Relaxed);
                    eprintln!("share rejected: {}", e);
                }
            }
        }

        if let Some(ref pool) = active_pool {
            let st = pool.stats();
            total_hashes.store(st.total_hashes, Ordering::Relaxed);
            if cfg.print_time > 0 && last_print.elapsed() >= Duration::from_secs(cfg.print_time) {
                println!(
                    "speed: {:.2} H/s (total={} accepted={} rejected={})",
                    st.hashrate_hps,
                    st.total_hashes,
                    accepted.load(Ordering::Relaxed),
                    rejected.load(Ordering::Relaxed)
                );
                last_print = Instant::now();
            }
        }

        if client.keepalive_enabled && last_keepalive.elapsed() >= Duration::from_secs(60) {
            let _ = client.send_keepalive();
            last_keepalive = Instant::now();
        }

        match client.read_message() {
            Ok(ServerMessage::JobNotification(job)) => {
                reconnect_attempts = 0;
                if let Some(old) = active_pool.take() {
                    let _ = old.stop();
                }
                println!("new job {} algo={} diff={}", job.id, job.algo, job.diff);
                let remaining = max_run_secs
                    .map(|l| l.saturating_sub(run_start.elapsed().as_secs()));
                let pool = WorkerPool::start_with_options(
                    cfg.cpu.threads,
                    job,
                    share_tx.clone(),
                    None,
                    remaining,
                    cached_rx.clone(),
                    cfg.cpu.huge_pages,
                    cfg.cpu.yield_cpu,
                );
                cached_rx = pool.rx_cache.clone();
                active_pool = Some(pool);
            }
            Ok(_) => {
                reconnect_attempts = 0;
            }
            Err(_) => {
                reconnect_attempts += 1;
                if reconnect_attempts > cfg.retries {
                    std::thread::sleep(Duration::from_secs(cfg.retry_pause.max(1)));
                    if let Ok((new_client, maybe_job)) =
                        StratumClient::connect_failover(&cfg.pools, cfg.algo)
                    {
                        client = new_client;
                        reconnect_attempts = 0;
                        if let Some(job) = maybe_job {
                            if let Some(old) = active_pool.take() {
                                let _ = old.stop();
                            }
                            let remaining = max_run_secs
                                .map(|l| l.saturating_sub(run_start.elapsed().as_secs()));
                            let pool = WorkerPool::start_with_options(
                                cfg.cpu.threads,
                                job,
                                share_tx.clone(),
                                None,
                                remaining,
                                cached_rx.clone(),
                                cfg.cpu.huge_pages,
                                cfg.cpu.yield_cpu,
                            );
                            cached_rx = pool.rx_cache.clone();
                            active_pool = Some(pool);
                        }
                    }
                } else {
                    std::thread::sleep(Duration::from_millis(100));
                }
            }
        }
    }
}
