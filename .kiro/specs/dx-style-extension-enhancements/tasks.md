# Implementation Plan: DX Style Extension Enhancements

## Overview

This implementation plan covers the enhancement of the DX VS Code extension with dx-style features including MDN hover information, mini CSS viewer with inline editing, color picker, smart inline expansion, and production fixes for the dx-style Rust crate. Tasks are organized to build incrementally with early validation of core functionality.

## Tasks

- [x] 1. Relocate Figlet Fonts to dx-font Crate
  - [x] 1.1 Create figlet/ directory in crates/font
    - Create `crates/font/figlet/` directory structure
    - _Requirements: 1.2_
  - [x] 1.2 Move all .dx font files from crates/style/fonts to crates/font/figlet
    - Copy all 400+ .dx font files
    - Verify file count matches original
    - _Requirements: 1.2, 1.4_
  - [x] 1.3 Write property test for font migration integrity
    - **Property 1: Font Migration Integrity**
    - **Validates: Requirements 1.4**
  - [x] 1.4 Add README.md documenting figlet fonts purpose and future usage
    - Document that these are CLI figlet fonts for ASCII art text rendering
    - Note future integration plans with dx-font crate
    - _Requirements: 1.3_
  - [x] 1.5 Remove fonts/ directory from crates/style
    - Delete the empty fonts/ directory after migration
    - _Requirements: 1.1_

- [x] 2. Checkpoint - Verify font migration
  - Ensure all font files are migrated correctly
  - Verify crates/style/fonts no longer exists
  - Ask the user if questions arise

- [x] 3. Fix BinaryDawnReader Binary Search
  - [x] 3.1 Update BinaryDawnWriter to sort entries by ID before building
    - Modify `build()` method to sort entries by ID
    - Ensure deterministic output for same input
    - _Requirements: 7.3, 7.4_
  - [x] 3.2 Update BinaryDawnReader::get_css() to use binary_search_by_key
    - Replace `.position()` with `.binary_search_by_key()`
    - Handle the Result type correctly
    - _Requirements: 7.1, 7.2_
  - [x] 3.3 Write property test for binary search correctness
    - **Property 8: Binary Search Correctness**
    - **Validates: Requirements 7.1, 7.2**
  - [x] 3.4 Write property test for entry sorting guarantee
    - **Property 9: Entry Sorting Guarantee**
    - **Validates: Requirements 7.3, 7.4**

- [x] 4. Fix UTF-8 Handling in HTML Rewriter
  - [x] 4.1 Update iter_class_attributes to use char_indices instead of byte indexing
    - Replace `bytes[pos] as char` with proper UTF-8 iteration
    - Handle multi-byte characters correctly
    - _Requirements: 8.1, 8.2_
  - [x] 4.2 Add support for escaped quotes in class attributes
    - Handle `\"` within attribute values
    - _Requirements: 8.3_
  - [x] 4.3 Add support for multi-line class attributes
    - Handle newlines within class attribute values
    - _Requirements: 8.4_
  - [x] 4.4 Write property test for UTF-8 preservation
    - **Property 10: UTF-8 Preservation**
    - **Validates: Requirements 8.1, 8.2**

- [x] 5. Checkpoint - Verify Rust fixes
  - Run `cargo test -p dx-style`
  - Ensure all existing tests pass
  - Ensure new property tests pass
  - Ask the user if questions arise

- [x] 6. Clean Up dx-style Dependencies
  - [x] 6.1 Analyze reqwest usage and remove if not needed for core functionality
    - Check if reqwest is used in core style generation
    - Move to optional feature if only used for specific features
    - _Requirements: 9.1_
  - [x] 6.2 Analyze tokio usage and make optional if not needed for core functionality
    - Check if tokio is used in core style generation
    - Move to optional feature if only used for async operations
    - _Requirements: 9.2_
  - [x] 6.3 Document which features require async runtime
    - Update README.md with feature documentation
    - _Requirements: 9.3_
  - [x] 6.4 Write test verifying core functionality works without async runtime
    - Test compile() function without tokio runtime
    - _Requirements: 9.4_

- [x] 7. Add Integration Tests for Full Pipeline
  - [x] 7.1 Create integration test for HTML → CSS compilation
    - Test with real HTML containing dx-style classnames
    - Verify CSS output is correct
    - _Requirements: 10.1_
  - [x] 7.2 Create integration test for Binary Dawn round-trip
    - Write CSS to Binary Dawn format
    - Read back and verify all entries
    - _Requirements: 10.2_
  - [x] 7.3 Write property test for pipeline round-trip
    - **Property 11: Pipeline Round-Trip**
    - **Validates: Requirements 10.3**
  - [x] 7.4 Create integration test for auto-grouping HTML output
    - Test that grouped HTML is valid
    - Verify classnames are correctly replaced
    - _Requirements: 10.4_
  - [x] 7.5 Add descriptive error messages for pipeline failures
    - Update error types to indicate which stage failed
    - _Requirements: 10.5_

- [x] 8. Document AppState and Engine Initialization
  - [x] 8.1 Add documentation for AppState initialization
    - Document how StyleEngine is loaded
    - Explain the OnceLock pattern used
    - _Requirements: 11.1_
  - [x] 8.2 Add documentation for engine configuration options
    - Document environment variables (DX_DEBUG, DX_FORCE_FULL, etc.)
    - Document config file options
    - _Requirements: 11.2_
  - [x] 8.3 Add example code for common usage patterns
    - Add examples/ directory with usage examples
    - _Requirements: 11.3_
  - [x] 8.4 Update compile() function to use proper error types
    - Replace `Result<(), String>` with `Result<(), StyleError>`
    - _Requirements: 11.4_

- [x] 9. Checkpoint - Verify Rust crate is production ready
  - Run full test suite: `cargo test -p dx-style`
  - Run clippy: `cargo clippy -p dx-style`
  - Verify documentation builds: `cargo doc -p dx-style`
  - Ask the user if questions arise

- [-] 10. Create MDN Reference Data Module
  - [x] 10.1 Create mdnData.ts with CSS property information
    - Include property name, description, syntax for common properties
    - Include browser support data
    - _Requirements: 2.1, 2.2, 2.4_
  - [x] 10.2 Create classname-to-property mapping
    - Map dx-style classname patterns to CSS properties
    - Support wildcard patterns (e.g., `p-*` → `padding`)
    - _Requirements: 2.1_
  - [ ] 10.3 Write property test for MDN hover content completeness
    - **Property 2: MDN Hover Content Completeness**
    - **Validates: Requirements 2.1, 2.2, 2.3, 2.4**

- [x] 11. Create StyleHoverProvider
  - [x] 11.1 Create styleHoverProvider.ts with basic hover functionality
    - Detect dx-style classnames at cursor position
    - Return hover content with MDN info
    - _Requirements: 2.1, 2.3_
  - [x] 11.2 Add browser compatibility display
    - Show browser version support
    - Highlight limited support warnings
    - _Requirements: 2.2, 2.5_
  - [x] 11.3 Add MDN documentation link
    - Include clickable link to full MDN page
    - _Requirements: 2.3_
  - [x] 11.4 Register hover provider in extension.ts
    - Register for HTML, JSX, TSX, Vue file types
    - _Requirements: 2.1_

- [x] 12. Create Output File Mapping Module
  - [x] 12.1 Create outputMapping.ts to track classname-to-line relationships
    - Parse output CSS file to build mapping
    - Track line numbers for each classname
    - _Requirements: 3.3, 3.4_
  - [x] 12.2 Add file watcher to update mapping on CSS file changes
    - Watch output CSS file for changes
    - Rebuild mapping when file changes
    - _Requirements: 3.1_
  - [x] 12.3 Write property test for generated CSS display accuracy
    - **Property 3: Generated CSS Display Accuracy**
    - **Validates: Requirements 3.1, 3.2, 3.3, 3.4**

- [x] 13. Create Mini CSS Viewer Component
  - [x] 13.1 Create cssMiniViewer.ts with webview panel
    - Display CSS with syntax highlighting
    - Show line numbers and file path
    - _Requirements: 3.1, 3.2, 3.3, 3.4_
  - [x] 13.2 Add click-to-navigate functionality
    - Open output file at specific line on click
    - _Requirements: 3.5_
  - [x] 13.3 Add inline editing capability
    - Make CSS content directly editable
    - _Requirements: 3.6, 3.7_
  - [x] 13.4 Add save functionality
    - Save changes to output file on blur or Ctrl+S
    - _Requirements: 3.8_
  - [x] 13.5 Add copy-to-clipboard button
    - Copy displayed CSS to clipboard
    - _Requirements: 3.10_
  - [x] 13.6 Handle missing output file case
    - Show "Styles not compiled" message
    - _Requirements: 3.9_

- [x] 14. Integrate Mini CSS Viewer with Hover Provider
  - [x] 14.1 Update StyleHoverProvider to include mini CSS viewer
    - Show generated CSS in hover content
    - Include file path and line numbers
    - _Requirements: 3.1, 3.3, 3.4_
  - [x] 14.2 Add command to open full mini viewer
    - Register command for detailed view
    - _Requirements: 3.5_

- [x] 15. Checkpoint - Verify hover and mini viewer
  - Test hover on dx-style classnames in HTML/JSX/TSX files
  - Verify MDN info displays correctly
  - Verify mini CSS viewer shows correct CSS
  - Test inline editing and save
  - Ask the user if questions arise

- [x] 16. Create Color Picker Module
  - [x] 16.1 Create colorPicker.ts with color parsing logic
    - Parse HEX, RGB, HSL, OKLCH formats
    - _Requirements: 4.4_
  - [x] 16.2 Add color classname detection
    - Detect color-related classnames (bg-*, text-*, border-*, etc.)
    - _Requirements: 4.1_
  - [x] 16.3 Write property test for color parsing round-trip
    - **Property 4: Color Parsing Round-Trip**
    - **Validates: Requirements 4.4, 4.5**
  - [x] 16.4 Add color swatch preview to hover
    - Display color swatch in hover content
    - _Requirements: 4.1, 4.5_
  - [x] 16.5 Integrate VS Code color picker
    - Use VS Code's built-in color picker API
    - _Requirements: 4.2_
  - [x] 16.6 Add classname update on color selection
    - Update classname when new color is selected
    - _Requirements: 4.3_

- [-] 17. Create Inline Decoration Provider
  - [ ] 17.1 Create inlineDecorationProvider.ts
    - Track cursor position changes
    - Manage decoration lifecycle
    - _Requirements: 5.1, 5.2, 5.3_
  - [ ] 17.2 Add grouped classname detection
    - Detect `dxg-` prefixed classnames
    - _Requirements: 5.4_
  - [ ] 17.3 Load group registry from dx-style output
    - Parse group definitions from Binary Dawn or config
    - _Requirements: 5.1_
  - [ ] 17.4 Write property test for inline expansion correctness
    - **Property 5: Inline Expansion Correctness**
    - **Validates: Requirements 5.1, 5.4**
  - [ ] 17.5 Write property test for document content preservation
    - **Property 6: Document Content Preservation**
    - **Validates: Requirements 5.6**
  - [ ] 17.6 Add decoration styling
    - Apply muted color and smaller font to expanded classnames
    - _Requirements: 5.5_
  - [ ] 17.7 Register decoration provider in extension.ts
    - Register for HTML, JSX, TSX, Vue file types
    - _Requirements: 5.1_

- [ ] 18. Add Auto-Grouping Configuration
  - [ ] 18.1 Add configuration option for auto-grouping
    - Add `dx.style.autoGrouping.enabled` setting
    - Default to false
    - _Requirements: 6.1, 6.3_
  - [ ] 18.2 Update grouping logic to respect configuration
    - Skip grouping when disabled
    - _Requirements: 6.4_
  - [ ] 18.3 Write property test for grouping optimization benefit
    - **Property 7: Grouping Optimization Benefit**
    - **Validates: Requirements 6.2**

- [ ] 19. Final Checkpoint - Full integration test
  - Test all features together in a real project
  - Verify hover with MDN info, CSS preview, and color picker
  - Verify inline expansion on cursor line
  - Verify auto-grouping configuration works
  - Run all property tests
  - Ask the user if questions arise

## Notes

- All tasks are required for comprehensive implementation
- Each task references specific requirements for traceability
- Checkpoints ensure incremental validation
- Property tests validate universal correctness properties
- Unit tests validate specific examples and edge cases
- The Rust crate fixes (tasks 3-8) should be completed before extension features (tasks 10-18) to ensure the backend is stable
