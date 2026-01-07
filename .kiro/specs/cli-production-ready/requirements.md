# Requirements Document

## Introduction

This document specifies the requirements for making the `dx-cli` crate production-ready. The CLI serves as the unified command-line interface for the DX ecosystem, orchestrating various tools including the web framework compiler, font utilities, code generation, and more. Currently, the crate has compilation errors, incomplete error handling, missing tests, and documentation gaps that must be addressed before production deployment.

## Glossary

- **CLI**: Command Line Interface - the dx-cli binary that users interact with
- **Daemon**: The Forge background process that handles file watching and tool execution
- **DX_Config**: The configuration system that loads settings from dx.toml or dx files
- **Output_Formatter**: The module responsible for formatting CLI output in table, JSON, or simple formats
- **Command_Handler**: Individual command implementations (forge, check, icon, font, etc.)
- **IPC_Client**: The daemon client that communicates with the Forge daemon via Unix sockets or TCP

## Requirements

### Requirement 1: Fix Compilation Errors

**User Story:** As a developer, I want the CLI crate to compile without errors, so that I can build and use the tool.

#### Acceptance Criteria

1. WHEN the CLI crate is compiled, THE CLI SHALL resolve all import errors in main.rs
2. WHEN the CLI references internal crates, THE CLI SHALL use correct module paths (dx_www_compiler, dx_style)
3. WHEN the CLI prints version information, THE CLI SHALL reference valid VERSION constants from dependencies
4. THE CLI SHALL compile successfully with `cargo build --release` without warnings

### Requirement 2: Standardize Error Handling

**User Story:** As a user, I want consistent and helpful error messages, so that I can understand and fix issues when they occur.

#### Acceptance Criteria

1. WHEN a command fails, THE Command_Handler SHALL return an anyhow::Result with context instead of calling std::process::exit()
2. WHEN an external service is unavailable, THE CLI SHALL provide a helpful error message with recovery suggestions
3. WHEN parsing user input fails, THE CLI SHALL display the specific validation error and expected format
4. IF a file operation fails, THEN THE CLI SHALL include the file path and operation type in the error message
5. WHEN outputting errors in JSON format, THE Output_Formatter SHALL use the standardized ErrorResponse structure with error, code, and optional hint fields

### Requirement 3: Consolidate Output Formatting

**User Story:** As a developer, I want a single source of truth for output formatting, so that all commands have consistent output behavior.

#### Acceptance Criteria

1. THE CLI SHALL define OutputFormat enum in exactly one location (output.rs)
2. WHEN any command needs output formatting, THE Command_Handler SHALL import from the shared output module
3. THE Output_Formatter SHALL support three formats: table (default), json, and simple
4. WHEN outputting JSON, THE Output_Formatter SHALL use SuccessResponse for successful operations
5. WHEN outputting JSON errors, THE Output_Formatter SHALL use ErrorResponse with standardized error codes

### Requirement 4: Complete Documentation

**User Story:** As a user, I want accurate and complete documentation, so that I can learn how to use the CLI effectively.

#### Acceptance Criteria

1. THE CLI SHALL have a CHANGELOG.md with valid release dates (not YYYY-MM-DD placeholders)
2. THE CLI SHALL have README.md that accurately reflects all available commands
3. WHEN a public function or struct is defined, THE CLI SHALL include rustdoc comments explaining its purpose
4. THE CLI SHALL document all environment variable overrides in README.md
5. THE CLI SHALL include usage examples for each subcommand in help text

### Requirement 5: Remove Dead Code

**User Story:** As a maintainer, I want clean code without unused functions, so that the codebase is easier to understand and maintain.

#### Acceptance Criteria

1. THE CLI SHALL not contain functions marked with #[allow(dead_code)] unless justified with a comment
2. WHEN code is genuinely unused, THE CLI SHALL remove it rather than suppress warnings
3. THE CLI SHALL compile with `cargo clippy` without warnings
4. THE CLI SHALL pass `cargo fmt --check` without formatting issues

### Requirement 6: Add Missing Tests

**User Story:** As a developer, I want comprehensive test coverage, so that I can confidently make changes without breaking functionality.

#### Acceptance Criteria

1. THE CLI SHALL have unit tests for all public functions in config.rs
2. THE CLI SHALL have unit tests for all output formatting functions
3. THE CLI SHALL have property tests for configuration parsing round-trips
4. THE CLI SHALL have integration tests that verify CLI binary execution
5. WHEN a test file exists, THE CLI SHALL ensure it compiles and runs without errors

### Requirement 7: Implement Structured Logging

**User Story:** As an operator, I want structured logs, so that I can monitor and debug the CLI in production.

#### Acceptance Criteria

1. THE CLI SHALL use a logging framework (tracing or log) instead of println! for operational messages
2. WHEN verbose mode is enabled, THE CLI SHALL output debug-level logs
3. THE CLI SHALL support log level configuration via environment variable (DX_LOG_LEVEL)
4. WHEN outputting logs, THE CLI SHALL include timestamps and log levels
5. IF the --quiet flag is provided, THEN THE CLI SHALL suppress all non-error output

### Requirement 8: Define Constants for Magic Numbers

**User Story:** As a maintainer, I want named constants instead of magic numbers, so that the code is self-documenting and easy to modify.

#### Acceptance Criteria

1. THE CLI SHALL define named constants for all port numbers (DEFAULT_LSP_PORT, DEFAULT_IPC_PORT, DEFAULT_DCP_PORT)
2. THE CLI SHALL define named constants for all timeout values
3. THE CLI SHALL define named constants for all default limits (max_errors, result limits)
4. WHEN a constant is used in multiple files, THE CLI SHALL define it in a shared constants module

### Requirement 9: Graceful Shutdown Handling

**User Story:** As a user, I want the CLI to handle interrupts gracefully, so that partial operations don't leave the system in an inconsistent state.

#### Acceptance Criteria

1. WHEN Ctrl+C is pressed during a long operation, THE CLI SHALL catch the signal and clean up resources
2. WHEN the daemon receives a shutdown command, THE Daemon SHALL complete in-progress operations before exiting
3. IF a file write is interrupted, THEN THE CLI SHALL not leave partial files on disk
4. THE CLI SHALL register signal handlers for SIGINT and SIGTERM on Unix systems

### Requirement 10: Version Compatibility Checks

**User Story:** As a user, I want the CLI to warn me about version mismatches, so that I don't encounter unexpected behavior.

#### Acceptance Criteria

1. WHEN connecting to the daemon, THE IPC_Client SHALL verify protocol version compatibility
2. IF the daemon version is incompatible, THEN THE CLI SHALL display a warning with upgrade instructions
3. THE CLI SHALL include version information in all JSON error responses
4. WHEN the --version flag is used, THE CLI SHALL display versions of all major components
