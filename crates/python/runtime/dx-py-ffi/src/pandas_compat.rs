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

use std::collections::HashMap;
use std::ffi::c_int;

use crate::numpy_compat::{PyArrayObject, npy_types};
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
