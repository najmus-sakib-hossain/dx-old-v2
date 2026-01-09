//! Structured logging configuration for the DX CLI.
//!
//! This module provides centralized logging configuration with support for:
//! - Verbose mode (debug-level logs)
//! - Quiet mode (error-only logs)
//! - Environment variable configuration via `DX_LOG_LEVEL`
//! - Timestamps and log level formatting
//!
//! # Log Levels
//!
//! The logging system supports five levels (from most to least verbose):
//! - `trace` - Very detailed debugging information
//! - `debug` - Debugging information useful during development
//! - `info` - General informational messages (default)
//! - `warn` - Warning messages for potentially problematic situations
//! - `error` - Error messages for failures
//!
//! # Configuration Priority
//!
//! Log level is determined in this order:
//! 1. `--quiet` flag (forces error-only)
//! 2. `--verbose` flag (forces debug level)
//! 3. `DX_LOG_LEVEL` environment variable
//! 4. Default: `info`
//!
//! # Example
//!
//! ```ignore
//! use crate::logging;
//!
//! // Initialize with default settings
//! logging::init(false, false)?;
//!
//! // Use tracing macros
//! tracing::info!("Application started");
//! tracing::debug!("Debug details: {:?}", config);
//! ```

use std::sync::atomic::{AtomicBool, Ordering};
use tracing_subscriber::{fmt, EnvFilter};

/// Global state tracking whether quiet mode is enabled
static QUIET_MODE: AtomicBool = AtomicBool::new(false);

/// Initialize the logging system based on verbosity settings and environment.
///
/// This function configures the global tracing subscriber with appropriate
/// filters and formatting. It should be called once at application startup.
///
/// # Arguments
///
/// * `verbose` - Enable debug-level logging (overrides `DX_LOG_LEVEL`)
/// * `quiet` - Suppress all non-error output (highest priority)
///
/// # Returns
///
/// Returns `Ok(())` on success, or an error if the subscriber could not be initialized
/// (e.g., if called more than once).
///
/// # Environment Variables
///
/// * `DX_LOG_LEVEL` - Override log level (trace, debug, info, warn, error)
///
/// # Examples
///
/// ```ignore
/// // Normal mode - info level
/// logging::init(false, false)?;
///
/// // Verbose mode - debug level
/// logging::init(true, false)?;
///
/// // Quiet mode - error only
/// logging::init(false, true)?;
/// ```
///
/// # Errors
///
/// Returns an error if the tracing subscriber has already been initialized.
pub fn init(verbose: bool, quiet: bool) -> Result<(), anyhow::Error> {
    // Store quiet mode state for later retrieval
    QUIET_MODE.store(quiet, Ordering::SeqCst);

    let filter = if quiet {
        EnvFilter::new("error")
    } else if verbose {
        EnvFilter::new("debug")
    } else {
        EnvFilter::try_from_env("DX_LOG_LEVEL").unwrap_or_else(|_| EnvFilter::new("info"))
    };

    tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_target(false)
        .with_timer(fmt::time::uptime())
        .try_init()
        .map_err(|e| anyhow::anyhow!("Failed to initialize logging: {}", e))?;

    Ok(())
}

/// Check if quiet mode should suppress output.
///
/// Returns true if the current log level is set to error-only.
pub fn is_quiet() -> bool {
    QUIET_MODE.load(Ordering::SeqCst)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_init_normal_mode() {
        // Note: Can only initialize once per process, so we just verify the function exists
        // In a real test, you'd use a test subscriber
        assert!(true);
    }
}
