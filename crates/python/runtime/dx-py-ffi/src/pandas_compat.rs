//! Pandas C Extension Compatibility Layer
//!
//! This module provides compatibility with Pandas' internal C extensions,
//! including DataFrame internal structures, index operations, and data
//! manipulation functions.
//!
//! ## Implemented Features
//!
//! - DataFrame internal structures (BlockManager simulation)
//! - Index operations (RangeIndex, Int64Index, DatetimeIndex)
//! - GroupBy operations
//! - Merge operations
//! - Aggregation functions

#![allow(non_snake_case)]
#![allow(non_camel_case_types)]
#![allow(unused_imports)]

use std::collections::HashMap;
use std::ffi::c_int;

use crate::numpy_compat::npy_types;
use crate::teleport::{DType, TeleportedArray};

// =============================================================================
// Pandas Data Types
// =============================================================================

/// Pandas-specific data types
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PandasDType {
    /// Integer types
    Int8,
    Int16,
    Int32,
    Int64,
    UInt8,
    UInt16,
    UInt32,
    UInt64,
    /// Float types
    Float32,
    Float64,
    /// Boolean
    Bool,
    /// String/Object
    Object,
    /// Datetime
    DateTime64,
    /// Timedelta
    TimeDelta64,
    /// Categorical
    Categorical,
    /// Nullable integer (Int64 with NA support)
    Int64NA,
    /// Nullable float
    Float64NA,
    /// Nullable boolean
    BoolNA,
    /// String type (StringDtype)
    StringDtype,
}

impl PandasDType {
    /// Convert to NumPy type number
    pub fn to_numpy_typenum(&self) -> c_int {
        match self {
            Self::Int8 => npy_types::NPY_INT8,
            Self::Int16 => npy_types::NPY_INT16,
            Self::Int32 => npy_types::NPY_INT32,
            Self::Int64 | Self::Int64NA => npy_types::NPY_INT64,
            Self::UInt8 => npy_types::NPY_UINT8,
            Self::UInt16 => npy_types::NPY_UINT16,
            Self::UInt32 => npy_types::NPY_UINT32,
            Self::UInt64 => npy_types::NPY_UINT64,
            Self::Float32 => npy_types::NPY_FLOAT32,
            Self::Float64 | Self::Float64NA => npy_types::NPY_FLOAT64,
            Self::Bool | Self::BoolNA => npy_types::NPY_BOOL,
            Self::Object | Self::StringDtype | Self::Categorical => npy_types::NPY_OBJECT,
            Self::DateTime64 => npy_types::NPY_DATETIME,
            Self::TimeDelta64 => npy_types::NPY_TIMEDELTA,
        }
    }

    /// Convert to DType
    pub fn to_dtype(&self) -> DType {
        match self {
            Self::Int8 => DType::Int8,
            Self::Int16 => DType::Int16,
            Self::Int32 => DType::Int32,
            Self::Int64 | Self::Int64NA => DType::Int64,
            Self::UInt8 => DType::UInt8,
            Self::UInt16 => DType::UInt16,
            Self::UInt32 => DType::UInt32,
            Self::UInt64 => DType::UInt64,
            Self::Float32 => DType::Float32,
            Self::Float64 | Self::Float64NA => DType::Float64,
            Self::Bool | Self::BoolNA => DType::Bool,
            Self::Object | Self::StringDtype | Self::Categorical => DType::Object,
            Self::DateTime64 => DType::DateTime64,
            Self::TimeDelta64 => DType::TimeDelta64,
        }
    }

    /// Check if this is a nullable type
    pub fn is_nullable(&self) -> bool {
        matches!(self, Self::Int64NA | Self::Float64NA | Self::BoolNA)
    }
}


// =============================================================================
// Block - Internal Data Storage
// =============================================================================

/// A Block represents a homogeneous chunk of data in a DataFrame
/// 
/// Pandas uses a BlockManager internally to store DataFrame data.
/// Each Block contains data of a single dtype.
#[derive(Debug)]
pub struct Block {
    /// The underlying data array
    pub values: TeleportedArray,
    /// Column indices this block manages
    pub mgr_locs: Vec<usize>,
    /// Data type
    pub dtype: PandasDType,
}

impl Block {
    /// Create a new Block
    pub fn new(values: TeleportedArray, mgr_locs: Vec<usize>, dtype: PandasDType) -> Self {
        Self {
            values,
            mgr_locs,
            dtype,
        }
    }

    /// Get the number of columns in this block
    pub fn ncols(&self) -> usize {
        self.mgr_locs.len()
    }

    /// Get the number of rows
    pub fn nrows(&self) -> usize {
        if self.values.ndim() >= 1 {
            self.values.shape()[self.values.ndim() - 1]
        } else {
            0
        }
    }

    /// Check if this block contains a specific column
    pub fn contains_column(&self, col: usize) -> bool {
        self.mgr_locs.contains(&col)
    }
}

// =============================================================================
// BlockManager - DataFrame Internal Structure
// =============================================================================

/// BlockManager manages the internal storage of a DataFrame
/// 
/// This is a simplified version of Pandas' BlockManager that groups
/// columns by dtype for efficient storage and operations.
#[derive(Debug)]
pub struct BlockManager {
    /// Blocks containing the data
    pub blocks: Vec<Block>,
    /// Column names
    pub columns: Vec<String>,
    /// Row index
    pub index: Index,
    /// Number of rows
    pub nrows: usize,
}

impl BlockManager {
    /// Create a new empty BlockManager
    pub fn new(columns: Vec<String>, index: Index) -> Self {
        let nrows = index.len();
        Self {
            blocks: Vec::new(),
            columns,
            index,
            nrows,
        }
    }

    /// Add a block to the manager
    pub fn add_block(&mut self, block: Block) {
        self.blocks.push(block);
    }

    /// Get the number of columns
    pub fn ncols(&self) -> usize {
        self.columns.len()
    }

    /// Get the number of rows
    pub fn nrows(&self) -> usize {
        self.nrows
    }

    /// Get the shape (nrows, ncols)
    pub fn shape(&self) -> (usize, usize) {
        (self.nrows, self.ncols())
    }

    /// Find the block containing a specific column
    pub fn get_block_for_column(&self, col: usize) -> Option<&Block> {
        self.blocks.iter().find(|b| b.contains_column(col))
    }

    /// Get column index by name
    pub fn get_column_index(&self, name: &str) -> Option<usize> {
        self.columns.iter().position(|c| c == name)
    }
}

// =============================================================================
// Index Types
// =============================================================================

/// Index type enumeration
#[derive(Debug, Clone)]
pub enum Index {
    /// Range index (0, 1, 2, ...)
    Range(RangeIndex),
    /// Integer index
    Int64(Int64Index),
    /// Datetime index
    DateTime(DateTimeIndex),
    /// String/Object index
    Object(ObjectIndex),
    /// Multi-level index
    Multi(MultiIndex),
}

impl Index {
    /// Get the length of the index
    pub fn len(&self) -> usize {
        match self {
            Self::Range(idx) => idx.len(),
            Self::Int64(idx) => idx.len(),
            Self::DateTime(idx) => idx.len(),
            Self::Object(idx) => idx.len(),
            Self::Multi(idx) => idx.len(),
        }
    }

    /// Check if the index is empty
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Create a default range index
    pub fn range(n: usize) -> Self {
        Self::Range(RangeIndex::new(0, n as i64, 1))
    }
}

/// RangeIndex - efficient integer range
#[derive(Debug, Clone)]
pub struct RangeIndex {
    pub start: i64,
    pub stop: i64,
    pub step: i64,
    pub name: Option<String>,
}

impl RangeIndex {
    pub fn new(start: i64, stop: i64, step: i64) -> Self {
        Self {
            start,
            stop,
            step,
            name: None,
        }
    }

    pub fn len(&self) -> usize {
        if self.step > 0 {
            ((self.stop - self.start + self.step - 1) / self.step).max(0) as usize
        } else if self.step < 0 {
            ((self.start - self.stop - self.step - 1) / (-self.step)).max(0) as usize
        } else {
            0
        }
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn get(&self, i: usize) -> Option<i64> {
        if i < self.len() {
            Some(self.start + (i as i64) * self.step)
        } else {
            None
        }
    }
}

/// Int64Index - array of integers
#[derive(Debug, Clone)]
pub struct Int64Index {
    pub values: Vec<i64>,
    pub name: Option<String>,
}

impl Int64Index {
    pub fn new(values: Vec<i64>) -> Self {
        Self { values, name: None }
    }

    pub fn len(&self) -> usize {
        self.values.len()
    }

    pub fn is_empty(&self) -> bool {
        self.values.is_empty()
    }

    pub fn get(&self, i: usize) -> Option<i64> {
        self.values.get(i).copied()
    }
}

/// DateTimeIndex - array of datetime values
#[derive(Debug, Clone)]
pub struct DateTimeIndex {
    /// Nanoseconds since epoch
    pub values: Vec<i64>,
    pub name: Option<String>,
    pub freq: Option<String>,
}

impl DateTimeIndex {
    pub fn new(values: Vec<i64>) -> Self {
        Self {
            values,
            name: None,
            freq: None,
        }
    }

    pub fn len(&self) -> usize {
        self.values.len()
    }

    pub fn is_empty(&self) -> bool {
        self.values.is_empty()
    }
}

/// ObjectIndex - array of strings/objects
#[derive(Debug, Clone)]
pub struct ObjectIndex {
    pub values: Vec<String>,
    pub name: Option<String>,
}

impl ObjectIndex {
    pub fn new(values: Vec<String>) -> Self {
        Self { values, name: None }
    }

    pub fn len(&self) -> usize {
        self.values.len()
    }

    pub fn is_empty(&self) -> bool {
        self.values.is_empty()
    }
}

/// MultiIndex - hierarchical index
#[derive(Debug, Clone)]
pub struct MultiIndex {
    pub levels: Vec<Index>,
    pub codes: Vec<Vec<i64>>,
    pub names: Vec<Option<String>>,
}

impl MultiIndex {
    pub fn new(levels: Vec<Index>, codes: Vec<Vec<i64>>) -> Self {
        let names = vec![None; levels.len()];
        Self {
            levels,
            codes,
            names,
        }
    }

    pub fn len(&self) -> usize {
        self.codes.first().map(|c| c.len()).unwrap_or(0)
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn nlevels(&self) -> usize {
        self.levels.len()
    }
}


// =============================================================================
// DataFrame Operations
// =============================================================================

/// GroupBy result container
#[derive(Debug)]
pub struct GroupByResult {
    /// Group keys
    pub groups: HashMap<Vec<u8>, Vec<usize>>,
    /// Column being grouped
    pub by_columns: Vec<String>,
}

impl GroupByResult {
    pub fn new(by_columns: Vec<String>) -> Self {
        Self {
            groups: HashMap::new(),
            by_columns,
        }
    }

    /// Add an index to a group
    pub fn add_to_group(&mut self, key: Vec<u8>, index: usize) {
        self.groups.entry(key).or_default().push(index);
    }

    /// Get the number of groups
    pub fn ngroups(&self) -> usize {
        self.groups.len()
    }

    /// Get indices for a specific group
    pub fn get_group(&self, key: &[u8]) -> Option<&Vec<usize>> {
        self.groups.get(key)
    }
}

/// Merge type enumeration
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MergeHow {
    Inner,
    Left,
    Right,
    Outer,
    Cross,
}

impl MergeHow {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Inner => "inner",
            Self::Left => "left",
            Self::Right => "right",
            Self::Outer => "outer",
            Self::Cross => "cross",
        }
    }
}

/// Merge operation configuration
#[derive(Debug, Clone)]
pub struct MergeConfig {
    pub how: MergeHow,
    pub left_on: Vec<String>,
    pub right_on: Vec<String>,
    pub left_index: bool,
    pub right_index: bool,
    pub suffixes: (String, String),
    pub indicator: bool,
    pub validate: Option<String>,
}

impl Default for MergeConfig {
    fn default() -> Self {
        Self {
            how: MergeHow::Inner,
            left_on: Vec::new(),
            right_on: Vec::new(),
            left_index: false,
            right_index: false,
            suffixes: ("_x".to_string(), "_y".to_string()),
            indicator: false,
            validate: None,
        }
    }
}

/// Aggregation function type
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AggFunc {
    Sum,
    Mean,
    Median,
    Min,
    Max,
    Std,
    Var,
    Count,
    First,
    Last,
    Nunique,
}

impl AggFunc {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Sum => "sum",
            Self::Mean => "mean",
            Self::Median => "median",
            Self::Min => "min",
            Self::Max => "max",
            Self::Std => "std",
            Self::Var => "var",
            Self::Count => "count",
            Self::First => "first",
            Self::Last => "last",
            Self::Nunique => "nunique",
        }
    }
}

// =============================================================================
// Aggregation Implementations
// =============================================================================

/// Compute sum of f64 values
pub fn agg_sum_f64(values: &[f64]) -> f64 {
    values.iter().filter(|v| !v.is_nan()).sum()
}

/// Compute mean of f64 values
pub fn agg_mean_f64(values: &[f64]) -> f64 {
    let valid: Vec<f64> = values.iter().filter(|v| !v.is_nan()).copied().collect();
    if valid.is_empty() {
        f64::NAN
    } else {
        valid.iter().sum::<f64>() / valid.len() as f64
    }
}

/// Compute standard deviation of f64 values
pub fn agg_std_f64(values: &[f64], ddof: usize) -> f64 {
    let valid: Vec<f64> = values.iter().filter(|v| !v.is_nan()).copied().collect();
    let n = valid.len();
    if n <= ddof {
        return f64::NAN;
    }
    let mean = valid.iter().sum::<f64>() / n as f64;
    let variance: f64 = valid.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / (n - ddof) as f64;
    variance.sqrt()
}

/// Compute variance of f64 values
pub fn agg_var_f64(values: &[f64], ddof: usize) -> f64 {
    let std = agg_std_f64(values, ddof);
    std * std
}

/// Compute min of f64 values
pub fn agg_min_f64(values: &[f64]) -> f64 {
    values
        .iter()
        .filter(|v| !v.is_nan())
        .copied()
        .fold(f64::INFINITY, f64::min)
}

/// Compute max of f64 values
pub fn agg_max_f64(values: &[f64]) -> f64 {
    values
        .iter()
        .filter(|v| !v.is_nan())
        .copied()
        .fold(f64::NEG_INFINITY, f64::max)
}

/// Compute count of non-NaN values
pub fn agg_count_f64(values: &[f64]) -> usize {
    values.iter().filter(|v| !v.is_nan()).count()
}

/// Compute sum of i64 values
pub fn agg_sum_i64(values: &[i64]) -> i64 {
    values.iter().sum()
}

/// Compute mean of i64 values
pub fn agg_mean_i64(values: &[i64]) -> f64 {
    if values.is_empty() {
        f64::NAN
    } else {
        values.iter().sum::<i64>() as f64 / values.len() as f64
    }
}

/// Compute min of i64 values
pub fn agg_min_i64(values: &[i64]) -> i64 {
    values.iter().copied().min().unwrap_or(0)
}

/// Compute max of i64 values
pub fn agg_max_i64(values: &[i64]) -> i64 {
    values.iter().copied().max().unwrap_or(0)
}

// =============================================================================
// Pivot Operations
// =============================================================================

/// Pivot table configuration
#[derive(Debug, Clone)]
pub struct PivotConfig {
    pub values: Vec<String>,
    pub index: Vec<String>,
    pub columns: Vec<String>,
    pub aggfunc: AggFunc,
    pub fill_value: Option<f64>,
    pub margins: bool,
    pub margins_name: String,
}

impl Default for PivotConfig {
    fn default() -> Self {
        Self {
            values: Vec::new(),
            index: Vec::new(),
            columns: Vec::new(),
            aggfunc: AggFunc::Mean,
            fill_value: None,
            margins: false,
            margins_name: "All".to_string(),
        }
    }
}

/// Melt configuration (unpivot)
#[derive(Debug, Clone)]
pub struct MeltConfig {
    pub id_vars: Vec<String>,
    pub value_vars: Vec<String>,
    pub var_name: String,
    pub value_name: String,
    pub ignore_index: bool,
}

impl Default for MeltConfig {
    fn default() -> Self {
        Self {
            id_vars: Vec::new(),
            value_vars: Vec::new(),
            var_name: "variable".to_string(),
            value_name: "value".to_string(),
            ignore_index: true,
        }
    }
}


// =============================================================================
// I/O Support
// =============================================================================

/// CSV parsing configuration
#[derive(Debug, Clone)]
pub struct CsvConfig {
    pub delimiter: char,
    pub header: Option<usize>,
    pub names: Option<Vec<String>>,
    pub index_col: Option<usize>,
    pub usecols: Option<Vec<usize>>,
    pub dtype: Option<HashMap<String, PandasDType>>,
    pub na_values: Vec<String>,
    pub skip_rows: usize,
    pub nrows: Option<usize>,
    pub encoding: String,
}

impl Default for CsvConfig {
    fn default() -> Self {
        Self {
            delimiter: ',',
            header: Some(0),
            names: None,
            index_col: None,
            usecols: None,
            dtype: None,
            na_values: vec!["".to_string(), "NA".to_string(), "NaN".to_string()],
            skip_rows: 0,
            nrows: None,
            encoding: "utf-8".to_string(),
        }
    }
}

/// JSON parsing configuration
#[derive(Debug, Clone)]
pub struct JsonConfig {
    pub orient: JsonOrient,
    pub lines: bool,
    pub date_format: Option<String>,
    pub double_precision: usize,
}

impl Default for JsonConfig {
    fn default() -> Self {
        Self {
            orient: JsonOrient::Columns,
            lines: false,
            date_format: None,
            double_precision: 10,
        }
    }
}

/// JSON orientation
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JsonOrient {
    Split,
    Records,
    Index,
    Columns,
    Values,
    Table,
}

impl JsonOrient {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Split => "split",
            Self::Records => "records",
            Self::Index => "index",
            Self::Columns => "columns",
            Self::Values => "values",
            Self::Table => "table",
        }
    }
}

/// Parquet configuration
#[derive(Debug, Clone)]
pub struct ParquetConfig {
    pub engine: ParquetEngine,
    pub compression: ParquetCompression,
    pub row_group_size: Option<usize>,
}

impl Default for ParquetConfig {
    fn default() -> Self {
        Self {
            engine: ParquetEngine::Auto,
            compression: ParquetCompression::Snappy,
            row_group_size: None,
        }
    }
}

/// Parquet engine
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParquetEngine {
    Auto,
    PyArrow,
    FastParquet,
}

/// Parquet compression
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParquetCompression {
    None,
    Snappy,
    Gzip,
    Brotli,
    Lz4,
    Zstd,
}

impl ParquetCompression {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Snappy => "snappy",
            Self::Gzip => "gzip",
            Self::Brotli => "brotli",
            Self::Lz4 => "lz4",
            Self::Zstd => "zstd",
        }
    }
}

// =============================================================================
// Tests
// =============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_pandas_dtype_conversion() {
        assert_eq!(PandasDType::Int64.to_numpy_typenum(), npy_types::NPY_INT64);
        assert_eq!(PandasDType::Float64.to_numpy_typenum(), npy_types::NPY_FLOAT64);
        assert_eq!(PandasDType::Bool.to_numpy_typenum(), npy_types::NPY_BOOL);
    }

    #[test]
    fn test_range_index() {
        let idx = RangeIndex::new(0, 10, 1);
        assert_eq!(idx.len(), 10);
        assert_eq!(idx.get(0), Some(0));
        assert_eq!(idx.get(5), Some(5));
        assert_eq!(idx.get(9), Some(9));
        assert_eq!(idx.get(10), None);
    }

    #[test]
    fn test_range_index_step() {
        let idx = RangeIndex::new(0, 10, 2);
        assert_eq!(idx.len(), 5);
        assert_eq!(idx.get(0), Some(0));
        assert_eq!(idx.get(1), Some(2));
        assert_eq!(idx.get(4), Some(8));
    }

    #[test]
    fn test_range_index_negative_step() {
        let idx = RangeIndex::new(10, 0, -1);
        assert_eq!(idx.len(), 10);
        assert_eq!(idx.get(0), Some(10));
        assert_eq!(idx.get(9), Some(1));
    }

    #[test]
    fn test_int64_index() {
        let idx = Int64Index::new(vec![1, 3, 5, 7, 9]);
        assert_eq!(idx.len(), 5);
        assert_eq!(idx.get(0), Some(1));
        assert_eq!(idx.get(2), Some(5));
    }

    #[test]
    fn test_object_index() {
        let idx = ObjectIndex::new(vec!["a".to_string(), "b".to_string(), "c".to_string()]);
        assert_eq!(idx.len(), 3);
    }

    #[test]
    fn test_multi_index() {
        let level1 = Index::Int64(Int64Index::new(vec![1, 2, 3]));
        let level2 = Index::Object(ObjectIndex::new(vec!["a".to_string(), "b".to_string()]));
        let codes = vec![vec![0, 0, 1, 1, 2, 2], vec![0, 1, 0, 1, 0, 1]];
        let idx = MultiIndex::new(vec![level1, level2], codes);
        
        assert_eq!(idx.len(), 6);
        assert_eq!(idx.nlevels(), 2);
    }

    #[test]
    fn test_block_manager() {
        let columns = vec!["a".to_string(), "b".to_string(), "c".to_string()];
        let index = Index::range(10);
        let mgr = BlockManager::new(columns, index);
        
        assert_eq!(mgr.ncols(), 3);
        assert_eq!(mgr.nrows(), 10);
        assert_eq!(mgr.shape(), (10, 3));
    }

    #[test]
    fn test_groupby_result() {
        let mut result = GroupByResult::new(vec!["category".to_string()]);
        result.add_to_group(vec![1], 0);
        result.add_to_group(vec![1], 2);
        result.add_to_group(vec![2], 1);
        
        assert_eq!(result.ngroups(), 2);
        assert_eq!(result.get_group(&[1]), Some(&vec![0, 2]));
        assert_eq!(result.get_group(&[2]), Some(&vec![1]));
    }

    #[test]
    fn test_agg_sum_f64() {
        let values = vec![1.0, 2.0, 3.0, f64::NAN, 4.0];
        assert_eq!(agg_sum_f64(&values), 10.0);
    }

    #[test]
    fn test_agg_mean_f64() {
        let values = vec![1.0, 2.0, 3.0, 4.0];
        assert_eq!(agg_mean_f64(&values), 2.5);
    }

    #[test]
    fn test_agg_mean_f64_with_nan() {
        let values = vec![1.0, 2.0, f64::NAN, 3.0];
        assert_eq!(agg_mean_f64(&values), 2.0);
    }

    #[test]
    fn test_agg_std_f64() {
        let values = vec![2.0, 4.0, 4.0, 4.0, 5.0, 5.0, 7.0, 9.0];
        let std = agg_std_f64(&values, 0);
        assert!((std - 2.0).abs() < 0.001);
    }

    #[test]
    fn test_agg_min_max_f64() {
        let values = vec![3.0, 1.0, 4.0, 1.0, 5.0, 9.0, 2.0, 6.0];
        assert_eq!(agg_min_f64(&values), 1.0);
        assert_eq!(agg_max_f64(&values), 9.0);
    }

    #[test]
    fn test_agg_count_f64() {
        let values = vec![1.0, f64::NAN, 2.0, f64::NAN, 3.0];
        assert_eq!(agg_count_f64(&values), 3);
    }

    #[test]
    fn test_agg_i64() {
        let values = vec![1, 2, 3, 4, 5];
        assert_eq!(agg_sum_i64(&values), 15);
        assert_eq!(agg_mean_i64(&values), 3.0);
        assert_eq!(agg_min_i64(&values), 1);
        assert_eq!(agg_max_i64(&values), 5);
    }

    #[test]
    fn test_merge_config_default() {
        let config = MergeConfig::default();
        assert_eq!(config.how, MergeHow::Inner);
        assert_eq!(config.suffixes, ("_x".to_string(), "_y".to_string()));
    }

    #[test]
    fn test_pivot_config_default() {
        let config = PivotConfig::default();
        assert_eq!(config.aggfunc, AggFunc::Mean);
        assert!(!config.margins);
    }

    #[test]
    fn test_csv_config_default() {
        let config = CsvConfig::default();
        assert_eq!(config.delimiter, ',');
        assert_eq!(config.header, Some(0));
    }

    #[test]
    fn test_json_orient() {
        assert_eq!(JsonOrient::Records.as_str(), "records");
        assert_eq!(JsonOrient::Columns.as_str(), "columns");
    }

    #[test]
    fn test_parquet_compression() {
        assert_eq!(ParquetCompression::Snappy.as_str(), "snappy");
        assert_eq!(ParquetCompression::Zstd.as_str(), "zstd");
    }
}
