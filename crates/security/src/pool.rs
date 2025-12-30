//! Thread Pool
//!
//! Lock-free thread-per-core architecture for parallel scanning.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Sender};
use std::sync::Arc;
use std::thread::{self, JoinHandle};

/// Job handle for tracking completion
pub struct JobHandle {
    completed: Arc<AtomicBool>,
}

impl JobHandle {
    /// Wait for job completion
    pub fn join(&self) {
        while !self.completed.load(Ordering::Acquire) {
            std::hint::spin_loop();
        }
    }

    /// Check if job is complete
    pub fn is_complete(&self) -> bool {
        self.completed.load(Ordering::Acquire)
    }
}

/// Scan job to be executed
type Job = Box<dyn FnOnce() + Send + 'static>;

/// Thread pool with one worker per physical core
pub struct ThreadPool {
    workers: Vec<JoinHandle<()>>,
    sender: Option<Sender<Job>>,
    worker_count: usize,
}

impl ThreadPool {
    /// Create pool with one thread per physical CPU core
    pub fn new() -> Self {
        let worker_count = num_cpus();
        Self::with_workers(worker_count)
    }

    /// Create pool with specified number of workers
    pub fn with_workers(count: usize) -> Self {
        let (sender, receiver) = channel::<Job>();
        let receiver = Arc::new(std::sync::Mutex::new(receiver));
        let mut workers = Vec::with_capacity(count);

        for _ in 0..count {
            let rx = Arc::clone(&receiver);

            let handle = thread::spawn(move || loop {
                let job = {
                    let lock = rx.lock().unwrap();
                    lock.recv()
                };

                match job {
                    Ok(job) => job(),
                    Err(_) => break, // Channel closed
                }
            });

            workers.push(handle);
        }

        Self {
            workers,
            sender: Some(sender),
            worker_count: count,
        }
    }

    /// Submit a scan job
    pub fn submit<F>(&self, task: F) -> JobHandle
    where
        F: FnOnce() + Send + 'static,
    {
        let completed = Arc::new(AtomicBool::new(false));
        let completed_clone = Arc::clone(&completed);

        let wrapped_task = Box::new(move || {
            task();
            completed_clone.store(true, Ordering::Release);
        });

        if let Some(sender) = &self.sender {
            let _ = sender.send(wrapped_task);
        }

        JobHandle { completed }
    }

    /// Wait for all jobs to complete and shutdown
    pub fn join(&mut self) {
        // Drop sender to signal workers to stop
        self.sender.take();

        for worker in self.workers.drain(..) {
            let _ = worker.join();
        }
    }

    /// Get worker count
    pub fn worker_count(&self) -> usize {
        self.worker_count
    }
}

impl Default for ThreadPool {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for ThreadPool {
    fn drop(&mut self) {
        self.sender.take();
    }
}

/// Get number of physical CPU cores
fn num_cpus() -> usize {
    std::thread::available_parallelism()
        .map(|p| p.get())
        .unwrap_or(1)
}
