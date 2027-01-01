//! Multi-threaded CPU worker pool with shared RandomXCache, optional Linux huge pages,
//! atomic hashrate & share channel.

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{mpsc, Arc};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use crate::algorithm::{AlgorithmFamily, AlgorithmId};
use crate::crypto::hash_blob;
use crate::crypto::randomx::{randomx_hash_with_scratchpad, RandomXCache};
use crate::job::{Job, JobResult};

#[derive(Debug, Clone, Copy)]
pub struct HashrateStats {
    pub total_hashes: u64,
    pub elapsed_secs: f64,
    pub hashrate_hps: f64,
}

/// Reusable scratchpad buffer with optional Linux huge-page backing (`mmap` + `madvise`).
pub struct ScratchpadBuf {
    ptr: *mut u8,
    len: usize,
    is_mmap: bool,
    pub huge_pages_active: bool,
}

impl ScratchpadBuf {
    pub fn new(len: usize, try_huge_pages: bool) -> Self {
        #[cfg(target_os = "linux")]
        {
            if try_huge_pages && len > 0 {
                const PROT_READ: i32 = 1;
                const PROT_WRITE: i32 = 2;
                const MAP_PRIVATE: i32 = 0x02;
                const MAP_ANONYMOUS: i32 = 0x20;
                const MAP_HUGETLB: i32 = 0x40000;
                const MADV_HUGEPAGE: i32 = 14;
                const MAP_FAILED: isize = -1;

                extern "C" {
                    fn mmap(
                        addr: *mut core::ffi::c_void,
                        length: usize,
                        prot: i32,
                        flags: i32,
                        fd: i32,
                        offset: isize,
                    ) -> *mut core::ffi::c_void;
                    fn madvise(addr: *mut core::ffi::c_void, length: usize, advice: i32) -> i32;
                }

                // Try explicit 2 MiB hugetlb first, then anonymous + MADV_HUGEPAGE
                let p = unsafe {
                    mmap(
                        core::ptr::null_mut(),
                        len,
                        PROT_READ | PROT_WRITE,
                        MAP_PRIVATE | MAP_ANONYMOUS | MAP_HUGETLB,
                        -1,
                        0,
                    )
                };
                if (p as isize) != MAP_FAILED && !p.is_null() {
                    return Self {
                        ptr: p as *mut u8,
                        len,
                        is_mmap: true,
                        huge_pages_active: true,
                    };
                }

                let p2 = unsafe {
                    mmap(
                        core::ptr::null_mut(),
                        len,
                        PROT_READ | PROT_WRITE,
                        MAP_PRIVATE | MAP_ANONYMOUS,
                        -1,
                        0,
                    )
                };
                if (p2 as isize) != MAP_FAILED && !p2.is_null() {
                    let rc = unsafe { madvise(p2, len, MADV_HUGEPAGE) };
                    return Self {
                        ptr: p2 as *mut u8,
                        len,
                        is_mmap: true,
                        huge_pages_active: rc == 0,
                    };
                }
            }
        }
        let _ = try_huge_pages;
        let mut vec = vec![0u8; len];
        let ptr = vec.as_mut_ptr();
        core::mem::forget(vec);
        Self {
            ptr,
            len,
            is_mmap: false,
            huge_pages_active: false,
        }
    }

    pub fn as_mut_slice(&mut self) -> &mut [u8] {
        unsafe { core::slice::from_raw_parts_mut(self.ptr, self.len) }
    }
}

impl Drop for ScratchpadBuf {
    fn drop(&mut self) {
        if self.is_mmap {
            #[cfg(target_os = "linux")]
            unsafe {
                extern "C" {
                    fn munmap(addr: *mut core::ffi::c_void, length: usize) -> i32;
                }
                munmap(self.ptr as *mut core::ffi::c_void, self.len);
            }
        } else {
            unsafe {
                let _ = Vec::from_raw_parts(self.ptr, self.len, self.len);
            }
        }
    }
}

pub struct WorkerPool {
    stop: Arc<AtomicBool>,
    hashes: Arc<AtomicU64>,
    handles: Vec<JoinHandle<()>>,
    started_at: Instant,
    pub rx_cache: Option<Arc<RandomXCache>>,
}

impl WorkerPool {
    pub fn start(
        threads: usize,
        job: Job,
        share_tx: mpsc::Sender<JobResult>,
        max_hashes_per_thread: Option<u64>,
    ) -> Self {
        Self::start_with_options(threads, job, share_tx, max_hashes_per_thread, None, None, true, true)
    }

    pub fn start_with_limit(
        threads: usize,
        job: Job,
        share_tx: mpsc::Sender<JobResult>,
        max_hashes_per_thread: Option<u64>,
        max_run_secs: Option<u64>,
    ) -> Self {
        Self::start_with_options(
            threads,
            job,
            share_tx,
            max_hashes_per_thread,
            max_run_secs,
            None,
            true,
            true,
        )
    }

    pub fn start_with_options(
        threads: usize,
        job: Job,
        share_tx: mpsc::Sender<JobResult>,
        max_hashes_per_thread: Option<u64>,
        max_run_secs: Option<u64>,
        existing_rx_cache: Option<Arc<RandomXCache>>,
        huge_pages: bool,
        yield_cpu: bool,
    ) -> Self {
        Self::start_with_duration(
            threads,
            job,
            share_tx,
            max_hashes_per_thread,
            max_run_secs.map(Duration::from_secs),
            existing_rx_cache,
            huge_pages,
            yield_cpu,
        )
    }

    pub fn start_with_duration(
        threads: usize,
        job: Job,
        share_tx: mpsc::Sender<JobResult>,
        max_hashes_per_thread: Option<u64>,
        max_run_duration: Option<Duration>,
        existing_rx_cache: Option<Arc<RandomXCache>>,
        huge_pages: bool,
        yield_cpu: bool,
    ) -> Self {
        let count = threads.max(1);
        let stop = Arc::new(AtomicBool::new(false));
        let hashes = Arc::new(AtomicU64::new(0));
        let started_at = Instant::now();

        let rx_cache = if job.algo.family() == AlgorithmFamily::RandomX {
            match existing_rx_cache {
                Some(c) if c.seed.as_slice() == job.seed_hash.as_slice() => Some(c),
                _ => Some(Arc::new(RandomXCache::new(&job.seed_hash, job.algo))),
            }
        } else {
            None
        };

        let mut handles = Vec::with_capacity(count);
        for tid in 0..count {
            let stop_flag = Arc::clone(&stop);
            let hash_counter = Arc::clone(&hashes);
            let tx = share_tx.clone();
            let job_local = job.clone();
            let cache_local = rx_cache.clone();

            let handle = thread::spawn(move || {
                let mut blob = job_local.blob.clone();
                let offset = job_local.nonce_offset();
                let mut nonce = (tid as u32).wrapping_mul(0x0100_0000);
                let mut done: u64 = 0;

                let scratch_len = match job_local.algo {
                    AlgorithmId::RxWow => 1_048_576,
                    AlgorithmId::RxArq => 262_144,
                    _ if job_local.algo.family() == AlgorithmFamily::RandomX => 2_097_152,
                    _ => 0,
                };
                let mut scratch = ScratchpadBuf::new(scratch_len, huge_pages);

                while !stop_flag.load(Ordering::Relaxed) {
                    if let Some(limit) = max_run_duration {
                        if started_at.elapsed() >= limit {
                            break;
                        }
                    }
                    if let Some(limit) = max_hashes_per_thread {
                        if done >= limit {
                            break;
                        }
                    }
                    Job::write_nonce(&mut blob, offset, nonce);
                    let digest = if let Some(ref cache) = cache_local {
                        randomx_hash_with_scratchpad(
                            &blob,
                            cache,
                            job_local.algo,
                            scratch.as_mut_slice(),
                        )
                    } else {
                        hash_blob(job_local.algo, &blob, &job_local.seed_hash)
                    };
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
                    if yield_cpu && (done & 0x3ff) == 0 {
                        thread::yield_now();
                    }
                }
            });
            handles.push(handle);
        }

        Self {
            stop,
            hashes,
            handles,
            started_at,
            rx_cache,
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

    #[test]
    fn scratchpad_buf_allocates_and_writes() {
        let mut buf = ScratchpadBuf::new(4096, true);
        buf.as_mut_slice()[0] = 0xaa;
        buf.as_mut_slice()[4095] = 0x55;
        assert_eq!(buf.as_mut_slice()[0], 0xaa);
        assert_eq!(buf.as_mut_slice()[4095], 0x55);
    }
}
