//! Signal Handling Module
//!
//! Provides graceful shutdown handling for the CLI.
//! Uses an AtomicBool to track shutdown state that can be checked
//! by long-running operations.

use std::sync::atomic::{AtomicBool, Ordering};

/// Global flag indicating whether a shutdown has been requested
static SHUTDOWN_REQUESTED: AtomicBool = AtomicBool::new(false);

/// Register signal handlers for graceful shutdown.
///
/// This sets up handlers for SIGINT (Ctrl+C) and SIGTERM signals.
/// When a signal is received, the shutdown flag is set to true.
///
/// # Returns
///
/// Returns `Ok(())` if handlers were registered successfully,
/// or an error if registration failed.
pub fn register_handlers() -> anyhow::Result<()> {
    ctrlc::set_handler(move || {
        // Set the shutdown flag
        SHUTDOWN_REQUESTED.store(true, Ordering::SeqCst);

        // Log the shutdown request
        tracing::info!("Shutdown signal received, initiating graceful shutdown...");

        // If this is the second signal, force exit
        if SHUTDOWN_REQUESTED.load(Ordering::SeqCst) {
            tracing::warn!("Second shutdown signal received, forcing exit");
            std::process::exit(130); // 128 + SIGINT (2)
        }
    })?;

    Ok(())
}

/// Check if a shutdown has been requested.
///
/// Long-running operations should periodically check this flag
/// and exit gracefully if it returns true.
///
/// # Returns
///
/// Returns `true` if a shutdown signal has been received.
pub fn is_shutdown_requested() -> bool {
    SHUTDOWN_REQUESTED.load(Ordering::SeqCst)
}

/// Reset the shutdown flag.
///
/// This is primarily useful for testing purposes.
#[allow(dead_code)]
pub fn reset_shutdown_flag() {
    SHUTDOWN_REQUESTED.store(false, Ordering::SeqCst);
}
