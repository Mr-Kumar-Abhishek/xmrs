//! Deterministic benchmark runner (--bench).

use std::sync::mpsc;

use crate::algorithm::AlgorithmId;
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
}

pub fn run_benchmark(algo: AlgorithmId, threads: usize, total_hashes: u64) -> BenchResult {
    run_benchmark_with_limit(algo, threads, total_hashes, None)
}

pub fn run_benchmark_with_limit(
    algo: AlgorithmId,
    threads: usize,
    total_hashes: u64,
    max_run_secs: Option<u64>,
) -> BenchResult {
    let t = threads.max(1);
    let per_thread = (total_hashes / (t as u64)).max(1);
    let mut job = Job::new("bench", algo);
    job.blob = vec![0x0eu8; 76];
    job.seed_hash = [0x42u8; 32];
    job.target = 1; // never hit during bench
    job.diff = u64::MAX;

    let (tx, _rx) = mpsc::channel();
    let pool = WorkerPool::start_with_limit(t, job, tx, Some(per_thread), max_run_secs);
    let stats = pool.wait();
    BenchResult {
        algo,
        threads: t,
        hashes: stats.total_hashes,
        elapsed_secs: stats.elapsed_secs,
        hashrate_hps: stats.hashrate_hps,
        max_run_secs,
    }
}
