//! CLI Constants Module
//!
//! Centralizes all magic numbers and default values used throughout the CLI.
//! This module provides a single source of truth for configuration defaults.

// ============================================================================
// PORT DEFAULTS
// ============================================================================

/// Default port for LSP/WebSocket connections to the Forge daemon.
pub const DEFAULT_LSP_PORT: u16 = 9876;

/// Default port for IPC communication with the Forge daemon (Windows).
pub const DEFAULT_IPC_PORT: u16 = 9877;

/// Default port for the DCP server.
pub const DEFAULT_DCP_PORT: u16 = 9000;

/// Default port for MCP compatibility mode.
pub const DEFAULT_MCP_PORT: u16 = 9001;

/// Default port for the development server.
pub const DEFAULT_DEV_PORT: u16 = 3000;

/// Default port for the production server.
pub const DEFAULT_SERVE_PORT: u16 = 8080;

// ============================================================================
// TIMEOUT DEFAULTS
// ============================================================================

/// Default timeout for daemon read operations in seconds.
pub const DEFAULT_DAEMON_READ_TIMEOUT_SECS: u64 = 30;

/// Default timeout for daemon write operations in seconds.
pub const DEFAULT_DAEMON_WRITE_TIMEOUT_SECS: u64 = 10;

/// Default timeout for tool execution in milliseconds.
pub const DEFAULT_TOOL_TIMEOUT_MS: u64 = 30_000;

// ============================================================================
// DEBOUNCE DEFAULTS
// ============================================================================

/// Default debounce time for Forge file watching in milliseconds.
pub const DEFAULT_FORGE_DEBOUNCE_MS: u64 = 100;

/// Default debounce time for Driven sync in milliseconds.
pub const DEFAULT_DRIVEN_DEBOUNCE_MS: u64 = 500;

// ============================================================================
// LIMIT DEFAULTS
// ============================================================================

/// Default maximum number of errors to report (0 = unlimited).
pub const DEFAULT_MAX_ERRORS: usize = 100;

/// Default search result limit.
pub const DEFAULT_SEARCH_LIMIT: usize = 20;

/// Default history entries to show.
pub const DEFAULT_HISTORY_LIMIT: usize = 20;

/// Default log lines to show.
pub const DEFAULT_LOG_LINES: usize = 50;

/// Default maximum concurrent tools.
pub const DEFAULT_MAX_CONCURRENT_TOOLS: usize = 4;

/// Default maximum connections for DCP server.
pub const DEFAULT_MAX_CONNECTIONS: usize = 100;

// ============================================================================
// PROTOCOL VERSION
// ============================================================================

/// Protocol version for daemon-client communication.
/// Increment this when making breaking changes to the IPC protocol.
pub const DAEMON_PROTOCOL_VERSION: &str = "1.0.0";
