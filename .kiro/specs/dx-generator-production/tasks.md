# Implementation Plan: dx-generator Production Ready

## Overview

This implementation plan transforms dx-generator from prototype to production-ready, integrating with dx-cli and dx-extension. Tasks are ordered to build foundational components first, then integration layers.

## Tasks

- [x] 1. Complete Core Generator Foundation
  - [x] 1.1 Remove `#![allow(dead_code)]` and implement all stub functions in `crates/generator/src/`
    - Complete `patcher.rs` XOR diff implementation
    - Complete `capability.rs` Ed25519 signing
    - Complete `fusion.rs` bundle generation
    - Complete `pool.rs` template pooling
    - Complete `cache.rs` caching logic
    - Complete `dirty.rs` dirty tracking
    - Complete `session.rs` session management
    - Complete `token.rs` token registry
    - _Requirements: 8.1, 8.2, 8.3, 5.5_

  - [x] 1.2 Write property test for XOR Patch Equivalence
    - **Property 3: XOR Patch Equivalence**
    - **Validates: Requirements 8.1, 8.2**

  - [x] 1.3 Implement Smart Placeholder system in `crates/generator/src/params.rs`
    - Add `SmartPlaceholder` struct with type information
    - Implement `PlaceholderValueType` enum (PascalCase, snake_case, etc.)
    - Implement `Transform` enum and transform pipeline
    - Add dependency resolution with topological sort
    - _Requirements: 4.1, 4.2, 4.3, 4.4, 4.5, 4.6_

  - [x] 1.4 Write property test for Placeholder Resolution
    - **Property 2: Placeholder Resolution Correctness**
    - **Validates: Requirements 4.1, 4.2, 4.3, 4.6**

- [x] 2. Checkpoint - Core Generator Tests Pass
  - Ensure all tests pass, ask the user if questions arise.

- [x] 3. Implement Template Registry
  - [x] 3.1 Create `crates/generator/src/registry.rs` module
    - Implement `TemplateMetadata` struct
    - Implement `ParameterSchema` struct
    - Implement `TemplateRegistry` with local storage
    - Add template discovery from `.dx/templates/` directory
    - _Requirements: 5.1, 5.4, 5.6_

  - [x] 3.2 Write property test for Registry Search
    - **Property 4: Registry Search Completeness**
    - **Validates: Requirements 5.1, 5.4**

  - [x] 3.3 Implement signature verification in registry
    - Add Ed25519 signature verification on template load
    - Add signature generation for publishing
    - _Requirements: 5.5_

  - [x] 3.4 Write property test for Signature Verification
    - **Property 11: Signature Verification**
    - **Validates: Requirements 5.5**

- [x] 4. Implement Metrics Tracking
  - [x] 4.1 Create `crates/generator/src/metrics.rs` module
    - Implement `GenerationMetrics` struct
    - Implement `TemplateStats` struct
    - Add persistence to `.dx/stats.json`
    - Implement token savings estimation
    - _Requirements: 10.1, 10.2, 10.5, 10.6_

  - [x] 4.2 Write property test for Metrics Accuracy
    - **Property 6: Metrics Accuracy**
    - **Validates: Requirements 10.1, 10.2, 10.5**

- [x] 5. Checkpoint - Registry and Metrics Tests Pass
  - Ensure all tests pass, ask the user if questions arise.

- [x] 6. Implement CLI Integration
  - [x] 6.1 Create `crates/cli/src/commands/gen.rs` module
    - Implement `GenCommands` enum with all subcommands
    - Add `dx gen run` command implementation
    - Add `dx gen list` command implementation
    - Add `dx gen init` command implementation
    - _Requirements: 1.1, 1.2, 1.3, 1.5, 1.6_

  - [x] 6.2 Add `dx gen compile` command
    - Implement template compilation from .hbs to .dxt
    - Add syntax error reporting with line/column
    - Add validation-only mode (--check)
    - _Requirements: 9.1, 9.2, 9.3, 9.5_

  - [x] 6.3 Write property test for Compilation Round-Trip
    - **Property 1: Template Compilation Round-Trip**
    - **Validates: Requirements 9.1, 9.4**

  - [x] 6.4 Add `dx gen scaffold` command
    - Implement multi-file bundle generation
    - Add conditional file inclusion
    - Add path placeholder resolution
    - _Requirements: 7.1, 7.2, 7.3, 7.4, 7.5_

  - [x] 6.5 Write property test for Scaffold Completeness
    - **Property 5: Scaffold Bundle Completeness**
    - **Validates: Requirements 7.1, 7.2, 7.3**

  - [x] 6.6 Add `dx gen watch` command
    - Implement file system watcher
    - Add debouncing logic
    - Add hook configuration from dx.toml
    - _Requirements: 6.1, 6.2, 6.3, 6.5, 6.6_

  - [x] 6.7 Write property test for Debounce Behavior
    - **Property 10: Watch Mode Debounce Behavior**
    - **Validates: Requirements 6.5**

  - [x] 6.8 Add `dx gen stats` command
    - Display generation metrics
    - Show token savings estimates
    - Add reset option
    - _Requirements: 10.3_

  - [x] 6.9 Add `dx gen registry` subcommands
    - Implement `search` command
    - Implement `install` command
    - Implement `publish` command
    - _Requirements: 5.1, 5.2, 5.3_

  - [x] 6.10 Register gen commands in CLI main.rs
    - Add `GenCommands` to main command enum
    - Add dx-generator dependency to Cargo.toml
    - Wire up command execution
    - _Requirements: 1.1_

- [x] 7. Checkpoint - CLI Integration Tests Pass
  - Ensure all tests pass, ask the user if questions arise.

- [x] 8. Implement Protected Region Preservation
  - [x] 8.1 Add protected region detection in `crates/generator/src/patcher.rs`
    - Parse `// @dx:preserve` markers
    - Extract and store protected content
    - Merge protected regions after regeneration
    - _Requirements: 8.4_

  - [x] 8.2 Write property test for Protected Region Preservation
    - **Property 7: Protected Region Preservation**
    - **Validates: Requirements 8.4**

- [x] 9. Implement AI Agent Protocol
  - [x] 9.1 Create `crates/generator/src/rpc.rs` module
    - Implement `GenerateRequest` struct
    - Implement `GenerateResponse` struct
    - Implement JSON-RPC handler
    - _Requirements: 3.1, 3.2, 3.4, 3.5_

  - [x] 9.2 Write property test for AI Protocol Consistency
    - **Property 8: AI Protocol Request-Response Consistency**
    - **Validates: Requirements 3.1, 3.4**

  - [x] 9.3 Add intelligent defaults for partial parameters
    - Implement default inference from template metadata
    - Add context-aware defaults (e.g., current directory name)
    - _Requirements: 3.3_

  - [x] 9.4 Write property test for Default Value Application
    - **Property 12: Default Value Application**
    - **Validates: Requirements 4.3, 3.3**

- [x] 10. Checkpoint - AI Protocol Tests Pass
  - Ensure all tests pass, ask the user if questions arise.

- [x] 11. Implement VS Code Extension Integration
  - [x] 11.1 Create `extension/src/generator/` directory structure
    - Create `triggerProvider.ts` for trigger detection
    - Create `templatePicker.ts` for template selection UI
    - Create `parameterInput.ts` for parameter dialogs
    - _Requirements: 2.1, 2.3, 2.4_

  - [x] 11.2 Implement trigger detection and replacement
    - Add trigger pattern matching (e.g., `//gen:component`)
    - Implement content replacement on Enter
    - Add cursor positioning after generation
    - _Requirements: 2.1, 2.5_

  - [x] 11.3 Add context menu and command palette integration
    - Register "Generate from Template" context menu
    - Register "DX: Generate" command
    - Add searchable template picker
    - _Requirements: 2.2, 2.3_

  - [x] 11.4 Implement hover preview for triggers
    - Add hover provider for trigger patterns
    - Show preview of generated output
    - _Requirements: 2.6_

  - [x] 11.5 Add token savings status bar
    - Show token savings after generation
    - Update status bar with cumulative savings
    - _Requirements: 10.4_

  - [x] 11.6 Register generator commands in extension.ts
    - Import generator modules
    - Register all commands and providers
    - Add configuration options
    - _Requirements: 2.1, 2.2, 2.3_

- [-] 12. Create Example Templates
  - [x] 12.1 Create `.dx/templates/` example templates
    - Create `component.dxt.hbs` - React/Vue component template
    - Create `model.dxt.hbs` - Data model template
    - Create `api-client.dxt.hbs` - API client template
    - Create `test.dxt.hbs` - Test file template
    - _Requirements: 1.3_

  - [-] 12.2 Create scaffold bundles
    - Create `rust-crate` bundle - Full Rust crate scaffold
    - Create `react-component` bundle - Component with tests and stories
    - Create `api-endpoint` bundle - API route with handler and tests
    - _Requirements: 7.1, 7.4_

- [ ] 13. Final Checkpoint - All Tests Pass
  - Ensure all tests pass, ask the user if questions arise.

- [ ] 14. Documentation and Polish
  - [ ] 14.1 Update `crates/generator/README.md` with usage examples
    - Add CLI command examples
    - Add template authoring guide
    - Add AI agent integration guide
    - _Requirements: All_

  - [ ] 14.2 Update `crates/cli/README.md` with gen commands
    - Document all `dx gen` subcommands
    - Add configuration examples
    - _Requirements: 1.1-1.6_

  - [ ] 14.3 Update `extension/package.json` with generator commands
    - Add command contributions
    - Add configuration schema
    - _Requirements: 2.1-2.6_

  - [ ] 14.4 Update CHANGELOG.md files
    - Document new features
    - Document breaking changes (if any)
    - _Requirements: All_

## Notes

- All tasks including property-based tests are required for comprehensive coverage
- Each task references specific requirements for traceability
- Checkpoints ensure incremental validation
- Property tests validate universal correctness properties
- Unit tests validate specific examples and edge cases

