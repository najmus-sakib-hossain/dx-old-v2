# Design Document: DX-JS Production Readiness

## Overview

This design document outlines the architectural changes and implementations required to make DX-JS production-ready. The design focuses on six major areas: error handling infrastructure, memory management improvements, versioning and API stability, compatibility testing framework, documentation system, and CI/CD pipeline.

The approach prioritizes incremental improvements that can be delivered in phases, allowing the project to reach production readiness while maintaining backward compatibility with existing functionality.

## Architecture

### High-Level Architecture Changes

```
┌─────────────────────────────────────────────────────────────────────────────┐
│                           DX-JS Production Architecture                      │
├─────────────────────────────────────────────────────────────────────────────┤
│                                                                              │
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────┐  ┌──────────────┐    │
│  │   dx-js      │  │     dx       │  │  dx-bundle   │  │   dx-test    │    │
│  │   Runtime    │  │  Pkg Manager │  │   Bundler    │  │  Test Runner │    │
│  └──────┬───────┘  └──────┬───────┘  └──────┬───────┘  └──────┬───────┘    │
│         │                 │                 │                 │             │
│         └─────────────────┴─────────────────┴─────────────────┘             │
│                                    │                                         │
│                    ┌───────────────┴───────────────┐                        │
│                    │      Shared Infrastructure     │                        │
│                    ├───────────────────────────────┤                        │
│                    │  • Error Handling (dx-error)   │                        │
│                    │  • Config System (dx-config)   │                        │
│                    │  • Telemetry (dx-telemetry)    │                        │
│                    │  • Version Info (dx-version)   │                        │
│                    └───────────────────────────────┘                        │
│                                                                              │
└─────────────────────────────────────────────────────────────────────────────┘
```

### Error Handling Architecture

```
┌─────────────────────────────────────────────────────────────────────────────┐
│                         Error Handling Pipeline                              │
├─────────────────────────────────────────────────────────────────────────────┤
│                                                                              │
│  JavaScript Error                                                            │
│       │                                                                      │
│       ▼                                                                      │
│  ┌─────────────────┐                                                        │
│  │  Error Capture  │  ← Captures: type, message, source location            │
│  └────────┬────────┘                                                        │
│           │                                                                  │
│           ▼                                                                  │
│  ┌─────────────────┐                                                        │
│  │ Stack Unwinder  │  ← Walks JIT call frames, maps to JS source            │
│  └────────┬────────┘                                                        │
│           │                                                                  │
│           ▼                                                                  │
│  ┌─────────────────┐                                                        │
│  │ Source Mapper   │  ← Maps native addresses to JS file:line:col           │
│  └────────┬────────┘                                                        │
│           │                                                                  │
│           ▼                                                                  │
│  ┌─────────────────┐                                                        │
│  │ Error Formatter │  ← Produces human-readable output with code snippets   │
│  └────────┬────────┘                                                        │
│           │                                                                  │
│           ▼                                                                  │
│  stderr / Error object                                                       │
│                                                                              │
└─────────────────────────────────────────────────────────────────────────────┘
```

### Memory Management Architecture

```
┌─────────────────────────────────────────────────────────────────────────────┐
│                         Memory Management System                             │
├─────────────────────────────────────────────────────────────────────────────┤
│                                                                              │
│  ┌─────────────────────────────────────────────────────────────────────┐    │
│  │                         GcHeap (Enhanced)                            │    │
│  ├─────────────────────────────────────────────────────────────────────┤    │
│  │                                                                      │    │
│  │  ┌─────────────────┐    ┌─────────────────┐    ┌─────────────────┐ │    │
│  │  │ Young Generation│    │ Old Generation  │    │  Memory Stats   │ │    │
│  │  │   (16 MB def)   │    │  (256 MB def)   │    │    Tracker      │ │    │
│  │  └────────┬────────┘    └────────┬────────┘    └────────┬────────┘ │    │
│  │           │                      │                      │          │    │
│  │           └──────────────────────┴──────────────────────┘          │    │
│  │                                  │                                  │    │
│  │                    ┌─────────────┴─────────────┐                   │    │
│  │                    │    Allocation Controller   │                   │    │
│  │                    │  • Enforces max heap size  │                   │    │
│  │                    │  • Triggers GC on pressure │                   │    │
│  │                    │  • Reports OOM errors      │                   │    │
│  │                    └───────────────────────────┘                   │    │
│  │                                                                      │    │
│  └─────────────────────────────────────────────────────────────────────┘    │
│                                                                              │
└─────────────────────────────────────────────────────────────────────────────┘
```

## Components and Interfaces

### 1. Error Handling Component (`dx-error`)

```rust
/// Structured JavaScript error with full context
pub struct JsException {
    /// Error type (TypeError, SyntaxError, etc.)
    pub error_type: JsErrorType,
    /// Error message
    pub message: String,
    /// Stack frames from innermost to outermost
    pub stack: Vec<StackFrame>,
    /// Original source location where error was thrown
    pub location: Option<SourceLocation>,
    /// Code snippet around the error
    pub snippet: Option<CodeSnippet>,
}

/// A single frame in the call stack
pub struct StackFrame {
    /// Function name (or "<anonymous>")
    pub function_name: String,
    /// Source file path
    pub file: String,
    /// Line number (1-indexed)
    pub line: u32,
    /// Column number (1-indexed)
    pub column: u32,
    /// Whether this is a native (Rust) frame
    pub is_native: bool,
}

/// Source location for error reporting
pub struct SourceLocation {
    pub file: String,
    pub line: u32,
    pub column: u32,
}

/// Code snippet for error context
pub struct CodeSnippet {
    /// Lines of code around the error
    pub lines: Vec<(u32, String)>,
    /// The line number with the error
    pub error_line: u32,
    /// Column range to highlight
    pub highlight_range: (u32, u32),
}

/// Error formatter for human-readable output
pub trait ErrorFormatter {
    fn format(&self, error: &JsException) -> String;
    fn format_colored(&self, error: &JsException) -> String;
}
```

### 2. Memory Management Component (`GcHeap` Enhancement)

```rust
/// Enhanced GC configuration with limits
pub struct GcConfig {
    /// Maximum total heap size in bytes
    pub max_heap_size: usize,
    /// Young generation size
    pub young_size: usize,
    /// Old generation size  
    pub old_size: usize,
    /// Threshold for minor GC
    pub minor_gc_threshold: f64,
    /// Threshold for major GC
    pub major_gc_threshold: f64,
    /// Promotion threshold
    pub promotion_threshold: u8,
}

/// Memory usage statistics (Node.js compatible)
pub struct MemoryUsage {
    /// Total memory allocated for the process
    pub rss: usize,
    /// Total size of the heap
    pub heap_total: usize,
    /// Heap actually used
    pub heap_used: usize,
    /// Memory used by external resources
    pub external: usize,
    /// Memory used by ArrayBuffers
    pub array_buffers: usize,
}

/// Extended GcHeap interface
impl GcHeap {
    /// Allocate with OOM handling
    pub fn alloc_checked<T: GcObject>(&mut self, value: T) -> Result<GcRef<T>, OomError>;
    
    /// Get memory usage in Node.js format
    pub fn memory_usage(&self) -> MemoryUsage;
    
    /// Force a full garbage collection
    pub fn force_gc(&mut self);
    
    /// Check if heap is near limit
    pub fn is_near_limit(&self) -> bool;
}

/// Out of memory error
pub struct OomError {
    pub requested_bytes: usize,
    pub available_bytes: usize,
    pub heap_stats: GcStats,
}
```

### 3. Version Management Component (`dx-version`)

```rust
/// Version information for the DX toolchain
pub struct DxVersion {
    /// Semantic version string
    pub version: &'static str,
    /// Git commit hash
    pub git_hash: &'static str,
    /// Build timestamp
    pub build_time: &'static str,
    /// Target triple
    pub target: &'static str,
    /// Enabled features
    pub features: &'static [&'static str],
}

/// Get version info (populated at build time)
pub fn version() -> DxVersion;

/// Check compatibility between versions
pub fn is_compatible(required: &str, actual: &str) -> bool;
```

### 4. Configuration Component (`dx-config`)

```rust
/// Project configuration loaded from dx.config.js or dx.config.json
pub struct DxConfig {
    /// Runtime configuration
    pub runtime: RuntimeConfig,
    /// Package manager configuration
    pub package_manager: PackageManagerConfig,
    /// Bundler configuration
    pub bundler: BundlerConfig,
    /// Test runner configuration
    pub test_runner: TestRunnerConfig,
}

/// Runtime-specific configuration
pub struct RuntimeConfig {
    /// Maximum heap size in MB
    pub max_heap_size: Option<usize>,
    /// Enable experimental features
    pub experimental: Vec<String>,
    /// Module resolution mode
    pub module_resolution: ModuleResolution,
}

/// Load configuration from project root
pub fn load_config(project_root: &Path) -> Result<DxConfig, ConfigError>;
```

### 5. Compatibility Testing Framework

```rust
/// Compatibility test result
pub struct CompatTestResult {
    pub api_name: String,
    pub status: CompatStatus,
    pub error: Option<String>,
    pub execution_time: Duration,
}

pub enum CompatStatus {
    /// Fully compatible
    Pass,
    /// Partially compatible (some features missing)
    Partial { missing_features: Vec<String> },
    /// Not compatible
    Fail,
    /// Not implemented
    NotImplemented,
}

/// Run compatibility tests for a Node.js module
pub async fn test_node_module(module: &str) -> Vec<CompatTestResult>;

/// Generate compatibility matrix
pub fn generate_compat_matrix() -> CompatibilityMatrix;
```

## Data Models

### Error Data Model

```rust
/// All JavaScript error types
pub enum JsErrorType {
    Error,
    TypeError,
    SyntaxError,
    ReferenceError,
    RangeError,
    URIError,
    EvalError,
    AggregateError,
    InternalError,
}

/// Source map entry for mapping native code to JS
pub struct SourceMapEntry {
    /// Native instruction address
    pub native_addr: usize,
    /// JavaScript source file
    pub source_file: String,
    /// Line in source
    pub line: u32,
    /// Column in source
    pub column: u32,
    /// Function name
    pub function_name: Option<String>,
}

/// Source map for a compiled module
pub struct ModuleSourceMap {
    pub module_id: ModuleId,
    pub entries: Vec<SourceMapEntry>,
}
```

### Configuration Data Model

```json
{
  "$schema": "https://dx.dev/schema/dx-config.json",
  "runtime": {
    "maxHeapSize": 512,
    "experimental": ["decorators"],
    "moduleResolution": "node"
  },
  "packageManager": {
    "registry": "https://registry.npmjs.org",
    "cacheDir": ".dx-cache"
  },
  "bundler": {
    "target": "es2022",
    "minify": true,
    "sourceMaps": true
  },
  "testRunner": {
    "parallel": true,
    "coverage": false,
    "timeout": 5000
  }
}
```

