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


/// Pandas test categories
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PandasTestCategory {
    /// DataFrame creation tests
    DataFrameCreation,
    /// Index operation tests
    IndexOperations,
    /// GroupBy operation tests
    GroupBy,
    /// Merge operation tests
    Merge,
    /// Pivot operation tests
    Pivot,
    /// Aggregation function tests
    Aggregation,
    /// CSV I/O tests
    CsvIo,
    /// JSON I/O tests
    JsonIo,
    /// Parquet I/O tests
    ParquetIo,
    /// C extension tests
    CExtension,
}

impl PandasTestCategory {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::DataFrameCreation => "dataframe_creation",
            Self::IndexOperations => "index_operations",
            Self::GroupBy => "groupby",
            Self::Merge => "merge",
            Self::Pivot => "pivot",
            Self::Aggregation => "aggregation",
            Self::CsvIo => "csv_io",
            Self::JsonIo => "json_io",
            Self::ParquetIo => "parquet_io",
            Self::CExtension => "c_extension",
        }
    }
    
    /// Map to FailureCategory for categorization
    pub fn to_failure_category(&self) -> FailureCategory {
        match self {
            Self::CExtension => FailureCategory::CExtensionLoad,
            Self::CsvIo | Self::JsonIo | Self::ParquetIo => FailureCategory::RuntimeError,
            _ => FailureCategory::RuntimeError,
        }
    }
}

/// Result of a single Pandas test
#[derive(Debug, Clone)]
pub struct PandasTestResult {
    /// Test name
    pub name: String,
    /// Test category
    pub category: PandasTestCategory,
    /// Whether the test passed
    pub passed: bool,
    /// Error message if failed
    pub error: Option<String>,
    /// Test duration
    pub duration: Duration,
}

/// Pandas validator for testing Pandas compatibility
pub struct PandasValidator {
    /// Validation configuration
    config: PandasValidationConfig,
    /// Test results
    results: Vec<PandasTestResult>,
}

impl PandasValidator {
    /// Create a new Pandas validator
    pub fn new() -> Self {
        Self {
            config: PandasValidationConfig::default(),
            results: Vec::new(),
        }
    }

    /// Create with custom configuration
    pub fn with_config(config: PandasValidationConfig) -> Self {
        Self {
            config,
            results: Vec::new(),
        }
    }

    /// Run all Pandas validation tests
    pub fn run_all(&mut self) -> FrameworkTestResult {
        self.results.clear();
        
        // C Extension tests (must pass first)
        self.test_c_extension_loading();
        self.test_internal_structures();
        
        // DataFrame creation tests
        if self.config.test_dataframe_creation {
            self.test_dataframe_from_dict();
            self.test_dataframe_from_list();
            self.test_dataframe_from_numpy();
            self.test_series_creation();
        }
        
        // Index operation tests
        if self.config.test_index_operations {
            self.test_index_creation();
            self.test_multiindex();
            self.test_index_slicing();
            self.test_loc_iloc();
        }
        
        // GroupBy tests
        if self.config.test_groupby {
            self.test_groupby_single_column();
            self.test_groupby_multiple_columns();
            self.test_groupby_aggregation();
            self.test_groupby_transform();
        }
        
        // Merge tests
        if self.config.test_merge {
            self.test_merge_inner();
            self.test_merge_left();
            self.test_merge_right();
            self.test_merge_outer();
            self.test_concat();
        }
        
        // Pivot tests
        if self.config.test_pivot {
            self.test_pivot_table();
            self.test_pivot();
            self.test_melt();
            self.test_stack_unstack();
        }
        
        // Aggregation tests
        if self.config.test_aggregation {
            self.test_sum();
            self.test_mean();
            self.test_std();
            self.test_min_max();
            self.test_describe();
        }
        
        // I/O tests
        if self.config.test_io {
            self.test_csv_read();
            self.test_csv_write();
            self.test_json_read();
            self.test_json_write();
            self.test_parquet_read();
            self.test_parquet_write();
        }
        
        self.build_result()
    }
