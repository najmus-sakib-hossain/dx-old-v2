# Design Document: DX Markdown (DXM)

## Overview

DX Markdown (DXM) is a next-generation documentation format that achieves 73% token reduction compared to standard Markdown while providing sub-nanosecond field access through its binary format. Built on the proven DX Serializer architecture, DXM follows the same "hub and spoke" model where all formats convert through a common internal representation (`DxmDocument`).

The crate will be located at `crates/markdown/` and will integrate with the existing `dx-serializer` crate for binary format support and the `dx-cli` crate for command-line tools.

## Architecture

```
┌─────────────────────────────────────────────────────────────────────────────┐
│                           DXM Architecture                                   │
├─────────────────────────────────────────────────────────────────────────────┤
│                                                                             │
│  ┌─────────────┐     ┌─────────────┐     ┌─────────────┐                   │
│  │  Markdown   │     │  DXM Text   │     │  DXM Human  │                   │
│  │   Input     │     │   (LLM)     │     │   Format    │                   │
│  └──────┬──────┘     └──────┬──────┘     └──────┬──────┘                   │
│         │                   │                   │                           │
│         ▼                   ▼                   ▼                           │
│  ┌─────────────┐     ┌─────────────┐     ┌─────────────┐                   │
│  │  MD Parser  │     │ DXM Parser  │     │Human Parser │                   │
│  └──────┬──────┘     └──────┬──────┘     └──────┬──────┘                   │
│         │                   │                   │                           │
│         └───────────────────┼───────────────────┘                           │
│                             ▼                                               │
│                    ┌─────────────────┐                                      │
│                    │   DxmDocument   │  ◄── Internal Representation (Hub)  │
│                    │      (AST)      │                                      │
│                    └────────┬────────┘                                      │
│                             │                                               │
│         ┌───────────────────┼───────────────────┐                           │
│         ▼                   ▼                   ▼                           │
│  ┌─────────────┐     ┌─────────────┐     ┌─────────────┐                   │
│  │LLM Serializer│    │Human Formatter│   │Binary Builder│                  │
│  └──────┬──────┘     └──────┬──────┘     └──────┬──────┘                   │
│         │                   │                   │                           │
│         ▼                   ▼                   ▼                           │
│  ┌─────────────┐     ┌─────────────┐     ┌─────────────┐                   │
│  │  DXM Text   │     │  DXM Human  │     │ DXM Binary  │                   │
│  │   (LLM)     │     │   Format    │     │  (Machine)  │                   │
│  └─────────────┘     └─────────────┘     └─────────────┘                   │
│                                                                             │
└─────────────────────────────────────────────────────────────────────────────┘
```

## Components and Interfaces

### Core Types (`src/types.rs`)

```rust
/// The internal document representation (AST hub)
pub struct DxmDocument {
    /// Document metadata (Brain Header)
    pub meta: DxmMeta,
    /// Reference definitions
    pub refs: HashMap<String, String>,
    /// Document content nodes
    pub nodes: Vec<DxmNode>,
}

/// Document metadata for AI query planning
pub struct DxmMeta {
    /// DXM format version
    pub version: String,
    /// Total token count (LLM format)
    pub token_count: usize,
    /// Section hierarchy with byte offsets
    pub sections: Vec<SectionInfo>,
    /// Priority distribution
    pub priorities: PriorityDistribution,
}

/// A single node in the document tree
pub enum DxmNode {
    /// Header with level 1-6
    Header(HeaderNode),
    /// Paragraph with inline content
    Paragraph(Vec<InlineNode>),
    /// Code block with language
    CodeBlock(CodeBlockNode),
    /// Table with schema
    Table(TableNode),
    /// List (ordered or unordered)
    List(ListNode),
    /// Semantic block (warning, FAQ, quote, etc.)
    SemanticBlock(SemanticBlockNode),
    /// Horizontal rule
    HorizontalRule,
}

/// Header node with level and priority
pub struct HeaderNode {
    pub level: u8,  // 1-6
    pub content: Vec<InlineNode>,
    pub priority: Option<Priority>,
}

/// Inline content types
pub enum InlineNode {
    /// Plain text
    Text(String),
    /// Bold text (!)
    Bold(Vec<InlineNode>),
    /// Italic text (/)
    Italic(Vec<InlineNode>),
    /// Strikethrough (~)
    Strikethrough(Vec<InlineNode>),
    /// Inline code (@)
    Code(String),
    /// Reference usage (^key)
    Reference(String),
    /// Link with optional title
    Link { text: Vec<InlineNode>, url: String, title: Option<String> },
    /// Image
    Image { alt: String, url: String, title: Option<String> },
}

/// Code block with language annotation
pub struct CodeBlockNode {
    pub language: Option<String>,
    pub content: String,
    pub priority: Option<Priority>,
}

/// Table with typed schema
pub struct TableNode {
    pub schema: Vec<ColumnDef>,
    pub rows: Vec<Vec<CellValue>>,
}

/// Column definition
pub struct ColumnDef {
    pub name: String,
    pub type_hint: Option<TypeHint>,
}

/// List node
pub struct ListNode {
    pub ordered: bool,
    pub items: Vec<ListItem>,
}

/// Semantic block types
pub enum SemanticBlockType {
    Warning,  // #!
    FAQ,      // #?
    Quote,    // #>
    Info,     // #i
    Example,  // #x
}

/// Priority levels
pub enum Priority {
    Critical,  // !!!
    Important, // !!
    Low,       // !
}
```

### Parser Module (`src/parser.rs`)

```rust
/// DXM text parser
pub struct DxmParser {
    /// Current position in input
    pos: usize,
    /// Current line number
    line: usize,
    /// Current column number
    col: usize,
    /// Reference graph for resolution
    refs: HashMap<String, String>,
}

impl DxmParser {
    /// Parse DXM text into document AST
    pub fn parse(input: &str) -> Result<DxmDocument, ParseError>;
    
    /// Parse with SIMD acceleration (when available)
    #[cfg(target_arch = "x86_64")]
    pub fn parse_simd(input: &str) -> Result<DxmDocument, ParseError>;
}

/// Parse error with location information
pub struct ParseError {
    pub message: String,
    pub line: usize,
    pub column: usize,
    pub snippet: String,
    pub suggestions: Vec<String>,
}
```

### Serializer Module (`src/serializer.rs`)

```rust
/// LLM format serializer (token-optimized)
pub struct LlmSerializer {
    /// Whether to include brain header
    pub include_brain_header: bool,
    /// Priority filter level
    pub priority_filter: Option<Priority>,
    /// Whether to auto-generate references
    pub auto_refs: bool,
}

impl LlmSerializer {
    /// Serialize document to LLM format
    pub fn serialize(&self, doc: &DxmDocument) -> String;
    
    /// Serialize with token counting
    pub fn serialize_with_tokens(&self, doc: &DxmDocument) -> (String, usize);
}

/// Human format serializer (beautiful display)
pub struct HumanSerializer {
    /// Indentation width
    pub indent: usize,
    /// Whether to use Unicode box drawing
    pub unicode_tables: bool,
}

impl HumanSerializer {
    /// Serialize document to human-readable format
    pub fn serialize(&self, doc: &DxmDocument) -> String;
}
```

### Binary Module (`src/binary.rs`)

```rust
/// Binary format builder (zero-copy)
pub struct BinaryBuilder {
    buffer: Vec<u8>,
    string_heap: Vec<u8>,
}

impl BinaryBuilder {
    /// Build binary representation
    pub fn build(doc: &DxmDocument) -> Vec<u8>;
}

/// Binary format reader (zero-copy)
pub struct BinaryReader<'a> {
    data: &'a [u8],
}

impl<'a> BinaryReader<'a> {
    /// Create reader from bytes
    pub fn new(data: &'a [u8]) -> Result<Self, BinaryError>;
    
    /// Get field by index (0.70ns access)
    pub fn get_field(&self, index: usize) -> Option<&'a [u8]>;
    
    /// Get document metadata
    pub fn get_meta(&self) -> DxmMeta;
}
```

### Converter Module (`src/convert.rs`)

```rust
/// Convert Markdown to DXM
pub fn markdown_to_dxm(input: &str) -> Result<DxmDocument, ConvertError>;

/// Convert DXM to Markdown
pub fn dxm_to_markdown(doc: &DxmDocument) -> String;

/// Convert between DXM formats
pub fn convert(
    input: &str,
    from: Format,
    to: Format,
) -> Result<String, ConvertError>;

pub enum Format {
    Llm,
    Human,
    Machine,
    Markdown,
}
```

### Reference Graph (`src/refs.rs`)

```rust
/// Reference graph for URL/entity deduplication
pub struct ReferenceGraph {
    /// Key to value mappings
    refs: HashMap<String, String>,
    /// Usage counts for optimization
    usage_counts: HashMap<String, usize>,
}

impl ReferenceGraph {
    /// Define a reference
    pub fn define(&mut self, key: &str, value: &str);
    
    /// Resolve a reference
    pub fn resolve(&self, key: &str) -> Option<&str>;
    
    /// Auto-generate references for repeated content
    pub fn auto_generate(&mut self, doc: &DxmDocument);
    
    /// Generate sequential keys (A, B, C, ...)
    fn next_key(&mut self) -> String;
}
```

## Data Models

### DXM LLM Format Syntax

```
# Document structure
@dxm|1.0                    # Version header
@meta|tokens:1234|sections:5 # Brain header (optional)

# Reference definitions
#:doc|https://docs.example.com
#:repo|https://github.com/example

# Headers (1-6 levels)
1|Main Title !!!            # Level 1, critical priority
2|Section !!                # Level 2, important priority
3|Subsection !              # Level 3, low priority

# Inline styles
This is bold! text          # Bold (postfix !)
This is italic/ text        # Italic (postfix /)
This is struck~ text        # Strikethrough (postfix ~)
This is code@ text          # Inline code (postfix @)

# References
See the ^doc for details    # Reference usage

# Code blocks
@rust
fn main() {
    println!("Hello");
}
@

# Tables
#t(id|name|score)
1|Alice|95.5
2|Bob|87.0

# Lists
*First item
*Second item
*Third item

# Semantic blocks
#!This is a warning
#?This is a FAQ item
#>This is a quote
#iThis is info
#xThis is an example
```

### DXM Human Format Syntax

```
[meta]
version = 1.0
tokens = 1234

[refs]
doc = https://docs.example.com
repo = https://github.com/example

# Main Title [!!!]

This is **bold** text and *italic* text.

See the [docs](^doc) for details.

```rust
fn main() {
    println!("Hello");
}
```

┌─────┬───────┬───────┐
│ id  │ name  │ score │
├─────┼───────┼───────┤
│ 1   │ Alice │ 95.5  │
│ 2   │ Bob   │ 87.0  │
└─────┴───────┴───────┘

> [!WARNING]
> This is a warning

> [?FAQ]
> This is a FAQ item
```

### DXM Binary Format

```
┌─────────────────────────────────────────┐
│ HEADER (8 bytes)                        │
│ - Magic: 0x44 0x58 0x4D 0x42 ("DXMB")   │
│ - Version: u16                          │
│ - Flags: u16 (endianness, compression)  │
├─────────────────────────────────────────┤
│ META SECTION (variable)                 │
│ - Token count: u32                      │
│ - Section count: u16                    │
│ - Ref count: u16                        │
│ - Section offsets: [u32; section_count] │
├─────────────────────────────────────────┤
│ REFS SECTION (variable)                 │
│ - Key-value pairs with length prefixes  │
├─────────────────────────────────────────┤
│ NODES SECTION (variable)                │
│ - Node type tags + data                 │
│ - Inline strings (≤14 bytes)            │
│ - Heap pointers (>14 bytes)             │
├─────────────────────────────────────────┤
│ STRING HEAP (variable)                  │
│ - Contiguous packed strings             │
└─────────────────────────────────────────┘
```

## Correctness Properties

*A property is a characteristic or behavior that should hold true across all valid executions of a system—essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.*

### Property 1: DXM Parse-Print Round Trip

*For any* valid DXM text document, parsing it into a DxmDocument AST and then printing it back to DXM text, then parsing again SHALL produce an equivalent AST.

**Validates: Requirements 2.2**

### Property 2: Binary Format Round Trip

*For any* valid DxmDocument, serializing to Machine_Format (binary) and then deserializing SHALL produce an equivalent document.

**Validates: Requirements 5.7**

### Property 3: Markdown Conversion Round Trip

*For any* valid CommonMark Markdown document, converting to DXM and then back to Markdown SHALL preserve all semantic content (headers, paragraphs, code blocks, links, images, lists, tables).

**Validates: Requirements 6.6**

### Property 4: Three-Format Equivalence

*For any* valid DxmDocument, converting through any chain of format conversions (LLM → Human → Machine → LLM, etc.) SHALL preserve semantic content.

**Validates: Requirements 11.7**

### Property 5: Header Level Preservation

*For any* header with level L (1-6) in DXM format, parsing SHALL create a HeaderNode with level exactly equal to L.

**Validates: Requirements 1.2**

### Property 6: Inline Style Preservation

*For any* text with inline style markers (!, /, ~, @), parsing SHALL create the corresponding style nodes (Bold, Italic, Strikethrough, Code) with the correct content.

**Validates: Requirements 1.3**

### Property 7: Reference Resolution

*For any* document with reference definitions (#:key|value) and usages (^key), all usages SHALL resolve to their defined values, and undefined references SHALL produce errors.

**Validates: Requirements 7.1, 7.2, 7.3**

### Property 8: Token Efficiency

*For any* document with repeated URLs (appearing 2+ times), the LLM format output with auto-refs enabled SHALL have fewer tokens than the equivalent Markdown.

**Validates: Requirements 3.1, 3.3**

### Property 9: Priority Marker Attachment

*For any* node with a priority marker (!!!, !!, !), parsing SHALL attach the correct Priority enum value to that node.

**Validates: Requirements 1.9, 8.1**

### Property 10: Semantic Block Type Parsing

*For any* semantic block with prefix (#!, #?, #>, #i, #x), parsing SHALL create a SemanticBlockNode with the correct SemanticBlockType.

**Validates: Requirements 9.1, 9.2, 9.3, 9.4, 9.5**

### Property 11: Table Schema Preservation

*For any* table with schema (#t(col1|col2|...)) and data rows, parsing SHALL create a TableNode with the correct column definitions and row data.

**Validates: Requirements 1.7**

### Property 12: Error Location Accuracy

*For any* parse error, the reported line and column numbers SHALL accurately point to the location of the error in the input.

**Validates: Requirements 13.1, 13.2**

### Property 13: UTF-8 Validation

*For any* input containing invalid UTF-8 sequences, the parser SHALL reject the input with an appropriate error.

**Validates: Requirements 1.12, 15.5**

### Property 14: String Inlining

*For any* string of 14 bytes or less in the binary format, the string SHALL be stored inline (not on the heap).

**Validates: Requirements 5.3**

### Property 15: Brain Header Completeness

*For any* document serialized with brain header enabled, the header SHALL contain token count, section hierarchy, reference list, and priority distribution.

**Validates: Requirements 10.1, 10.2, 10.3, 10.4**

## Error Handling

### Parse Errors

```rust
pub enum ParseError {
    /// Invalid syntax at location
    InvalidSyntax {
        message: String,
        line: usize,
        column: usize,
        snippet: String,
    },
    /// Undefined reference
    UndefinedReference {
        key: String,
        line: usize,
        defined_refs: Vec<String>,
    },
    /// Invalid header level
    InvalidHeaderLevel {
        level: u8,
        line: usize,
    },
    /// Table column mismatch
    TableColumnMismatch {
        expected: usize,
        actual: usize,
        line: usize,
    },
    /// Invalid UTF-8
    InvalidUtf8 {
        position: usize,
    },
    /// Input too large
    InputTooLarge {
        size: usize,
        max: usize,
    },
    /// Recursion limit exceeded
    RecursionLimitExceeded {
        depth: usize,
        max: usize,
    },
}
```

### Conversion Errors

```rust
pub enum ConvertError {
    /// Parse error during conversion
    Parse(ParseError),
    /// Unsupported Markdown feature
    UnsupportedFeature {
        feature: String,
        suggestion: String,
    },
    /// Binary format error
    BinaryError {
        message: String,
    },
}
```

## Testing Strategy

### Unit Tests

Unit tests will cover specific examples and edge cases:

- Empty documents
- Single-node documents (header only, paragraph only, etc.)
- Escape sequences and special characters
- Unicode edge cases (emoji, RTL text, combining characters)
- Maximum nesting depth
- Large tables (boundary testing)
- Invalid inputs (malformed syntax, undefined refs)

### Property-Based Tests

Property-based tests will use the `proptest` crate with minimum 100 iterations per property:

1. **Round-trip properties** (Properties 1, 2, 3, 4)
   - Generate random valid documents
   - Convert through format chain
   - Verify equivalence

2. **Structural properties** (Properties 5, 6, 9, 10, 11)
   - Generate random nodes with specific attributes
   - Parse and verify attributes are preserved

3. **Reference properties** (Property 7)
   - Generate documents with random refs
   - Verify resolution and error handling

4. **Token efficiency** (Property 8)
   - Generate documents with repeated URLs
   - Compare token counts

5. **Error properties** (Properties 12, 13)
   - Generate invalid inputs
   - Verify error locations and messages

### Benchmark Tests

Performance benchmarks using `criterion`:

- Parse throughput (target: 100MB/s)
- Binary field access (target: 0.70ns)
- LLM serialization throughput (target: 50MB/s)
- Memory usage during parsing

### Fuzzing

Security fuzzing using `cargo-fuzz`:

- Random byte sequences
- Malformed UTF-8
- Deeply nested structures
- Large inputs

## File Structure

```
crates/markdown/
├── Cargo.toml
├── README.md
├── src/
│   ├── lib.rs           # Public API exports
│   ├── types.rs         # Core data types (DxmDocument, DxmNode, etc.)
│   ├── parser.rs        # DXM text parser
│   ├── serializer.rs    # LLM and Human format serializers
│   ├── binary.rs        # Binary format builder/reader
│   ├── convert.rs       # Format conversion functions
│   ├── refs.rs          # Reference graph
│   ├── markdown.rs      # Markdown parser/converter
│   ├── error.rs         # Error types
│   ├── simd.rs          # SIMD-accelerated parsing
│   └── token.rs         # Token counting utilities
├── tests/
│   ├── parser_tests.rs
│   ├── serializer_tests.rs
│   ├── binary_tests.rs
│   ├── convert_tests.rs
│   ├── props/           # Property-based tests
│   │   ├── round_trip_props.rs
│   │   ├── structure_props.rs
│   │   └── error_props.rs
│   └── fixtures/        # Test fixtures
│       ├── valid/
│       └── invalid/
└── benches/
    └── dxm_bench.rs
```
