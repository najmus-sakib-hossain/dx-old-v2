# Requirements Document

## Introduction

This specification defines the requirements for making the dx-www codebase production-ready. The codebase is a high-performance web framework with a TSX-to-binary compilation pipeline. While the architecture is sound and follows Rust best practices, there are gaps in implementation completeness, test coverage, and documentation that must be addressed before production deployment.

The goal is to close all critical TODOs, achieve comprehensive test coverage, complete API documentation, and ensure all core features are fully implemented.

## Glossary

- **Parser**: The module that parses TSX/JSX source files into an AST using OXC or regex fallback
- **HTIP**: Hyper Text Interchange Protocol - the binary format for template streaming
- **Delta_Patch**: Binary diff format for efficient incremental updates
- **Tree_Shaker**: Module that eliminates unused code from the compilation output
- **Morph**: The DOM morphing/diffing layer that applies state changes to the DOM
- **Reactor**: Cross-platform I/O abstraction layer (io_uring, epoll, kqueue, IOCP)
- **SSR**: Server-Side Rendering - generating HTML on the server for SEO and initial load
- **WASM_Client**: The WebAssembly runtime that executes in the browser
- **Dirty_Bit**: A flag indicating which component state fields have changed
- **Binding_Map**: Static lookup table mapping dirty bits to DOM update operations

## Requirements

### Requirement 1: Parser Completeness

**User Story:** As a developer, I want the parser to correctly handle all valid TSX/JSX syntax, so that my components compile without errors.

#### Acceptance Criteria

1. WHEN parsing valid TSX source, THE Parser SHALL produce a complete AST with all components, imports, and exports extracted
2. WHEN parsing JSX with nested expressions, THE Parser SHALL correctly identify all dynamic bindings
3. WHEN parsing fails, THE Parser SHALL return an error with accurate line and column information
4. WHEN parsing source with banned keywords (eval, innerHTML, etc.), THE Parser SHALL reject the source with a security error
5. FOR ALL valid TSX sources, parsing then pretty-printing then parsing again SHALL produce an equivalent AST (round-trip property)
6. THE Parser SHALL support all React hook patterns (useState, useEffect, useMemo, useCallback, useRef)

### Requirement 2: JSX Splitter Implementation

**User Story:** As a developer, I want the JSX splitter to correctly separate templates from bindings, so that the binary output is optimized.

#### Acceptance Criteria

1. WHEN splitting a component, THE Splitter SHALL extract static HTML templates from dynamic expressions
2. WHEN a component contains conditional rendering, THE Splitter SHALL generate appropriate binding entries
3. WHEN a component contains list rendering (map), THE Splitter SHALL generate iteration bindings
4. THE Splitter SHALL NOT produce "dummy templates" - all templates must be derived from actual JSX
5. FOR ALL components, the generated templates combined with bindings SHALL reproduce the original component behavior

### Requirement 3: Delta Patching Completeness

**User Story:** As a developer, I want delta patching to work end-to-end, so that incremental updates are efficient.

#### Acceptance Criteria

1. WHEN generating a delta between two binary versions, THE Delta_Generator SHALL produce a minimal patch
2. WHEN applying a delta patch, THE Delta_Applier SHALL reconstruct the target binary exactly
3. FOR ALL base and target pairs, generating then applying a delta SHALL produce the exact target (round-trip property)
4. WHEN the delta would be larger than the target, THE Delta_Generator SHALL return the full target instead
5. THE WASM_Client SHALL implement patch chunk handling (currently stubbed)

### Requirement 4: Morph Binding Completeness

**User Story:** As a developer, I want all binding types to work, so that my components update correctly.

#### Acceptance Criteria

1. WHEN a Text binding is triggered, THE Morph SHALL update the text content of the target node
2. WHEN an Attribute binding is triggered, THE Morph SHALL update the attribute value of the target node
3. WHEN a ClassToggle binding is triggered, THE Morph SHALL add or remove the class from the target node
4. WHEN a Style binding is triggered, THE Morph SHALL update the style property of the target node
5. FOR ALL dirty bit patterns, the Morph SHALL process all set bits and generate correct RenderOps

### Requirement 5: Binary Validation

**User Story:** As a developer, I want binary streams to be validated, so that corrupted data is detected.

#### Acceptance Criteria

1. WHEN loading a binary stream, THE Validator SHALL verify the magic bytes match "DXB1"
2. WHEN loading a binary stream, THE Validator SHALL verify the version is supported
3. WHEN loading a binary stream, THE Validator SHALL verify the Ed25519 signature
4. WHEN loading a binary stream, THE Validator SHALL verify the CRC32 checksum (currently TODO)
5. IF validation fails, THE Validator SHALL return a specific error indicating the failure reason

### Requirement 6: Storage Statistics

**User Story:** As a developer, I want to monitor cache storage usage, so that I can optimize my application.

#### Acceptance Criteria

1. WHEN requesting storage stats, THE Cache SHALL return the IndexedDB size in bytes
2. WHEN requesting storage stats, THE Cache SHALL return the Cache API size in bytes
3. WHEN requesting storage stats, THE Cache SHALL return the total entry count
4. THE Storage_Stats SHALL be accurate within 5% of actual usage

### Requirement 7: Server Integration Tests

**User Story:** As a developer, I want the server to be thoroughly tested, so that I can deploy with confidence.

#### Acceptance Criteria

1. THE Server SHALL have integration tests that verify the health check endpoint
2. THE Server SHALL have integration tests that verify binary streaming
3. THE Server SHALL have integration tests that verify SSR output for bots
4. THE Server SHALL have integration tests that verify delta patch serving
5. WHEN an error occurs, THE Server SHALL return appropriate HTTP status codes

### Requirement 8: End-to-End Tests

**User Story:** As a developer, I want end-to-end tests that verify the full pipeline, so that regressions are caught.

#### Acceptance Criteria

1. THE Test_Suite SHALL include tests that compile TSX, serve it, and verify browser rendering
2. THE Test_Suite SHALL include tests that verify state updates propagate to the DOM
3. THE Test_Suite SHALL include tests that verify event handlers are correctly wired
4. THE Test_Suite SHALL include tests that verify SSR hydration works correctly

### Requirement 9: API Documentation

**User Story:** As a developer, I want comprehensive API documentation, so that I can use the framework effectively.

#### Acceptance Criteria

1. THE Documentation SHALL include rustdoc for all public types and functions
2. THE Documentation SHALL include usage examples for each crate
3. THE Documentation SHALL include architecture diagrams showing data flow
4. THE Documentation SHALL build without warnings (RUSTDOCFLAGS=-Dwarnings)
5. THE Documentation SHALL be published to docs.rs or a custom documentation site

### Requirement 10: Example Applications

**User Story:** As a developer, I want complete example applications, so that I can learn how to use the framework.

#### Acceptance Criteria

1. THE Examples SHALL include a complete todo application with all features working
2. THE Examples SHALL include a dashboard application demonstrating data fetching
3. THE Examples SHALL include a blog application demonstrating SSR and routing
4. EACH Example SHALL have a README with setup instructions and feature explanations
5. EACH Example SHALL compile and run without errors

### Requirement 11: Error Messages

**User Story:** As a developer, I want clear error messages, so that I can debug issues quickly.

#### Acceptance Criteria

1. WHEN a parse error occurs, THE Error SHALL include the file path, line number, and column number
2. WHEN a compilation error occurs, THE Error SHALL include a suggestion for how to fix it
3. WHEN a runtime error occurs, THE Error SHALL include a stack trace when available
4. THE Error messages SHALL NOT expose internal implementation details to end users

### Requirement 12: Performance Benchmarks

**User Story:** As a developer, I want performance benchmarks, so that I can verify the framework meets its performance claims.

#### Acceptance Criteria

1. THE Benchmarks SHALL measure parser throughput (lines/second, bytes/second)
2. THE Benchmarks SHALL measure delta patch generation and application speed
3. THE Benchmarks SHALL measure SSR rendering time
4. THE Benchmarks SHALL measure WASM client initialization time
5. THE Benchmarks SHALL be run in CI and results tracked over time

### Requirement 13: Property-Based Test Coverage

**User Story:** As a developer, I want property-based tests for all core modules, so that edge cases are discovered.

#### Acceptance Criteria

1. THE Parser SHALL have property tests for round-trip consistency
2. THE Delta_Patch SHALL have property tests for round-trip consistency
3. THE Morph SHALL have property tests for dirty bit operations
4. THE Binary_Encoder SHALL have property tests for encode/decode round-trip
5. EACH property test SHALL run at least 100 iterations in CI

### Requirement 14: Security Hardening

**User Story:** As a developer, I want the framework to be secure by default, so that my applications are protected.

#### Acceptance Criteria

1. THE Codebase SHALL document all uses of unsafe code with safety invariants
2. THE Codebase SHALL run cargo audit in CI to detect known vulnerabilities
3. THE Codebase SHALL use #![forbid(unsafe_code)] in crates that don't require unsafe
4. WHEN unsafe is required, THE Codebase SHALL isolate it in dedicated modules with clear boundaries
5. THE Security documentation SHALL list the threat model and security assumptions

### Requirement 15: CI/CD Completeness

**User Story:** As a maintainer, I want comprehensive CI/CD, so that releases are reliable.

#### Acceptance Criteria

1. THE CI SHALL run all tests on Linux, macOS, and Windows
2. THE CI SHALL run clippy with all warnings as errors
3. THE CI SHALL run cargo fmt and fail on formatting issues
4. THE CI SHALL run cargo doc and fail on documentation warnings
5. THE CI SHALL run cargo audit and fail on known vulnerabilities
6. THE CI SHALL publish to crates.io when a version tag is pushed
