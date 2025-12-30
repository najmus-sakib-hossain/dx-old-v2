//! DX-Py FFI - Memory Teleportation (Zero-Copy) FFI
//!
//! This crate implements zero-copy data sharing with C extensions like NumPy:
//! - Direct pointer sharing for array data
//! - SIMD operations on teleported arrays
//! - GIL-free execution for pure computation
//! - C-API compatibility layer
//! - Buffer protocol (PEP 3118)
//! - NumPy C API compatibility

pub mod api_registry;
pub mod capi;
pub mod cpython_compat;
pub mod fast_ffi;
pub mod numpy_compat;
pub mod pandas_compat;
pub mod teleport;

pub use capi::CApiCompat;
pub use cpython_compat::{
    buffer_flags, compare_ops, type_flags, AllowThreads, GilGuard, GilState, PyBufferProcs,
    PyGILState_STATE, PyObject, PyTypeObject, Py_buffer,
    // Argument parsing
    ArgParseError, ArgParseResult, ParsedArg,
    PyArg_ParseTuple, PyArg_ParseTupleAndKeywords, Py_BuildValue,
    // PyObject Bridge
    DxValue, BridgeError, BridgeResult, PyObjectBridge, dx_values_equal,
    // API Tracking
    ApiCategory, ApiPriority, ApiFunction, MissingApiError, ApiTracker, ApiCoverageStats,
    get_api_tracker, record_api_call, check_api_implemented,
};
pub use fast_ffi::FastFfi;
pub use numpy_compat::{
    npy_types, npy_flags,
    dtype_to_typenum, typenum_to_dtype,
    array_flags_to_npy, npy_to_array_flags,
    PyArrayObject,
    PyArray_DATA, PyArray_DIMS, PyArray_STRIDES, PyArray_NDIM,
    PyArray_DIM, PyArray_STRIDE, PyArray_SIZE, PyArray_ITEMSIZE, PyArray_NBYTES,
    PyArray_FLAGS, PyArray_ISCONTIGUOUS, PyArray_ISFORTRAN, PyArray_ISWRITEABLE,
    PyArray_SimpleNew, PyArray_SimpleNewFromData, PyArray_ZEROS, PyArray_EMPTY, PyArray_Free,
};
pub use teleport::{DType, TeleportedArray, ArrayInterface, ArrayFlags, StructField, StructuredDType};

// Pandas compatibility exports
pub use pandas_compat::{
    PandasDType, Block, BlockManager,
    Index, RangeIndex, Int64Index, DateTimeIndex, ObjectIndex, MultiIndex,
    GroupByResult, MergeHow, MergeConfig, AggFunc,
    PivotConfig, MeltConfig,
    CsvConfig, JsonConfig, JsonOrient, ParquetConfig, ParquetEngine, ParquetCompression,
    agg_sum_f64, agg_mean_f64, agg_std_f64, agg_var_f64, agg_min_f64, agg_max_f64, agg_count_f64,
    agg_sum_i64, agg_mean_i64, agg_min_i64, agg_max_i64,
};

// API Registry exports
pub use api_registry::{
    ApiFunctionDef, ApiRegistry, CategoryStats, RegistryCoverageStats,
    CoverageSnapshot, CoverageHistory, CoverageTrend,
    get_api_registry,
};
