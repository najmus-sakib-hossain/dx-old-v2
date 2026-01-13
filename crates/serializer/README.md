# DX Serializer: LLM-Optimized Data Format

**Status**: Production Ready | **Tests**: 34 spec tests passing

---

## Two Simple Formats

| Format | Use Case | Performance |
|--------|----------|-------------|
| **DX LLM** | Text format for humans & LLMs | -25% tokens vs TOON, -63.5% vs JSON |
| **DX Machine** | Binary format for runtime | 0.70ns field access |

---

## Related: DX Markdown Context Compiler

DX Serializer powers the table format in **DX Markdown**, a Context Compiler that achieves **21-40% token savings** on Markdown documents:

```
  DX Markdown Context Compiler Benchmark
  ======================================

  +---------------------------------------------------------------------+
  | TOON.md (28.5 KB) -> DX_MARKDOWN.md                                 |
  +---------------------------------------------------------------------+
  | Tokenizer              |       Progress       |  Saved  |    Tokens     |
  +------------------------+----------------------+---------+---------------+
  | OpenAI cl100k (GPT-4)  | [################--] |  36.2%  | 11586 ->  7397 |
  | OpenAI o200k (GPT-4o)  | [################--] |  37.1%  | 11584 ->  7285 |
  | OpenAI p50k (GPT-3.5)  | [##################] |  40.5%  | 13599 ->  8093 |
  +------------------------+----------------------+---------+---------------+
  | Average                |                      |  36.8%  |               |
  +------------------------+----------------------+---------+---------------+
```

Tables in Markdown are converted to DX Serializer LLM format with SPACE separators:

**Input:**
```markdown
| Name | Role | Salary |
|------|------|--------|
| Alice | Engineer | 150000 |
| Bob | Designer | 120000 |
```

**Output:**
```
t:2(Name Role Salary)[
Alice Engineer 150000
Bob Designer 120000]
```

See: [DX Markdown README](../markdown/README.md)

---

## Token Efficiency Benchmarks

Tested on 7 real-world JSON datasets using multiple LLM tokenizers:

### Summary by Model

| Model           | Avg Original | Avg DX | Avg Savings |
|-----------------|--------------|--------|-------------|
| GPT-4o          | 5,496        | 1,465  | 73.3%       |
| o1              | 5,496        | 1,465  | 73.3%       |
| Claude Sonnet 4 | 5,785        | 1,541  | 73.4%       |
| Gemini 3        | 6,281        | 1,674  | 73.3%       |

### Per-File Results

| File                | Format | Original | DX    | Savings |
|---------------------|--------|----------|-------|---------|
| analytics.json      | JSON   | 2,383    | 544   | 77.2%   |
| event-logs.json     | JSON   | 4,980    | 170   | 96.6%   |
| github.json         | JSON   | 10,905   | 5,287 | 51.5%   |
| nested-config.json  | JSON   | 719      | 251   | 65.1%   |
| nested.json         | JSON   | 8,728    | 846   | 90.3%   |
| tabular.json        | JSON   | 5,263    | 1,692 | 67.9%   |

### Benchmark Methodology

To reproduce these benchmarks:

```bash
# Run DX Serializer benchmark
dx dxs benchmark essence/

# Run both DX Markdown and DX Serializer benchmarks
./scripts/benchmark.sh -v
```

**Source data**: `essence/datasets/` directory contains the JSON files used in benchmarks.

**Tokenizers used**:
- OpenAI cl100k_base (GPT-4, GPT-3.5-turbo)
- OpenAI o200k_base (GPT-4o, o1)
- Anthropic Claude tokenizer
- Google Gemini tokenizer

### Comparison with Other Formats

| Format | Tokens | vs JSON | vs TOON |
|--------|--------|---------|---------|
| JSON | 32,863 | -- | +105.5% |
| JSON compact | 22,417 | -31.8% | +40.2% |
| YAML | 29,310 | -10.8% | +83.3% |
| XML | 37,574 | +14.3% | +135.0% |
| TOON | 15,991 | -51.3% | -- |
| **DX Serializer** | **11,994** | **-63.5%** | **-25.0%** |

### By Structure Type

| Structure | TOON | DX Serializer | Difference |
|-----------|------|---------------|------------|
| Mixed (nested/semi-uniform) | 8,412 | 4,542 | -46.0% |
| Flat (tabular) | 7,579 | 7,447 | -1.7% |

---

## Quick Start

```rust
use serializer::{DxDocument, DxLlmValue, DxSection};
use serializer::{document_to_llm, llm_to_document};  // LLM format
use serializer::zero::DxZeroBuilder;                  // Machine format

// Create a document
let mut doc = DxDocument::new();
doc.context.insert("name".to_string(), DxLlmValue::Str("MyApp".to_string()));
doc.context.insert("version".to_string(), DxLlmValue::Str("1.0.0".to_string()));

// Convert to DX LLM format (text)
let llm_text = document_to_llm(&doc);

// Convert to DX Machine format (binary)
let mut buffer = Vec::new();
let mut builder = DxZeroBuilder::new(&mut buffer, 8, 1);
builder.write_u64(0, 12345);
builder.write_string(8, "MyApp");
builder.finish();
```

---

## Format Details

### DX LLM Format (Text)

Token-optimized text format for humans and LLMs:

```
nm|MyApp
v|1.0.0
ac|+
#d(id|nm|score)
1|Alice|95.5
2|Bob|87.0
```

**Features:**
- Root-level key|value pairs for config (no `#c:` prefix needed)
- `+` / `-` for booleans (vs `true`/`false`)
- `~` for null
- `*a,b,c` for arrays
- `^ref` for references
- `#:key|value` for reference definitions
- `#<letter>(schema)` for data sections
- Abbreviated keys (`nm` -> name, `v` -> version)

**Legacy Support:**
- `#c:key|val;key|val` format is still supported for backward compatibility

### DX Machine Format (Binary)

Zero-copy binary format for runtime:

```
+-------------------------------------------+
| HEADER (4 bytes)                          |
| - Magic: 0x5A 0x44 ("ZD")                 |
| - Version: 0x01                           |
| - Flags: endianness, heap, etc.           |
+-------------------------------------------+
| FIXED SECTION (variable size)             |
| - Primitive fields packed                 |
+-------------------------------------------+
| VARIABLE SLOTS (16 bytes x N)             |
| - Inline (<=14 bytes): [len, data, 0x00]  |
| - Heap (>14 bytes): [offset, len, 0xFF]   |
+-------------------------------------------+
| HEAP SECTION (variable size)              |
| - Contiguous packed data                  |
+-------------------------------------------+
```

**Features:**
- Sub-nanosecond field access via direct memory mapping
- Zero-copy deserialization
- Inline strings (<=14 bytes, no pointer chase)
- Little-endian encoding

---

## Test Coverage

34 comprehensive tests ensure correctness:

| Category | Tests | Coverage |
|----------|-------|----------|
| LLM Format | 8 | Empty, strings, numbers, booleans, nulls, arrays, tables, round-trip |
| Machine Format | 6 | Empty, all types, header, round-trip, tables, unicode |
| Zero-Copy | 6 | Primitives, floats, inline strings, heap strings, memory access |
| Cross-Format | 2 | LLM to Machine conversion, data preservation |
| Edge Cases | 5 | Empty strings, large numbers, many fields, large tables, nested arrays |
| Platform | 3 | Endianness, alignment, UTF-8 encoding |
| Performance | 3 | LLM speed, Machine speed, Zero-copy speed |

Run tests:
```bash
cargo test --package serializer --test dx_format_spec
```

---

## Installation

```toml
[dependencies]
serializer = { path = "crates/serializer" }
```

---

## dx Format (Token-Efficient LLM Format)

The **dx format** is a token-efficient serialization format designed for LLM context windows:

### Core Principles

- **SPACE** separates items (not commas!)
- **EQUALS** binds key to value tightly: `key=value` (no spaces around `=`!)
- **QUOTES** only for strings with spaces: `"Hello World"`
- **NO** commas, NO colons, NO indentation

### Quick Examples

```dx
// Objects
config[host=localhost port=8080 debug=true]

// Simple Arrays
friends=ana luis sam

// Tabular Data
metrics(date views clicks)[
2025-01-01 5200 180
2025-01-02 6100 220]

// Nested Objects
logs(timestamp level error(message retryable))[
"2025-01-15T10:24:12Z" error ("Database timeout" true)]
```

### Token Savings

```
+-------------------------------------------------------------+
|  key = value    ->  3+ tokens  (key, space, =, space, value)|
|  key=value      ->  1-2 tokens (often single token!)        |
|                                                             |
|  Savings: ~50% on key-value pairs                           |
+-------------------------------------------------------------+
```

### Usage

```rust
use serializer::{parse_dx_format, serialize_dx_format};
use serializer::{DxFormatValue, FieldDef, serialize_object, serialize_table};
use indexmap::IndexMap;

// Parse dx format
let input = "config[host=localhost port=8080]";
let values = parse_dx_format(input)?;

// Create and serialize objects
let mut obj = IndexMap::new();
obj.insert("host".into(), DxFormatValue::String("localhost".into()));
obj.insert("port".into(), DxFormatValue::Number(8080.0));
let output = serializer::llm::dx_format::serialize_object("config", &obj);
// Output: config[host=localhost port=8080]
```

---

## Format Conversion

Seamless conversion between all formats:

```rust
use serializer::{
    // LLM format
    document_to_llm, llm_to_document,
    llm_to_human, human_to_llm,
    
    // Machine format
    document_to_machine, machine_to_document,
    
    // Cross-format
    llm_to_machine, machine_to_llm,
};

// LLM <-> Human (for editors)
let human = llm_to_human(&llm_input)?;
let llm = human_to_llm(&human_input)?;

// LLM <-> Machine (for runtime)
let machine = llm_to_machine(&llm_input)?;
let llm = machine_to_llm(&machine)?;
```

---

## Security & Robustness

| Limit | Value | Purpose |
|-------|-------|---------|
| `MAX_INPUT_SIZE` | 100 MB | Prevents memory exhaustion |
| `MAX_RECURSION_DEPTH` | 1000 levels | Prevents stack overflow |
| `MAX_TABLE_ROWS` | 10 million | Prevents DoS attacks |

---

## Safety

DX Serializer uses `unsafe` code in performance-critical paths for zero-copy deserialization and SIMD optimizations. All unsafe code is carefully documented and isolated to specific modules.

### Unsafe Code Locations

All unsafe code is isolated to the following modules:

1. **`zero/` module**: Zero-copy binary format operations
   - `zero/quantum.rs`: Compile-time offset calculations with unchecked accessors
   - `zero/simd.rs`: SSE4.2 SIMD string comparison
   - `zero/simd512.rs`: AVX-512 bulk operations
   - `zero/safe_deserialize.rs`: Validated pointer casting for deserialization

2. **`io/iocp.rs`**: Windows IOCP async I/O (Windows-only, behind `async-io` feature)

3. **`utf8.rs`**: Manual UTF-8 validation with `from_utf8_unchecked`

### Safety Invariants

All unsafe operations maintain the following invariants:

#### Zero-Copy Deserialization (`zero/safe_deserialize.rs`)

- **Bounds checking**: All pointer casts are preceded by `check_bounds()` validation
- **Alignment checking**: All typed reads verify alignment via `check_alignment()`
- **Lifetime safety**: References are tied to the buffer lifetime via `&'a`

#### SIMD Operations (`zero/simd.rs`, `zero/simd512.rs`)

- **Target feature guards**: All SIMD functions are marked with `#[target_feature]`
- **Length validation**: All SIMD operations validate input length via `debug_assert!`
- **Unaligned loads**: Use `_loadu` intrinsics that handle unaligned data safely

#### Quantum Reader (`zero/quantum.rs`)

- **Compile-time offsets**: Unchecked accessors require caller to guarantee bounds
- **Documented preconditions**: All `_unchecked` methods document required invariants
- **Marked unsafe**: Functions with caller invariants are marked `unsafe fn`

#### UTF-8 Validation (`utf8.rs`)

- **Manual validation**: All bytes are validated before calling `from_utf8_unchecked`
- **Sequence checking**: Multi-byte sequences are validated per UTF-8 spec
- **Error reporting**: Invalid sequences return errors with byte offsets

### Thread Safety

- **Stateless parsing**: All parsers are stateless and safe to call from multiple threads
- **Immutable references**: Zero-copy readers use `&[u8]` which is `Send + Sync`
- **No shared mutable state**: No global mutable state in the library

### Testing

All unsafe code is covered by:

- **Unit tests**: Specific test cases for each unsafe operation
- **Property-based tests**: 1000+ iterations testing invariants with random inputs
- **Fuzzing targets**: Available in `fuzz/` directory (requires `cargo-fuzz`)

### Audit Status

Last safety audit: January 2026

All unsafe blocks include `// SAFETY:` comments explaining why the operation is safe.

---

## Limitations and Known Issues

### Format Limitations

- **DX-Apex decoder**: The DX-Apex format encoder is available, but the decoder is not yet implemented. Use DX LLM or DX Machine format for round-trip operations.
- **Legacy formats**: DX-Ultra, DX-Hyper, and DX-Apex are available behind the `legacy` feature flag but are not recommended for new projects. These formats may be deprecated in future versions.
- **Binary format portability**: DX Machine format uses little-endian encoding; big-endian systems require byte swapping.
- **Maximum string length**: Inline strings in Machine format are limited to 14 bytes; longer strings use heap allocation.

### Implementation Notes

- **Batch I/O operations**: The `io_uring`, `kqueue`, and `IOCP` backends currently fall back to sequential operations. True async batch operations are planned for a future release.
- **WASM support**: WASM bindings are available but may have different performance characteristics than native builds.

### Security Limits

The following limits are enforced to prevent resource exhaustion:

| Limit | Value | Error |
|-------|-------|-------|
| Maximum input size | 100 MB | `SecurityLimit` error |
| Maximum recursion depth | 1000 levels | `SecurityLimit` error |
| Maximum table rows | 10 million | `SecurityLimit` error |

Inputs exceeding these limits will return an error without allocating unbounded memory.

---

## Format Recommendation Guide

Choose the right format for your use case:

### Use DX LLM Format When:

- **Sending data to LLMs**: Optimized for token efficiency in context windows
- **Human-readable output needed**: Easy to read and edit manually
- **Debugging**: Text format makes inspection straightforward
- **Configuration files**: Compact and readable
- **Inter-process communication**: When text-based protocols are preferred

**Example use cases:**
- LLM prompts with structured data
- Configuration files
- Log output
- API responses where readability matters

### Use DX Machine Format When:

- **Performance is critical**: Sub-nanosecond field access
- **Memory efficiency matters**: Zero-copy deserialization
- **High-throughput systems**: Minimal parsing overhead
- **Binary protocols**: When binary format is acceptable
- **Caching**: Efficient storage and retrieval

**Example use cases:**
- In-memory caches
- High-frequency trading systems
- Game state serialization
- Database storage

### Quick Decision Matrix

| Requirement | Recommended Format |
|-------------|-------------------|
| LLM context window | DX LLM |
| Human editing | DX LLM |
| Maximum performance | DX Machine |
| Zero-copy access | DX Machine |
| Cross-language compatibility | DX LLM |
| Debugging ease | DX LLM |

---

## Summary

DX Serializer provides two complementary formats optimized for different use cases:

| Audience | Format | Key Benefit |
|----------|--------|-------------|
| **Humans** | DX LLM | Readable, editable, keyboard-only characters |
| **LLMs** | DX LLM | Token-efficient (25% fewer tokens than TOON) |
| **Machines** | DX Machine | Sub-nanosecond field access, zero-copy |

---

## License

MIT License
