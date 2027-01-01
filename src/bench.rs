//! Deterministic benchmark runner (--bench).

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{mpsc, Arc};
use std::thread;
use std::time::{Duration, Instant};

use crate::algorithm::AlgorithmId;
use crate::arch::CpuArch;
use crate::crypto::micro_pow_hash_for_arch;
use crate::job::Job;
use crate::worker::WorkerPool;

#[derive(Debug, Clone, Copy)]
pub struct BenchResult {
    pub algo: AlgorithmId,
    pub threads: usize,
    pub hashes: u64,
    pub elapsed_secs: f64,
    pub hashrate_hps: f64,
    pub max_run_secs: Option<u64>,
    pub max_run_nanos: Option<u64>,
    pub cpu_arch: Option<CpuArch>,
}

pub fn run_benchmark(algo: AlgorithmId, threads: usize, total_hashes: u64) -> BenchResult {
    run_benchmark_for_arch(algo, threads, total_hashes, None, None)
}

pub fn run_benchmark_with_limit(
    algo: AlgorithmId,
    threads: usize,
    total_hashes: u64,
    max_run_secs: Option<u64>,
) -> BenchResult {
    run_benchmark_for_arch(algo, threads, total_hashes, max_run_secs, None)
}

pub fn run_benchmark_for_arch(
    algo: AlgorithmId,
    threads: usize,
    total_hashes: u64,
    max_run_secs: Option<u64>,
    cpu_arch: Option<CpuArch>,
) -> BenchResult {
    run_benchmark_for_arch_with_duration(
        algo,
        threads,
        total_hashes,
        max_run_secs.map(Duration::from_secs),
        cpu_arch,
    )
}

pub fn run_benchmark_for_arch_with_duration(
    algo: AlgorithmId,
    threads: usize,
    total_hashes: u64,
    max_run_duration: Option<Duration>,
    cpu_arch: Option<CpuArch>,
) -> BenchResult {
    let max_run_secs = max_run_duration.map(|d| d.as_secs());
    let max_run_nanos = max_run_duration.map(|d| d.as_nanos().min(u64::MAX as u128) as u64);
    let t = threads.max(1);
    if let Some(arch) = cpu_arch {
        if !arch.exec_profile().supports_full_cn {
            let per_thread = (total_hashes / (t as u64)).max(1);
            let done = Arc::new(AtomicU64::new(0));
            let start = Instant::now();
            let mut handles = Vec::with_capacity(t);
            for tid in 0..t {
                let done_c = Arc::clone(&done);
                handles.push(thread::spawn(move || {
                    let mut blob = [0x0eu8; 76];
                    blob[0] = tid as u8;
                    for n in 0..per_thread {
                        if let Some(limit) = max_run_duration {
                            if start.elapsed() >= limit {
                                break;
                            }
                        }
                        blob[39..43].copy_from_slice(&(n as u32).to_le_bytes());
                        let _ = micro_pow_hash_for_arch(&blob, arch);
                        done_c.fetch_add(1, Ordering::Relaxed);
                    }
                }));
            }
            for h in handles {
                let _ = h.join();
            }
            let elapsed = start.elapsed().as_secs_f64().max(1e-9);
            let hashes = done.load(Ordering::Relaxed);
            return BenchResult {
                algo,
                threads: t,
                hashes,
                elapsed_secs: elapsed,
                hashrate_hps: (hashes as f64) / elapsed,
                max_run_secs,
                max_run_nanos,
                cpu_arch: Some(arch),
            };
        }
    }

    let per_thread = (total_hashes / (t as u64)).max(1);
    let mut job = Job::new("bench", algo);
    job.blob = vec![0x0eu8; 76];
    job.seed_hash = [0x42u8; 32];
    job.target = 1; // never hit during bench
    job.diff = u64::MAX;

    let (tx, _rx) = mpsc::channel();
    let pool = WorkerPool::start_with_duration(
        t,
        job,
        tx,
        Some(per_thread),
        max_run_duration,
        None,
        true,
        true,
    );
    let stats = pool.wait();
    BenchResult {
        algo,
        threads: t,
        hashes: stats.total_hashes,
        elapsed_secs: stats.elapsed_secs,
        hashrate_hps: stats.hashrate_hps,
        max_run_secs,
        max_run_nanos,
        cpu_arch,
    }
}
