//! DX-Py FFI - Memory Teleportation (Zero-Copy) FFI
//!
//! This crate implements zero-copy data sharing with C extensions like NumPy:
//! - Direct pointer sharing for array data
//! - SIMD operations on teleported arrays
//! - GIL-free execution for pure computation
//! - C-API compatibility layer
//! - Buffer protocol (PEP 3118)

pub mod capi;
pub mod cpython_compat;
pub mod fast_ffi;
pub mod teleport;

pub use capi::CApiCompat;
pub use cpython_compat::{
    buffer_flags, compare_ops, type_flags, AllowThreads, GilGuard, GilState, PyBufferProcs,
    PyGILState_STATE, PyObject, PyTypeObject, Py_buffer,
};
pub use fast_ffi::FastFfi;
pub use teleport::{DType, TeleportedArray};
