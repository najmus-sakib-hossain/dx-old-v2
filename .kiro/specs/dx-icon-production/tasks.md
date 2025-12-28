# Implementation Plan: DX Icon Production

## Overview

This implementation plan migrates the `dx-icon` crate from FlatBuffers to DX Serializer, making it production-ready with proper binary loading, indexing, and search capabilities. The implementation follows an incremental approach, ensuring each step builds on the previous and ends with working, tested code.

## Tasks

- [x] 1. Update Dependencies and Remove FlatBuffers
  - [x] 1.1 Update Cargo.toml to remove FlatBuffers dependencies
    - Remove `flatbuffers` and `flatc-rust` from dependencies and build-dependencies
    - Add `serializer = { path = "../serializer" }` as workspace dependency
    - Add `thiserror = "1.0"` for error handling
    - Add `proptest = "1.0"` as dev-dependency for property testing
    - _Requirements: 1.1, 1.2, 1.3_

  - [x] 1.2 Remove FlatBuffers generated code and schema
    - Delete `src/icon_generated.rs`
    - Remove `schema/icon.fbs` (keep for reference in docs if needed)
    - Remove FlatBuffers-related code from `src/lib.rs`
    - _Requirements: 1.1, 1.4_

- [x] 2. Implement Data Model
  - [x] 2.1 Create `src/model.rs` with core data structures
    - Define `Icon`, `IconSet`, `IconSetInfo`, `Author`, `License` structs
    - Define `SvglIcon` struct for SVG file icons
    - Define `RegistryEntry` and `IconRegistry` structs
    - Implement `Serialize` and `Deserialize` for all structs
    - _Requirements: 5.1, 5.2, 5.3, 5.4_

  - [x] 2.2 Write property test for data model serialization round-trip
    - **Property 1: DX Format Round-Trip Consistency**
    - **Validates: Requirements 2.1, 2.2, 5.4**

- [x] 3. Implement Error Handling
  - [x] 3.1 Create `src/error.rs` with IconError enum
    - Define `SetNotFound`, `IconNotFound`, `MissingField`, `ParseError`, `ConversionError`, `IoError`, `DxError` variants
    - Implement `From` traits for std::io::Error, serde_json::Error, serializer::DxError
    - Define `Result<T>` type alias
    - _Requirements: 9.1, 9.2, 9.3, 9.4, 9.5_

- [x] 4. Implement DX Serializer Integration
  - [x] 4.1 Create `src/dx_format.rs` with conversion functions
    - Implement `iconset_to_document()` - convert IconSet to DxDocument
    - Implement `document_to_iconset()` - convert DxDocument to IconSet
    - Implement `iconset_to_llm()` - serialize to DX LLM text format
    - Implement `iconset_to_machine()` - serialize to DX Machine binary format
    - Implement `llm_to_iconset()` - parse from DX LLM format
    - Implement `machine_to_iconset()` - parse from DX Machine format
    - Use abbreviated keys: px, nm, t, v, h, cat, pal, b, w
    - _Requirements: 2.1, 2.2, 2.5, 8.1, 8.2, 8.3, 8.4, 8.5, 8.6_

  - [x] 4.2 Write property test for SVG body preservation
    - **Property 2: SVG Body Preservation**
    - **Validates: Requirements 2.6**

  - [x] 4.3 Write property test for abbreviated keys
    - **Property 4: Abbreviated Keys in Output**
    - **Validates: Requirements 2.5**

- [x] 5. Implement Registry
  - [x] 5.1 Create `src/registry.rs` with registry functions
    - Implement `registry_to_document()` - convert IconRegistry to DxDocument
    - Implement `document_to_registry()` - convert DxDocument to IconRegistry
    - Implement `registry_to_llm()` and `registry_to_machine()`
    - Implement `llm_to_registry()` and `machine_to_registry()`
    - _Requirements: 3.1, 3.3_
    - Note: Registry functions implemented in `src/dx_format.rs`

  - [x] 5.2 Write property test for registry completeness
    - **Property 5: Registry Completeness**
    - **Validates: Requirements 3.1, 3.3**

- [x] 6. Checkpoint - Core Conversion Working
  - All 28 tests pass including:
    - Model tests (JSON round-trip)
    - Error handling tests
    - DX format conversion tests (LLM and Machine)
    - Property tests for SVG body preservation
    - Property tests for abbreviated keys
    - Property tests for registry completeness

- [x] 7. Update Build Script
  - [x] 7.1 Rewrite `build.rs` to use DX Serializer
    - Remove FlatBuffers compilation code
    - Implement JSON icon set processing with DX conversion
    - Implement SVG file processing with DX conversion
    - Generate registry manifest
    - Output conversion statistics (size comparison)
    - Handle parse errors gracefully with warnings
    - _Requirements: 6.1, 6.2, 6.3, 6.4, 6.5_

  - [x] 7.2 Generate embedded loader code
    - Create `src/generated/mod.rs` with `include_bytes!` for all icon sets
    - Generate loader function that initializes all icon sets
    - _Requirements: 4.1_

- [x] 8. Implement Icon Reader
  - [x] 8.1 Create `src/reader.rs` with IconReader struct
    - Implement `IconReader::new()` with embedded data loading
    - Implement `get(prefix, id)` for O(1) icon lookup
    - Implement `get_set(prefix)` for full icon set access
    - Implement `list_sets()` for registry enumeration
    - Implement `search(query)` for substring matching
    - Implement `total_icons()` and `total_sets()` accessors
    - _Requirements: 4.2, 4.4, 4.5, 4.6_

  - [-] 8.2 Write property test for icon lookup correctness
    - **Property 6: Icon Lookup Correctness**
    - **Validates: Requirements 4.4**

  - [ ] 8.3 Write property test for list sets completeness
    - **Property 7: List Sets Completeness**
    - **Validates: Requirements 4.5**

  - [ ] 8.4 Write property test for search result validity
    - **Property 8: Search Result Validity**
    - **Validates: Requirements 4.6**

- [x] 9. Implement SVGL Reader
  - [x] 9.1 Create `src/svgl_reader.rs` with SvglReader struct
    - Implement `SvglReader::new()` with embedded SVGL data
    - Implement `get(id)` for icon lookup
    - Implement `list_icons()` for enumeration
    - Implement `search(query)` for substring matching
    - _Requirements: 4.3_

- [x] 10. Checkpoint - Readers Working
  - All readers implemented and compiling
  - IconReader: loads 225 icon sets with 297,030 icons
  - SvglReader: loads 912 SVGL brand icons
  - Tests pass for reader functionality

- [ ] 11. Update Framework Component Generation
  - [ ] 11.1 Move and update `src/converters/utils.rs` to `src/components.rs`
    - Add `to_svg()` method to Icon struct
    - Update `to_react_component()` to work with new Icon struct
    - Update `to_vue_component()` to work with new Icon struct
    - Update `to_svelte_component()` to work with new Icon struct
    - Update `to_solid_component()` to work with new Icon struct
    - Update `to_qwik_component()` to work with new Icon struct
    - Update `to_astro_component()` to work with new Icon struct
    - Ensure proper escaping of special characters
    - _Requirements: 7.1, 7.2, 7.3, 7.4, 7.5, 7.6, 7.7, 7.8_

  - [ ] 11.2 Write property test for framework component body inclusion
    - **Property 9: Framework Component Body Inclusion**
    - **Validates: Requirements 7.1, 7.2, 7.3, 7.4, 7.5, 7.6, 7.7**

  - [ ] 11.3 Write property test for special character escaping
    - **Property 10: Special Character Escaping**
    - **Validates: Requirements 7.8**

- [ ] 12. Update Public API
  - [ ] 12.1 Update `src/lib.rs` with new module structure
    - Export `IconReader`, `SvglReader` as primary APIs
    - Export `Icon`, `IconSet`, `IconSetInfo`, `IconRegistry` types
    - Export `IconError` and `Result` types
    - Export DX format conversion functions for advanced use
    - Remove old FlatBuffers exports
    - _Requirements: 5.1, 5.2, 5.3, 9.1_

- [ ] 13. Write Size Reduction Test
  - [ ] 13.1 Write property test for size reduction
    - **Property 3: Size Reduction**
    - **Validates: Requirements 2.3**

- [ ] 14. Update Examples
  - [ ] 14.1 Update `examples/iconsets_usage.rs`
    - Use new IconReader API
    - Demonstrate get, search, list_sets operations
    - Show framework component generation
    - _Requirements: 11.4_

  - [ ] 14.2 Update `examples/framework_usage.rs`
    - Use new Icon struct methods
    - Generate components for multiple frameworks
    - _Requirements: 11.4_

- [ ] 15. Update Documentation
  - [ ] 15.1 Update `README.md` with comprehensive documentation
    - Document IconReader API usage
    - Document search and filter capabilities
    - Document framework component generation
    - Include DX Serializer integration pattern for other DX crates
    - Add performance comparison notes
    - _Requirements: 11.1, 11.2, 11.3, 11.5, 8.7_

- [ ] 16. Final Checkpoint
  - Ensure all tests pass, ask the user if questions arise.

- [ ] 17. Cleanup
  - [ ] 17.1 Remove deprecated files and code
    - Remove `src/converters/iconsets.rs` (functionality moved)
    - Remove `src/converters/svgl.rs` (functionality moved)
    - Remove `src/converters/mod.rs` if empty
    - Remove `src/readers/mod.rs` (replaced by new reader)
    - Clean up any unused imports
    - _Requirements: 1.1, 1.2_

## Notes

- All tasks including property-based tests are required for comprehensive coverage
- Each task references specific requirements for traceability
- Checkpoints ensure incremental validation
- Property tests validate universal correctness properties
- Unit tests validate specific examples and edge cases
