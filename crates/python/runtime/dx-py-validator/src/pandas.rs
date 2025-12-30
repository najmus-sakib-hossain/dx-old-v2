//! Pandas Validation Test Suite
//!
//! Validates Pandas compatibility by testing:
//! - DataFrame creation and internal structures
//! - Index operations
//! - DataFrame operations (groupby, merge, pivot)
//! - I/O operations (CSV, JSON, Parquet)

use crate::{
    FrameworkInfo, FrameworkTestResult, FailureCategory, TestFailure,
};
use std::collections::HashMap;
use std::path::PathBuf;
use std::time::Duration;
use chrono::Utc;
use thiserror::Error;

/// Errors that can occur during Pandas validation
#[derive(Debug, Error)]
pub enum PandasValidationError {
    #[error("Failed to import pandas: {0}")]
    ImportFailed(String),
    
    #[error("DataFrame creation failed: {0}")]
    DataFrameCreationFailed(String),
    
    #[error("Index operation failed: {0}")]
    IndexOperationFailed(String),
    
    #[error("GroupBy operation failed: {0}")]
    GroupByFailed(String),
    
    #[error("Merge operation failed: {0}")]
    MergeFailed(String),
    
    #[error("Pivot operation failed: {0}")]
    PivotFailed(String),
    
    #[error("I/O operation failed: {0}")]
    IoOperationFailed(String),
    
    #[error("C extension load failed: {0}")]
    CExtensionFailed(String),
    
    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),
    
    #[error("Timeout waiting for operation")]
    Timeout,
    
    #[error("Pandas not installed or not found")]
    PandasNotFound,
}

/// Pandas validation configuration
#[derive(Debug, Clone)]
pub struct PandasValidationConfig {
    /// Pandas version to test
    pub pandas_version: String,
    /// Path to test data directory
    pub test_data_path: Option<PathBuf>,
    /// Temporary directory for test files
    pub temp_dir: Option<PathBuf>,
    /// Whether to run Pandas' own test suite
    pub run_pandas_tests: bool,
    /// Whether to test DataFrame creation
    pub test_dataframe_creation: bool,
    /// Whether to test index operations
    pub test_index_operations: bool,
    /// Whether to test groupby operations
    pub test_groupby: bool,
    /// Whether to test merge operations
    pub test_merge: bool,
    /// Whether to test pivot operations
    pub test_pivot: bool,
    /// Whether to test I/O operations
    pub test_io: bool,
    /// Whether to test aggregation functions
    pub test_aggregation: bool,
    /// Timeout for test execution
    pub timeout: Duration,
    /// Python interpreter to use
    pub interpreter: String,
}

impl Default for PandasValidationConfig {
    fn default() -> Self {
        Self {
            pandas_version: "2.0+".to_string(),
            test_data_path: None,
            temp_dir: None,
            run_pandas_tests: true,
            test_dataframe_creation: true,
            test_index_operations: true,
            test_groupby: true,
            test_merge: true,
            test_pivot: true,
            test_io: true,
            test_aggregation: true,
            timeout: Duration::from_secs(600),
            interpreter: "dx-py".to_string(),
        }
    }
}
