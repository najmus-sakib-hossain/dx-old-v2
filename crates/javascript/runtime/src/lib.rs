//! dx-js-runtime: A high-performance JavaScript/TypeScript runtime
//!
//! Designed for performance through:
//! - OXC for fast parsing
//! - Cranelift JIT for native code generation
//! - Type-directed compilation
//! - Arena-based execution
//! - Persistent code cache
//!
//! # Example
//!
//! ```no_run
//! use dx_js_runtime::DxRuntime;
//!
//! fn main() -> anyhow::Result<()> {
//!     let mut runtime = DxRuntime::new()?;
//!     let result = runtime.run_sync("console.log('Hello from dx!')", "hello.js")?;
//!     Ok(())
//! }
//! ```

#![allow(dead_code)]
#![allow(unused_variables)]

pub mod compiler;
pub mod constants;
pub mod crystallized;
pub mod debugger;
pub mod deploy;
pub mod distributed;
pub mod error;
pub mod gc;
pub mod gpu;
pub mod io;
pub mod profiler;
pub mod runtime;
pub mod simd;
pub mod snapshot;
pub mod value;
pub mod wasm;
pub mod workers;
pub mod zero_copy;

pub use compiler::{CompiledModule, Compiler, CompilerConfig};
pub use compiler::{
    set_structured_exception, get_structured_exception, clear_structured_exception,
    throw_type_error, throw_reference_error, throw_range_error, throw_syntax_error,
};
pub use error::{
    DxError, DxResult, JsException, JsErrorType, StackFrame, SourceLocation, CodeSnippet, 
    ErrorFormatter, DefaultErrorFormatter, ConsoleErrorFormatter, SourceMapEntry, ModuleSourceMap,
    CallFrame, push_call_frame, pop_call_frame, capture_stack_trace, capture_stack_trace_limited,
    create_exception_with_stack, type_error_with_stack, reference_error_with_stack,
    range_error_with_stack, syntax_error_with_stack, register_source_map, get_source_map,
    call_stack_depth, clear_call_stack,
    // CLI helpers
    format_error_for_cli, format_error_plain, print_error,
    create_error_with_snippet, syntax_error_with_snippet, type_error_with_snippet, reference_error_with_snippet,
};
pub use runtime::{Runtime, RuntimeConfig};
pub use snapshot::ImmortalCache;
pub use value::Value;

use std::path::{Path, PathBuf};

/// The main dx JavaScript/TypeScript runtime
pub struct DxRuntime {
    /// Compiler for TypeScript/JavaScript
    compiler: Compiler,
    /// Runtime execution environment
    runtime: Runtime,
    /// Immortal code cache
    cache: ImmortalCache,
    /// Configuration
    config: DxConfig,
}

/// Runtime configuration
#[derive(Clone, Debug)]
pub struct DxConfig {
    /// Directory for immortal cache
    pub cache_dir: PathBuf,
    /// Enable TypeScript type checking
    pub type_check: bool,
    /// Enable speculative execution
    pub speculation: bool,
    /// Number of worker threads
    pub workers: usize,
    /// Arena size per worker (bytes)
    pub arena_size: usize,
    /// Maximum heap size in megabytes (default: 512 MB, range: 16 MB - 16 GB)
    pub max_heap_size_mb: usize,
}

impl Default for DxConfig {
    fn default() -> Self {
        Self {
            cache_dir: PathBuf::from(".dx/cache"),
            type_check: true,
            speculation: false,
            workers: num_cpus::get(),
            arena_size: 256 * 1024 * 1024, // 256MB
            max_heap_size_mb: 512, // 512 MB default
        }
    }
}

impl DxRuntime {
    /// Create a new dx runtime with default configuration
    pub fn new() -> DxResult<Self> {
        Self::with_config(DxConfig::default())
    }

    /// Create a new dx runtime with custom configuration
    pub fn with_config(config: DxConfig) -> DxResult<Self> {
        // Ensure cache directory exists
        std::fs::create_dir_all(&config.cache_dir)?;

        // Initialize compiler
        let compiler = Compiler::new(CompilerConfig {
            type_check: config.type_check,
            optimization_level: compiler::OptLevel::Aggressive,
        })?;

        // Initialize runtime
        let runtime = Runtime::new(RuntimeConfig {
            arena_size: config.arena_size,
        })?;

        // Load or create immortal cache
        let cache = ImmortalCache::open_or_create(&config.cache_dir)?;

        Ok(Self {
            compiler,
            runtime,
            cache,
            config,
        })
    }

    /// Run a JavaScript/TypeScript file
    pub fn run_file(&mut self, path: impl AsRef<Path>) -> DxResult<Value> {
        let path = path.as_ref();
        let source = std::fs::read_to_string(path)?;
        let filename = path.to_string_lossy();
        self.run_sync(&source, &filename)
    }

    /// Run JavaScript/TypeScript source code synchronously
    pub fn run_sync(&mut self, source: &str, filename: &str) -> DxResult<Value> {
        // Check immortal cache first
        let source_hash = self.cache.hash_source(source);

        let module = if let Some(cached) = self.cache.get(&source_hash)? {
            // Cache hit - use pre-compiled native code
            cached
        } else {
            // Cache miss - compile and store
            let module = self.compiler.compile(source, filename)?;
            self.cache.store(&source_hash, &module)?;
            module
        };

        // Execute in runtime
        self.runtime.execute(&module)
    }

    /// Compile without executing (for benchmarking)
    pub fn compile(&mut self, source: &str, filename: &str) -> DxResult<CompiledModule> {
        self.compiler.compile(source, filename)
    }

    /// Get cache statistics
    pub fn cache_stats(&self) -> CacheStats {
        self.cache.stats()
    }
}

/// Cache statistics
#[derive(Debug, Clone, Default)]
pub struct CacheStats {
    pub hits: u64,
    pub misses: u64,
    pub modules_cached: usize,
    pub total_size_bytes: u64,
}
