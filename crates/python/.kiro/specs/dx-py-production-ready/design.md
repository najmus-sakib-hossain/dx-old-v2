# Design Document

## Overview

This design document outlines the technical approach to make DX-Py production-ready by addressing all critical, high, and medium severity issues. The implementation follows a phased approach, prioritizing critical runtime fixes first, then high-priority features, and finally medium-priority improvements.

## Architecture

### High-Level Component Interaction

```
┌─────────────────────────────────────────────────────────────────┐
│                        DX-Py Runtime                            │
├─────────────────────────────────────────────────────────────────┤
│  ┌─────────────┐  ┌─────────────┐  ┌─────────────────────────┐  │
│  │   Parser    │→ │  Compiler   │→ │      JIT Tiers          │  │
│  │             │  │  (Bytecode) │  │  ┌─────┐ ┌─────┐ ┌────┐ │  │
│  └─────────────┘  └─────────────┘  │  │Base │→│Opt  │→│AOT │ │  │
│                                     │  └─────┘ └─────┘ └────┘ │  │
│                                     └─────────────────────────┘  │
│  ┌─────────────────────────────────────────────────────────────┐│
│  │                    Runtime Helpers                          ││
│  │  ┌──────────┐ ┌──────────┐ ┌──────────┐ ┌────────────────┐ ││
│  │  │ String   │ │  Math    │ │Container │ │  C Extension   │ ││
│  │  │ Ops      │ │  Ops     │ │ Ops      │ │  Loader        │ ││
│  │  └──────────┘ └──────────┘ └──────────┘ └────────────────┘ ││
│  └─────────────────────────────────────────────────────────────┘│
└─────────────────────────────────────────────────────────────────┘
```

### Runtime Helper Architecture

The JIT compilers will call into runtime helper functions for complex operations. This design:
1. Keeps JIT code generation simple
2. Allows sharing implementation between interpreter and JIT
3. Enables gradual optimization of hot paths

```rust
// Runtime helper function signature
pub type RuntimeHelper = extern "C" fn(*mut PyObject, *mut PyObject) -> *mut PyObject;

// Helper registry
pub struct RuntimeHelpers {
    pub string_concat: RuntimeHelper,
    pub string_repeat: RuntimeHelper,
    pub string_compare: RuntimeHelper,
    pub power_int: RuntimeHelper,
    pub power_float: RuntimeHelper,
    pub contains_list: RuntimeHelper,
    pub contains_dict: RuntimeHelper,
    pub contains_string: RuntimeHelper,
}
```

## Components and Interfaces

### Component 1: JIT Runtime Helpers

**Purpose:** Provide correct implementations for complex operations called from JIT-compiled code.

**Interface:**
```rust
// runtime/dx-py-jit/src/helpers.rs

/// String concatenation helper
/// Called from JIT for string + string operations
pub extern "C" fn rt_string_concat(a: *mut PyObject, b: *mut PyObject) -> *mut PyObject;

/// String repetition helper
/// Called from JIT for string * int operations
pub extern "C" fn rt_string_repeat(s: *mut PyObject, n: *mut PyObject) -> *mut PyObject;

/// String comparison helper
/// Returns -1, 0, or 1 for lexicographic comparison
pub extern "C" fn rt_string_compare(a: *mut PyObject, b: *mut PyObject) -> i64;

/// Power operation helper
pub extern "C" fn rt_power(base: *mut PyObject, exp: *mut PyObject) -> *mut PyObject;

/// Membership test helper
pub extern "C" fn rt_contains(container: *mut PyObject, item: *mut PyObject) -> i64;
```

### Component 2: JIT Code Generation Updates

**Purpose:** Update baseline and optimizing JIT to call runtime helpers instead of using placeholders.

**Changes to baseline.rs:**
```rust
// Before (placeholder):
DpbOpcode::BinaryAdd => {
    let result = builder.ins().iadd(a, b); // WRONG for strings
}

// After (runtime helper call):
DpbOpcode::BinaryAdd => {
    // Check if operands might be strings (or use generic path)
    let helper_addr = builder.ins().iconst(types::I64, rt_string_concat as i64);
    let result = builder.ins().call_indirect(sig, helper_addr, &[a, b]);
}
```

### Component 3: AOT Compilation Cache

**Purpose:** Persist compiled code to disk for faster subsequent loads.

**Interface:**
```rust
// runtime/dx-py-jit/src/aot.rs

pub struct AotCache {
    cache_dir: PathBuf,
}

impl AotCache {
    /// Get cached compiled code for a function
    pub fn get(&self, source_hash: &[u8; 32], func_name: &str) -> Option<CompiledCode>;
    
    /// Store compiled code in cache
    pub fn put(&self, source_hash: &[u8; 32], func_name: &str, code: &CompiledCode) -> Result<()>;
    
    /// Invalidate cache for a source file
    pub fn invalidate(&self, source_hash: &[u8; 32]) -> Result<()>;
}
```

### Component 4: C Extension Loader

**Purpose:** Load and initialize C extension modules (.pyd/.so files).

**Interface:**
```rust
// runtime/dx-py-ext-loader/src/loader.rs

pub struct ExtensionLoader {
    loaded_modules: HashMap<String, LoadedExtension>,
}

impl ExtensionLoader {
    /// Load a C extension module
    pub fn load(&mut self, path: &Path, name: &str) -> Result<PyModule, ExtensionError>;
    
    /// Check ABI compatibility
    pub fn check_abi(&self, path: &Path) -> Result<AbiInfo, ExtensionError>;
}

/// CPython C API function table
pub struct CApiTable {
    pub PyObject_GetAttr: extern "C" fn(*mut PyObject, *mut PyObject) -> *mut PyObject,
    pub PyObject_SetAttr: extern "C" fn(*mut PyObject, *mut PyObject, *mut PyObject) -> c_int,
    // ... 200+ more functions for NumPy compatibility
}
```

### Component 5: Module Execution Engine

**Purpose:** Execute module code and create proper function/class objects.

**Interface:**
```rust
// runtime/dx-py-modules/src/executor.rs

pub struct ModuleExecutor {
    vm: Arc<VirtualMachine>,
}

impl ModuleExecutor {
    /// Execute module code and populate namespace
    pub fn execute(&self, module: &mut PyModule, code: &CodeObject) -> Result<()>;
    
    /// Create a function object from code
    pub fn create_function(&self, code: &CodeObject, globals: &PyDict) -> PyFunction;
    
    /// Create a class object from code
    pub fn create_class(&self, name: &str, bases: &[PyObject], body: &CodeObject) -> PyClass;
}
```

### Component 6: Watch Mode Implementation

**Purpose:** Monitor file system and re-run affected tests.

**Interface:**
```rust
// test-runner/crates/dx-py-cli/src/watch.rs

pub struct WatchRunner {
    watcher: FileWatcher,
    dependency_graph: DependencyGraph,
    executor: TestExecutor,
}

impl WatchRunner {
    /// Start watch mode
    pub fn run(&mut self, root: &Path, filter: &TestFilter) -> Result<()>;
    
    /// Get tests affected by a file change
    pub fn affected_tests(&self, changed_file: &Path) -> Vec<TestId>;
    
    /// Re-run affected tests
    pub fn rerun_tests(&mut self, tests: &[TestId]) -> TestResults;
}
```

### Component 7: DPP Bytecode Compilation

**Purpose:** Pre-compile Python files when building packages.

**Interface:**
```rust
// package-manager/dx-py-package-manager/src/converter/bytecode.rs

pub struct BytecodeCompiler {
    python_version: PythonVersion,
}

impl BytecodeCompiler {
    /// Compile a Python source file to bytecode
    pub fn compile(&self, source: &str, filename: &str) -> Result<CodeObject>;
    
    /// Serialize bytecode to DPB format
    pub fn serialize(&self, code: &CodeObject) -> Vec<u8>;
}
```

### Component 8: Fixture Teardown Manager

**Purpose:** Execute fixture teardown in correct order with proper error handling.

**Interface:**
```rust
// test-runner/crates/dx-py-fixture/src/teardown.rs

pub struct TeardownManager {
    pending_teardowns: Vec<PendingTeardown>,
}

impl TeardownManager {
    /// Register a fixture for teardown
    pub fn register(&mut self, fixture: FixtureId, teardown_code: TeardownCode);
    
    /// Execute all pending teardowns in reverse order
    pub fn execute_all(&mut self) -> Vec<TeardownResult>;
    
    /// Execute teardowns for a specific scope
    pub fn execute_scope(&mut self, scope: FixtureScope) -> Vec<TeardownResult>;
}
```

## Data Models

### PyObject Representation

```rust
/// Core Python object representation
#[repr(C)]
pub struct PyObject {
    pub ob_refcnt: isize,
    pub ob_type: *mut PyTypeObject,
}

/// String object with inline data
#[repr(C)]
pub struct PyStringObject {
    pub ob_base: PyObject,
    pub length: usize,
    pub hash: i64,
    pub data: [u8; 0], // Flexible array member
}

/// Function object
#[repr(C)]
pub struct PyFunctionObject {
    pub ob_base: PyObject,
    pub code: *mut PyCodeObject,
    pub globals: *mut PyDictObject,
    pub defaults: *mut PyTupleObject,
    pub closure: *mut PyTupleObject,
    pub name: *mut PyStringObject,
}
```

### AOT Cache Format

```rust
/// AOT cache file header
#[repr(C)]
pub struct AotCacheHeader {
    pub magic: [u8; 4],        // "DXAO"
    pub version: u32,
    pub source_hash: [u8; 32], // BLAKE3 hash of source
    pub code_offset: u32,
    pub code_size: u32,
    pub reloc_offset: u32,
    pub reloc_count: u32,
}
```

### DPP Bytecode Section

```rust
/// DPP bytecode section entry
#[repr(C)]
pub struct DppBytecodeEntry {
    pub path_len: u16,
    pub path: [u8; 0],         // Variable length
    pub bytecode_offset: u64,
    pub bytecode_size: u64,
    pub source_hash: [u8; 32],
}
```

## Correctness Properties

*A property is a characteristic or behavior that should hold true across all valid executions of a system—essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.*

### Property 1: String Concatenation Correctness

*For any* two valid Python strings `a` and `b`, concatenating them with the `+` operator SHALL produce a string equal to CPython's result for the same operation.

**Validates: Requirements 1.1, 1.5**

### Property 2: String Repetition Correctness

*For any* valid Python string `s` and non-negative integer `n`, the operation `s * n` SHALL produce a string equal to CPython's result for the same operation.

**Validates: Requirements 1.2, 1.5**

### Property 3: Power Operation Correctness

*For any* valid Python numeric values `base` and `exp`, the operation `base ** exp` SHALL produce a result equal to CPython's result for the same operation.

**Validates: Requirements 2.1, 2.2, 2.4, 2.5**

### Property 4: Membership Test Correctness

*For any* valid Python container `c` and item `x`, the operation `x in c` SHALL return the same boolean result as CPython for the same operation.

**Validates: Requirements 3.1, 3.3, 3.4, 3.5, 3.6**

### Property 5: AOT Cache Round-Trip

*For any* compiled function, storing it in the AOT cache and loading it back SHALL produce functionally equivalent code that produces identical results.

**Validates: Requirements 4.1, 4.2, 4.3**

### Property 6: Module Import Completeness

*For any* valid Python module, after import, all functions and classes defined in the module SHALL be callable objects (not placeholder strings).

**Validates: Requirements 6.1, 6.2, 6.3, 6.4, 6.5**

### Property 7: Fixture Teardown Ordering

*For any* set of fixtures with dependencies, teardown SHALL execute in reverse order of setup, and all teardowns SHALL execute even if some fail.

**Validates: Requirements 9.1, 9.2, 9.3, 9.4**

### Property 8: Watch Mode Affected Test Detection

*For any* file change, the set of tests re-run SHALL include all tests that directly or transitively depend on the changed file.

**Validates: Requirements 7.2, 7.3**

### Property 9: DPP Bytecode Validity

*For any* Python source file, the bytecode stored in a DPP package SHALL be valid and produce the same execution results as compiling the source at runtime.

**Validates: Requirements 8.1, 8.3**

### Property 10: Error Recovery

*For any* JIT compilation failure, the runtime SHALL successfully fall back to interpreter mode and produce correct results.

**Validates: Requirements 11.1, 11.3**

## Error Handling

### JIT Compilation Failures

```rust
impl TieredJit {
    pub fn compile_with_fallback(&mut self, func_id: FunctionId, code: &CodeObject) -> ExecutionMode {
        match self.compile_code_object(func_id, CompilationTier::BaselineJit, code) {
            Ok(ptr) => ExecutionMode::Jit(ptr),
            Err(e) => {
                // Log the error for debugging
                log::warn!("JIT compilation failed for {:?}: {}", func_id, e);
                // Record failure to avoid retry
                self.record_compilation_failure(func_id, CompilationTier::BaselineJit, &e.to_string());
                // Fall back to interpreter
                ExecutionMode::Interpreter
            }
        }
    }
}
```

### C Extension Loading Failures

```rust
impl ExtensionLoader {
    pub fn load(&mut self, path: &Path, name: &str) -> Result<PyModule, ExtensionError> {
        // Check ABI compatibility first
        let abi = self.check_abi(path)?;
        if !abi.is_compatible() {
            return Err(ExtensionError::IncompatibleAbi {
                expected: ABI_VERSION,
                found: abi.version,
                module: name.to_string(),
            });
        }
        
        // Load the shared library
        let lib = unsafe { Library::new(path) }
            .map_err(|e| ExtensionError::LoadFailed {
                path: path.to_path_buf(),
                reason: e.to_string(),
            })?;
        
        // Find and call init function
        let init_fn = self.find_init_function(&lib, name)?;
        let module = unsafe { init_fn() };
        
        if module.is_null() {
            return Err(ExtensionError::InitFailed {
                module: name.to_string(),
            });
        }
        
        Ok(module)
    }
}
```

### Worker Crash Recovery

```rust
impl DaemonPool {
    pub fn execute_with_recovery(&mut self, test: &TestCase) -> TestResult {
        for attempt in 0..MAX_RETRIES {
            match self.execute(test) {
                Ok(result) => return result,
                Err(WorkerError::Crashed { worker_id }) => {
                    log::warn!("Worker {} crashed, restarting (attempt {})", worker_id, attempt + 1);
                    self.restart_worker(worker_id);
                }
                Err(e) => return TestResult::Error(e.to_string()),
            }
        }
        TestResult::Error("Worker crashed after max retries".to_string())
    }
}
```

## Testing Strategy

### Unit Tests

Unit tests verify individual components in isolation:

1. **Runtime Helpers**: Test each helper function with various inputs
2. **JIT Code Generation**: Verify generated code calls correct helpers
3. **AOT Cache**: Test serialization/deserialization round-trips
4. **Fixture Manager**: Test teardown ordering and error handling

### Property-Based Tests

Property-based tests verify correctness properties across many generated inputs:

1. **String Operations**: Generate random strings, compare DX-Py vs CPython results
2. **Power Operations**: Generate random numeric values, compare results
3. **Membership Tests**: Generate random containers and items, compare results
4. **Module Imports**: Generate random module structures, verify callable objects

**Property Test Configuration:**
- Minimum 100 iterations per property test
- Use `proptest` crate for Rust property testing
- Tag format: **Feature: dx-py-production-ready, Property {number}: {property_text}**

### Integration Tests

Integration tests verify end-to-end functionality:

1. **Flask Application**: Run a Flask hello world app
2. **Requests Library**: Make HTTP requests
3. **NumPy Operations**: Perform basic array operations
4. **Click CLI**: Run a CLI application

### Compatibility Tests

Compatibility tests verify CPython equivalence:

1. Run CPython test suite subset
2. Compare output for identical inputs
3. Verify error messages match

## See Also

- [Requirements Document](requirements.md)
- [Runtime README](../../../runtime/README.md)
- [Package Manager README](../../../package-manager/README.md)
- [Test Runner README](../../../test-runner/README.md)
