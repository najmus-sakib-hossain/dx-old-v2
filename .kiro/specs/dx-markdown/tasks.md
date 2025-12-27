# Implementation Plan: DX Markdown (DXM)

## Overview

This implementation plan breaks down the DXM crate into discrete, incremental tasks. Each task builds on previous work, ensuring no orphaned code. The implementation follows the architecture defined in the design document, using Rust as the implementation language to integrate with the existing dx-serializer crate.

## Tasks

- [x] 1. Project Setup and Core Types
  - [x] 1.1 Create crate structure at `crates/markdown/`
    - Create `Cargo.toml` with dependencies (dx-serializer, memchr, thiserror, proptest)
    - Add crate to workspace `Cargo.toml`
    - Create `src/lib.rs` with module declarations
    - _Requirements: 1.1, 14.1_

  - [x] 1.2 Implement core AST types in `src/types.rs`
    - Define `DxmDocument`, `DxmMeta`, `DxmNode` enum
    - Define `HeaderNode`, `InlineNode`, `CodeBlockNode`, `TableNode`, `ListNode`
    - Define `SemanticBlockType`, `Priority`, `ColumnDef`, `CellValue`
    - Implement `Default`, `Clone`, `Debug`, `PartialEq` traits
    - _Requirements: 1.2, 1.3, 1.6, 1.7, 1.8, 1.9, 1.10_

  - [x] 1.3 Implement error types in `src/error.rs`
    - Define `ParseError` with line, column, snippet, suggestions
    - Define `ConvertError` for format conversion errors
    - Define `BinaryError` for binary format errors
    - Implement `std::error::Error` and `Display` traits
    - _Requirements: 13.1, 13.2, 13.3, 13.4, 13.5_

- [x] 2. Reference Graph System
  - [x] 2.1 Implement reference graph in `src/refs.rs`
    - Create `ReferenceGraph` struct with HashMap storage
    - Implement `define()`, `resolve()`, `contains()` methods
    - Implement `auto_generate()` for repeated content detection
    - Implement sequential key generation (A, B, C, ..., AA, AB, ...)
    - _Requirements: 7.1, 7.2, 7.3, 7.4, 7.5_

  - [x] 2.2 Write property test for reference resolution
    - **Property 7: Reference Resolution**
    - **Validates: Requirements 7.1, 7.2, 7.3**

- [x] 3. DXM Text Parser
  - [x] 3.1 Implement tokenizer in `src/parser.rs`
    - Create `Token` enum for all syntax elements
    - Implement byte-level scanner with position tracking
    - Handle UTF-8 validation using dx-serializer utilities
    - _Requirements: 1.12, 15.5_

  - [x] 3.2 Implement header parsing
    - Parse level syntax (`1|` to `6|`)
    - Parse priority markers (`!!!`, `!!`, `!`)
    - Create `HeaderNode` with correct level and priority
    - _Requirements: 1.2, 1.9_

  - [x] 3.3 Write property test for header parsing
    - **Property 5: Header Level Preservation**
    - **Validates: Requirements 1.2**

  - [x] 3.4 Implement inline style parsing
    - Parse bold (`text!`), italic (`text/`), strikethrough (`text~`), code (`text@`)
    - Handle nested styles
    - Create appropriate `InlineNode` variants
    - _Requirements: 1.3_

  - [x] 3.5 Write property test for inline styles
    - **Property 6: Inline Style Preservation**
    - **Validates: Requirements 1.3**

  - [x] 3.6 Implement reference parsing
    - Parse reference definitions (`#:key|value`)
    - Parse reference usages (`^key`)
    - Integrate with `ReferenceGraph`
    - Report errors for undefined references
    - _Requirements: 1.4, 1.5, 7.1, 7.2, 7.3_

  - [x] 3.7 Implement code block parsing
    - Parse `@lang ... @` syntax
    - Extract language annotation
    - Preserve code content exactly
    - _Requirements: 1.6_

  - [x] 3.8 Implement table parsing
    - Parse schema line `#t(col1|col2|...)`
    - Parse data rows with `|` separator
    - Validate column count matches schema
    - _Requirements: 1.7_

  - [x] 3.9 Write property test for table parsing
    - **Property 11: Table Schema Preservation**
    - **Validates: Requirements 1.7**

  - [x] 3.10 Implement semantic block parsing
    - Parse `#!` (Warning), `#?` (FAQ), `#>` (Quote), `#i` (Info), `#x` (Example)
    - Create `SemanticBlockNode` with correct type
    - _Requirements: 1.8, 9.1, 9.2, 9.3, 9.4, 9.5_

  - [x] 3.11 Write property test for semantic blocks
    - **Property 10: Semantic Block Type Parsing**
    - **Validates: Requirements 9.1, 9.2, 9.3, 9.4, 9.5**

  - [x] 3.12 Implement list parsing
    - Parse unordered lists (`*item`)
    - Parse ordered lists (`1.item`)
    - Handle nested lists
    - _Requirements: 1.10_

  - [x] 3.13 Implement error recovery and diagnostics
    - Collect all errors (not just first)
    - Include line, column, snippet in errors
    - Suggest defined references for undefined usage
    - _Requirements: 1.11, 13.1, 13.2, 13.3, 13.4, 13.5_

  - [x] 3.14 Write property test for error locations
    - **Property 12: Error Location Accuracy**
    - **Validates: Requirements 13.1, 13.2**

- [x] 4. Checkpoint - Parser Complete
  - Ensure all parser tests pass, ask the user if questions arise.

- [x] 5. DXM Pretty Printer (LLM Format Serializer)
  - [x] 5.1 Implement LLM serializer in `src/serializer.rs`
    - Create `LlmSerializer` struct with configuration
    - Implement `serialize()` method
    - Output headers as `N|content`
    - Output inline styles with postfix notation
    - _Requirements: 3.2, 3.4_

  - [x] 5.2 Implement reference serialization
    - Output definitions before usages
    - Use `#:key|value` syntax
    - Replace inline content with `^key` references
    - _Requirements: 2.5, 3.3, 7.4_

  - [x] 5.3 Implement table serialization
    - Output schema as `#t(col1|col2|...)`
    - Output rows with `|` separator
    - _Requirements: 3.5_

  - [x] 5.4 Implement list serialization
    - Use compressed array notation for simple lists (`*a,b,c`)
    - Use multi-line for complex lists
    - _Requirements: 3.6_

  - [x] 5.5 Implement priority and semantic block serialization
    - Preserve priority markers
    - Preserve semantic block prefixes
    - _Requirements: 3.7, 9.6_

  - [x] 5.6 Implement brain header generation
    - Calculate token count
    - Build section hierarchy with offsets
    - Include reference list
    - Include priority distribution
    - _Requirements: 3.8, 10.1, 10.2, 10.3, 10.4_

  - [x] 5.7 Write property test for brain header
    - **Property 15: Brain Header Completeness**
    - **Validates: Requirements 10.1, 10.2, 10.3, 10.4**

  - [x] 5.8 Write property test for parse-print round trip
    - **Property 1: DXM Parse-Print Round Trip**
    - **Validates: Requirements 2.2**

- [x] 6. Human Format Serializer
  - [x] 6.1 Implement human serializer in `src/serializer.rs`
    - Create `HumanSerializer` struct
    - Output readable format with indentation
    - Use Markdown-like syntax for headers
    - _Requirements: 4.1_

  - [x] 6.2 Implement Unicode table rendering
    - Use box-drawing characters (┌, │, ├, └, ─, etc.)
    - Calculate column widths
    - Align content
    - _Requirements: 4.2_

  - [x] 6.3 Implement semantic block rendering
    - Use descriptive labels (Warning, FAQ, Quote, Info, Example)
    - Use blockquote syntax with type markers
    - _Requirements: 4.3, 4.4_

  - [x] 6.4 Implement reference expansion
    - Expand references inline for readability
    - Preserve reference IDs in comments or annotations
    - _Requirements: 4.5_

- [-] 7. Human Format Parser
  - [-] 7.1 Implement human format parser
    - Parse TOML-like sections ([meta], [refs])
    - Parse Markdown-style headers and content
    - Parse Unicode tables
    - _Requirements: 11.2_

- [ ] 8. Checkpoint - Text Formats Complete
  - Ensure all text format tests pass, ask the user if questions arise.

- [ ] 9. Binary Format (Machine Format)
  - [ ] 9.1 Implement binary builder in `src/binary.rs`
    - Create `BinaryBuilder` struct
    - Write DXMB magic header
    - Write meta section (token count, section count, ref count)
    - _Requirements: 5.1, 5.5_

  - [ ] 9.2 Implement string inlining
    - Inline strings ≤14 bytes
    - Use heap allocation for larger strings
    - Track heap offsets
    - _Requirements: 5.3, 5.4_

  - [ ] 9.3 Write property test for string inlining
    - **Property 14: String Inlining**
    - **Validates: Requirements 5.3**

  - [ ] 9.4 Implement node serialization
    - Write node type tags
    - Serialize node data
    - Handle nested structures
    - _Requirements: 5.1_

  - [ ] 9.5 Implement binary reader
    - Create `BinaryReader` struct
    - Validate magic header
    - Implement zero-copy field access
    - _Requirements: 5.2, 5.6_

  - [ ] 9.6 Implement binary to document conversion
    - Parse binary format back to DxmDocument
    - Validate structure integrity
    - _Requirements: 5.7_

  - [ ] 9.7 Write property test for binary round trip
    - **Property 2: Binary Format Round Trip**
    - **Validates: Requirements 5.7**

- [ ] 10. Checkpoint - Binary Format Complete
  - Ensure all binary format tests pass, ask the user if questions arise.

- [ ] 11. Markdown Compatibility
  - [ ] 11.1 Implement Markdown parser in `src/markdown.rs`
    - Parse CommonMark headers, paragraphs, code blocks
    - Parse links, images, emphasis
    - Parse lists (ordered and unordered)
    - _Requirements: 6.1_

  - [ ] 11.2 Implement GFM extensions
    - Parse GFM tables
    - Parse task lists
    - Parse strikethrough
    - _Requirements: 6.2_

  - [ ] 11.3 Implement URL hoisting
    - Detect repeated URLs
    - Auto-generate references
    - Replace inline URLs with references
    - _Requirements: 6.3_

  - [ ] 11.4 Implement DXM to Markdown conversion
    - Convert DxmDocument to CommonMark
    - Expand all references
    - Convert tables to GFM format
    - _Requirements: 6.5_

  - [ ] 11.5 Write property test for Markdown round trip
    - **Property 3: Markdown Conversion Round Trip**
    - **Validates: Requirements 6.6**

- [ ] 12. Three-Format Conversion
  - [ ] 12.1 Implement format conversion functions in `src/convert.rs`
    - `llm_to_human()`, `human_to_llm()`
    - `llm_to_machine()`, `machine_to_llm()`
    - `human_to_machine()`, `machine_to_human()`
    - _Requirements: 11.1, 11.2, 11.3, 11.4, 11.5, 11.6_

  - [ ] 12.2 Write property test for three-format equivalence
    - **Property 4: Three-Format Equivalence**
    - **Validates: Requirements 11.7**

- [ ] 13. Token Efficiency
  - [ ] 13.1 Implement token counting in `src/token.rs`
    - Count tokens using tiktoken-compatible algorithm
    - Compare DXM vs Markdown token counts
    - _Requirements: 3.1_

  - [ ] 13.2 Write property test for token efficiency
    - **Property 8: Token Efficiency**
    - **Validates: Requirements 3.1, 3.3**

- [ ] 14. Priority-Based Filtering
  - [ ] 14.1 Implement priority filtering in serializer
    - Filter by priority level
    - Collapse low-priority sections to summaries
    - Include full content for high-priority
    - _Requirements: 8.2, 8.3, 8.4_

  - [ ] 14.2 Write property test for priority markers
    - **Property 9: Priority Marker Attachment**
    - **Validates: Requirements 1.9, 8.1**

- [ ] 15. SIMD Acceleration (Optional)
  - [ ] 15.1 Implement SIMD-accelerated parsing
    - Use AVX2 for byte scanning on x86_64
    - Implement fallback for other platforms
    - _Requirements: 14.4_

- [ ] 16. Security Limits
  - [ ] 16.1 Implement input size limits
    - Reject inputs > 100MB
    - Limit recursion depth to 1000
    - Limit table rows to 10 million
    - _Requirements: 15.1, 15.2, 15.3_

  - [ ] 16.2 Write property test for UTF-8 validation
    - **Property 13: UTF-8 Validation**
    - **Validates: Requirements 1.12, 15.5**

- [ ] 17. CLI Integration
  - [ ] 17.1 Add DXM commands to dx-cli
    - `dx dxm convert <input>` - Markdown to DXM
    - `dx dxm render <input>` - DXM to HTML
    - `dx dxm validate <input>` - Syntax check
    - `dx dxm tokens <input>` - Token count comparison
    - `dx dxm optimize <input>` - Auto-generate references
    - _Requirements: 12.1, 12.2, 12.3, 12.4, 12.5_

- [ ] 18. Final Checkpoint
  - Ensure all tests pass, ask the user if questions arise.
  - Run benchmarks to verify performance targets
  - Run fuzzing to verify security

## Notes

- Tasks are all required for comprehensive validation
- Each task references specific requirements for traceability
- Checkpoints ensure incremental validation
- Property tests validate universal correctness properties
- Unit tests validate specific examples and edge cases
- The implementation uses Rust to integrate with the existing dx-serializer crate
