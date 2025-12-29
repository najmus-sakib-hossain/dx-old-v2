//! Benchmark framework orchestration

use super::{BenchmarkConfig, BenchmarkRunner};
use crate::analysis::StatisticalAnalyzer;
use crate::data::ResultStore;
use crate::report::ReportGenerator;
use std::time::Duration;

/// Central orchestrator for benchmark execution
pub struct BenchmarkFramework {
    pub config: BenchmarkConfig,
    pub runner: BenchmarkRunner,
    pub analyzer: StatisticalAnalyzer,
    pub reporter: ReportGenerator,
    pub result_store: ResultStore,
}

impl BenchmarkFramework {
    pub fn new(config: BenchmarkConfig) -> Self {
        let runner = BenchmarkRunner::new(
            config.warmup_iterations,
            config.measurement_iterations,
            Duration::from_secs(config.timeout_seconds),
        );
        
        Self {
            config: config.clone(),
            runner,
            analyzer: StatisticalAnalyzer::new(),
            reporter: ReportGenerator::new(config.output_dir.clone()),
            result_store: ResultStore::new(config.output_dir.clone()),
        }
    }
}
