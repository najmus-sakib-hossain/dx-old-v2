//! Daemon pool for pre-warmed Python interpreters
//!
//! This crate manages a pool of pre-warmed Python interpreters
//! for fast test execution with real Python code execution.

pub use dx_py_core::{AssertionStats, AssertionFailure, DaemonError, TestCase, TestId, TestResult, TestStatus};

use crossbeam::channel::{bounded, Receiver, Sender};
use std::collections::HashSet;
use std::io::{BufRead, BufReader, Write};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// Python worker script that runs in each daemon process
const WORKER_SCRIPT: &str = r#"
import sys
import json
import traceback
import time
import importlib.util

def run_test(module_path, function_name, class_name=None):
    """Execute a single test function and return the result."""
    start_time = time.perf_counter_ns()
    stdout_capture = []
    stderr_capture = []
    
    try:
        # Load the module
        spec = importlib.util.spec_from_file_location("test_module", module_path)
        if spec is None or spec.loader is None:
            return {
                "status": "error",
                "message": f"Could not load module: {module_path}",
                "duration_ns": time.perf_counter_ns() - start_time,
                "stdout": "",
                "stderr": "",
                "traceback": None
            }
        
        module = importlib.util.module_from_spec(spec)
        sys.modules["test_module"] = module
        spec.loader.exec_module(module)
        
        # Get the test function
        if class_name:
            test_class = getattr(module, class_name)
            instance = test_class()
            test_func = getattr(instance, function_name)
        else:
            test_func = getattr(module, function_name)
        
        # Execute the test
        test_func()
        
        duration_ns = time.perf_counter_ns() - start_time
        return {
            "status": "pass",
            "duration_ns": duration_ns,
            "stdout": "".join(stdout_capture),
            "stderr": "".join(stderr_capture),
            "traceback": None
        }
        
    except AssertionError as e:
        duration_ns = time.perf_counter_ns() - start_time
        return {
            "status": "fail",
            "duration_ns": duration_ns,
            "stdout": "".join(stdout_capture),
            "stderr": "".join(stderr_capture),
            "traceback": traceback.format_exc()
        }
    except Exception as e:
        duration_ns = time.perf_counter_ns() - start_time
        return {
            "status": "error",
            "message": str(e),
            "duration_ns": duration_ns,
            "stdout": "".join(stdout_capture),
            "stderr": "".join(stderr_capture),
            "traceback": traceback.format_exc()
        }

def main():
    """Main worker loop - reads JSON commands from stdin, writes results to stdout."""
    while True:
        try:
            line = sys.stdin.readline()
            if not line:
                break
            
            command = json.loads(line.strip())
            
            if command.get("type") == "run":
                result = run_test(
                    command["module_path"],
                    command["function_name"],
                    command.get("class_name")
                )
                print(json.dumps(result), flush=True)
            elif command.get("type") == "ping":
                print(json.dumps({"status": "pong"}), flush=True)
            elif command.get("type") == "shutdown":
                break
            else:
                print(json.dumps({"status": "error", "message": "Unknown command"}), flush=True)
                
        except json.JSONDecodeError as e:
            print(json.dumps({"status": "error", "message": f"Invalid JSON: {e}"}), flush=True)
        except Exception as e:
            print(json.dumps({"status": "error", "message": str(e)}), flush=True)

if __name__ == "__main__":
    main()
"#;

/// Configuration for the daemon pool
#[derive(Debug, Clone)]
pub struct DaemonConfig {
    /// Number of workers in the pool
    pub pool_size: usize,
    /// Modules to pre-import in workers
    pub preload_modules: Vec<String>,
    /// Python executable path
    pub python_path: String,
    /// Timeout for test execution
    pub timeout: Duration,
    /// Maximum number of restart attempts for crashed workers
    pub max_restart_attempts: u32,
    /// Delay between restart attempts
    pub restart_delay: Duration,
}

impl Default for DaemonConfig {
    fn default() -> Self {
        Self {
            pool_size: num_cpus::get(),
            preload_modules: vec![],
            python_path: "python".to_string(),
            timeout: Duration::from_secs(60),
            max_restart_attempts: 3,
            restart_delay: Duration::from_millis(100),
        }
    }
}

impl DaemonConfig {
    pub fn with_pool_size(mut self, size: usize) -> Self {
        self.pool_size = size;
        self
    }

    pub fn with_preload(mut self, modules: Vec<String>) -> Self {
        self.preload_modules = modules;
        self
    }

    pub fn with_python(mut self, path: impl Into<String>) -> Self {
        self.python_path = path.into();
        self
    }

    pub fn with_timeout(mut self, timeout: Duration) -> Self {
        self.timeout = timeout;
        self
    }

    pub fn with_max_restart_attempts(mut self, attempts: u32) -> Self {
        self.max_restart_attempts = attempts;
        self
    }

    pub fn with_restart_delay(mut self, delay: Duration) -> Self {
        self.restart_delay = delay;
        self
    }
}

/// State of a worker
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorkerState {
    Idle,
    Busy,
    Crashed,
}

/// Statistics about worker crashes
#[derive(Debug, Clone)]
pub struct WorkerCrashStats {
    /// Worker ID
    pub worker_id: usize,
    /// Number of times this worker has been restarted
    pub restart_count: u32,
    /// Last crash reason (if any)
    pub last_crash_reason: Option<String>,
    /// Current worker state
    pub state: WorkerState,
}

/// A Python worker process that can execute tests
pub struct PythonWorker {
    #[allow(dead_code)]
    id: usize,
    process: Option<Child>,
    state: WorkerState,
    preloaded_modules: HashSet<String>,
    /// Number of times this worker has been restarted
    restart_count: u32,
    /// Last crash reason (if any)
    last_crash_reason: Option<String>,
}

impl PythonWorker {
    fn new(id: usize) -> Self {
        Self {
            id,
            process: None,
            state: WorkerState::Idle,
            preloaded_modules: HashSet::new(),
            restart_count: 0,
            last_crash_reason: None,
        }
    }

    /// Spawn the Python worker process
    fn spawn(&mut self, config: &DaemonConfig) -> Result<(), DaemonError> {
        let child = Command::new(&config.python_path)
            .arg("-c")
            .arg(WORKER_SCRIPT)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| DaemonError::StartupFailure(e.to_string()))?;

        self.process = Some(child);
        self.state = WorkerState::Idle;
        self.preloaded_modules = config.preload_modules.iter().cloned().collect();
        // Clear crash reason on successful spawn
        self.last_crash_reason = None;
        Ok(())
    }

    fn is_available(&self) -> bool {
        self.state == WorkerState::Idle
    }

    fn mark_busy(&mut self) {
        self.state = WorkerState::Busy;
    }

    fn mark_idle(&mut self) {
        self.state = WorkerState::Idle;
    }

    fn mark_crashed(&mut self) {
        self.state = WorkerState::Crashed;
    }

    fn record_crash(&mut self, reason: String) {
        self.state = WorkerState::Crashed;
        self.last_crash_reason = Some(reason);
        self.restart_count += 1;
    }

    fn get_restart_count(&self) -> u32 {
        self.restart_count
    }

    fn get_last_crash_reason(&self) -> Option<&str> {
        self.last_crash_reason.as_deref()
    }

    fn terminate(&mut self) -> Result<(), DaemonError> {
        if let Some(ref mut process) = self.process {
            // Try to send shutdown command first
            if let Some(ref mut stdin) = process.stdin {
                let _ = writeln!(stdin, r#"{{"type": "shutdown"}}"#);
            }
            // Give it a moment to shut down gracefully
            std::thread::sleep(Duration::from_millis(100));
            process.kill().ok();
            process.wait().ok();
        }
        self.process = None;
        self.state = WorkerState::Crashed;
        Ok(())
    }

    /// Execute a test in this worker
    pub fn execute_test(
        &mut self,
        test: &TestCase,
        timeout: Duration,
    ) -> Result<TestResult, DaemonError> {
        let process = self
            .process
            .as_mut()
            .ok_or_else(|| DaemonError::WorkerCrash("Worker process not running".to_string()))?;

        let stdin = process
            .stdin
            .as_mut()
            .ok_or_else(|| DaemonError::WorkerCrash("Worker stdin not available".to_string()))?;

        let stdout = process
            .stdout
            .as_mut()
            .ok_or_else(|| DaemonError::WorkerCrash("Worker stdout not available".to_string()))?;

        // Send the test execution command
        let command = serde_json::json!({
            "type": "run",
            "module_path": test.file_path.to_string_lossy(),
            "function_name": test.name,
            "class_name": test.class_name
        });

        writeln!(stdin, "{}", command)
            .map_err(|e| DaemonError::WorkerCrash(format!("Failed to write to worker: {}", e)))?;

        // Read the response with timeout
        let start = Instant::now();
        let mut reader = BufReader::new(stdout);
        let mut response_line = String::new();

        // Simple timeout implementation
        loop {
            if start.elapsed() > timeout {
                return Err(DaemonError::Timeout(timeout));
            }

            match reader.read_line(&mut response_line) {
                Ok(0) => {
                    return Err(DaemonError::WorkerCrash("Worker closed stdout".to_string()));
                }
                Ok(_) => break,
                Err(ref e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                    std::thread::sleep(Duration::from_millis(10));
                    continue;
                }
                Err(e) => {
                    return Err(DaemonError::WorkerCrash(format!(
                        "Failed to read from worker: {}",
                        e
                    )));
                }
            }
        }

        // Parse the response
        let response: serde_json::Value = serde_json::from_str(&response_line)
            .map_err(|e| DaemonError::WorkerCrash(format!("Invalid JSON response: {}", e)))?;

        let status = match response["status"].as_str() {
            Some("pass") => TestStatus::Pass,
            Some("fail") => TestStatus::Fail,
            Some("skip") => TestStatus::Skip {
                reason: response["reason"].as_str().unwrap_or("").to_string(),
            },
            Some("error") => TestStatus::Error {
                message: response["message"].as_str().unwrap_or("Unknown error").to_string(),
            },
            _ => TestStatus::Error {
                message: "Unknown status from worker".to_string(),
            },
        };

        let duration_ns = response["duration_ns"].as_u64().unwrap_or(0);
        let duration = Duration::from_nanos(duration_ns);

        Ok(TestResult {
            test_id: test.id,
            status,
            duration,
            stdout: response["stdout"].as_str().unwrap_or("").to_string(),
            stderr: response["stderr"].as_str().unwrap_or("").to_string(),
            traceback: response["traceback"].as_str().map(|s| s.to_string()),
            assertions: AssertionStats::default(),
            assertion_failure: None,
        })
    }

    /// Check if the worker is alive by sending a ping
    pub fn ping(&mut self) -> bool {
        if let Some(ref mut process) = self.process {
            if let Some(ref mut stdin) = process.stdin {
                if writeln!(stdin, r#"{{"type": "ping"}}"#).is_ok() {
                    // For simplicity, assume it's alive if we can write
                    return true;
                }
            }
        }
        false
    }
}

/// Pool of pre-warmed Python workers
pub struct DaemonPool {
    config: DaemonConfig,
    workers: Arc<Mutex<Vec<PythonWorker>>>,
    available_count: AtomicUsize,
    shutdown: AtomicBool,
    test_queue: Sender<TestCase>,
    test_receiver: Receiver<TestCase>,
}

impl DaemonPool {
    /// Create a new daemon pool with the given configuration
    pub fn new(config: DaemonConfig) -> Result<Self, DaemonError> {
        let (tx, rx) = bounded(config.pool_size * 10);
        let mut workers = Vec::with_capacity(config.pool_size);

        for i in 0..config.pool_size {
            let mut worker = PythonWorker::new(i);
            worker.spawn(&config)?;
            workers.push(worker);
        }

        Ok(Self {
            available_count: AtomicUsize::new(config.pool_size),
            config,
            workers: Arc::new(Mutex::new(workers)),
            shutdown: AtomicBool::new(false),
            test_queue: tx,
            test_receiver: rx,
        })
    }

    /// Get the pool size
    pub fn pool_size(&self) -> usize {
        self.config.pool_size
    }

    /// Get the number of available workers
    pub fn available_workers(&self) -> usize {
        self.available_count.load(Ordering::Acquire)
    }

    /// Get the number of busy workers
    pub fn busy_workers(&self) -> usize {
        self.pool_size() - self.available_workers()
    }

    /// Check if shutdown has been requested
    pub fn is_shutdown(&self) -> bool {
        self.shutdown.load(Ordering::Acquire)
    }

    /// Acquire a worker for test execution
    pub fn acquire_worker(&self) -> Result<usize, DaemonError> {
        if self.is_shutdown() {
            return Err(DaemonError::ShutdownError("Pool is shutting down".into()));
        }

        let mut workers = self.workers.lock().unwrap();
        for (i, worker) in workers.iter_mut().enumerate() {
            if worker.is_available() {
                worker.mark_busy();
                self.available_count.fetch_sub(1, Ordering::Release);
                return Ok(i);
            }
        }

        Err(DaemonError::NoWorkerAvailable)
    }

    /// Release a worker back to the pool
    pub fn release_worker(&self, worker_id: usize) -> Result<(), DaemonError> {
        let mut workers = self.workers.lock().unwrap();
        if worker_id >= workers.len() {
            return Err(DaemonError::WorkerCrash(format!("Invalid worker id: {}", worker_id)));
        }

        workers[worker_id].mark_idle();
        self.available_count.fetch_add(1, Ordering::Release);
        Ok(())
    }

    /// Execute a test on a specific worker
    pub fn execute_test(
        &self,
        worker_id: usize,
        test: &TestCase,
    ) -> Result<TestResult, DaemonError> {
        let mut workers = self.workers.lock().unwrap();
        if worker_id >= workers.len() {
            return Err(DaemonError::WorkerCrash(format!("Invalid worker id: {}", worker_id)));
        }

        workers[worker_id].execute_test(test, self.config.timeout)
    }

    /// Mark a worker as crashed and attempt to restart it
    pub fn handle_worker_crash(&self, worker_id: usize) -> Result<(), DaemonError> {
        let mut workers = self.workers.lock().unwrap();
        if worker_id >= workers.len() {
            return Err(DaemonError::WorkerCrash(format!("Invalid worker id: {}", worker_id)));
        }

        workers[worker_id].mark_crashed();
        workers[worker_id].terminate()?;
        workers[worker_id].spawn(&self.config)?;
        self.available_count.fetch_add(1, Ordering::Release);
        Ok(())
    }

    /// Handle a worker crash with automatic restart and retry logic
    /// Returns the crash reason if restart fails after max attempts
    pub fn handle_worker_crash_with_retry(
        &self,
        worker_id: usize,
        crash_reason: &str,
    ) -> Result<(), DaemonError> {
        let mut workers = self.workers.lock().unwrap();
        if worker_id >= workers.len() {
            return Err(DaemonError::WorkerCrash(format!("Invalid worker id: {}", worker_id)));
        }

        // Record the crash
        workers[worker_id].record_crash(crash_reason.to_string());
        let restart_count = workers[worker_id].get_restart_count();

        // Check if we've exceeded max restart attempts
        if restart_count > self.config.max_restart_attempts {
            return Err(DaemonError::WorkerCrash(format!(
                "Worker {} crashed {} times (max: {}). Last crash reason: {}",
                worker_id,
                restart_count,
                self.config.max_restart_attempts,
                crash_reason
            )));
        }

        // Terminate the crashed worker
        if let Err(e) = workers[worker_id].terminate() {
            // Log but continue - we still want to try restarting
            #[cfg(debug_assertions)]
            eprintln!("[DAEMON WARN] Failed to terminate crashed worker {}: {}", worker_id, e);
        }

        // Wait before restarting (helps avoid rapid restart loops)
        drop(workers); // Release lock during sleep
        std::thread::sleep(self.config.restart_delay);
        let mut workers = self.workers.lock().unwrap();

        // Attempt to restart
        match workers[worker_id].spawn(&self.config) {
            Ok(()) => {
                self.available_count.fetch_add(1, Ordering::Release);
                #[cfg(debug_assertions)]
                eprintln!(
                    "[DAEMON INFO] Worker {} restarted successfully (attempt {}/{})",
                    worker_id,
                    restart_count,
                    self.config.max_restart_attempts
                );
                Ok(())
            }
            Err(e) => {
                Err(DaemonError::WorkerCrash(format!(
                    "Failed to restart worker {} after crash: {}. Original crash reason: {}",
                    worker_id, e, crash_reason
                )))
            }
        }
    }

    /// Execute a test with automatic crash recovery
    /// If the worker crashes, it will be restarted and the test will be retried
    pub fn execute_test_with_recovery(
        &self,
        worker_id: usize,
        test: &TestCase,
    ) -> Result<TestResult, DaemonError> {
        match self.execute_test(worker_id, test) {
            Ok(result) => Ok(result),
            Err(DaemonError::WorkerCrash(reason)) => {
                // Worker crashed - attempt recovery
                #[cfg(debug_assertions)]
                eprintln!(
                    "[DAEMON WARN] Worker {} crashed during test '{}': {}",
                    worker_id,
                    test.full_name(),
                    reason
                );

                // Try to restart the worker
                self.handle_worker_crash_with_retry(worker_id, &reason)?;

                // Return an error result for this test (don't retry the test itself)
                Ok(TestResult {
                    test_id: test.id,
                    status: TestStatus::Error {
                        message: format!("Worker crashed during execution: {}", reason),
                    },
                    duration: Duration::ZERO,
                    stdout: String::new(),
                    stderr: String::new(),
                    traceback: Some(format!(
                        "Worker {} crashed and was restarted. Crash reason: {}",
                        worker_id, reason
                    )),
                    assertions: AssertionStats::default(),
                    assertion_failure: None,
                })
            }
            Err(DaemonError::Timeout(duration)) => {
                // Timeout - worker might be stuck, restart it
                #[cfg(debug_assertions)]
                eprintln!(
                    "[DAEMON WARN] Worker {} timed out after {:?} during test '{}'",
                    worker_id,
                    duration,
                    test.full_name()
                );

                let reason = format!("Test execution timed out after {:?}", duration);
                self.handle_worker_crash_with_retry(worker_id, &reason)?;

                Ok(TestResult {
                    test_id: test.id,
                    status: TestStatus::Error {
                        message: format!("Test timed out after {:?}", duration),
                    },
                    duration,
                    stdout: String::new(),
                    stderr: String::new(),
                    traceback: Some(format!(
                        "Worker {} was restarted due to timeout. Test: {}",
                        worker_id,
                        test.full_name()
                    )),
                    assertions: AssertionStats::default(),
                    assertion_failure: None,
                })
            }
            Err(e) => Err(e),
        }
    }

    /// Get crash statistics for all workers
    pub fn get_crash_stats(&self) -> Vec<WorkerCrashStats> {
        let workers = self.workers.lock().unwrap();
        workers
            .iter()
            .enumerate()
            .map(|(id, worker)| WorkerCrashStats {
                worker_id: id,
                restart_count: worker.get_restart_count(),
                last_crash_reason: worker.get_last_crash_reason().map(|s| s.to_string()),
                state: worker.state,
            })
            .collect()
    }

    /// Queue a test for execution
    pub fn queue_test(&self, test: TestCase) -> Result<(), DaemonError> {
        if self.is_shutdown() {
            return Err(DaemonError::ShutdownError("Pool is shutting down".into()));
        }

        self.test_queue.send(test).map_err(|e| DaemonError::WorkerCrash(e.to_string()))
    }

    /// Get the next queued test
    pub fn next_queued_test(&self) -> Option<TestCase> {
        self.test_receiver.try_recv().ok()
    }

    /// Get the number of queued tests
    pub fn queued_tests(&self) -> usize {
        self.test_receiver.len()
    }

    /// Gracefully shutdown the pool
    pub fn shutdown(&self) -> Result<(), DaemonError> {
        self.shutdown.store(true, Ordering::Release);

        let mut workers = self.workers.lock().unwrap();
        let mut errors = Vec::new();

        for worker in workers.iter_mut() {
            if let Err(e) = worker.terminate() {
                errors.push(e);
            }
        }

        if errors.is_empty() {
            Ok(())
        } else {
            Err(DaemonError::ShutdownError(format!(
                "Failed to terminate {} workers",
                errors.len()
            )))
        }
    }
}

impl Drop for DaemonPool {
    fn drop(&mut self) {
        let _ = self.shutdown();
    }
}

#[cfg(test)]
mod tests;
