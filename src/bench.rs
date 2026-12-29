//! Deterministic benchmark runner (--bench).

use std::sync::mpsc;
use std::time::Instant;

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
}

pub fn run_benchmark(algo: AlgorithmId, threads: usize, total_hashes: u64) -> BenchResult {
    let t = threads.max(1);
    let per_thread = (total_hashes / (t as u64)).max(1);
    let mut job = Job::new("bench", algo);
    job.blob = vec![0x0eu8; 76];
    job.seed_hash = [0x42u8; 32];
    job.target = 1; // never hit during bench
    job.diff = u64::MAX;

    let start = Instant::now();
    let (tx, _rx) = mpsc::channel();
    let pool = WorkerPool::start(t, job, tx, Some(per_thread));
    drop(pool.handles_wait());
    let elapsed = start.elapsed().as_secs_f64().max(1e-9);
    let hashes = per_thread * (t as u64);
    BenchResult {
        algo,
        threads: t,
        hashes,
        elapsed_secs: elapsed,
        hashrate_hps: (hashes as f64) / elapsed,
    }
}

trait WaitHelper {
    fn handles_wait(self) -> ();
}

impl WaitHelper for WorkerPool {
    fn handles_wait(self) {
        let _ = self.stop();
    }
}
