# Design Document: CLI Production Ready

## Overview

This design document outlines the architectural changes and implementation details required to make the `dx-cli` crate production-ready. The changes focus on fixing compilation errors, standardizing error handling, consolidating output formatting, improving documentation, removing dead code, adding comprehensive tests, implementing structured logging, defining constants, handling graceful shutdown, and adding version compatibility checks.

## Architecture

The CLI follows a modular command-based architecture where each subcommand is implemented in its own module under `src/commands/`. The main entry point dispatches to these command handlers based on user input.

```
┌─────────────────────────────────────────────────────────────┐
│                        main.rs                               │
│  ┌─────────────┐  ┌─────────────┐  ┌─────────────────────┐  │
│  │   Clap      │  │   Logger    │  │  Signal Handler     │  │
│  │   Parser    │  │   (tracing) │  │  (ctrlc)            │  │
│  └──────┬──────┘  └──────┬──────┘  └──────────┬──────────┘  │
│         │                │                     │             │
│         ▼                ▼                     ▼             │
│  ┌──────────────────────────────────────────────────────┐   │
│  │                  Command Dispatcher                   │   │
│  └──────────────────────────────────────────────────────┘   │
└─────────────────────────────────────────────────────────────┘
                              │
        ┌─────────────────────┼─────────────────────┐
        ▼                     ▼                     ▼
┌───────────────┐    ┌───────────────┐    ┌───────────────┐
│  ForgeCommands│    │  CheckCommands│    │  IconCommands │
│               │    │               │    │               │
│  - start      │    │  - lint       │    │  - search     │
│  - stop       │    │  - rule       │    │  - list       │
│  - status     │    │  - analyze    │    │  - get        │
└───────────────┘    └───────────────┘    └───────────────┘
        │                     │                     │
        └─────────────────────┼─────────────────────┘
                              ▼
                    ┌───────────────────┐
                    │  Shared Modules   │
                    │  - output.rs      │
                    │  - config.rs      │
                    │  - constants.rs   │
                    │  - logging.rs     │
                    └───────────────────┘
```

## Components and Interfaces

### 1. Constants Module (NEW)

A new `constants.rs` module will centralize all magic numbers.

```rust
//! Centralized constants for the DX CLI.

/// Default port for LSP connections to the Forge daemon
pub const DEFAULT_LSP_PORT: u16 = 9876;

/// Default port for IPC connections (Windows TCP fallback)
pub const DEFAULT_IPC_PORT: u16 = 9877;

/// Default port for DCP server
pub const DEFAULT_DCP_PORT: u16 = 9000;

/// Default port for MCP compatibility mode
pub const DEFAULT_MCP_PORT: u16 = 9001;

/// Default debounce time for file watchers (milliseconds)
pub const DEFAULT_DEBOUNCE_MS: u64 = 100;

/// Default maximum errors to report in check command
pub const DEFAULT_MAX_ERRORS: usize = 100;

/// Default maximum search results
pub const DEFAULT_SEARCH_LIMIT: usize = 20;

/// Default timeout for daemon operations (seconds)
pub const DEFAULT_DAEMON_TIMEOUT_SECS: u64 = 30;

/// Default timeout for tool execution (milliseconds)
pub const DEFAULT_TOOL_TIMEOUT_MS: u64 = 60_000;

/// Protocol version for daemon communication
pub const DAEMON_PROTOCOL_VERSION: u32 = 1;
```

### 2. Logging Module (NEW)

A new `logging.rs` module will provide structured logging.

```rust
//! Structured logging configuration for the DX CLI.

use tracing_subscriber::{fmt, EnvFilter};

/// Initialize the logging system based on verbosity and environment.
pub fn init(verbose: bool, quiet: bool) -> Result<(), anyhow::Error> {
    let filter = if quiet {
        EnvFilter::new("error")
    } else if verbose {
        EnvFilter::new("debug")
    } else {
        EnvFilter::try_from_env("DX_LOG_LEVEL")
            .unwrap_or_else(|_| EnvFilter::new("info"))
    };

    tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_target(false)
        .with_timer(fmt::time::uptime())
        .init();

    Ok(())
}
```

### 3. Output Module (ENHANCED)

The existing `output.rs` will be enhanced to be the single source of truth for output formatting.

```rust
//! Unified output formatting for all CLI commands.

use clap::ValueEnum;
use serde::Serialize;

/// Output format for CLI commands.
/// This is the ONLY definition of OutputFormat in the codebase.
#[derive(Debug, Clone, Copy, ValueEnum, Default, PartialEq, Eq)]
pub enum OutputFormat {
    /// Human-readable table format with colors
    #[default]
    Table,
    /// JSON format for programmatic consumption
    Json,
    /// Minimal text format for scripting
    Simple,
}

/// Standard success response for JSON output.
#[derive(Debug, Clone, Serialize)]
pub struct SuccessResponse<T: Serialize> {
    pub success: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub results: Option<T>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<T>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
}

/// Standard error response for JSON output.
#[derive(Debug, Clone, Serialize)]
pub struct ErrorResponse {
    pub success: bool,
    pub error: String,
    pub code: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hint: Option<String>,
}

impl ErrorResponse {
    pub fn new(error: impl Into<String>, code: impl Into<String>) -> Self {
        Self {
            success: false,
            error: error.into(),
            code: code.into(),
            version: Some(env!("CARGO_PKG_VERSION").to_string()),
            hint: None,
        }
    }
}
```

### 4. Signal Handler (NEW)

Graceful shutdown handling via signal registration.

```rust
//! Signal handling for graceful shutdown.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

/// Global shutdown flag
static SHUTDOWN_REQUESTED: AtomicBool = AtomicBool::new(false);

/// Check if shutdown has been requested
pub fn is_shutdown_requested() -> bool {
    SHUTDOWN_REQUESTED.load(Ordering::SeqCst)
}

/// Register signal handlers for graceful shutdown
pub fn register_handlers() -> Result<(), anyhow::Error> {
    ctrlc::set_handler(move || {
        SHUTDOWN_REQUESTED.store(true, Ordering::SeqCst);
        tracing::info!("Shutdown requested, cleaning up...");
    })?;
    Ok(())
}
```

### 5. Fixed main.rs Imports

```rust
// BEFORE (broken):
use dx_compiler as www;
use style as dx_style;

// AFTER (fixed):
use dx_www_compiler as www;
use dx_style;
```

### 6. Version Information Fix

```rust
fn print_version() {
    use console::style;

    println!();
    println!("  {} {}", style("DX CLI").cyan().bold(), style(env!("CARGO_PKG_VERSION")).dim());
    println!();
    println!("  Components:");
    println!("    Forge:      {}", dx_forge::VERSION);
    println!("    Serializer: {}", dx_serializer::VERSION);
    println!("    Check:      {}", dx_check::VERSION);
    println!();
}
```

## Data Models

### DaemonCommand Enhancement

Add protocol version to daemon communication:

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DaemonHandshake {
    pub protocol_version: u32,
    pub client_version: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum DaemonCommand {
    Handshake(DaemonHandshake),
    GetStatus,
    // ... existing commands
}
```

## Correctness Properties

*A property is a characteristic or behavior that should hold true across all valid executions of a system—essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.*

### Property 1: Error Handling Consistency

*For any* command that fails, the error SHALL be returned as an `anyhow::Result` with context, never via `std::process::exit()` in command handlers.

**Validates: Requirements 2.1**

### Property 2: JSON Error Structure

*For any* error output in JSON format, the output SHALL parse as a valid `ErrorResponse` containing at minimum `success: false`, `error`, and `code` fields.

**Validates: Requirements 2.5, 3.5**

### Property 3: JSON Success Structure

*For any* successful operation output in JSON format, the output SHALL parse as a valid `SuccessResponse` containing `success: true`.

**Validates: Requirements 3.4**

### Property 4: Configuration Round-Trip

*For any* valid `DxConfig` instance, serializing to TOML and deserializing back SHALL produce an equivalent configuration.

**Validates: Requirements 6.3**

### Property 5: Atomic File Writes

*For any* file write operation that is interrupted, the CLI SHALL NOT leave partial files on disk; either the complete file exists or no file exists.

**Validates: Requirements 9.3**

### Property 6: Log Output Format

*For any* log message output when logging is enabled, the message SHALL contain a timestamp and log level indicator.

**Validates: Requirements 7.4**

### Property 7: Quiet Mode Suppression

*For any* command executed with `--quiet` flag, the CLI SHALL produce no stdout output except for the primary result or errors.

**Validates: Requirements 7.5**

### Property 8: Help Text Examples

*For any* subcommand, running `--help` SHALL display at least one usage example.

**Validates: Requirements 4.5**

### Property 9: Public API Documentation

*For any* public function, struct, or enum in the CLI crate, rustdoc documentation SHALL be present.

**Validates: Requirements 4.3**

### Property 10: Version in Error Responses

*For any* JSON error response, the response SHALL include a `version` field with the CLI version.

**Validates: Requirements 10.3**

## Error Handling

### Error Categories and Codes

| Code | Category | Description |
|------|----------|-------------|
| `INVALID_ARG` | User Error | Invalid command-line argument |
| `NOT_FOUND` | User Error | Requested resource not found |
| `PARSE_ERROR` | User Error | Failed to parse input file |
| `FS_ERROR` | System Error | File system operation failed |
| `NETWORK_ERROR` | System Error | Network operation failed |
| `DAEMON_ERROR` | System Error | Daemon communication failed |
| `PROVIDER_ERROR` | External Error | External service failed |
| `VERSION_MISMATCH` | Compatibility | Version incompatibility detected |

### Error Context Pattern

All errors should include context using anyhow's context methods:

```rust
// Good: Provides context
std::fs::read_to_string(&path)
    .with_context(|| format!("Failed to read config file: {}", path.display()))?;

// Bad: No context
std::fs::read_to_string(&path)?;
```

## Testing Strategy

### Unit Tests

Unit tests will verify individual functions in isolation:

- `config.rs`: Test parsing, validation, environment overrides
- `output.rs`: Test JSON serialization, format selection
- `constants.rs`: Test constant values are reasonable
- `logging.rs`: Test log level selection logic

### Property-Based Tests

Property tests will verify universal properties:

1. **Config round-trip**: Any valid config survives serialize/deserialize
2. **JSON structure**: All JSON outputs conform to schema
3. **Error messages**: All errors contain required context

### Integration Tests

Integration tests will verify CLI binary behavior:

1. **Compilation test**: `cargo build --release` succeeds
2. **Help test**: All commands respond to `--help`
3. **Version test**: `--version` outputs valid version info
4. **Format test**: `--format json` produces valid JSON

### Test Configuration

- Property tests: Minimum 100 iterations per property
- Use `proptest` crate for property-based testing
- Use `assert_cmd` crate for CLI integration tests
- Tag format: **Feature: cli-production-ready, Property {number}: {property_text}**
