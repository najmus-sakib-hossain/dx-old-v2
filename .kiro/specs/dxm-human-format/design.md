# Design Document: DXM Human Format Enhancement

## Overview

The DXM Human Format Enhancement extends the existing DX Markdown human format with advanced auto-formatting, enhanced table rendering, and VSCode extension integration. This design builds on the existing `crates/markdown/` implementation and the `extension/` VSCode extension.

The enhancement follows the same "hub and spoke" architecture as the base DXM crate, where all formats convert through the common `DxmDocument` AST. The human format serves as the primary editing experience, with automatic conversion to/from LLM format.

## Architecture

```
┌─────────────────────────────────────────────────────────────────────────────┐
│                    DXM Human Format Architecture                             │
├─────────────────────────────────────────────────────────────────────────────┤
│                                                                             │
│  ┌─────────────────────────────────────────────────────────────────────┐   │
│  │                      VSCode Extension Layer                          │   │
│  │  ┌──────────────┐  ┌──────────────┐  ┌──────────────┐               │   │
│  │  │Format Detector│  │Syntax Highlighter│ │Auto Formatter│            │   │
│  │  └──────┬───────┘  └──────┬───────┘  └──────┬───────┘               │   │
│  │         │                 │                 │                        │   │
│  │  ┌──────┴─────────────────┴─────────────────┴───────┐               │   │
│  │  │              DXM Document Manager                 │               │   │
│  │  └──────────────────────┬───────────────────────────┘               │   │
│  └─────────────────────────┼───────────────────────────────────────────┘   │
│                            │                                               │
│  ┌─────────────────────────┼───────────────────────────────────────────┐   │
│  │                    Rust Core (WASM)                                  │   │
│  │                         │                                            │   │
│  │         ┌───────────────┼───────────────┐                           │   │
│  │         ▼               ▼               ▼                           │   │
│  │  ┌─────────────┐ ┌─────────────┐ ┌─────────────┐                   │   │
│  │  │Human Parser │ │Human Formatter│ │Table Renderer│                 │   │
│  │  └──────┬──────┘ └──────┬──────┘ └──────┬──────┘                   │   │
│  │         │               │               │                           │   │
│  │         └───────────────┼───────────────┘                           │   │
│  │                         ▼                                           │   │
│  │                ┌─────────────────┐                                  │   │
│  │                │   DxmDocument   │  ◄── Internal AST (Hub)         │   │
│  │                │      (AST)      │                                  │   │
│  │                └────────┬────────┘                                  │   │
│  │                         │                                           │   │
│  │         ┌───────────────┼───────────────┐                           │   │
│  │         ▼               ▼               ▼                           │   │
│  │  ┌─────────────┐ ┌─────────────┐ ┌─────────────┐                   │   │
│  │  │LLM Serializer│ │Binary Builder│ │MD Converter │                  │   │
│  │  └─────────────┘ └─────────────┘ └─────────────┘                   │   │
│  └─────────────────────────────────────────────────────────────────────┘   │
│                                                                             │
└─────────────────────────────────────────────────────────────────────────────┘
```

## Components and Interfaces

### Enhanced Human Parser (`src/human_parser.rs`)

The existing `HumanParser` will be enhanced with additional capabilities:

```rust
/// Enhanced human format parser configuration.
#[derive(Debug, Clone)]
pub struct HumanParserConfig {
    /// Maximum input size (default: 100MB)
    pub max_input_size: usize,
    /// Whether to collect all errors or stop at first
    pub collect_all_errors: bool,
    /// Whether to allow GFM extensions
    pub allow_gfm: bool,
}

impl Default for HumanParserConfig {
    fn default() -> Self {
        Self {
            max_input_size: 100 * 1024 * 1024,
            collect_all_errors: true,
            allow_gfm: true,
        }
    }
}

impl HumanParser<'_> {
    /// Parse with custom configuration.
    pub fn parse_with_config(input: &str, config: HumanParserConfig) -> ParseResult<DxmDocument>;
    
    /// Parse GFM-style pipe table (| col1 | col2 |).
    fn parse_gfm_table(&mut self) -> ParseResult<DxmNode>;
    
    /// Parse Unicode box-drawing table.
    fn parse_unicode_table(&mut self) -> ParseResult<DxmNode>;
}
```

### Enhanced Human Formatter (`src/human_formatter.rs`)

New module for advanced formatting capabilities:

```rust
/// Human format formatter with auto-formatting support.
#[derive(Debug, Clone)]
pub struct HumanFormatter {
    /// Configuration options
    pub config: FormatterConfig,
}

/// Formatter configuration.
#[derive(Debug, Clone)]
pub struct FormatterConfig {
    /// Indentation width (spaces)
    pub indent_width: usize,
    /// Use Unicode box-drawing for tables
    pub unicode_tables: bool,
    /// Column padding for table alignment
    pub table_padding: usize,
    /// Align numeric columns to the right
    pub align_numbers_right: bool,
    /// Add blank lines between sections
    pub section_spacing: bool,
    /// Maximum line width (0 = no limit)
    pub max_line_width: usize,
}

impl Default for FormatterConfig {
    fn default() -> Self {
        Self {
            indent_width: 2,
            unicode_tables: true,
            table_padding: 1,
            align_numbers_right: true,
            section_spacing: true,
            max_line_width: 0,
        }
    }
}

impl HumanFormatter {
    /// Create formatter with default config.
    pub fn new() -> Self;
    
    /// Create formatter with custom config.
    pub fn with_config(config: FormatterConfig) -> Self;
    
    /// Format a document to human-readable string.
    pub fn format(&self, doc: &DxmDocument) -> String;
    
    /// Format a single node.
    pub fn format_node(&self, node: &DxmNode) -> String;
    
    /// Format a table with Unicode box-drawing.
    pub fn format_table_unicode(&self, table: &TableNode) -> String;
    
    /// Format a table with ASCII characters.
    pub fn format_table_ascii(&self, table: &TableNode) -> String;
    
    /// Calculate optimal column widths.
    fn calculate_column_widths(&self, table: &TableNode) -> Vec<usize>;
}
```

### Table Renderer (`src/table_renderer.rs`)

Dedicated module for advanced table rendering:

```rust
/// Unicode box-drawing characters for table rendering.
pub mod box_chars {
    pub const TOP_LEFT: char = '┌';
    pub const TOP_RIGHT: char = '┐';
    pub const BOTTOM_LEFT: char = '└';
    pub const BOTTOM_RIGHT: char = '┘';
    pub const HORIZONTAL: char = '─';
    pub const VERTICAL: char = '│';
    pub const T_DOWN: char = '┬';
    pub const T_UP: char = '┴';
    pub const T_RIGHT: char = '├';
    pub const T_LEFT: char = '┤';
    pub const CROSS: char = '┼';
}

/// Table renderer with alignment support.
pub struct TableRenderer {
    /// Use Unicode characters
    pub unicode: bool,
    /// Column padding
    pub padding: usize,
    /// Align numbers right
    pub align_numbers_right: bool,
}

impl TableRenderer {
    /// Render a table to string.
    pub fn render(&self, table: &TableNode) -> String;
    
    /// Render top border.
    fn render_top_border(&self, widths: &[usize]) -> String;
    
    /// Render header separator.
    fn render_header_separator(&self, widths: &[usize]) -> String;
    
    /// Render bottom border.
    fn render_bottom_border(&self, widths: &[usize]) -> String;
    
    /// Render a data row.
    fn render_row(&self, cells: &[CellValue], widths: &[usize], schema: &[ColumnDef]) -> String;
    
    /// Determine cell alignment based on content type.
    fn get_cell_alignment(&self, cell: &CellValue) -> Alignment;
}

/// Cell alignment.
pub enum Alignment {
    Left,
    Right,
    Center,
}
```

### Format Detector (`src/format_detector.rs`)

New module for automatic format detection:

```rust
/// Detected DXM format.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DxmFormat {
    /// LLM format (token-optimized)
    Llm,
    /// Human format (Markdown-like)
    Human,
    /// Machine format (binary)
    Machine,
    /// Unknown format
    Unknown,
}

/// Format detector for DXM content.
pub struct FormatDetector;

impl FormatDetector {
    /// Detect the format of DXM content.
    pub fn detect(content: &[u8]) -> DxmFormat;
    
    /// Detect format from string content.
    pub fn detect_str(content: &str) -> DxmFormat;
    
    /// Check if content is LLM format.
    fn is_llm_format(content: &str) -> bool;
    
    /// Check if content is Human format.
    fn is_human_format(content: &str) -> bool;
    
    /// Check if content is Machine format.
    fn is_machine_format(content: &[u8]) -> bool;
}
```

### Auto-Formatter (`src/auto_formatter.rs`)

New module for automatic formatting on save:

```rust
/// Auto-formatter for DXM documents.
pub struct AutoFormatter {
    /// Formatter instance
    formatter: HumanFormatter,
    /// Whether auto-format is enabled
    pub enabled: bool,
}

impl AutoFormatter {
    /// Create auto-formatter with default settings.
    pub fn new() -> Self;
    
    /// Create auto-formatter with custom config.
    pub fn with_config(config: FormatterConfig) -> Self;
    
    /// Format content if enabled.
    pub fn format_if_enabled(&self, content: &str) -> Result<String, FormatError>;
    
    /// Format content unconditionally.
    pub fn format(&self, content: &str) -> Result<String, FormatError>;
}

/// Format error.
#[derive(Debug)]
pub enum FormatError {
    /// Parse error
    Parse(ParseError),
    /// Format detection failed
    UnknownFormat,
}
```

### VSCode Extension Components

#### Format Detector (TypeScript)

```typescript
// extension/src/formatDetector.ts

export enum DxmFormat {
    Llm = 'llm',
    Human = 'human',
    Machine = 'machine',
    Unknown = 'unknown'
}

export function detectFormat(content: string): DxmFormat {
    // Check for binary magic bytes
    if (content.startsWith('DXMB')) {
        return DxmFormat.Machine;
    }
    
    // Check for LLM format markers
    if (content.startsWith('@dxm|') || /^\d\|/.test(content)) {
        return DxmFormat.Llm;
    }
    
    // Check for Human format markers
    if (content.startsWith('[meta]') || content.startsWith('#')) {
        return DxmFormat.Human;
    }
    
    return DxmFormat.Unknown;
}
```

#### Document Manager (TypeScript)

```typescript
// extension/src/dxmDocumentManager.ts

export class DxmDocumentManager {
    private documents: Map<string, DxmDocument>;
    
    constructor() {
        this.documents = new Map();
    }
    
    async openDocument(uri: vscode.Uri): Promise<DxmDocument>;
    async saveDocument(uri: vscode.Uri, format?: DxmFormat): Promise<void>;
    async formatDocument(uri: vscode.Uri): Promise<void>;
    async convertFormat(uri: vscode.Uri, targetFormat: DxmFormat): Promise<void>;
}
```

## Data Models

### Human Format Syntax

The human format uses familiar Markdown syntax with DXM extensions:

```markdown
[meta]
version = 1.0
tokens = 1234

[refs]
doc = https://docs.example.com
repo = https://github.com/example

# Main Title [!!!]

This is **bold** text and *italic* text with `inline code`.

See the [^doc] for more details.

## Code Example

```rust
fn main() {
    println!("Hello, DXM!");
}
```

## Data Table

┌─────┬───────────┬───────┐
│ id  │ name      │ score │
├─────┼───────────┼───────┤
│ 1   │ Alice     │  95.5 │
│ 2   │ Bob       │  87.0 │
│ 3   │ Charlie   │  92.3 │
└─────┴───────────┴───────┘

## Lists

- First item
- Second item
- Third item

1. Ordered first
2. Ordered second
3. Ordered third

> [!WARNING]
> This is an important warning message.

> [!INFO]
> This is informational content.
```

### Table Rendering Comparison

**Unicode Style (default):**
```
┌─────┬───────────┬───────┐
│ id  │ name      │ score │
├─────┼───────────┼───────┤
│ 1   │ Alice     │  95.5 │
│ 2   │ Bob       │  87.0 │
└─────┴───────────┴───────┘
```

**ASCII Style (fallback):**
```
| id  | name      | score |
|-----|-----------|-------|
| 1   | Alice     |  95.5 |
| 2   | Bob       |  87.0 |
```

### Format Detection Heuristics

| Format  | Detection Criteria                                    |
|---------|-------------------------------------------------------|
| Machine | Starts with `DXMB` magic bytes (0x44 0x58 0x4D 0x42) |
| LLM     | Starts with `@dxm|` or line matches `^\d\|`          |
| Human   | Starts with `[meta]` or `#` or contains `[refs]`     |



## Correctness Properties

*A property is a characteristic or behavior that should hold true across all valid executions of a system—essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.*

### Property 1: Human Format Parse-Format Round Trip

*For any* valid DxmDocument, formatting it to human format and then parsing the result SHALL produce an equivalent AST (same nodes, same content, same structure).

**Validates: Requirements 2.9, 1.1-1.9**

### Property 2: Format Detection Accuracy

*For any* DXM content in LLM format (starting with `@dxm|` or `N|`), Human format (starting with `[meta]` or `#`), or Machine format (starting with `DXMB`), the Format_Detector SHALL correctly identify the format.

**Validates: Requirements 6.1, 6.2, 6.3**

### Property 3: LLM-Human Format Conversion Round Trip

*For any* valid DXM document, converting from LLM format to Human format and back to LLM format SHALL preserve all semantic content (headers, paragraphs, code blocks, tables, lists, semantic blocks, references).

**Validates: Requirements 6.4, 6.5, 6.6**

### Property 4: Table Column Width Calculation

*For any* table with varying cell content lengths, the Table_Renderer SHALL calculate column widths such that all cell content fits within its column without truncation.

**Validates: Requirements 4.2, 2.5**

### Property 5: Table Alignment by Type

*For any* table with numeric cells, the Table_Renderer SHALL right-align numeric values, and for text cells, SHALL left-align text values.

**Validates: Requirements 4.3, 4.4**

### Property 6: Semantic Block Type Preservation

*For any* semantic block (Warning, Info, FAQ, Quote, Example), formatting SHALL produce output with the correct type label (> [!WARNING], > [!INFO], > [!FAQ], > [!QUOTE], > [!EXAMPLE]), and parsing that output SHALL recover the original SemanticBlockType.

**Validates: Requirements 8.1, 8.2, 8.3, 8.4, 8.5, 1.7**

### Property 7: Reference Resolution

*For any* document with reference definitions in [refs] section and reference usages ([^key]), the parser SHALL correctly resolve all references, and for undefined references, SHALL report an error listing defined references as suggestions.

**Validates: Requirements 7.4, 7.5, 1.8**

### Property 8: Error Location Accuracy

*For any* parse error, the reported line and column numbers SHALL accurately point to the location of the error in the input, and the error SHALL include a snippet of the problematic content.

**Validates: Requirements 10.1, 10.2**

### Property 9: Auto-Formatter Idempotence

*For any* valid DXM document, applying the auto-formatter twice SHALL produce the same output as applying it once (f(f(x)) = f(x)).

**Validates: Requirements 3.1, 3.6**

### Property 10: Code Block Content Preservation

*For any* code block, formatting SHALL preserve the content exactly (byte-for-byte), only normalizing the delimiter syntax (``` markers).

**Validates: Requirements 3.4, 1.4**

### Property 11: Unicode Table Structure

*For any* table rendered with Unicode mode enabled, the output SHALL contain the required box-drawing characters (┌, ┐, └, ┘, │, ─, ┬, ┴, ├, ┤, ┼) forming a valid table structure.

**Validates: Requirements 4.1, 2.4**

### Property 12: Multiple Error Collection

*For any* document with multiple syntax errors, the parser SHALL report all errors (not just the first one), each with accurate location information.

**Validates: Requirements 10.5**

## Error Handling

### Parse Errors

```rust
/// Parse error with location and context.
#[derive(Debug, Clone)]
pub struct ParseError {
    /// Error kind
    pub kind: ParseErrorKind,
    /// Line number (1-indexed)
    pub line: usize,
    /// Column number (1-indexed)
    pub column: usize,
    /// Snippet of problematic content
    pub snippet: String,
    /// Suggestions for fixing the error
    pub suggestions: Vec<String>,
}

/// Parse error kinds.
#[derive(Debug, Clone)]
pub enum ParseErrorKind {
    /// Invalid syntax
    InvalidSyntax { message: String },
    /// Undefined reference
    UndefinedReference { key: String, defined: Vec<String> },
    /// Table column mismatch
    TableColumnMismatch { expected: usize, actual: usize },
    /// Invalid header level
    InvalidHeaderLevel { level: u8 },
    /// Unclosed delimiter
    UnclosedDelimiter { delimiter: String },
    /// Input too large
    InputTooLarge { size: usize, max: usize },
}
```

### Format Errors

```rust
/// Format error.
#[derive(Debug)]
pub enum FormatError {
    /// Parse error during formatting
    Parse(ParseError),
    /// Unknown format
    UnknownFormat,
    /// IO error
    Io(std::io::Error),
}
```

## Testing Strategy

### Unit Tests

Unit tests will cover specific examples and edge cases:

- Empty documents
- Documents with only meta section
- Documents with only refs section
- Single-element documents (header only, paragraph only, etc.)
- Tables with varying column counts
- Tables with empty cells
- Nested lists
- Code blocks with various languages
- Semantic blocks of each type
- References with special characters
- Unicode content (emoji, CJK, RTL)
- Maximum nesting depth
- Large documents (boundary testing)

### Property-Based Tests

Property-based tests will use the `proptest` crate with minimum 100 iterations per property:

1. **Round-trip properties** (Properties 1, 3)
   - Generate random valid documents
   - Format/convert and parse back
   - Verify AST equivalence

2. **Format detection** (Property 2)
   - Generate content in each format
   - Verify correct detection

3. **Table properties** (Properties 4, 5, 11)
   - Generate random tables
   - Verify alignment and structure

4. **Semantic block properties** (Property 6)
   - Generate random semantic blocks
   - Verify type preservation

5. **Reference properties** (Property 7)
   - Generate documents with refs
   - Verify resolution and error handling

6. **Error properties** (Properties 8, 12)
   - Generate invalid inputs
   - Verify error accuracy

7. **Idempotence** (Property 9)
   - Generate random documents
   - Verify f(f(x)) = f(x)

8. **Content preservation** (Property 10)
   - Generate code blocks
   - Verify exact content preservation

### Integration Tests (VSCode Extension)

Integration tests for the VSCode extension:

- Format detection on file open
- Auto-format on save
- Format conversion commands
- Reference hover information
- Error diagnostics display

## File Structure

```
crates/markdown/
├── src/
│   ├── human_parser.rs      # Enhanced (existing)
│   ├── human_formatter.rs   # New - advanced formatting
│   ├── table_renderer.rs    # New - table rendering
│   ├── format_detector.rs   # New - format detection
│   ├── auto_formatter.rs    # New - auto-formatting
│   └── ...                  # Existing files
├── tests/
│   ├── human_format_tests.rs
│   ├── table_renderer_tests.rs
│   ├── format_detector_tests.rs
│   └── props/
│       ├── round_trip_props.rs
│       ├── table_props.rs
│       └── format_props.rs
└── benches/
    └── human_format_bench.rs

extension/
├── src/
│   ├── formatDetector.ts    # Enhanced (existing)
│   ├── humanFormatter.ts    # Enhanced (existing)
│   ├── dxmDocumentManager.ts # New - document management
│   └── ...                  # Existing files
└── tests/
    └── humanFormat.test.ts
```

