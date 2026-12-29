//! Multi-threaded CPU worker pool with atomic hashrate & share channel.

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{mpsc, Arc};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use crate::crypto::hash_blob;
use crate::job::{Job, JobResult};

#[derive(Debug, Clone, Copy)]
pub struct HashrateStats {
    pub total_hashes: u64,
    pub elapsed_secs: f64,
    pub hashrate_hps: f64,
}

pub struct WorkerPool {
    stop: Arc<AtomicBool>,
    hashes: Arc<AtomicU64>,
    handles: Vec<JoinHandle<()>>,
    started_at: Instant,
}

impl WorkerPool {
    pub fn start(
        threads: usize,
        job: Job,
        share_tx: mpsc::Sender<JobResult>,
        max_hashes_per_thread: Option<u64>,
    ) -> Self {
        Self::start_with_limit(threads, job, share_tx, max_hashes_per_thread, None)
    }

    pub fn start_with_limit(
        threads: usize,
        job: Job,
        share_tx: mpsc::Sender<JobResult>,
        max_hashes_per_thread: Option<u64>,
        max_run_secs: Option<u64>,
    ) -> Self {
        let count = threads.max(1);
        let stop = Arc::new(AtomicBool::new(false));
        let hashes = Arc::new(AtomicU64::new(0));
        let started_at = Instant::now();
        let mut handles = Vec::with_capacity(count);

        for tid in 0..count {
            let stop_flag = Arc::clone(&stop);
            let hash_counter = Arc::clone(&hashes);
            let tx = share_tx.clone();
            let job_local = job.clone();

            let handle = thread::spawn(move || {
                let mut blob = job_local.blob.clone();
                let offset = job_local.nonce_offset();
                let mut nonce = (tid as u32).wrapping_mul(0x0100_0000);
                let mut done: u64 = 0;

                while !stop_flag.load(Ordering::Relaxed) {
                    if let Some(secs) = max_run_secs {
                        if started_at.elapsed() >= Duration::from_secs(secs) {
                            break;
                        }
                    }
                    if let Some(limit) = max_hashes_per_thread {
                        if done >= limit {
                            break;
                        }
                    }
                    Job::write_nonce(&mut blob, offset, nonce);
                    let digest = hash_blob(job_local.algo, &blob, &job_local.seed_hash);
                    hash_counter.fetch_add(1, Ordering::Relaxed);
                    done += 1;

                    if job_local.meets_target(&digest) {
                        let _ = tx.send(JobResult {
                            job_id: job_local.id.clone(),
                            client_id: job_local.client_id.clone(),
                            nonce,
                            result: digest,
                            diff: job_local.diff,
                            algo: job_local.algo,
                        });
                    }
                    nonce = nonce.wrapping_add(1);
                }
            });
            handles.push(handle);
        }

        Self {
            stop,
            hashes,
            handles,
            started_at,
        }
    }

    pub fn stats(&self) -> HashrateStats {
        let total = self.hashes.load(Ordering::Relaxed);
        let elapsed = self.started_at.elapsed().as_secs_f64().max(1e-9);
        HashrateStats {
            total_hashes: total,
            elapsed_secs: elapsed,
            hashrate_hps: (total as f64) / elapsed,
        }
    }

    pub fn wait(self) -> HashrateStats {
        for h in self.handles {
            let _ = h.join();
        }
        let total = self.hashes.load(Ordering::Relaxed);
        let elapsed = self.started_at.elapsed().as_secs_f64().max(1e-9);
        HashrateStats {
            total_hashes: total,
            elapsed_secs: elapsed,
            hashrate_hps: (total as f64) / elapsed,
        }
    }

    pub fn stop(self) -> HashrateStats {
        self.stop.store(true, Ordering::Relaxed);
        for h in self.handles {
            let _ = h.join();
        }
        let total = self.hashes.load(Ordering::Relaxed);
        let elapsed = self.started_at.elapsed().as_secs_f64().max(1e-9);
        HashrateStats {
            total_hashes: total,
            elapsed_secs: elapsed,
            hashrate_hps: (total as f64) / elapsed,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::algorithm::AlgorithmId;

    #[test]
    fn worker_pool_finds_easy_share() {
        let mut job = Job::new("test-job", AlgorithmId::CnPico0);
        job.blob = vec![0x07u8; 76];
        job.target = u64::MAX / 2; // ~50% of hashes qualify
        job.diff = 2;

        let (tx, rx) = mpsc::channel();
        let pool = WorkerPool::start(2, job, tx, Some(16));
        let share = rx.recv().expect("expected at least one share");
        let stats = pool.stop();
        assert!(stats.total_hashes >= 1);
        assert_eq!(share.job_id, "test-job");
    }
}
