# Requirements Document

## Introduction

This specification defines the requirements for making the DX CLI codebase production-ready and professional. Based on a thorough assessment, the CLI has a solid foundation but needs bug fixes, code cleanup, improved error handling, enhanced testing, and professional polish to be ready for production use.

## Glossary

- **CLI**: Command Line Interface - the `dx` binary that users interact with
- **Daemon**: The Forge background process that the CLI communicates with via IPC
- **IPC**: Inter-Process Communication - Unix sockets on Linux/macOS, TCP on Windows
- **Signal_Handler**: Module responsible for graceful shutdown on SIGINT/SIGTERM
- **Daemon_Client**: Module for CLI-to-daemon communication
- **Dead_Code**: Code marked with `#[allow(dead_code)]` that may be unused
- **Shell_Completion**: Auto-completion scripts for bash/zsh/fish/PowerShell
- **Property_Test**: Tests using randomized inputs to verify properties hold for all values

## Requirements

### Requirement 1: Fix Signal Handler Bug

**User Story:** As a developer, I want the CLI to handle multiple Ctrl+C signals correctly, so that I can force-exit when graceful shutdown is stuck.

#### Acceptance Criteria

1. WHEN a first shutdown signal is received, THE Signal_Handler SHALL set the shutdown flag and log the graceful shutdown message
2. WHEN a second shutdown signal is received after the first, THE Signal_Handler SHALL force exit with code 130
3. THE Signal_Handler SHALL use a counter or separate flag to distinguish between first and subsequent signals

### Requirement 2: Remove or Justify Dead Code

**User Story:** As a maintainer, I want all code to be either used or removed, so that the codebase is clean and maintainable.

#### Acceptance Criteria

1. THE CLI SHALL NOT contain `#[allow(dead_code)]` annotations on code that is genuinely unused
2. WHEN code is part of a public API but not yet used internally, THE CLI SHALL document why with a comment explaining the intended use
3. THE CLI SHALL compile without dead_code warnings when `#[allow(dead_code)]` annotations are removed from genuinely unused code

### Requirement 3: Add Daemon Client Reconnection Logic

**User Story:** As a user, I want the CLI to automatically retry connecting to the daemon, so that transient failures don't cause command failures.

#### Acceptance Criteria

1. WHEN the daemon connection fails, THE Daemon_Client SHALL retry up to 3 times with exponential backoff
2. WHEN all retry attempts fail, THE Daemon_Client SHALL return a clear error message suggesting the user check if the daemon is running
3. WHEN the daemon disconnects mid-operation, THE Daemon_Client SHALL attempt to reconnect and retry the operation once
4. THE Daemon_Client SHALL log each retry attempt at debug level

### Requirement 4: Enforce Version Compatibility

**User Story:** As a user, I want the CLI to fail clearly when protocol versions are incompatible, so that I don't get confusing errors from version mismatches.

#### Acceptance Criteria

1. WHEN the handshake response indicates `compatible: false`, THE Daemon_Client SHALL return an error and refuse to proceed
2. WHEN protocol versions are incompatible, THE CLI SHALL display a clear message instructing the user to upgrade
3. THE CLI SHALL NOT continue with daemon operations after an incompatible handshake

### Requirement 5: Add Shell Completion Generation

**User Story:** As a user, I want to generate shell completion scripts, so that I can use tab-completion for CLI commands.

#### Acceptance Criteria

1. WHEN a user runs `dx --generate-completion bash`, THE CLI SHALL output a valid bash completion script
2. WHEN a user runs `dx --generate-completion zsh`, THE CLI SHALL output a valid zsh completion script
3. WHEN a user runs `dx --generate-completion fish`, THE CLI SHALL output a valid fish completion script
4. WHEN a user runs `dx --generate-completion powershell`, THE CLI SHALL output a valid PowerShell completion script
5. THE CLI SHALL support all shells that clap_complete supports

### Requirement 6: Add Command Integration Tests

**User Story:** As a developer, I want integration tests for actual CLI commands, so that I can verify commands work correctly beyond just help output.

#### Acceptance Criteria

1. THE CLI SHALL have integration tests for the `config` subcommand that verify configuration loading
2. THE CLI SHALL have integration tests for the `cache` subcommand that verify cache operations
3. THE CLI SHALL have integration tests that verify error handling for missing files
4. THE CLI SHALL have integration tests that verify JSON output format when `--format json` is used
5. WHEN integration tests run, THE tests SHALL use temporary directories to avoid affecting the user's system

### Requirement 7: Fix Cross-Platform Test Paths

**User Story:** As a developer, I want tests to work on all platforms, so that CI passes on Windows, Linux, and macOS.

#### Acceptance Criteria

1. THE tests SHALL NOT use hardcoded Unix-style paths like `/nonexistent/path`
2. WHEN tests need nonexistent paths, THE tests SHALL use platform-appropriate invalid paths
3. THE tests SHALL use `std::path::PathBuf` and `std::path::MAIN_SEPARATOR` for path construction
4. THE tests SHALL pass on Windows, Linux, and macOS

### Requirement 8: Improve Error Context

**User Story:** As a user, I want error messages to include helpful context, so that I can understand and fix problems quickly.

#### Acceptance Criteria

1. WHEN a file operation fails, THE CLI SHALL include the file path in the error message
2. WHEN a daemon connection fails, THE CLI SHALL include the socket path or port in the error message
3. WHEN a configuration parse fails, THE CLI SHALL include the line number and field name if available
4. THE CLI SHALL use `anyhow::Context` consistently for all fallible operations

### Requirement 9: Add Update Check Command

**User Story:** As a user, I want to check if a newer version of the CLI is available, so that I can stay up to date.

#### Acceptance Criteria

1. WHEN a user runs `dx --check-update`, THE CLI SHALL check for newer versions
2. WHEN a newer version is available, THE CLI SHALL display the current and latest versions
3. WHEN the current version is up to date, THE CLI SHALL confirm no update is needed
4. WHEN the update check fails (network error), THE CLI SHALL display a warning but not fail
5. THE CLI SHALL cache the update check result for 24 hours to avoid excessive network requests

### Requirement 10: Standardize JSON Output

**User Story:** As a developer integrating with the CLI, I want consistent JSON output format, so that I can reliably parse CLI output.

#### Acceptance Criteria

1. WHEN `--format json` is specified, THE CLI SHALL output valid JSON to stdout
2. THE JSON output SHALL always include a `success` boolean field
3. THE JSON output SHALL always include a `version` field with the CLI version
4. WHEN an error occurs with JSON format, THE CLI SHALL output a JSON error object instead of plain text
5. THE JSON error object SHALL include `error`, `code`, and optional `hint` fields

### Requirement 11: Add Diagnostic Command

**User Story:** As a user troubleshooting issues, I want a diagnostic command that shows system information, so that I can provide useful information in bug reports.

#### Acceptance Criteria

1. WHEN a user runs `dx doctor`, THE CLI SHALL display system diagnostic information
2. THE diagnostic output SHALL include CLI version, OS, architecture, and Rust version
3. THE diagnostic output SHALL include daemon status (running/stopped)
4. THE diagnostic output SHALL include configuration file location if found
5. THE diagnostic output SHALL check for common issues and display warnings

