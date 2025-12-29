//! Benchmark runner implementation

use serde::{Deserialize, Serialize};
use std::process::{Command, Output};
use std::time::{Duration, Instant};
use thiserror::Error;

/// Minimum required measurement iterations for statistical validity
pub const MIN_MEASUREMENT_ITERATIONS: u32 = 30;

/// Python runtime type for benchmarks
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PythonRuntime {
    CPython,
    DxPy,
}

/// Metadata associated with a benchmark result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BenchmarkMetadata {
    pub runtime: Option<PythonRuntime>,
    pub description: String,
    pub tags: Vec<String>,
}

impl Default for BenchmarkMetadata {
    fn default() -> Self {
        Self {
            runtime: None,
            description: String::new(),
            tags: vec![],
        }
    }
}

/// Result of a single benchmark execution
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BenchmarkResult {
    pub name: String,
    pub timings: Vec<Duration>,
    pub memory_samples: Vec<usize>,
    pub metadata: BenchmarkMetadata,
    pub warmup_completed: bool,
    pub timed_out: bool,
}

impl BenchmarkResult {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            timings: vec![],
            memory_samples: vec![],
            metadata: BenchmarkMetadata::default(),
            warmup_completed: false,
            timed_out: false,
        }
    }
}

/// Errors that can occur during benchmark execution
#[derive(Debug, Error)]
pub enum BenchmarkError {
    #[error("Invalid iteration count: measurement iterations must be >= {MIN_MEASUREMENT_ITERATIONS}")]
    InvalidIterationCount,
    
    #[error("Invalid timeout: timeout must be > 0")]
    InvalidTimeout,
    
    #[error("Benchmark timed out after {0:?}")]
    Timeout(Duration),
    
    #[error("External command failed: {0}")]
    CommandFailed(String),
    
    #[error("External tool not found: {0}")]
    ToolNotFound(String),
}

/// Configuration validation result
#[derive(Debug, Clone)]
pub struct ConfigValidation {
    pub is_valid: bool,
    pub warnings: Vec<String>,
    pub errors: Vec<String>,
}

/// Benchmark runner that executes benchmarks with warmup and measurement phases
pub struct BenchmarkRunner {
    pub warmup_iterations: u32,
    pub measurement_iterations: u32,
    pub timeout: Duration,
}

impl BenchmarkRunner {
    /// Create a new benchmark runner with the specified configuration
    pub fn new(warmup_iterations: u32, measurement_iterations: u32, timeout: Duration) -> Self {
        Self {
            warmup_iterations,
            measurement_iterations,
            timeout,
        }
    }

    /// Validate the runner configuration
    pub fn validate(&self) -> ConfigValidation {
        let mut validation = ConfigValidation {
            is_valid: true,
            warnings: vec![],
            errors: vec![],
        };

        // Check minimum measurement iterations
        if self.measurement_iterations < MIN_MEASUREMENT_ITERATIONS {
            validation.warnings.push(format!(
                "Measurement iterations ({}) is below recommended minimum ({}). Results may not be statistically valid.",
                self.measurement_iterations, MIN_MEASUREMENT_ITERATIONS
            ));
        }

        // Check timeout
        if self.timeout.is_zero() {
            validation.is_valid = false;
            validation.errors.push("Timeout must be greater than 0".to_string());
        }

        validation
    }

    /// Run a benchmark function with warmup and measurement phases
    pub fn run_benchmark<F>(&self, name: &str, mut f: F) -> BenchmarkResult
    where
        F: FnMut(),
    {
        let mut result = BenchmarkResult::new(name);
        let start_time = Instant::now();

        // Warmup phase - execute but don't record timings
        for _ in 0..self.warmup_iterations {
            if start_time.elapsed() > self.timeout {
                result.timed_out = true;
                return result;
            }
            f();
        }
        result.warmup_completed = true;

        // Measurement phase - record timings
        for _ in 0..self.measurement_iterations {
            if start_time.elapsed() > self.timeout {
                result.timed_out = true;
                return result;
            }

            let iter_start = Instant::now();
            f();
            let elapsed = iter_start.elapsed();
            result.timings.push(elapsed);
        }

        result
    }

    /// Run an external command and measure its execution time
    pub fn run_external_command(&self, name: &str, cmd: &[&str]) -> Result<BenchmarkResult, BenchmarkError> {
        if cmd.is_empty() {
            return Err(BenchmarkError::CommandFailed("Empty command".to_string()));
        }

        let mut result = BenchmarkResult::new(name);
        let start_time = Instant::now();

        // Warmup phase
        for _ in 0..self.warmup_iterations {
            if start_time.elapsed() > self.timeout {
                result.timed_out = true;
                return Ok(result);
            }
            self.execute_command(cmd)?;
        }
        result.warmup_completed = true;

        // Measurement phase
        for _ in 0..self.measurement_iterations {
            if start_time.elapsed() > self.timeout {
                result.timed_out = true;
                return Ok(result);
            }

            let iter_start = Instant::now();
            self.execute_command(cmd)?;
            let elapsed = iter_start.elapsed();
            result.timings.push(elapsed);
        }

        Ok(result)
    }

    /// Execute a command and return its output
    fn execute_command(&self, cmd: &[&str]) -> Result<Output, BenchmarkError> {
        let output = Command::new(cmd[0])
            .args(&cmd[1..])
            .output()
            .map_err(|e| {
                if e.kind() == std::io::ErrorKind::NotFound {
                    BenchmarkError::ToolNotFound(cmd[0].to_string())
                } else {
                    BenchmarkError::CommandFailed(e.to_string())
                }
            })?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(BenchmarkError::CommandFailed(format!(
                "Command failed with status {}: {}",
                output.status, stderr
            )));
        }

        Ok(output)
    }

    /// Run a Python benchmark on the specified runtime
    pub fn run_python_benchmark(
        &self,
        name: &str,
        script: &str,
        runtime: PythonRuntime,
    ) -> Result<BenchmarkResult, BenchmarkError> {
        // Try different Python commands in order of preference
        let python_commands: Vec<Vec<&str>> = match runtime {
            PythonRuntime::CPython => vec![
                vec!["uv", "run", "python", "-c", script],
                vec!["python", "-c", script],
                vec!["python3", "-c", script],
            ],
            PythonRuntime::DxPy => vec![
                // Local dx-py executable in benchmark directory
                vec!["./dx-py.exe", "-c", script],
                vec!["dx-py.exe", "-c", script],
                vec!["dx-py", "-c", script],
            ],
        };

        for cmd in &python_commands {
            match self.run_external_command(name, cmd) {
                Ok(mut result) => {
                    result.metadata.runtime = Some(runtime);
                    return Ok(result);
                }
                Err(BenchmarkError::ToolNotFound(_)) => continue,
                Err(e) => return Err(e),
            }
        }

        Err(BenchmarkError::ToolNotFound(format!(
            "No Python runtime found for {:?}",
            runtime
        )))
    }

    /// Check if measurement iterations meet minimum requirement
    pub fn meets_minimum_iterations(&self) -> bool {
        self.measurement_iterations >= MIN_MEASUREMENT_ITERATIONS
    }
}
