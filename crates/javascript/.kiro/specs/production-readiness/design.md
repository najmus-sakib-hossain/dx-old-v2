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



## Correctness Properties

*A property is a characteristic or behavior that should hold true across all valid executions of a system—essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.*

### Property 1: Error Message Completeness

*For any* JavaScript runtime error thrown during execution, the resulting error object SHALL contain all required fields: error_type (non-empty string), message (non-empty string), file (valid file path), line (positive integer), and column (positive integer).

**Validates: Requirements 1.1**

### Property 2: Stack Trace Accuracy

*For any* call stack of depth N (where N > 0), when an error is thrown in the innermost function, the captured stack trace SHALL contain exactly N frames, and each frame SHALL have a valid function_name, file, line, and column.

**Validates: Requirements 1.2**

### Property 3: Syntax Error Position Accuracy

*For any* JavaScript source code with a syntax error introduced at position (line L, column C), the reported SyntaxError SHALL have line equal to L and column within 3 characters of C.

**Validates: Requirements 1.3**

### Property 4: Type Error Information Completeness

*For any* type mismatch error (e.g., calling a non-function, accessing property of null), the error message SHALL contain both the expected type and the actual type received.

**Validates: Requirements 1.4**

### Property 5: Built-in Error Source Mapping

*For any* error thrown by a native built-in function when called from JavaScript source at location (file F, line L), the error's stack trace SHALL include a frame pointing to file F at line L.

**Validates: Requirements 1.6**

### Property 6: Heap Limit Enforcement

*For any* configured maximum heap size M, the GC_Heap SHALL:
1. Allow allocations while total heap usage is below M
2. Trigger garbage collection when allocation would exceed M
3. Throw OomError only after a full GC fails to free sufficient memory

**Validates: Requirements 2.1, 2.2**

### Property 7: Memory Statistics Completeness

*For any* call to `memory_usage()` or `process.memoryUsage()`, the returned object SHALL contain all required fields (heap_total, heap_used, rss, external, array_buffers) with non-negative values, and heap_used SHALL be less than or equal to heap_total.

**Validates: Requirements 2.4, 2.6**

### Property 8: Version Format Validity

*For any* version string in the DX codebase, the string SHALL match the semantic versioning pattern `MAJOR.MINOR.PATCH` where MAJOR, MINOR, and PATCH are non-negative integers.

**Validates: Requirements 3.1**

### Property 9: CommonJS Module Resolution Correctness

*For any* `require(specifier)` call from a file at path P, the resolved module path SHALL match the path that Node.js would resolve using its CommonJS resolution algorithm, given the same file system structure.

**Validates: Requirements 4.2**

### Property 10: ESM Module Resolution Correctness

*For any* `import` statement with specifier S from a file at path P, the resolved module path SHALL match the path that Node.js would resolve using its ESM resolution algorithm, given the same file system structure and package.json configurations.

**Validates: Requirements 4.3**

### Property 11: Unimplemented API Error Format

*For any* call to an unimplemented Node.js API with name N, the thrown error message SHALL contain the substring "Not implemented:" followed by the API name N.

**Validates: Requirements 4.6**

### Property 12: CLI Help Completeness

*For any* CLI command C in the DX toolchain, running `C --help` SHALL produce output containing: a description of the command, all available flags with descriptions, and at least one usage example.

**Validates: Requirements 5.5**

### Property 13: Thread Safety Under Concurrent Execution

*For any* set of N JavaScript contexts (N >= 2) executing concurrently in separate threads, each context SHALL complete execution without data races, and the final state of each context SHALL be independent of execution interleaving.

**Validates: Requirements 7.1, 7.2, 7.3, 7.4**

### Property 14: Configuration File Loading

*For any* valid dx.config.json or dx.config.js file in a project root, the loaded configuration SHALL contain all specified values, and unspecified values SHALL use documented defaults.

**Validates: Requirements 8.3**

### Property 15: Unsupported Feature Error Clarity

*For any* unsupported JavaScript feature F or unsupported API option O, the thrown error message SHALL explicitly name the unsupported feature or option, not just report a generic error.

**Validates: Requirements 10.1, 10.5**

### Property 16: Feature Detection Object Structure

*For any* access to `dx.features`, the returned object SHALL be a valid JavaScript object with boolean values for each feature key, and the set of keys SHALL include at least: `es2015`, `es2016`, `es2017`, `es2018`, `es2019`, `es2020`, `es2021`, `es2022`, `typescript`.

**Validates: Requirements 10.2, 10.4**

## Error Handling

### Error Categories

| Category | Handling Strategy | User Impact |
|----------|------------------|-------------|
| Syntax Errors | Report with source location and snippet | User fixes code |
| Runtime Errors | Capture stack trace, format for display | User debugs with context |
| OOM Errors | Attempt GC, then report with heap stats | User increases heap or optimizes |
| Configuration Errors | Report invalid config with path to issue | User fixes config file |
| Internal Errors | Log full context, report simplified message | User reports bug |

### Error Recovery

```rust
/// Error recovery strategy for different error types
pub enum RecoveryStrategy {
    /// Abort execution immediately
    Abort,
    /// Try to continue with default value
    ContinueWithDefault(Value),
    /// Retry operation after cleanup
    RetryAfterGc,
    /// Propagate to JavaScript catch handler
    PropagateToJs,
}

impl JsException {
    pub fn recovery_strategy(&self) -> RecoveryStrategy {
        match self.error_type {
            JsErrorType::SyntaxError => RecoveryStrategy::Abort,
            JsErrorType::RangeError if self.is_oom() => RecoveryStrategy::RetryAfterGc,
            _ => RecoveryStrategy::PropagateToJs,
        }
    }
}
```

## Testing Strategy

### Dual Testing Approach

This project uses both unit tests and property-based tests for comprehensive coverage:

- **Unit tests**: Verify specific examples, edge cases, and error conditions
- **Property tests**: Verify universal properties across randomly generated inputs

### Property-Based Testing Configuration

- **Library**: `proptest` (already in dev-dependencies)
- **Minimum iterations**: 100 per property test
- **Tag format**: `Feature: production-readiness, Property {number}: {property_text}`

### Test Categories

#### 1. Error Handling Tests

```rust
// Property test: Error messages contain all required fields
proptest! {
    #[test]
    fn prop_error_message_completeness(
        error_type in prop_error_type(),
        message in "[a-zA-Z ]{1,100}",
        file in "[a-z/]{1,50}\\.js",
        line in 1u32..10000,
        column in 1u32..1000
    ) {
        // Feature: production-readiness, Property 1: Error Message Completeness
        let error = JsException::new(error_type, message, file, line, column);
        
        prop_assert!(!error.error_type_name().is_empty());
        prop_assert!(!error.message.is_empty());
        prop_assert!(!error.location.file.is_empty());
        prop_assert!(error.location.line > 0);
        prop_assert!(error.location.column > 0);
    }
}
```

#### 2. Memory Management Tests

```rust
// Property test: Heap limit enforcement
proptest! {
    #[test]
    fn prop_heap_limit_enforcement(
        max_heap_mb in 16usize..512,
        allocation_sizes in prop::collection::vec(1usize..1024, 1..100)
    ) {
        // Feature: production-readiness, Property 6: Heap Limit Enforcement
        let config = GcConfig {
            max_heap_size: max_heap_mb * 1024 * 1024,
            ..Default::default()
        };
        let mut heap = GcHeap::with_config(config).unwrap();
        
        let mut total_allocated = 0usize;
        for size in allocation_sizes {
            match heap.alloc_checked(TestObject::new(size)) {
                Ok(_) => total_allocated += size,
                Err(OomError { .. }) => {
                    // OOM should only happen after GC was attempted
                    prop_assert!(heap.stats().major_gc_count > 0);
                    break;
                }
            }
        }
        
        // Total allocated should never exceed max heap
        prop_assert!(total_allocated <= max_heap_mb * 1024 * 1024);
    }
}
```

#### 3. Module Resolution Tests

```rust
// Property test: CommonJS resolution matches Node.js
proptest! {
    #[test]
    fn prop_commonjs_resolution(
        module_structure in prop_module_structure(),
        require_from in prop_file_path(),
        specifier in prop_module_specifier()
    ) {
        // Feature: production-readiness, Property 9: CommonJS Module Resolution
        let fs = create_virtual_fs(module_structure);
        
        let dx_result = dx_resolve_commonjs(&fs, &require_from, &specifier);
        let node_result = node_resolve_commonjs(&fs, &require_from, &specifier);
        
        prop_assert_eq!(dx_result, node_result);
    }
}
```

#### 4. Concurrency Tests

```rust
// Property test: Thread safety
proptest! {
    #[test]
    fn prop_thread_safety(
        num_threads in 2usize..8,
        operations_per_thread in 10usize..100
    ) {
        // Feature: production-readiness, Property 13: Thread Safety
        let results: Vec<_> = (0..num_threads)
            .into_par_iter()
            .map(|thread_id| {
                let mut runtime = DxRuntime::new().unwrap();
                let mut results = Vec::new();
                
                for i in 0..operations_per_thread {
                    let code = format!("({} + {}) * 2", thread_id, i);
                    let result = runtime.run_sync(&code, "test.js").unwrap();
                    results.push(result);
                }
                
                results
            })
            .collect();
        
        // Each thread should have independent results
        for (thread_id, thread_results) in results.iter().enumerate() {
            for (i, result) in thread_results.iter().enumerate() {
                let expected = ((thread_id + i) * 2) as f64;
                prop_assert_eq!(*result, Value::Number(expected));
            }
        }
    }
}
```

### Integration Tests

| Test Suite | Purpose | External Dependencies |
|------------|---------|----------------------|
| `test262` | ECMAScript compliance | test262 test suite |
| `node-compat` | Node.js API compatibility | Node.js for comparison |
| `npm-packages` | Real-world package compatibility | lodash, express, chalk, commander |
| `benchmark-regression` | Performance regression detection | Historical benchmark data |

### Test Execution

```bash
# Run all unit tests
cargo test --workspace

# Run property tests with more iterations
PROPTEST_CASES=1000 cargo test --workspace

# Run with thread sanitizer (nightly only)
RUSTFLAGS="-Z sanitizer=thread" cargo +nightly test --workspace

# Run integration tests
cargo test --workspace --features integration-tests
```

## Implementation Phases

### Phase 1: Error Handling Foundation (Week 1-2)
- Implement `JsException` struct with all required fields
- Add source map generation during JIT compilation
- Implement stack unwinding for JIT-compiled code
- Add error formatting with code snippets

### Phase 2: Memory Management (Week 3-4)
- Add configurable heap limits to `GcConfig`
- Implement `alloc_checked` with OOM handling
- Add `MemoryUsage` struct and `process.memoryUsage()` API
- Add `--max-heap-size` CLI flag

### Phase 3: Versioning and Cleanup (Week 5)
- Update all crate versions to 0.2.0 (or 1.0.0 if ready)
- Remove `#![allow(dead_code)]` and fix all warnings
- Add `#[doc]` attributes to public APIs
- Set up workspace version inheritance

### Phase 4: CI/CD Infrastructure (Week 6)
- Create GitHub Actions workflow for PR checks
- Add multi-platform test matrix
- Create release workflow with binary builds
- Add benchmark regression testing

### Phase 5: Compatibility and Documentation (Week 7-8)
- Implement missing Node.js core module APIs
- Create compatibility test suite
- Write Getting Started guide
- Create API reference documentation
- Build compatibility matrix

### Phase 6: CLI Completeness (Week 9)
- Implement global package installation
- Implement `--inspect` debugging
- Implement `--watch` mode for bundler
- Remove or implement all "not yet implemented" features

### Phase 7: Final Validation (Week 10)
- Run full test262 suite
- Test with real npm packages
- Verify all benchmark claims
- Security audit
- Release 1.0.0
