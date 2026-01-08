# Design Document: Production Readiness

## Overview

This design document outlines the technical approach for making the dx-www codebase production-ready. The work is organized into five major areas:

1. **Implementation Completeness** - Closing all TODOs in critical paths
2. **Test Coverage** - Property-based and integration tests
3. **Documentation** - API docs and examples
4. **Validation & Security** - Binary validation and security hardening
5. **CI/CD** - Release automation

The design prioritizes correctness properties that can be verified through property-based testing, ensuring the framework behaves correctly across all inputs.

## Architecture

The dx-www framework follows a compilation pipeline architecture:

```
┌─────────────┐     ┌─────────────┐     ┌─────────────┐     ┌─────────────┐
│   TSX/JSX   │────▶│   Parser    │────▶│  Splitter   │────▶│   Codegen   │
│   Source    │     │   (OXC)     │     │             │     │   (HTIP)    │
└─────────────┘     └─────────────┘     └─────────────┘     └─────────────┘
                                                                   │
                                                                   ▼
┌─────────────┐     ┌─────────────┐     ┌─────────────┐     ┌─────────────┐
│   Browser   │◀────│   WASM      │◀────│   Server    │◀────│   Binary    │
│   DOM       │     │   Client    │     │   (Axum)    │     │   (.dxb)    │
└─────────────┘     └─────────────┘     └─────────────┘     └─────────────┘
```

## Components and Interfaces

### 1. Parser Module (`core/src/parser.rs`)

The parser transforms TSX/JSX source into a `ParsedModule` AST.

```rust
pub struct ParsedModule {
    pub path: PathBuf,
    pub imports: Vec<ImportDecl>,
    pub exports: Vec<ExportDecl>,
    pub components: Vec<Component>,
    pub hash: String,
}

pub fn parse_entry(
    entry: &Path,
    symbol_table: &SymbolTable,
    verbose: bool,
) -> Result<Vec<ParsedModule>>;

pub fn tree_shake(
    modules: Vec<ParsedModule>,
    verbose: bool,
) -> Result<Vec<ParsedModule>>;
```

**Changes Required:**
- Ensure all hook patterns are extracted correctly
- Improve error messages with line/column information
- Add pretty-printer for round-trip testing

### 2. Splitter Module (`core/src/splitter.rs`)

The splitter separates static templates from dynamic bindings.

```rust
pub struct Template {
    pub id: u32,
    pub html: String,
    pub slots: Vec<Slot>,
}

pub struct Binding {
    pub slot_id: u32,
    pub component: String,
    pub expression: String,
    pub dirty_bit: u8,
}

pub fn split_components(
    modules: Vec<ParsedModule>,
    verbose: bool,
) -> Result<(Vec<Template>, Vec<Binding>, StateSchema)>;
```

**Changes Required:**
- Replace dummy template generation with actual JSX parsing
- Implement conditional rendering detection
- Implement list rendering (map) detection
- Assign proper dirty bits to bindings

### 3. Delta Patch Module (`binary/src/delta.rs`)

The delta module generates and applies binary patches.

```rust
pub fn generate_delta(base: &[u8], target: &[u8]) -> Result<Vec<u8>>;
pub fn generate_delta_with_block_size(
    base: &[u8],
    target: &[u8],
    block_size: usize,
) -> Result<Vec<u8>>;
pub fn apply_delta(base: &[u8], patch: &[u8]) -> Result<Vec<u8>>;
```

**Changes Required:**
- Implement size comparison to return full target when patch is larger
- Implement patch chunk handling in WASM client

### 4. Morph Module (`morph/src/lib.rs`)

The morph module applies state changes to the DOM via dirty bit tracking.

```rust
pub enum BindingType {
    Text = 1,
    Attribute = 2,
    ClassToggle = 3,  // TODO: Implement
    Style = 4,        // TODO: Implement
}

pub fn patch<S: ComponentState>(&self, state: &S) -> Vec<RenderOp>;
```

**Changes Required:**
- Implement ClassToggle binding type
- Implement Style binding type
- Add tests for all binding types

### 5. Binary Validator (`binary/src/deserializer.rs`)

The validator ensures binary streams are valid before processing.

```rust
pub struct HtipStream<'a> {
    data: &'a [u8],
    header: HtipHeader,
}

impl<'a> HtipStream<'a> {
    pub fn new(data: &'a [u8], verifying_key: &VerifyingKey) -> Result<Self>;
}
```

**Changes Required:**
- Add CRC32 checksum validation
- Improve error types for specific failure modes

### 6. Storage Stats (`cache/src/storage/mod.rs`)

The storage module provides cache statistics.

```rust
pub struct StorageStats {
    pub indexeddb_size: u64,
    pub cache_api_size: u64,
    pub entry_count: u32,
}

pub async fn get_storage_stats() -> Result<StorageStats, JsValue>;
```

**Changes Required:**
- Implement actual IndexedDB size calculation
- Implement Cache API size calculation
- Implement entry counting

## Data Models

### HTIP Binary Format

```
┌─────────────────────────────────────────┐
│  HEADER (77 bytes fixed)                │
├─────────────────────────────────────────┤
│  - Magic: b"DXB1" (4 bytes)             │
│  - Version: 1 (1 byte)                  │
│  - Signature: Ed25519 (64 bytes)        │
│  - Template Count: u16                  │
│  - String Count: u32                    │
│  - Total Size: u32                      │
│  - CRC32 Checksum: u32 (NEW)            │
├─────────────────────────────────────────┤
│  STRING TABLE (variable)                │
├─────────────────────────────────────────┤
│  TEMPLATE DICTIONARY (variable)         │
├─────────────────────────────────────────┤
│  OPCODE STREAM (variable)               │
└─────────────────────────────────────────┘
```

### Delta Patch Format

```
┌─────────────────────────────────────────┐
│  HEADER                                 │
├─────────────────────────────────────────┤
│  - Magic: b"DXDP" (4 bytes)             │
│  - Version: 1 (1 byte)                  │
│  - Base Hash: BLAKE3 (32 bytes)         │
│  - Target Hash: BLAKE3 (32 bytes)       │
│  - Target Size: u32                     │
├─────────────────────────────────────────┤
│  OPERATIONS (variable)                  │
│  - Copy(offset, length)                 │
│  - Insert(data)                         │
└─────────────────────────────────────────┘
```

## Correctness Properties

*A property is a characteristic or behavior that should hold true across all valid executions of a system—essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.*

### Property 1: Parser Round-Trip Consistency

*For any* valid TSX source, parsing then pretty-printing then parsing again SHALL produce an equivalent AST (same component count, import count, export count, and content hash).

**Validates: Requirements 1.5**

### Property 2: Parser Error Location Accuracy

*For any* syntactically invalid TSX source, the parser SHALL return an error with line and column coordinates that are within the bounds of the source file.

**Validates: Requirements 1.3**

### Property 3: Parser Banned Keyword Detection

*For any* TSX source containing a banned keyword (eval, innerHTML, outerHTML, document.write, Function(, dangerouslySetInnerHTML, javascript:, data:text/html), the parser SHALL reject the source with a security error.

**Validates: Requirements 1.4**

### Property 4: Delta Patch Round-Trip

*For any* base and target byte sequences, generating a delta patch and applying it to the base SHALL produce a byte sequence identical to the target.

**Validates: Requirements 3.2, 3.3**

### Property 5: Delta Patch Size Bound

*For any* base and target byte sequences, the generated delta patch size SHALL be less than or equal to the target size plus a fixed header overhead.

**Validates: Requirements 3.1, 3.4**

### Property 6: Morph Dirty Bit Processing

*For any* dirty bit mask and binding map, the morph module SHALL generate exactly one RenderOp for each binding associated with each set dirty bit.

**Validates: Requirements 4.5**

### Property 7: Morph Binding Type Coverage

*For any* binding type (Text, Attribute, ClassToggle, Style), when the corresponding dirty bit is set, the morph module SHALL generate a RenderOp with the correct opcode.

**Validates: Requirements 4.1, 4.2, 4.3, 4.4**

### Property 8: Binary Validation Magic Bytes

*For any* byte sequence that does not start with b"DXB1", the binary validator SHALL return an InvalidMagic error.

**Validates: Requirements 5.1**

### Property 9: Binary Validation Version

*For any* byte sequence with valid magic but unsupported version, the binary validator SHALL return an UnsupportedVersion error.

**Validates: Requirements 5.2**

### Property 10: Binary Validation Signature

*For any* byte sequence with valid magic and version but invalid Ed25519 signature, the binary validator SHALL return a SignatureVerificationFailed error.

**Validates: Requirements 5.3**

### Property 11: Binary Validation Checksum

*For any* byte sequence with valid magic, version, and signature but invalid CRC32 checksum, the binary validator SHALL return a ChecksumMismatch error.

**Validates: Requirements 5.4**

### Property 12: Splitter No Dummy Templates

*For any* parsed component, the splitter SHALL NOT produce templates containing placeholder strings like "dummy", "TODO", or "placeholder".

**Validates: Requirements 2.4**

### Property 13: Splitter Conditional Binding Generation

*For any* component containing conditional rendering (&&, ternary), the splitter SHALL generate at least one binding entry with a conditional flag.

**Validates: Requirements 2.2**

### Property 14: Splitter Iteration Binding Generation

*For any* component containing list rendering (.map()), the splitter SHALL generate at least one binding entry with an iteration flag.

**Validates: Requirements 2.3**

## Error Handling

### Error Types

```rust
#[derive(Debug, thiserror::Error)]
pub enum DxError {
    // Parser errors
    #[error("Parse error at {file}:{line}:{column}: {message}")]
    ParseError {
        file: PathBuf,
        line: usize,
        column: usize,
        message: String,
    },
    
    #[error("Security violation in {file}: banned keyword '{keyword}' detected")]
    SecurityViolation {
        file: PathBuf,
        keyword: String,
    },
    
    // Binary errors
    #[error("Invalid magic bytes: expected DXB1")]
    InvalidMagic,
    
    #[error("Unsupported version: {0}")]
    UnsupportedVersion(u8),
    
    #[error("Signature verification failed")]
    SignatureVerificationFailed,
    
    #[error("Checksum mismatch: expected {expected}, got {actual}")]
    ChecksumMismatch { expected: u32, actual: u32 },
    
    // Delta errors
    #[error("Delta patch corrupted")]
    DeltaCorrupted,
    
    #[error("Base hash mismatch")]
    BaseHashMismatch,
}
```

### Error Recovery Strategy

1. **Parser Errors**: Fail fast with detailed location information
2. **Binary Validation Errors**: Reject the stream, do not attempt partial processing
3. **Delta Errors**: Fall back to full binary download
4. **Runtime Errors**: Isolate to component via error boundaries

## Testing Strategy

### Unit Tests

Unit tests verify specific examples and edge cases:

- Parser: Test each hook type extraction
- Splitter: Test conditional and iteration detection
- Delta: Test edge cases (empty, identical, completely different)
- Morph: Test each binding type
- Validator: Test each validation step

### Property-Based Tests

Property-based tests verify universal properties using `proptest`:

```rust
proptest! {
    #![proptest_config(ProptestConfig::with_cases(100))]
    
    // Property 1: Parser Round-Trip
    #[test]
    fn parser_roundtrip(source in valid_tsx_component()) {
        let ast1 = parse(&source)?;
        let printed = pretty_print(&ast1);
        let ast2 = parse(&printed)?;
        prop_assert_eq!(ast1.components.len(), ast2.components.len());
    }
    
    // Property 4: Delta Round-Trip
    #[test]
    fn delta_roundtrip(base in vec(any::<u8>(), 0..10000), 
                       target in vec(any::<u8>(), 0..10000)) {
        let patch = generate_delta(&base, &target)?;
        let result = apply_delta(&base, &patch)?;
        prop_assert_eq!(result, target);
    }
}
```

### Integration Tests

Integration tests verify the full pipeline:

1. Compile TSX → HTIP binary
2. Serve binary via HTTP
3. Load in headless browser
4. Verify DOM matches expected output

### Benchmark Tests

Benchmark tests track performance:

- Parser throughput (lines/sec, bytes/sec)
- Delta generation/application speed
- SSR rendering time
- WASM initialization time

## Implementation Notes

### Priority Order

1. **Critical Path TODOs** (blocks production use)
   - JSX splitter proper implementation
   - Morph ClassToggle/Style bindings
   - CRC32 checksum validation

2. **Test Coverage** (ensures correctness)
   - Property tests for all properties
   - Server integration tests
   - E2E tests

3. **Documentation** (enables adoption)
   - API rustdoc
   - Example applications

4. **Polish** (improves experience)
   - Error messages
   - Storage stats
   - Performance tracking

### Dependencies

- `proptest` 1.4 for property-based testing
- `crc32fast` for CRC32 checksum
- `axum-test` for server integration tests
- `headless_chrome` or `playwright` for E2E tests
