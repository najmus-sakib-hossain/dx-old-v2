# Implementation Plan: CLI Production Ready

## Overview

This implementation plan transforms the dx-cli crate from its current state with compilation errors and missing production features into a fully production-ready CLI. Tasks are ordered to fix blocking issues first, then add infrastructure, and finally implement tests.

## Tasks

- [x] 1. Fix Compilation Errors
  - [x] 1.1 Add proptest to workspace dependencies
    - Add `proptest = "1.4"` to workspace.dependencies in root Cargo.toml
    - This is blocking compilation of the entire workspace
    - _Requirements: 1.4_

  - [x] 1.2 Fix imports in main.rs
    - Change `use dx_compiler as www;` to `use dx_www_compiler as www;`
    - Change `use style as dx_style;` to `use dx_style;`
    - _Requirements: 1.1, 1.2_

  - [x] 1.3 Fix print_version() function
    - Fix `serializer::zero::VERSION` reference to `dx_serializer::VERSION`
    - _Requirements: 1.3, 10.4_

  - [x] 1.4 Verify compilation succeeds
    - Run `cargo build -p dx-cli`
    - Ensure zero compilation errors
    - _Requirements: 1.4_

- [x] 2. Create Constants Module
  - [x] 2.1 Create src/constants.rs with all magic numbers
    - Define DEFAULT_LSP_PORT, DEFAULT_IPC_PORT, DEFAULT_DCP_PORT
    - Define DEFAULT_DEBOUNCE_MS, DEFAULT_MAX_ERRORS, DEFAULT_SEARCH_LIMIT
    - Define DEFAULT_DAEMON_TIMEOUT_SECS, DEFAULT_TOOL_TIMEOUT_MS
    - Define DAEMON_PROTOCOL_VERSION
    - _Requirements: 8.1, 8.2, 8.3, 8.4_

  - [x] 2.2 Update all files to use constants
    - Replace hardcoded port 9877 in daemon_client.rs with DEFAULT_IPC_PORT
    - Replace hardcoded port 9876 in config.rs with DEFAULT_LSP_PORT
    - Replace hardcoded timeout 30 secs in daemon_client.rs
    - _Requirements: 8.1, 8.2, 8.3_

- [x] 3. Consolidate Output Formatting
  - [x] 3.1 Enhance output.rs as single source of truth
    - ✓ OutputFormat enum exists in output.rs with Table, Json, Simple variants
    - ✓ SuccessResponse and ErrorResponse structs exist with builder methods
    - _Requirements: 3.1, 3.4, 3.5_

  - [x] 3.2 Add version field to response structs
    - Add version field to SuccessResponse
    - Add version field to ErrorResponse (include CLI version by default)
    - _Requirements: 10.3_

  - [x] 3.3 Remove duplicate OutputFormat definitions
    - Remove OutputFormat from commands/check.rs (line 15)
    - Remove OutputFormat from commands/icon.rs (line 12)
    - Remove OutputFormat from commands/security.rs (line 21)
    - Update all command files to import from crate::output
    - _Requirements: 3.1, 3.2_

  - [x] 3.4 Write property test for JSON output structure
    - ✓ **Property 2: JSON Error Structure** exists in tests/output_property_tests.rs
    - ✓ **Property 3: JSON Success Structure** exists in tests/output_property_tests.rs
    - **Validates: Requirements 2.5, 3.4, 3.5**

- [x] 4. Implement Structured Logging
  - [x] 4.1 Add tracing dependencies to Cargo.toml
    - Add tracing = "0.1"
    - Add tracing-subscriber = { version = "0.3", features = ["env-filter"] }
    - _Requirements: 7.1_

  - [x] 4.2 Create src/logging.rs module
    - Implement init() function with verbose/quiet support
    - Support DX_LOG_LEVEL environment variable
    - Configure timestamp and level formatting
    - _Requirements: 7.1, 7.2, 7.3, 7.4_

  - [x] 4.3 Integrate logging in main.rs
    - Add mod logging declaration
    - Call logging::init() at startup
    - Add --verbose and --quiet global flags to CLI struct
    - _Requirements: 7.1, 7.2_

  - [x] 4.4 Write property test for logging behavior
    - ✓ **Property 6: Log Output Format** exists in tests/logging_property_tests.rs
    - ✓ **Property 7: Quiet Mode Suppression** exists in tests/logging_property_tests.rs
    - **Validates: Requirements 7.4, 7.5**

- [x] 5. Standardize Error Handling
  - [x] 5.1 Remove std::process::exit() from command handlers
    - Replace exit(1) in check.rs (line 266)
    - Replace exit(2) in icon.rs (line 447)
    - Replace exit(2) in font.rs (line 566)
    - Replace exit(1), exit(2), exit(5) in media.rs (lines 394, 414, 786, 802)
    - Replace exit(1) in driven.rs (line 1337)
    - Replace exit(1) in dcp.rs (line 550)
    - Replace exit(1) in security.rs (line 222)
    - Return anyhow::Result with appropriate error instead
    - _Requirements: 2.1_

  - [x] 5.2 Update main.rs to handle exit codes centrally
    - Modify main() to return appropriate exit codes based on Result
    - Use std::process::exit() only in main() after command execution
    - _Requirements: 2.1_

  - [x] 5.3 Add context to error returns
    - Use .with_context() for file operations
    - Use .context() for simple error wrapping
    - Include file paths in file operation errors
    - _Requirements: 2.2, 2.3, 2.4_

  - [x] 5.4 Write property test for error handling
    - ✓ **Property 1: Error Handling Consistency** exists in tests/error_handling_property_tests.rs
    - **Validates: Requirements 2.1**

- [x] 6. Checkpoint - Verify Core Fixes
  - Ensure all tests pass, ask the user if questions arise.
  - Run `cargo build -p dx-cli`
  - Run `cargo clippy -p dx-cli`

- [x] 7. Implement Graceful Shutdown
  - [x] 7.1 Add ctrlc dependency to Cargo.toml
    - Add ctrlc = "3.4"
    - _Requirements: 9.1_

  - [x] 7.2 Create src/signal.rs module
    - Implement register_handlers() function
    - Implement is_shutdown_requested() check using AtomicBool
    - _Requirements: 9.1, 9.4_

  - [x] 7.3 Integrate signal handling in main.rs
    - Add mod signal declaration
    - Call signal::register_handlers() at startup
    - _Requirements: 9.1, 9.2_

  - [x] 7.4 Implement atomic file writes utility
    - Create write_atomic() function in a utils module
    - Write to temp file first, then rename
    - Clean up temp files on error
    - _Requirements: 9.3_

  - [x] 7.5 Write property test for atomic writes
    - ✓ **Property 5: Atomic File Writes** exists in tests/atomic_writes_property_tests.rs
    - **Validates: Requirements 9.3**

- [x] 8. Add Version Compatibility
  - [x] 8.1 Add DaemonHandshake struct to daemon_client.rs
    - Add protocol_version and client_version fields
    - Add Handshake variant to DaemonCommand enum
    - _Requirements: 10.1_

  - [x] 8.2 Implement version compatibility check
    - Send handshake on connect
    - Compare protocol versions
    - Display warning for mismatched versions
    - _Requirements: 10.1, 10.2_

  - [x] 8.3 Write property test for version in responses
    - **Property 10: Version in Error Responses**
    - **Validates: Requirements 10.3**

- [x] 9. Remove Dead Code
  - [x] 9.1 Review and remove #[allow(dead_code)] annotations
    - Review annotations in output.rs (SuccessResponse, ErrorResponse, print_json, print_error)
    - Review annotations in config.rs (load_from, validate)
    - Either remove unused code or make public with justification
    - _Requirements: 5.1, 5.2_

  - [x] 9.2 Run cargo clippy and fix warnings
    - Fix all clippy warnings in dx-cli crate
    - Ensure clean clippy output
    - _Requirements: 5.3_

  - [x] 9.3 Run cargo fmt
    - Format all code in dx-cli crate
    - Verify with cargo fmt --check
    - _Requirements: 5.4_

- [x] 10. Complete Documentation
  - [x] 10.1 Update CHANGELOG.md
    - Replace YYYY-MM-DD with actual date (2026-01-08)
    - Add entries for production-ready changes
    - _Requirements: 4.1_

  - [x] 10.2 Update README.md
    - Add missing commands: forge, tools, branch, dxm, dxs, media, driven, dcp, www, security, convert, tokens
    - Add environment variables section (DX_LOG_LEVEL, DX_FORGE_PORT, DX_FORGE_IPC_PORT, etc.)
    - Add troubleshooting section
    - _Requirements: 4.2, 4.4_

  - [x] 10.3 Add rustdoc comments to public APIs
    - Document all public functions in constants.rs (new module)
    - Document all public functions in logging.rs (new module)
    - Document all public functions in signal.rs (new module)
    - _Requirements: 4.3_

  - [x] 10.4 Add usage examples to command help
    - Add #[command(after_help = "...")] with examples to major subcommands
    - Cover Forge, Check, Icon, Font, Media, Gen commands
    - _Requirements: 4.5_

  - [x] 10.5 Write property test for documentation
    - **Property 8: Help Text Examples**
    - **Property 9: Public API Documentation**
    - **Validates: Requirements 4.3, 4.5**

- [x] 11. Verify Existing Tests
  - [x] 11.1 Unit tests for config.rs exist
    - ✓ Tests exist in tests/config_property_tests.rs
    - ✓ Test DxConfig round-trip serialization
    - ✓ Test defaults and partial overrides
    - _Requirements: 6.1_

  - [x] 11.2 Unit tests for output.rs exist
    - ✓ Tests exist in src/output.rs (inline tests)
    - ✓ Tests exist in tests/output_property_tests.rs
    - ✓ Test SuccessResponse serialization
    - ✓ Test ErrorResponse serialization
    - ✓ Test OutputFormat default
    - _Requirements: 6.2_

  - [x] 11.3 Property test for config round-trip exists
    - ✓ **Property 4: Configuration Round-Trip** exists in config_property_tests.rs
    - **Validates: Requirements 6.3**

- [x] 12. Add Integration Tests
  - [x] 12.1 Add assert_cmd dependency
    - Add assert_cmd = "2.0" to dev-dependencies
    - Add predicates = "3.0" to dev-dependencies
    - _Requirements: 6.4_

  - [x] 12.2 Create integration test file
    - Create tests/cli_integration_tests.rs
    - Test --version flag
    - Test --help flag
    - Test invalid command handling
    - _Requirements: 6.4, 6.5_

- [x] 13. Final Checkpoint
  - Ensure all tests pass, ask the user if questions arise.
  - Run full test suite: `cargo test -p dx-cli`
  - Run clippy: `cargo clippy -p dx-cli`
  - Run fmt check: `cargo fmt -p dx-cli --check`
  - Verify build: `cargo build -p dx-cli --release`

## Notes

- Tasks marked with `*` are optional property-based tests that can be skipped for faster MVP
- Each task references specific requirements for traceability
- Checkpoints ensure incremental validation
- Property tests validate universal correctness properties
- Unit tests validate specific examples and edge cases
- Tasks 11.1, 11.2, 11.3 are already complete based on existing test files
- Task 3.1 is complete - output.rs already has the required structures
