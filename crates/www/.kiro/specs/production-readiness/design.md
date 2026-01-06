# Design Document: Production Readiness

## Overview

This design document outlines the architecture and implementation approach for making dx-www production-ready. The transformation involves completing unfinished implementations, establishing proper CI/CD infrastructure, improving error handling, and adding comprehensive testing.

The design prioritizes incremental improvements that can be validated independently, allowing the codebase to become progressively more production-ready without requiring a complete rewrite.

## Architecture

### Current State

```
┌─────────────────────────────────────────────────────────────────────┐
│                         dx-www Monorepo                              │
├─────────────────────────────────────────────────────────────────────┤
│  ┌─────────┐  ┌─────────┐  ┌─────────┐  ┌─────────┐  ┌─────────┐   │
│  │  core   │  │ binary  │  │ server  │  │ reactor │  │ client  │   │
│  │ (parser)│  │ (HTIP)  │  │  (SSR)  │  │  (I/O)  │  │ (WASM)  │   │
│  └────┬────┘  └────┬────┘  └────┬────┘  └────┬────┘  └────┬────┘   │
│       │            │            │            │            │         │
│       └────────────┴────────────┴────────────┴────────────┘         │
│                              │                                       │
│                    ┌─────────┴─────────┐                            │
│                    │  Supporting Crates │                            │
│                    │  (a11y, auth, db,  │                            │
│                    │   state, sync...)  │                            │
│                    └───────────────────┘                            │
└─────────────────────────────────────────────────────────────────────┘
```

### Target State

```
┌─────────────────────────────────────────────────────────────────────┐
│                    dx-www Production Monorepo                        │
├─────────────────────────────────────────────────────────────────────┤
│  Cargo.toml (workspace root)                                        │
│  ├── [workspace] members = [...]                                    │
│  ├── [workspace.package] version, edition, license                  │
│  └── [workspace.dependencies] shared deps                           │
├─────────────────────────────────────────────────────────────────────┤
│  .github/workflows/                                                  │
│  ├── ci.yml (fmt, clippy, test, build)                             │
│  ├── release.yml (publish to crates.io)                            │
│  └── bench.yml (performance regression)                             │
├─────────────────────────────────────────────────────────────────────┤
│  Core Pipeline (with OXC parser)                                    │
│  ┌─────────┐    ┌─────────┐    ┌─────────┐    ┌─────────┐          │
│  │  Parse  │───▶│ Analyze │───▶│ Codegen │───▶│ Binary  │          │
│  │  (OXC)  │    │(TreeShk)│    │ (HTIP)  │    │ (Delta) │          │
│  └─────────┘    └─────────┘    └─────────┘    └─────────┘          │
├─────────────────────────────────────────────────────────────────────┤
│  Runtime                                                             │
│  ┌─────────────────┐    ┌─────────────────┐                        │
│  │  Reactor (I/O)  │    │  Client (WASM)  │                        │
│  │  io_uring/epoll │    │  + JS Host Glue │                        │
│  │  kqueue/IOCP    │    │                 │                        │
│  └─────────────────┘    └─────────────────┘                        │
└─────────────────────────────────────────────────────────────────────┘
```

## Components and Interfaces

### 1. Parser Component (core/src/parser.rs)

**Current State:** Regex-based fallback parser with OXC feature flag

**Target State:** OXC-first parser with proper AST traversal

```rust
/// Parser interface
pub trait Parser {
    /// Parse a TSX/JSX file into a ParsedModule
    fn parse(&self, source: &str, path: &Path) -> Result<ParsedModule>;
    
    /// Parse with custom options
    fn parse_with_options(&self, source: &str, path: &Path, opts: ParseOptions) -> Result<ParsedModule>;
}

/// OXC-based parser implementation
pub struct OxcParser {
    allocator: oxc_allocator::Allocator,
}

impl Parser for OxcParser {
    fn parse(&self, source: &str, path: &Path) -> Result<ParsedModule> {
        // Full OXC AST parsing
    }
}

/// Parse options
pub struct ParseOptions {
    pub preserve_types: bool,
    pub extract_jsx: bool,
    pub validate_security: bool,
}
```

### 2. Tree Shaking Component (core/src/feature_tree_shaking.rs)

**Current State:** No-op implementation

**Target State:** Graph-based dead code elimination

```rust
/// Symbol usage graph for tree shaking
pub struct UsageGraph {
    /// All symbols in the module graph
    symbols: HashMap<SymbolId, Symbol>,
    /// Edges: symbol -> symbols it references
    edges: HashMap<SymbolId, HashSet<SymbolId>>,
    /// Entry point symbols (always retained)
    entry_points: HashSet<SymbolId>,
}

impl UsageGraph {
    /// Mark reachable symbols starting from entry points
    pub fn mark_reachable(&mut self) -> HashSet<SymbolId>;
    
    /// Remove unreachable symbols from modules
    pub fn shake(&self, modules: Vec<ParsedModule>) -> Vec<ParsedModule>;
    
    /// Report statistics
    pub fn stats(&self) -> TreeShakeStats;
}

pub struct TreeShakeStats {
    pub symbols_removed: usize,
    pub bytes_saved: usize,
    pub modules_affected: usize,
}
```

### 3. Delta Patching Component (binary/src/delta.rs)

**Current State:** Fully implemented with block-based algorithm

**Target State:** Add property tests and optimize for common cases

The delta module is already implemented with:
- Block-based hashing using BLAKE3
- COPY and LITERAL instructions
- Serialization/deserialization
- Base hash verification

### 4. Reactor I/O Component (reactor/src/)

**Current State:** Stub implementation with `ignite()` that loops forever

**Target State:** Platform-specific I/O backends

```rust
/// Platform-agnostic I/O driver trait
pub trait IoDriver: Send + Sync {
    /// Submit an I/O operation
    fn submit(&self, op: IoOp) -> Result<IoHandle>;
    
    /// Poll for completions
    fn poll(&self, timeout: Duration) -> Result<Vec<IoCompletion>>;
    
    /// Wake the driver from another thread
    fn wake(&self) -> Result<()>;
}

/// io_uring implementation (Linux 5.1+)
#[cfg(all(target_os = "linux", feature = "io_uring"))]
pub struct IoUringDriver { /* ... */ }

/// epoll implementation (Linux fallback)
#[cfg(target_os = "linux")]
pub struct EpollDriver { /* ... */ }

/// kqueue implementation (macOS/BSD)
#[cfg(any(target_os = "macos", target_os = "freebsd"))]
pub struct KqueueDriver { /* ... */ }

/// IOCP implementation (Windows)
#[cfg(target_os = "windows")]
pub struct IocpDriver { /* ... */ }
```

### 5. Client Runtime Component (client/)

**Current State:** WASM module with FFI imports but no JS host

**Target State:** Complete runtime with JavaScript glue

```javascript
// dx-client-host.js - JavaScript host functions
class DxClientHost {
    constructor(wasmModule) {
        this.wasm = wasmModule;
        this.nodes = new Map();
        this.templates = new Map();
        this.handlers = new Map();
    }
    
    // Template operations
    host_clone_template(id) { /* ... */ }
    host_cache_template(id, htmlPtr, htmlLen) { /* ... */ }
    
    // DOM operations
    host_append(parent, child) { /* ... */ }
    host_remove(node) { /* ... */ }
    host_set_text(node, ptr, len) { /* ... */ }
    host_set_attr(node, keyPtr, keyLen, valPtr, valLen) { /* ... */ }
    host_toggle_class(node, classPtr, classLen, enable) { /* ... */ }
    
    // Events
    host_listen(node, eventType, handlerId) { /* ... */ }
    
    // Debug
    host_log(val) { console.log('[dx-client]', val); }
}
```

### 6. CI/CD Pipeline (.github/workflows/)

```yaml
# ci.yml structure
name: CI
on: [push, pull_request]
jobs:
  fmt:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - run: cargo fmt --all -- --check
      
  clippy:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - run: cargo clippy --all-targets --all-features -- -D warnings
      
  test:
    strategy:
      matrix:
        os: [ubuntu-latest, macos-latest, windows-latest]
    runs-on: ${{ matrix.os }}
    steps:
      - uses: actions/checkout@v4
      - run: cargo test --all-features
      
  coverage:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: taiki-e/install-action@cargo-llvm-cov
      - run: cargo llvm-cov --all-features --codecov --output-path codecov.json
      - uses: codecov/codecov-action@v3
```

### 7. Workspace Configuration (Cargo.toml)

```toml
[workspace]
resolver = "2"
members = [
    "a11y", "auth", "binary", "cache", "client", "client-tiny",
    "core", "db", "db-teleport", "debug", "dom", "error",
    "fallback", "form", "framework-core", "guard", "interaction",
    "morph", "offline", "packet", "print", "query", "reactor",
    "rtl", "sched", "server", "state", "sync"
]

[workspace.package]
version = "0.1.0"
edition = "2024"
authors = ["dx-www contributors"]
license = "MIT OR Apache-2.0"
repository = "https://github.com/example/dx-www"
rust-version = "1.75"

[workspace.dependencies]
# Serialization
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"

# Async runtime
tokio = { version = "1.0", features = ["full"] }

# Error handling
anyhow = "1.0"
thiserror = "1.0"

# Hashing
blake3 = "1.5"

# Testing
proptest = "1.4"
```

## Data Models

### ParsedModule

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParsedModule {
    pub path: PathBuf,
    pub imports: Vec<ImportDecl>,
    pub exports: Vec<ExportDecl>,
    pub components: Vec<Component>,
    pub hash: String,
    pub source_map: Option<SourceMap>,
}
```

### HTIP Binary Format

```
┌─────────────────────────────────────────┐
│  HEADER (8 bytes)                       │
├─────────────────────────────────────────┤
│  - Magic: b"HTIP" (4 bytes)             │
│  - Version: u8                          │
│  - Flags: u8                            │
│  - Reserved: u16                        │
├─────────────────────────────────────────┤
│  TEMPLATE DEFINITIONS                   │
│  - OP_TEMPLATE_DEF (0x08)               │
│  - Template ID (u8)                     │
│  - HTML Length (u16)                    │
│  - HTML Bytes                           │
├─────────────────────────────────────────┤
│  INSTRUCTIONS                           │
│  - OP_CLONE (0x01): template_id         │
│  - OP_PATCH_TEXT (0x02): node, text     │
│  - OP_PATCH_ATTR (0x03): node, k, v     │
│  - OP_CLASS_TOGGLE (0x04): node, class  │
│  - OP_REMOVE (0x05): node               │
│  - OP_EVENT (0x06): node, type, handler │
│  - OP_EOF (0xFF)                        │
└─────────────────────────────────────────┘
```

### Delta Patch Format

```
┌─────────────────────────────────────────┐
│  HEADER (16 bytes)                      │
├─────────────────────────────────────────┤
│  - Magic: b"DXDL" (4 bytes)             │
│  - Version: 1 (1 byte)                  │
│  - Block Size: u16                      │
│  - Base Hash: [u8; 8]                   │
│  - Reserved: 1 byte                     │
├─────────────────────────────────────────┤
│  INSTRUCTIONS                           │
│  - 0x01 COPY: block_idx(u32)            │
│  - 0x02 LITERAL: len(u16) + data        │
└─────────────────────────────────────────┘
```



## Correctness Properties

*A property is a characteristic or behavior that should hold true across all valid executions of a system—essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.*

### Property 1: Parser Round-Trip Consistency

*For any* valid TSX/JSX source code, parsing with OXC then pretty-printing the AST SHALL produce output that, when parsed again, yields an equivalent AST.

This is the gold standard for parser correctness. If parse(print(parse(source))) == parse(source), the parser correctly captures all semantic information.

**Validates: Requirements 1.1, 1.2, 1.3, 1.4, 1.6**

### Property 2: Parser Error Location Accuracy

*For any* syntactically invalid TSX/JSX source, the parser SHALL return an error containing the line number and column number where the error was detected, and these coordinates SHALL point to a position within the source bounds.

**Validates: Requirements 1.5**

### Property 3: Tree Shaking Reachability Preservation

*For any* module graph with defined entry points, tree shaking SHALL preserve all symbols that are transitively reachable from entry points, and remove only symbols that are provably unreachable.

Formally: Let R = transitive_closure(entry_points, references). After shaking, all symbols in R remain, and no symbols outside R remain.

**Validates: Requirements 2.1, 2.2, 2.3, 2.5**

### Property 4: Tree Shaking Statistics Accuracy

*For any* tree shaking operation, the reported statistics (symbols_removed, bytes_saved) SHALL exactly match the actual difference between input and output.

**Validates: Requirements 2.4**

### Property 5: Delta Patch Round-Trip

*For any* pair of byte sequences (base, target), generating a delta patch from base to target and then applying that patch to base SHALL produce exactly the target sequence.

Formally: apply_delta(base, generate_delta(base, target)) == target

**Validates: Requirements 3.2, 3.4**

### Property 6: Delta Patch Efficiency

*For any* pair of byte sequences where the edit distance is less than 50% of the target length, the generated delta patch SHALL be smaller than the target length.

**Validates: Requirements 3.1, 3.5**

### Property 7: Delta Corruption Detection

*For any* valid delta patch, if any byte is modified, the apply_delta function SHALL return an error rather than silently producing incorrect output.

**Validates: Requirements 3.3**

### Property 8: Reactor I/O Callback Invocation

*For any* submitted I/O operation that completes (successfully or with error), the reactor SHALL invoke exactly one callback with the operation result.

**Validates: Requirements 4.6, 4.7**

### Property 9: Client HTIP Rendering Correctness

*For any* valid HTIP stream, the client runtime SHALL produce a DOM structure that matches the template definitions and instruction sequence in the stream.

**Validates: Requirements 8.2, 8.6**

### Property 10: Client Event Dispatch

*For any* registered event handler, when the corresponding DOM event fires, the client SHALL invoke the handler exactly once with the correct handler ID.

**Validates: Requirements 8.3**

### Property 11: Client Incremental Updates

*For any* state change, the client SHALL update only DOM nodes whose content depends on the changed state, leaving unaffected nodes untouched.

**Validates: Requirements 8.4**

### Property 12: A11y Rule Detection

*For any* JSX AST containing accessibility violations (missing alt, missing labels, invalid ARIA, heading skips), the A11y analyzer SHALL detect and report all violations.

**Validates: Requirements 11.2, 11.3, 11.4, 11.5**

### Property 13: A11y Error Report Completeness

*For any* detected accessibility violation, the error report SHALL contain: file path, line number, column number, rule violated, and suggested fix.

**Validates: Requirements 11.6**

## Error Handling

### Error Types

```rust
/// Core error type for dx-www
#[derive(Debug, thiserror::Error)]
pub enum DxError {
    #[error("Parse error at {file}:{line}:{column}: {message}")]
    Parse {
        file: PathBuf,
        line: usize,
        column: usize,
        message: String,
    },
    
    #[error("Security violation in {file}: {message}")]
    Security {
        file: PathBuf,
        message: String,
    },
    
    #[error("Tree shaking error: {0}")]
    TreeShake(String),
    
    #[error("Delta error: {0}")]
    Delta(#[from] DeltaError),
    
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    
    #[error("HTIP decode error: {0}")]
    HtipDecode(String),
}

#[derive(Debug, thiserror::Error)]
pub enum DeltaError {
    #[error("Invalid magic bytes")]
    InvalidMagic,
    
    #[error("Unsupported version: {0}")]
    UnsupportedVersion(u8),
    
    #[error("Base hash mismatch")]
    HashMismatch,
    
    #[error("Corrupted patch data")]
    Corrupted,
    
    #[error("Block index out of bounds: {0}")]
    BlockOutOfBounds(u32),
}
```

### Error Handling Strategy

1. **No panics in library code**: All fallible operations return `Result<T, E>`
2. **Descriptive errors**: Errors include context (file, line, column where applicable)
3. **Error propagation**: Use `?` operator consistently
4. **Expect for invariants**: Use `.expect("reason")` only for true invariants with clear messages

### Unwrap Elimination Plan

| Crate | Current .unwrap() | Target | Strategy |
|-------|-------------------|--------|----------|
| core | ~15 | 0 | Replace with `?` or `.ok_or()` |
| binary | ~8 | 0 | Replace with `?` |
| server | ~12 | 0 | Replace with `?` or `.expect()` for invariants |
| reactor | ~5 | 0 | Replace with `?` |
| client | 0 | 0 | Already clean (no_std) |

## Testing Strategy

### Dual Testing Approach

This project uses both unit tests and property-based tests:

- **Unit tests**: Verify specific examples, edge cases, and error conditions
- **Property tests**: Verify universal properties across randomly generated inputs

Both are complementary and necessary for comprehensive coverage.

### Property-Based Testing Configuration

- **Library**: `proptest` (already used in reactor, morph, db-teleport)
- **Minimum iterations**: 100 per property test
- **Shrinking**: Enabled for minimal counterexamples

### Test Organization

```
crate/
├── src/
│   └── lib.rs
├── tests/
│   ├── unit_tests.rs      # Specific examples
│   └── property_tests.rs  # Universal properties
└── proptest-regressions/  # Saved counterexamples
```

### Property Test Annotation Format

Each property test must reference its design document property:

```rust
// Feature: production-readiness, Property 5: Delta Patch Round-Trip
// Validates: Requirements 3.2, 3.4
proptest! {
    #[test]
    fn delta_roundtrip(base in any::<Vec<u8>>(), target in any::<Vec<u8>>()) {
        let patch = generate_delta(&base, &target)?;
        let result = apply_delta(&base, &patch)?;
        prop_assert_eq!(result, target);
    }
}
```

### Test Coverage Targets

| Component | Unit Test Coverage | Property Coverage |
|-----------|-------------------|-------------------|
| Parser | 80% | Properties 1, 2 |
| Tree Shaking | 75% | Properties 3, 4 |
| Delta | 90% | Properties 5, 6, 7 |
| Reactor | 70% | Property 8 |
| Client | 80% | Properties 9, 10, 11 |
| A11y | 85% | Properties 12, 13 |

### Integration Test Scenarios

1. **Hello World**: Minimal TSX → HTIP → DOM
2. **Counter App**: State management and event handling
3. **Form Validation**: Form inputs with validation
4. **Routing**: Multi-page navigation
5. **SSR Hydration**: Server render → client hydration
