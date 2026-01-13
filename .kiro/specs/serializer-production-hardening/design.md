# Design Document: Serializer Production Hardening

## Overview

This design transforms the dx-serializer crate from alpha quality to production-ready status. The core architecture remains sound - the issues are primarily around test failures, documentation quality, format proliferation, and publishability.

The transformation follows a "fix, consolidate, document" approach:
1. Fix the 5 failing tests by correcting format conversion logic
2. Consolidate 6+ formats down to 2 primary formats with legacy feature flag
3. Remove marketing language and add honest documentation
4. Ensure standalone publishability by inlining dx-safety

## Architecture

The existing architecture is well-designed with clear separation:

```
┌─────────────────────────────────────────────────────────────────┐
│                        Public API                                │
│  serialize() / deserialize() - Simple entry points              │
│  DxLlmFormat / DxMachineFormat - Two primary formats            │
├─────────────────────────────────────────────────────────────────┤
│                     Format Layer                                 │
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────────────┐  │
│  │  LLM Format  │  │Machine Format│  │  Legacy (feature)    │  │
│  │  (text)      │  │  (binary)    │  │  Ultra/Hyper/Apex    │  │
│  └──────────────┘  └──────────────┘  └──────────────────────┘  │
├─────────────────────────────────────────────────────────────────┤
│                   Core Document Model                            │
│  DxDocument { context, refs, sections }                         │
├─────────────────────────────────────────────────────────────────┤
│                    Parser / Encoder                              │
│  parse() → DxValue    encode() → bytes                          │
├─────────────────────────────────────────────────────────────────┤
│                   Security Layer                                 │
│  Input limits, recursion guards, UTF-8 validation               │
└─────────────────────────────────────────────────────────────────┘
```

## Components and Interfaces

### 1. Simplified Public API

```rust
// Primary entry points (new)
pub fn serialize<T: Serialize>(value: &T) -> Result<String, DxError>;
pub fn deserialize<T: DeserializeOwned>(input: &str) -> Result<T, DxError>;

// Format-specific (existing, cleaned up)
pub fn to_llm(doc: &DxDocument) -> String;
pub fn from_llm(input: &str) -> Result<DxDocument, DxError>;
pub fn to_machine(doc: &DxDocument) -> Vec<u8>;
pub fn from_machine(input: &[u8]) -> Result<DxDocument, DxError>;

// Legacy formats (behind feature flag)
#[cfg(feature = "legacy")]
pub mod legacy {
    pub fn to_ultra(doc: &DxDocument) -> String;
    pub fn to_hyper(doc: &DxDocument) -> String;
    pub fn to_apex(doc: &DxDocument) -> String;
}
```

### 2. Error Types (Enhanced)

```rust
#[derive(Debug, Error)]
pub enum DxError {
    #[error("Parse error at line {line}, column {column}: {message}")]
    Parse {
        message: String,
        line: usize,
        column: usize,
        byte_offset: usize,
        snippet: String,  // Up to 50 chars of context
    },
    
    #[error("Type mismatch: expected {expected}, found {actual}")]
    TypeMismatch {
        expected: String,
        actual: String,
    },
    
    #[error("Security limit exceeded: {limit_name} ({value} > {max})")]
    SecurityLimit {
        limit_name: String,
        value: usize,
        max: usize,
    },
    
    #[error("Invalid UTF-8 at byte offset {offset}")]
    InvalidUtf8 { offset: usize },
    
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
}
```

### 3. Security Constants

```rust
// Already defined in error.rs, ensure they're enforced
pub const MAX_INPUT_SIZE: usize = 100 * 1024 * 1024;  // 100 MB
pub const MAX_RECURSION_DEPTH: usize = 1000;
pub const MAX_TABLE_ROWS: usize = 10_000_000;  // 10M rows
```

### 4. Test Fixes

The 5 failing tests have these root causes:

1. **test_llm_human_round_trip**: The LLM parser doesn't recognize the new format `nm|Test\nct|42` (without `#c:` prefix). Fix: Update `is_llm_format()` to handle root-level key|value pairs.

2. **test_special_values_conversion**: Boolean markers `|+` and `|-` are not being preserved through Human format conversion. Fix: Ensure HumanFormatter outputs `true`/`false` and HumanParser converts back to `+`/`-`.

3. **test_serializer_to_dense**: The assertion expects `#c:` in output but the new format doesn't use it. Fix: Update test to match new format behavior.

4. **prop_llm_round_trip_context**: Same issue as #1 - format detection.

5. **prop_llm_round_trip_booleans**: Same issue as #2 - boolean preservation.

## Data Models

### DxDocument (Existing)

```rust
pub struct DxDocument {
    pub context: IndexMap<String, DxLlmValue>,
    pub refs: IndexMap<String, String>,
    pub sections: IndexMap<char, DxSection>,
}

pub struct DxSection {
    pub schema: Vec<String>,
    pub rows: Vec<Vec<DxLlmValue>>,
}

pub enum DxLlmValue {
    Str(String),
    Num(f64),
    Bool(bool),
    Null,
    Arr(Vec<DxLlmValue>),
    Ref(String),
}
```

### Format Mapping

| LLM Format | Human Format | Machine Format |
|------------|--------------|----------------|
| `+` | `true` | `0x02 0x01` |
| `-` | `false` | `0x02 0x00` |
| `~` | `none` | `0x03` |
| `key\|value` | `key = value` | length-prefixed |

## Correctness Properties

*A property is a characteristic or behavior that should hold true across all valid executions of a system - essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.*

### Property 1: Round-Trip Preservation

*For any* valid DxDocument containing strings, numbers, booleans, nulls, arrays, and references, converting to LLM format and back to DxDocument SHALL produce a semantically equivalent document (same keys, same values, same structure).

**Validates: Requirements 1.2, 1.3, 1.5, 1.6**

### Property 2: Boolean Marker Preservation

*For any* DxDocument containing boolean values, converting to LLM format SHALL represent `true` as `+` and `false` as `-`, and converting from LLM format SHALL correctly interpret `+` as `true` and `-` as `false`.

**Validates: Requirements 1.3, 1.6**

### Property 3: Error Diagnostics Quality

*For any* invalid input that causes a parse error, the returned DxError SHALL contain: (a) line number ≥ 1, (b) column number ≥ 1, (c) byte offset ≥ 0, and (d) a non-empty snippet of the problematic input (up to 50 characters).

**Validates: Requirements 7.1, 7.2, 7.3**

### Property 4: Security Limits Enforcement

*For any* input that exceeds MAX_INPUT_SIZE, MAX_RECURSION_DEPTH, or MAX_TABLE_ROWS, the parser SHALL return a SecurityLimit error without allocating unbounded memory or causing stack overflow.

**Validates: Requirements 15.1, 15.2, 15.3, 15.4**

### Property 5: API Error Handling

*For any* error condition during parsing or serialization, the public API functions SHALL return `Result::Err` rather than panicking.

**Validates: Requirements 11.4**

### Property 6: Thread Safety

*For any* valid input, calling `parse()` concurrently from multiple threads SHALL not cause data races, undefined behavior, or inconsistent results.

**Validates: Requirements 13.3**

### Property 7: UTF-8 Validation

*For any* byte sequence containing invalid UTF-8, the parser SHALL return an InvalidUtf8 error with the byte offset of the first invalid byte.

**Validates: Requirements 15.5**

### Property 8: Machine Format Round-Trip

*For any* valid DxDocument, converting to Machine format (binary) and back SHALL produce a semantically equivalent document.

**Validates: Requirements 1.2**

## Error Handling

### Error Categories

1. **Parse Errors**: Invalid syntax, unexpected tokens, malformed input
2. **Type Errors**: Type mismatches during conversion
3. **Security Errors**: Input exceeds limits
4. **IO Errors**: File system or network issues
5. **Encoding Errors**: Invalid UTF-8 or binary format

### Error Recovery Strategy

- All errors are non-fatal (return Result, never panic)
- Errors include actionable context (line, column, snippet)
- Security errors are logged but don't expose internal state

## Testing Strategy

### Unit Tests

Unit tests verify specific examples and edge cases:

- Empty input handling
- Single key-value pairs
- Nested structures
- Special characters (quotes, pipes, newlines)
- Boundary values (max int, empty string)
- Error conditions (invalid syntax, type mismatches)

### Property-Based Tests

Property tests verify universal properties using proptest with minimum 100 iterations:

1. **Round-trip tests**: Generate random DxDocuments, convert through formats, verify equivalence
2. **Security tests**: Generate oversized/malicious inputs, verify rejection
3. **Error quality tests**: Generate invalid inputs, verify error contains required fields
4. **Thread safety tests**: Run parsing concurrently, verify no races

### Test Configuration

```rust
proptest! {
    #![proptest_config(ProptestConfig::with_cases(100))]
    
    // Feature: serializer-production-hardening, Property 1: Round-Trip Preservation
    #[test]
    fn prop_round_trip(doc in arb_dx_document()) {
        let llm = document_to_llm(&doc);
        let back = llm_to_document(&llm).unwrap();
        assert_eq!(doc.context.len(), back.context.len());
        // ... verify all fields
    }
}
```

### Fuzzing Targets

```
fuzz/
├── fuzz_targets/
│   ├── parse.rs          # Fuzz parse() entry point
│   ├── llm_to_doc.rs     # Fuzz llm_to_document()
│   └── machine_to_doc.rs # Fuzz machine_to_document()
```

## CI Pipeline Configuration

```yaml
# .github/workflows/ci.yml
name: CI
on: [push, pull_request]

jobs:
  test:
    strategy:
      matrix:
        os: [ubuntu-latest, macos-latest, windows-latest]
        rust: [1.85, stable]
    runs-on: ${{ matrix.os }}
    steps:
      - uses: actions/checkout@v4
      - uses: dtolnay/rust-toolchain@master
        with:
          toolchain: ${{ matrix.rust }}
          components: clippy, rustfmt
      - run: cargo fmt -- --check
      - run: cargo clippy -- -D warnings
      - run: cargo test --all-features
      - run: cargo doc --no-deps

  benchmark:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - run: cargo bench --no-run
      # Compare against baseline, warn on >10% regression
```

## Dependency Resolution

### dx-safety Inlining

The `dx-safety` crate provides:
- `SafeSlice` - bounds-checked slice access
- `SafeString` - validated string operations

These are small utilities (~200 lines). Options:
1. **Inline into serializer** (recommended) - Copy the code directly
2. **Publish dx-safety first** - Requires separate release process
3. **Make optional** - Feature flag for safety checks

Recommendation: Inline the code with attribution comment.

## Migration Path

### For Existing Users

1. **v0.1.0**: Current API preserved, tests fixed, docs cleaned
2. **v0.2.0**: Simplified API added, legacy formats behind feature flag
3. **v1.0.0**: Stable API, legacy formats deprecated

### Breaking Changes

- None in v0.1.0 (bug fixes only)
- v0.2.0: Legacy format functions moved to `legacy` module
- Format output may differ slightly (whitespace, ordering)
