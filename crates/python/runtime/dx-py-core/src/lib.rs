//! Core object model for DX-Py runtime
//!
//! Provides the fundamental Python object types and runtime structures.
//!
//! ## Features
//!
//! - Lock-free reference counting via PyObjectHeader
//! - Core Python types: int, str, list, dict, tuple, function
//! - Stack frames for execution
//! - Built-in functions (print, len, type, range, etc.)
//! - Standard library modules (sys, os, io, json)
//! - Debugging support with line tables and tracebacks
//!
//! ## Error Handling
//!
//! All operations return `RuntimeResult<T>` for graceful error handling.

pub mod builtins;
pub mod cleanup;
pub mod context;
pub mod debug;
pub mod error;
pub mod gc;
pub mod header;
pub mod pydict;
pub mod pyexception;
pub mod pyframe;
pub mod pyfunction;
pub mod pygenerator;
pub mod pyint;
pub mod pylist;
pub mod pystr;
pub mod pytuple;
pub mod stdlib;
pub mod types;
pub mod weakref;

pub use debug::{Debugger, ExceptionInfo, LineTable, Traceback, TracebackFrame};
pub use error::{RuntimeError, RuntimeResult};
pub use header::PyObjectHeader;
pub use pydict::PyDict;
pub use pyexception::{exceptions, PyException};
pub use pyframe::PyFrame;
pub use pyfunction::PyFunction;
pub use pygenerator::{
    CoroutineResult, CoroutineState, GeneratorResult, GeneratorState, PyCoroutine, PyGenerator,
};
pub use pyint::PyInt;
pub use pylist::PyList;
pub use pystr::PyStr;
pub use pytuple::PyTuple;
pub use types::{PyInstance, PySuper, PyType, PyTypeSlot, TypeFlags};
pub use cleanup::{CleanupManager, Finalizable};
pub use gc::{collect, force_collect, stats, add_potential_cycle, GcStats};
pub use weakref::{PyWeakRef, PyWeakProxy, clear_weak_references, get_weak_ref_count, clear_all_weak_references};
pub use context::{ContextManager, EnterResult, ExitResult, with_context};

/// Legacy error types module (deprecated, use RuntimeError instead)
#[allow(deprecated)]
mod legacy_errors {
    /// Legacy error types (deprecated, use RuntimeError instead)
    #[derive(Debug, thiserror::Error)]
    #[deprecated(since = "0.2.0", note = "Use RuntimeError instead")]
    pub enum CoreError {
        #[error("Type error: {0}")]
        TypeError(String),

        #[error("Value error: {0}")]
        ValueError(String),

        #[error("Index error: {0}")]
        IndexError(String),

        #[error("Key error: {0}")]
        KeyError(String),

        #[error("Attribute error: {0}")]
        AttributeError(String),

        #[error("Name error: {0}")]
        NameError(String),

        #[error("Runtime error: {0}")]
        RuntimeError(String),

        #[error("Overflow error")]
        OverflowError,
    }

    pub type CoreResult<T> = Result<T, CoreError>;
}

#[allow(deprecated)]
pub use legacy_errors::{CoreError, CoreResult};
