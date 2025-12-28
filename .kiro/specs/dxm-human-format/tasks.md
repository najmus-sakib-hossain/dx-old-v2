# Implementation Plan: DXM Human Format Enhancement

## Overview

This implementation plan enhances the existing DXM human format with advanced auto-formatting, Unicode table rendering, and VSCode extension integration. The implementation builds on the existing `crates/markdown/` crate and `extension/` VSCode extension, adding new modules and enhancing existing ones.

## Tasks

- [x] 1. Enhanced Table Renderer
  - [x] 1.1 Create `src/table_renderer.rs` module
    - Define `TableRenderer` struct with configuration
    - Define `box_chars` module with Unicode constants
    - Define `Alignment` enum (Left, Right, Center)
    - Implement `calculate_column_widths()` method
    - _Requirements: 4.2, 2.5_

  - [x] 1.2 Implement Unicode table rendering
    - Implement `render_top_border()` with ┌─┬─┐ pattern
    - Implement `render_header_separator()` with ├─┼─┤ pattern
    - Implement `render_bottom_border()` with └─┴─┘ pattern
    - Implement `render_row()` with │ separators
    - _Requirements: 4.1, 2.4_

  - [x] 1.3 Write property test for Unicode table structure
    - **Property 11: Unicode Table Structure**
    - **Validates: Requirements 4.1, 2.4**

  - [x] 1.4 Implement type-based alignment
    - Implement `get_cell_alignment()` to detect numeric vs text
    - Right-align numeric columns
    - Left-align text columns
    - _Requirements: 4.3, 4.4_

  - [x] 1.5 Write property test for table alignment
    - **Property 5: Table Alignment by Type**
    - **Validates: Requirements 4.3, 4.4**

  - [x] 1.6 Implement ASCII fallback mode
    - Implement `render_ascii()` method using | and - characters
    - Support GFM-style pipe table output
    - _Requirements: 4.8_

  - [x] 1.7 Write property test for column width calculation
    - **Property 4: Table Column Width Calculation**
    - **Validates: Requirements 4.2, 2.5**

- [x] 2. Checkpoint - Table Renderer Complete
  - Ensure all table renderer tests pass, ask the user if questions arise.

- [x] 3. Enhanced Human Formatter
  - [x] 3.1 Create `src/human_formatter.rs` module
    - Define `HumanFormatter` struct
    - Define `FormatterConfig` with all options
    - Implement `new()` and `with_config()` constructors
    - _Requirements: 2.1-2.8_

  - [x] 3.2 Implement header formatting
    - Format headers with # to ###### syntax
    - Include priority markers [!!!], [!!], [!]
    - Ensure consistent spacing after # markers
    - _Requirements: 2.1, 3.5_

  - [x] 3.3 Implement inline style formatting
    - Format bold as **text**
    - Format italic as *text*
    - Format strikethrough as ~~text~~
    - Format inline code as `code`
    - _Requirements: 2.2_

  - [x] 3.4 Implement code block formatting
    - Format with triple backticks and language
    - Preserve content exactly
    - _Requirements: 2.3, 3.4_

  - [x] 3.5 Write property test for code block preservation
    - **Property 10: Code Block Content Preservation**
    - **Validates: Requirements 3.4, 1.4**

  - [x] 3.6 Integrate table renderer
    - Use TableRenderer for table formatting
    - Support both Unicode and ASCII modes via config
    - _Requirements: 2.4, 2.5_

  - [x] 3.7 Implement list formatting
    - Format ordered lists with 1. 2. 3. markers
    - Format unordered lists with - markers
    - Normalize indentation
    - _Requirements: 2.6, 3.3_

  - [x] 3.8 Implement semantic block formatting
    - Format Warning as > [!WARNING]
    - Format Info as > [!INFO]
    - Format FAQ as > [!FAQ]
    - Format Quote as > [!QUOTE]
    - Format Example as > [!EXAMPLE]
    - _Requirements: 2.7, 8.1-8.5_

  - [x] 3.9 Write property test for semantic block preservation
    - **Property 6: Semantic Block Type Preservation**
    - **Validates: Requirements 8.1-8.5, 1.7**

  - [x] 3.10 Implement reference formatting
    - Format references as [^key]
    - Output [refs] section with definitions
    - _Requirements: 2.8, 7.1, 7.3_

  - [x] 3.11 Implement full document formatting
    - Output [meta] section
    - Output [refs] section
    - Output content nodes
    - _Requirements: 2.1-2.8_

- [x] 4. Checkpoint - Human Formatter Complete
  - Ensure all formatter tests pass, ask the user if questions arise.

- [x] 5. Format Detector
  - [x] 5.1 Create `src/format_detector.rs` module
    - Define `DxmFormat` enum (Llm, Human, Machine, Unknown)
    - Define `FormatDetector` struct
    - _Requirements: 6.1-6.3_

  - [x] 5.2 Implement format detection logic
    - Check for DXMB magic bytes (Machine format)
    - Check for @dxm| or N| patterns (LLM format)
    - Check for [meta] or # patterns (Human format)
    - _Requirements: 6.1, 6.2, 6.3_

  - [x] 5.3 Write property test for format detection
    - **Property 2: Format Detection Accuracy**
    - **Validates: Requirements 6.1, 6.2, 6.3**

- [x] 6. Auto-Formatter
  - [x] 6.1 Create `src/auto_formatter.rs` module
    - Define `AutoFormatter` struct
    - Define `FormatError` enum
    - Implement `new()` and `with_config()` constructors
    - _Requirements: 3.1-3.7_

  - [x] 6.2 Implement auto-format logic
    - Parse input to DxmDocument
    - Format using HumanFormatter
    - Return formatted output
    - _Requirements: 3.1, 3.6_

  - [x] 6.3 Write property test for auto-formatter idempotence
    - **Property 9: Auto-Formatter Idempotence**
    - **Validates: Requirements 3.1, 3.6**

- [x] 7. Round-Trip Properties
  - [x] 7.1 Write property test for human format round trip
    - **Property 1: Human Format Parse-Format Round Trip**
    - **Validates: Requirements 2.9, 1.1-1.9**

  - [x] 7.2 Write property test for LLM-Human conversion round trip
    - **Property 3: LLM-Human Format Conversion Round Trip**
    - **Validates: Requirements 6.4, 6.5, 6.6**

- [x] 8. Checkpoint - Core Rust Implementation Complete
  - Ensure all Rust tests pass, ask the user if questions arise.

- [x] 9. Enhanced Human Parser
  - [x] 9.1 Enhance GFM table parsing
    - Parse | col1 | col2 | header rows
    - Parse |---|---| separator rows
    - Parse | data | data | data rows
    - _Requirements: 1.5_

  - [x] 9.2 Enhance reference error handling
    - Collect undefined reference errors
    - Include suggestions from defined refs
    - _Requirements: 7.5, 10.4_

  - [x] 9.3 Write property test for reference resolution
    - **Property 7: Reference Resolution**
    - **Validates: Requirements 7.4, 7.5, 1.8**

  - [x] 9.4 Enhance error collection
    - Collect all errors (not just first)
    - Include line, column, snippet for each
    - _Requirements: 10.1, 10.2, 10.5_

  - [x] 9.5 Write property test for error location accuracy
    - **Property 8: Error Location Accuracy**
    - **Validates: Requirements 10.1, 10.2**

  - [x] 9.6 Write property test for multiple error collection
    - **Property 12: Multiple Error Collection**
    - **Validates: Requirements 10.5**

- [x] 10. Checkpoint - Parser Enhancements Complete
  - Ensure all parser tests pass, ask the user if questions arise.

- [x] 11. VSCode Extension - Format Detector
  - [x] 11.1 Enhance `extension/src/formatDetector.ts`
    - Add DxmFormat enum with Llm, Human, Machine, Unknown
    - Implement detectFormat() function
    - Add detection for DXMB magic bytes
    - Add detection for LLM syntax patterns
    - Add detection for Human syntax patterns
    - _Requirements: 5.1, 6.1-6.3_

- [x] 12. VSCode Extension - Document Manager
  - [x] 12.1 Create `extension/src/dxmDocumentManager.ts`
    - Define DxmDocumentManager class
    - Implement openDocument() method
    - Implement saveDocument() method
    - Implement formatDocument() method
    - _Requirements: 5.1, 5.3_

  - [x] 12.2 Implement format conversion
    - Implement convertFormat() method
    - Support LLM to Human conversion
    - Support Human to LLM conversion
    - _Requirements: 5.4, 6.4, 6.5_

- [x] 13. VSCode Extension - Commands
  - [x] 13.1 Register format conversion commands
    - Add "DXM: Convert to Human Format" command
    - Add "DXM: Convert to LLM Format" command
    - Add "DXM: Toggle Table Style" command
    - _Requirements: 5.4, 5.5_

  - [x] 13.2 Implement auto-format on save
    - Add configuration option for auto-format
    - Hook into onWillSaveTextDocument event
    - Apply formatting when enabled
    - _Requirements: 5.3, 3.1_

- [x] 14. VSCode Extension - Hover Provider
  - [x] 14.1 Implement reference hover
    - Detect [^key] patterns in document
    - Show resolved value on hover
    - _Requirements: 5.6, 7.2_

- [x] 15. VSCode Extension - Diagnostics
  - [x] 15.1 Implement error diagnostics
    - Parse document and collect errors
    - Display errors as inline diagnostics
    - Update diagnostics on document change
    - _Requirements: 5.8, 10.6_

- [x] 16. Checkpoint - VSCode Extension Complete
  - Ensure all extension tests pass, ask the user if questions arise.

- [x] 17. Integration and Wiring
  - [x] 17.1 Export new modules from lib.rs
    - Export table_renderer module
    - Export human_formatter module
    - Export format_detector module
    - Export auto_formatter module
    - _Requirements: All_

  - [x] 17.2 Update existing serializer.rs
    - Use new HumanFormatter for human serialization
    - Deprecate old HumanSerializer in favor of new one
    - _Requirements: 2.1-2.8_

  - [x] 17.3 Wire extension to WASM
    - Extension uses TypeScript implementations (humanFormatterV3, humanParserV3) as primary
    - WASM bindings in dx-serializer are optional fallback for validation
    - TypeScript formatters already integrate with new human format functionality
    - _Requirements: 5.1-5.8_

- [x] 18. Final Checkpoint
  - Rust code compiles: `cargo check -p dx-markdown` passes with only pre-existing warnings
  - TypeScript compiles: `npx tsc -p . --noEmit` passes in extension folder
  - All new modules exported from lib.rs (table_renderer, human_formatter, format_detector, auto_formatter)
  - HumanSerializer deprecated in favor of HumanFormatter
  - Extension hover provider and diagnostics provider registered
  - Format conversion commands registered (dxm.convertToHuman, dxm.convertToLlm, dxm.toggleTableStyle)

## Notes

- All tasks are required for comprehensive validation
- Each task references specific requirements for traceability
- Checkpoints ensure incremental validation
- Property tests validate universal correctness properties
- Unit tests validate specific examples and edge cases
- The implementation uses Rust for core functionality and TypeScript for VSCode extension

