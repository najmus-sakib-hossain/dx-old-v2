# Implementation Plan: Token Efficiency Display

## Overview

This implementation plan covers adding comprehensive token efficiency metrics to the DX Serializer extension and CLI. The work is organized into phases: Rust crate enhancements, WASM bindings, TypeScript services, status bar UI, and CLI commands.

## Tasks

- [x] 1. Enhance Rust Serializer Token Counter
  - [x] 1.1 Add TOON format converter to serializer crate
    - Add `toon_to_dx` and `dx_to_toon` functions in `crates/serializer/src/converters/`
    - Implement TOON parsing and serialization
    - _Requirements: 2.1, 2.4_

  - [x] 1.2 Write property test for TOON conversion round-trip
    - **Property 2: Format Conversion Round-Trip**
    - **Validates: Requirements 2.1, 2.2**

  - [x] 1.3 Extend TokenCounter with all model support
    - Ensure TokenCounter returns counts for all 4 models (OpenAI, Claude, Gemini, Other)
    - Add token ID extraction when available
    - _Requirements: 1.1, 1.3_

  - [x] 1.4 Write property test for multi-model token counting
    - **Property 1: Multi-Model Token Counting Completeness**
    - **Validates: Requirements 1.1, 1.3**

- [x] 2. Checkpoint - Ensure Rust tests pass
  - Ensure all tests pass, ask the user if questions arise.
  - ✅ All 527 tests pass (fixed pre-existing alignment issue in safe_deserialize_props.rs)

- [x] 3. Extend WASM Bindings
  - [x] 3.1 Add token counting WASM exports
    - Export `count_tokens` and `count_tokens_all` functions
    - Export token ID arrays
    - _Requirements: 1.2_

  - [x] 3.2 Add format conversion WASM exports
    - Export `dx_to_json`, `dx_to_yaml`, `dx_to_toml`, `dx_to_toon`
    - Export reverse conversions for CLI support
    - _Requirements: 2.1_

  - [ ] 3.3 Rebuild WASM package
    - Run `wasm-pack build` in serializer crate
    - Copy output to `extension/wasm/`
    - _Requirements: 1.2_
    - ⚠️ Note: WASM build requires cdylib crate-type which causes issues on Windows. Build on Linux/Mac or CI.

- [x] 4. Implement TypeScript Services
  - [x] 4.1 Create TokenEfficiencyService
    - Implement `countTokens()` using WASM bindings
    - Implement fallback character-based counting
    - _Requirements: 1.1, 1.4_

  - [x] 4.2 Create FormatConverterService
    - Implement all format conversion methods
    - Use WASM bindings for conversions
    - _Requirements: 2.1, 2.2_

  - [x] 4.3 Write property test for savings calculation
    - **Property 3: Savings Calculation Correctness**
    - **Validates: Requirements 4.1, 4.2**

  - [x] 4.4 Implement EfficiencyReport generation
    - Combine token counts and format equivalents
    - Calculate savings percentages for all formats
    - _Requirements: 4.1, 4.4_

- [ ] 5. Checkpoint - Ensure TypeScript tests pass
  - Ensure all tests pass, ask the user if questions arise.
  - ⚠️ Note: Pre-existing TypeScript compilation errors in extension (85 errors in 12 files). New TokenEfficiencyService and FormatConverterService files compile without errors.

- [x] 6. Implement Status Bar UI
  - [x] 6.1 Enhance TokenCounterStatusBar class
    - Update to use TokenEfficiencyService
    - Display savings percentage in status bar text
    - _Requirements: 3.1_

  - [x] 6.2 Implement detailed panel webview
    - Create webview panel showing all token counts
    - Display savings vs JSON, YAML, TOML, TOON
    - Show token IDs when available
    - _Requirements: 3.2_

  - [x] 6.3 Add copy buttons to panel
    - Implement copy functionality for all 5 formats
    - Show confirmation notification on copy
    - _Requirements: 7.1, 7.2, 7.3, 7.4, 7.5, 7.6_

  - [x] 6.4 Add debounced update on document change
    - Implement 500ms debounce for token recalculation
    - _Requirements: 3.3_

- [ ] 7. Checkpoint - Test extension manually
  - Ensure all tests pass, ask the user if questions arise.

- [ ] 8. Implement CLI Convert Command
  - [ ] 8.1 Create convert command structure
    - Add `convert` subcommand to CLI
    - Parse glob pattern, --output-dir, --dry-run, --format flags
    - _Requirements: 5.1, 5.4, 5.5, 5.7_

  - [ ] 8.2 Implement file discovery and filtering
    - Use glob crate for pattern matching
    - Filter by format when --format specified
    - _Requirements: 5.1, 5.7_

  - [ ] 8.3 Write property test for glob pattern matching
    - **Property 4: Glob Pattern File Matching**
    - **Validates: Requirements 5.1**

  - [ ] 8.4 Implement bulk conversion logic
    - Convert each file using serializer crate
    - Write output with .dx extension
    - _Requirements: 5.2, 5.3_

  - [ ] 8.5 Write property test for format conversion support
    - **Property 5: Format-Specific Conversion Support**
    - **Validates: Requirements 5.2, 5.3**

  - [ ] 8.6 Implement conversion summary output
    - Display file count, success/failure counts
    - Show total token savings
    - _Requirements: 5.6_

- [ ] 9. Implement CLI Tokens Command
  - [ ] 9.1 Create tokens command structure
    - Add `tokens` subcommand to CLI
    - Parse file/pattern, --json, --compare flags
    - _Requirements: 6.1_

  - [ ] 9.2 Implement single file token analysis
    - Display token counts for all models
    - Show token IDs when available
    - _Requirements: 6.1_

  - [ ] 9.3 Implement JSON output mode
    - Output valid JSON with tokenCounts, tokenIds, savings
    - _Requirements: 6.2_

  - [ ] 9.4 Write property test for JSON output schema
    - **Property 7: JSON Output Schema Validity**
    - **Validates: Requirements 6.2**

  - [ ] 9.5 Implement compare mode
    - Show side-by-side DX vs other formats
    - _Requirements: 6.3_

  - [ ] 9.6 Implement multi-file aggregation
    - Sum token counts across files
    - Calculate total savings
    - _Requirements: 6.4_

  - [ ] 9.7 Write property test for aggregation correctness
    - **Property 8: Multi-File Aggregation Correctness**
    - **Validates: Requirements 6.4**

- [ ] 10. Final Checkpoint
  - Ensure all tests pass, ask the user if questions arise.

## Notes

- All tasks including property-based tests are required
- Each task references specific requirements for traceability
- Checkpoints ensure incremental validation
- Property tests validate universal correctness properties
- Unit tests validate specific examples and edge cases
