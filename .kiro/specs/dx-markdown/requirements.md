# Requirements Document

## Introduction

DX Markdown (DXM) is a next-generation documentation format designed for the AI era. While traditional Markdown was created for Perl scripts and human-to-HTML conversion, DXM is optimized for three audiences simultaneously: LLMs (token efficiency), Machines (zero-copy binary), and Humans (beautiful rendering). Built on top of the proven DX Serializer architecture, DXM achieves 73% token reduction compared to standard Markdown while providing sub-nanosecond field access through its binary format.

## Glossary

- **DXM**: DX Markdown - the documentation format being specified
- **DXM_Parser**: The component that parses DXM text format into an AST
- **DXM_Serializer**: The component that converts AST to various output formats
- **DXM_Document**: The internal representation (AST) of a DXM document
- **DXM_Node**: A single node in the document tree (header, paragraph, code block, etc.)
- **LLM_Format**: Token-optimized text format for AI consumption
- **Human_Format**: Beautiful, readable format for editor display
- **Machine_Format**: Zero-copy binary format for runtime performance
- **Reference_Graph**: System for defining URLs/entities once and referencing by ID
- **Priority_Marker**: Syntax for indicating section importance (`!!!`, `!!`, `!`)
- **Brain_Header**: Document metadata section containing topology information for LLMs
- **Semantic_Block**: Typed content blocks (`#!warn`, `#?faq`, `#>quote`)

## Requirements

### Requirement 1: DXM Document Parsing

**User Story:** As a developer, I want to parse DXM text documents into a structured AST, so that I can process and convert documentation programmatically.

#### Acceptance Criteria

1. WHEN a valid DXM document is provided, THE DXM_Parser SHALL parse it into a DXM_Document AST within 1ms for documents up to 50KB
2. WHEN parsing headers with level syntax (`1|` to `6|`), THE DXM_Parser SHALL create Header nodes with the correct level (1-6)
3. WHEN parsing inline styles (`text!` for bold, `text/` for italic, `text~` for strikethrough, `text@` for code), THE DXM_Parser SHALL create appropriate Style nodes
4. WHEN parsing reference definitions (`#:key|value`), THE DXM_Parser SHALL store them in the Reference_Graph
5. WHEN parsing reference usages (`^key`), THE DXM_Parser SHALL create Reference nodes linked to the Reference_Graph
6. WHEN parsing code blocks (`@lang ... @`), THE DXM_Parser SHALL create CodeBlock nodes with language annotation
7. WHEN parsing tables (`#t(schema)` followed by data rows), THE DXM_Parser SHALL create Table nodes with typed columns
8. WHEN parsing semantic blocks (`#!warn`, `#?faq`, `#>quote`), THE DXM_Parser SHALL create SemanticBlock nodes with the appropriate type
9. WHEN parsing priority markers (`!!!`, `!!`, `!`), THE DXM_Parser SHALL attach priority metadata to the associated node
10. WHEN parsing lists (`*item` for unordered, `1.item` for ordered), THE DXM_Parser SHALL create List nodes with correct ordering
11. IF an invalid DXM syntax is encountered, THEN THE DXM_Parser SHALL return a descriptive error with line and column information
12. WHEN parsing UTF-8 content, THE DXM_Parser SHALL validate encoding and handle all Unicode characters correctly

### Requirement 2: DXM Pretty Printer

**User Story:** As a developer, I want to convert DXM AST back to valid DXM text, so that I can round-trip documents without data loss.

#### Acceptance Criteria

1. THE DXM_Pretty_Printer SHALL format DXM_Document objects back into valid DXM text
2. FOR ALL valid DXM_Document objects, parsing then printing then parsing SHALL produce an equivalent AST (round-trip property)
3. WHEN printing headers, THE DXM_Pretty_Printer SHALL use the compact level syntax (`1|` to `6|`)
4. WHEN printing inline styles, THE DXM_Pretty_Printer SHALL use post-fix notation (`text!`, `text/`, `text~`, `text@`)
5. WHEN printing references, THE DXM_Pretty_Printer SHALL output definitions before usages

### Requirement 3: LLM Format Serialization

**User Story:** As an AI system, I want to receive documentation in a token-optimized format, so that I can process more content within my context window.

#### Acceptance Criteria

1. WHEN serializing to LLM_Format, THE DXM_Serializer SHALL produce output that is at least 60% smaller in token count than equivalent Markdown
2. WHEN serializing headers, THE DXM_Serializer SHALL use single-byte level notation (`1|Title` instead of `# Title`)
3. WHEN serializing repeated URLs or entities, THE DXM_Serializer SHALL use the Reference_Graph to define once and reference by ID
4. WHEN serializing code blocks, THE DXM_Serializer SHALL use compressed notation (`@rust ... @` instead of triple backticks)
5. WHEN serializing tables, THE DXM_Serializer SHALL use schema-based format (`#t(col1|col2)` + data rows) instead of ASCII art
6. WHEN serializing lists, THE DXM_Serializer SHALL use compressed array notation (`*a,b,c`) for simple lists
7. WHEN priority markers are present, THE DXM_Serializer SHALL include them to enable AI-driven content filtering
8. WHEN a Brain_Header is requested, THE DXM_Serializer SHALL prepend document metadata (token count, section depth, dependencies)

### Requirement 4: Human Format Serialization

**User Story:** As a developer editing documentation, I want to see a beautiful, readable format in my editor, so that I can easily understand and modify content.

#### Acceptance Criteria

1. WHEN serializing to Human_Format, THE DXM_Serializer SHALL produce readable output with proper indentation and spacing
2. WHEN serializing tables, THE DXM_Serializer SHALL use Unicode box-drawing characters for visual clarity
3. WHEN serializing code blocks, THE DXM_Serializer SHALL include syntax highlighting hints
4. WHEN serializing semantic blocks, THE DXM_Serializer SHALL use descriptive labels (Warning, FAQ, Quote)
5. WHEN serializing references, THE DXM_Serializer SHALL expand inline for readability while preserving reference IDs

### Requirement 5: Machine Format Serialization (Binary)

**User Story:** As a runtime system, I want to access documentation fields in sub-nanosecond time, so that I can render documentation instantly.

#### Acceptance Criteria

1. WHEN serializing to Machine_Format, THE DXM_Serializer SHALL produce a zero-copy binary representation
2. THE Machine_Format SHALL provide field access in 0.70ns or less (hardware limit)
3. WHEN serializing strings 14 bytes or less, THE Machine_Format SHALL inline them to avoid pointer chasing
4. WHEN serializing larger strings, THE Machine_Format SHALL use heap allocation with offset pointers
5. THE Machine_Format SHALL include a magic number header (`DXMB`) for format identification
6. THE Machine_Format SHALL support memory-mapped file access for large documents
7. FOR ALL valid DXM_Document objects, serializing to Machine_Format then deserializing SHALL produce an equivalent document

### Requirement 6: Markdown Compatibility

**User Story:** As a developer with existing Markdown documentation, I want to convert my files to DXM, so that I can benefit from token efficiency without rewriting everything.

#### Acceptance Criteria

1. WHEN converting from CommonMark Markdown, THE DXM_Converter SHALL preserve all semantic content
2. WHEN converting from GitHub Flavored Markdown (GFM), THE DXM_Converter SHALL handle tables, task lists, and strikethrough
3. WHEN converting links, THE DXM_Converter SHALL automatically hoist repeated URLs to the Reference_Graph
4. WHEN converting code blocks, THE DXM_Converter SHALL preserve language annotations
5. WHEN converting to Markdown, THE DXM_Serializer SHALL produce valid CommonMark output
6. FOR ALL valid Markdown documents, converting to DXM then back to Markdown SHALL preserve semantic content

### Requirement 7: Reference Graph System

**User Story:** As a documentation author, I want to define URLs and repeated entities once, so that I can reduce redundancy and token usage.

#### Acceptance Criteria

1. WHEN a reference is defined (`#:key|value`), THE Reference_Graph SHALL store the key-value mapping
2. WHEN a reference is used (`^key`), THE DXM_Parser SHALL resolve it against the Reference_Graph
3. IF a reference key is used but not defined, THEN THE DXM_Parser SHALL return an error indicating the undefined reference
4. WHEN serializing to LLM_Format, THE DXM_Serializer SHALL output reference definitions before their usages
5. WHEN auto-generating references during Markdown conversion, THE DXM_Converter SHALL use short, sequential keys (A, B, C, ...)

### Requirement 8: Priority-Based Content Filtering

**User Story:** As an AI system processing large documentation, I want to receive high-priority content first, so that I can answer queries efficiently without loading entire documents.

#### Acceptance Criteria

1. WHEN priority markers are present (`!!!` critical, `!!` important, `!` low), THE DXM_Parser SHALL attach priority metadata to nodes
2. WHEN serializing with priority filtering enabled, THE DXM_Serializer SHALL include full content for high-priority sections
3. WHEN serializing with priority filtering enabled, THE DXM_Serializer SHALL collapse low-priority sections to one-line summaries
4. WHEN no priority markers are present, THE DXM_Serializer SHALL treat all content as normal priority

### Requirement 9: Semantic Block Types

**User Story:** As a documentation author, I want to mark content with semantic meaning (warning, FAQ, quote), so that AI systems can understand the purpose of each section.

#### Acceptance Criteria

1. WHEN parsing `#!` prefix, THE DXM_Parser SHALL create a Warning semantic block
2. WHEN parsing `#?` prefix, THE DXM_Parser SHALL create a FAQ semantic block
3. WHEN parsing `#>` prefix, THE DXM_Parser SHALL create a Quote semantic block
4. WHEN parsing `#i` prefix, THE DXM_Parser SHALL create an Info semantic block
5. WHEN parsing `#x` prefix, THE DXM_Parser SHALL create an Example semantic block
6. WHEN serializing semantic blocks to LLM_Format, THE DXM_Serializer SHALL preserve the semantic type marker

### Requirement 10: Brain Header (Document Metadata)

**User Story:** As an AI system, I want to read document metadata before loading content, so that I can plan my reading strategy and request only relevant sections.

#### Acceptance Criteria

1. WHEN generating a Brain_Header, THE DXM_Serializer SHALL include total token count
2. WHEN generating a Brain_Header, THE DXM_Serializer SHALL include section hierarchy with byte offsets
3. WHEN generating a Brain_Header, THE DXM_Serializer SHALL include a list of defined references
4. WHEN generating a Brain_Header, THE DXM_Serializer SHALL include priority distribution (count of `!!!`, `!!`, `!` sections)
5. THE Brain_Header SHALL be parseable independently without loading the full document

### Requirement 11: Three-Format Conversion

**User Story:** As a developer, I want to convert between LLM, Human, and Machine formats seamlessly, so that I can use the optimal format for each use case.

#### Acceptance Criteria

1. THE DXM_Converter SHALL support LLM_Format to Human_Format conversion
2. THE DXM_Converter SHALL support Human_Format to LLM_Format conversion
3. THE DXM_Converter SHALL support LLM_Format to Machine_Format conversion
4. THE DXM_Converter SHALL support Machine_Format to LLM_Format conversion
5. THE DXM_Converter SHALL support Human_Format to Machine_Format conversion
6. THE DXM_Converter SHALL support Machine_Format to Human_Format conversion
7. FOR ALL valid DXM documents, converting through any format chain SHALL preserve semantic content

### Requirement 12: CLI Integration

**User Story:** As a developer, I want to use command-line tools to convert and validate DXM files, so that I can integrate DXM into my build pipeline.

#### Acceptance Criteria

1. WHEN running `dx dxm convert <input>`, THE CLI SHALL convert Markdown to DXM format
2. WHEN running `dx dxm render <input>`, THE CLI SHALL render DXM to HTML output
3. WHEN running `dx dxm validate <input>`, THE CLI SHALL check syntax and report errors
4. WHEN running `dx dxm tokens <input>`, THE CLI SHALL report token count comparison (DXM vs Markdown equivalent)
5. WHEN running `dx dxm optimize <input>`, THE CLI SHALL auto-generate references for repeated content

### Requirement 13: Error Handling and Diagnostics

**User Story:** As a developer, I want clear error messages when my DXM document has issues, so that I can quickly fix problems.

#### Acceptance Criteria

1. WHEN a syntax error occurs, THE DXM_Parser SHALL report the line number and column
2. WHEN a syntax error occurs, THE DXM_Parser SHALL include a snippet of the problematic content
3. WHEN an undefined reference is used, THE DXM_Parser SHALL list all defined references as suggestions
4. WHEN a table row has incorrect column count, THE DXM_Parser SHALL report the expected vs actual count
5. IF multiple errors exist, THEN THE DXM_Parser SHALL report all errors (not just the first one)

### Requirement 14: Performance Requirements

**User Story:** As a platform operator, I want DXM to be extremely fast, so that documentation rendering never becomes a bottleneck.

#### Acceptance Criteria

1. THE DXM_Parser SHALL parse documents at a rate of at least 100MB/s
2. THE Machine_Format SHALL provide field access in 0.70ns or less
3. THE DXM_Serializer SHALL serialize to LLM_Format at a rate of at least 50MB/s
4. WHEN using SIMD acceleration, THE DXM_Parser SHALL achieve at least 2x speedup on supported platforms
5. THE DXM_Parser SHALL use no more than 2x the input size in memory during parsing

### Requirement 15: Security and Safety

**User Story:** As a platform operator, I want DXM to be secure by design, so that malicious content cannot exploit the parser or renderer.

#### Acceptance Criteria

1. THE DXM_Parser SHALL reject inputs larger than 100MB to prevent memory exhaustion
2. THE DXM_Parser SHALL limit recursion depth to 1000 levels to prevent stack overflow
3. THE DXM_Parser SHALL limit table rows to 10 million to prevent DoS attacks
4. THE Machine_Format SHALL NOT support executable content (no script injection possible)
5. WHEN parsing untrusted input, THE DXM_Parser SHALL validate all UTF-8 sequences
