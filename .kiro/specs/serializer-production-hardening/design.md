# Design Document: Serializer Production Hardening

## Overview

This design transforms dx-serializer from alpha to production-ready by:
1. Fixing all failing tests (5 tests currently broken)
2. Consolidating format proliferation (6+ formats → 2 primary)
3. Removing marketing language and dead code
4. Ensuring standalone publishability
5. Hardening security and error handling

The architecture maintains the existing "hub and spoke" model where all formats convert through `DxDocument`, while cleaning up the public API surface.

## Architecture

```
┌─────────────────────────────────────────────────────────────────┐
│                        Public API                                │
│  serialize() / deserialize() - Simple entry points              │
│  SerializerBuilder - Advanced configuration                      │
└─────────────────────────────────────────────────────────────────┘
                              │
                              ▼
┌─────────────────────────────────────────────────────────────────┐
│                      DxDocument (Hub)                            │
│  - context: HashMap<String, DxLlmValue>                         │
│  - sections: Vec<DxSection>                                      │
└─────────────────────────────────────────────────────────────────┘
                    ╱                    ╲
                   ╱                      ╲
                  ▼                        ▼
┌──────────────────────────┐    ┌──────────────────────────┐
│   DX LLM Format (Text)   │    │  DX Machine Format (Bin) │
│   - Token-efficient      │    │  - Zero-copy access      │
│   - Human-readable       │    │  - Sub-nanosecond reads  │
│   - LLM-friendly         │    │  - Runtime optimized     │
└──────────────────────────┘    └──────────────────────────┘
                    ╲                      ╱
                     ╲                    ╱
                      ▼                  ▼
┌─────────────────────────────────────────────────────────────────┐
│              Legacy Formats (behind feature flag)                │
│  DX-Ultra, DX-Hyper, DX-Apex - Deprecated, backward compat only │
└─────────────────────────────────────────────────────────────────┘
```

## Components and Interfaces

### 1. Simplified Public API

```rust
// Primary entry points (already exist, need verification)
pub fn serialize(doc: &DxDocument) -> String;
pub fn deserialize(input: &str) -> Result<DxDocument, ConvertError>;

// Builder for advanced use cases (already exists)
pub struct SerializerBuilder { ... }
impl SerializerBuilder {
    pub fn new() -> Self;
    pub fn indent_size(self, size: usize) -> Self;
    pub fn expand_keys(self, expand: bool) -> Self;
    pub fn for_humans(self) -> Self;
    pub fn for_llm(self) -> Self;
    pub fn build(self) -> Serializer;
}
```

### 2. Error Types (Already Well-Designed)

The existing `DxError` enum is comprehensive with:
- `SourceLocation` for line/column/offset
- `extract_snippet()` for context
- Resource limit errors (InputTooLarge, RecursionLimitExceeded, TableTooLarge)

No changes needed to error types - they already meet requirements.

### 3. Safety Module (Inline dx-safety)

The `safety` module is already inlined in `src/safety.rs`. Verify it provides:
- Input validation
- Recursion depth tracking
- Memory limit enforcement

### 4. Format Consolidation

Current state: 6+ formats (LLM, Machine, Ultra, Hyper, Apex, dx format)
Target state: 2 primary + legacy feature flag

```rust
// Primary formats (public)
pub use llm::{document_to_llm, llm_to_document};
pub use zero::DxZeroBuilder;

// Legacy formats (behind feature flag)
#[cfg(feature = "legacy")]
pub mod legacy;
```

## Data Models

### DxDocument (Existing - No Changes)

```rust
pub struct DxDocument {
    pub context: HashMap<String, DxLlmValue>,
    pub sections: Vec<DxSection>,
}

pub enum DxLlmValue {
    Str(String),
    Num(f64),
    Bool(bool),
    Array(Vec<DxLlmValue>),
    Object(HashMap<String, DxLlmValue>),
    Null,
}
```

### DxError (Existing - No Changes)

Already implements:
- `std::error::Error` via thiserror
- Location information (line, column, offset)
- Snippet extraction
- Resource limit errors

## Correctness Properties

*A property is a characteristic or behavior that should hold true across all valid executions of a system—essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.*

### Property 1: LLM Format Round-Trip Preservation

*For any* valid `DxDocument`, serializing to LLM format and deserializing back SHALL produce an equivalent document (context keys and values preserved).

**Validates: Requirements 1.2, 1.3, 1.5, 1.6**

### Property 2: Error Messages Contain Location Context

*For any* invalid input that causes a parse error, the resulting `DxError` SHALL contain:
- Line number (≥ 1)
- Column number (≥ 1)  
- Byte offset
- Non-empty snippet of problematic input

**Validates: Requirements 7.1, 7.2, 7.3**

### Property 3: Type Mismatch Errors Include Both Types

*For any* type mismatch error, the error message SHALL contain both the expected type name and the actual type name.

**Validates: Requirements 7.2**

### Property 4: Resource Limits Are Enforced

*For any* input exceeding resource limits:
- Input > MAX_INPUT_SIZE (100MB) → `InputTooLarge` error
- Recursion > MAX_RECURSION_DEPTH (1000) → `RecursionLimitExceeded` error
- Table rows > MAX_TABLE_ROWS (10M) → `TableTooLarge` error

**Validates: Requirements 15.1, 15.2, 15.3**

### Property 5: No Exponential Expansion (Billion Laughs Protection)

*For any* input with entity references or expansion patterns, the parser SHALL NOT expand content beyond a linear factor of input size.

**Validates: Requirements 15.4**

### Property 6: Invalid UTF-8 Returns Error with Offset

*For any* input containing invalid UTF-8 sequences, the parser SHALL return a `Utf8Error` containing the byte offset of the first invalid byte.

**Validates: Requirements 15.5**

### Property 7: Parser Thread Safety

*For any* set of concurrent parse operations on different inputs, all operations SHALL complete without data races or undefined behavior.

**Validates: Requirements 13.3**

### Property 8: API Returns Result (No Panics)

*For any* input (valid or invalid), public API functions SHALL return `Result` types and SHALL NOT panic.

**Validates: Requirements 11.4**

## Error Handling

### Error Categories

1. **Parse Errors**: Include location (line, column, offset) and snippet
2. **Type Errors**: Include expected and actual type names
3. **Resource Errors**: Include actual size/depth and maximum allowed
4. **I/O Errors**: Wrap underlying error with context

### Error Recovery

- Parse errors are not recoverable (return immediately)
- Type mismatches may be recoverable in lenient mode
- Resource limit errors are not recoverable

## Testing Strategy

### Dual Testing Approach

Both unit tests and property-based tests are required:

1. **Unit Tests**: Verify specific examples, edge cases, error conditions
2. **Property Tests**: Verify universal properties across all inputs

### Property-Based Testing Configuration

- Library: `proptest` (already in dev-dependencies)
- Minimum iterations: 100 per property
- Tag format: `Feature: serializer-production-hardening, Property N: description`

### Test Categories

| Category | Type | Coverage |
|----------|------|----------|
| Round-trip | Property | All valid documents |
| Error messages | Property | All invalid inputs |
| Resource limits | Property | Oversized inputs |
| Security | Property | Malicious inputs |
| Thread safety | Property | Concurrent access |
| API contracts | Unit | Specific examples |
| Regression | Unit | Previously failing tests |

### Existing Property Tests to Fix

The following property tests are currently failing and need fixes:
1. `wasm::property_tests::prop_llm_round_trip_context`
2. `wasm::property_tests::prop_llm_round_trip_booleans`

### New Property Tests to Add

1. Error location property test
2. Resource limit property test
3. UTF-8 validation property test

## Security Considerations

### Input Validation

- MAX_INPUT_SIZE: 100 MB (prevents memory exhaustion)
- MAX_RECURSION_DEPTH: 1000 (prevents stack overflow)
- MAX_TABLE_ROWS: 10 million (prevents OOM)

### Unsafe Code Audit

All `unsafe` blocks must have:
1. `// SAFETY:` comment explaining invariants
2. Minimal scope (isolated to specific modules)
3. Documentation of preconditions

### Fuzzing Targets

Required fuzz targets:
1. `fuzz_parse` - Main parser entry point
2. `fuzz_llm_to_document` - LLM format parser
3. `fuzz_machine_to_document` - Binary format parser

## CI/CD Configuration

### GitHub Actions Workflow

```yaml
jobs:
  test:
    strategy:
      matrix:
        os: [ubuntu-latest, macos-latest, windows-latest]
        rust: [1.85, stable]
    steps:
      - cargo test
      - cargo clippy -- -D warnings
      - cargo fmt -- --check
      - cargo doc --no-deps
```

### Performance Regression

- Run benchmarks on PR
- Compare against baseline
- Warn (not fail) on >10% regression
