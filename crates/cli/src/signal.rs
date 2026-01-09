//! Signal Handling Module
//!
//! Provides graceful shutdown handling for the CLI.
//! Uses an AtomicU32 counter to track shutdown signals that can be checked
//! by long-running operations. The counter allows distinguishing between
//! first signal (graceful shutdown) and subsequent signals (force exit).

use std::sync::atomic::{AtomicU32, Ordering};

/// Global counter tracking the number of shutdown signals received
static SIGNAL_COUNT: AtomicU32 = AtomicU32::new(0);

/// Register signal handlers for graceful shutdown.
///
/// This sets up handlers for SIGINT (Ctrl+C) and SIGTERM signals.
/// - First signal: Sets shutdown flag and logs graceful shutdown message
/// - Second+ signal: Forces immediate exit with code 130
///
/// # Returns
///
/// Returns `Ok(())` if handlers were registered successfully,
/// or an error if registration failed.
pub fn register_handlers() -> anyhow::Result<()> {
    ctrlc::set_handler(move || {
        // Atomically increment and get the previous count
        let count = SIGNAL_COUNT.fetch_add(1, Ordering::SeqCst);

        if count == 0 {
            // First signal - graceful shutdown
            tracing::info!("Shutdown signal received, initiating graceful shutdown...");
        } else {
            // Second+ signal - force exit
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
/// Returns `true` if at least one shutdown signal has been received.
pub fn is_shutdown_requested() -> bool {
    SIGNAL_COUNT.load(Ordering::SeqCst) > 0
}

/// Reset the shutdown flag.
///
/// This is primarily useful for testing purposes.
#[allow(dead_code)]
pub fn reset_shutdown_flag() {
    SIGNAL_COUNT.store(0, Ordering::SeqCst);
}

/// Get the current signal count.
///
/// This is primarily useful for testing purposes.
#[cfg(test)]
pub fn get_signal_count() -> u32 {
    SIGNAL_COUNT.load(Ordering::SeqCst)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_initial_state() {
        reset_shutdown_flag();
        assert!(!is_shutdown_requested());
        assert_eq!(get_signal_count(), 0);
    }

    #[test]
    fn test_shutdown_requested_after_signal() {
        reset_shutdown_flag();
        // Simulate first signal by incrementing counter
        SIGNAL_COUNT.fetch_add(1, Ordering::SeqCst);
        assert!(is_shutdown_requested());
        assert_eq!(get_signal_count(), 1);
    }

    #[test]
    fn test_counter_increments() {
        reset_shutdown_flag();
        assert_eq!(get_signal_count(), 0);
        
        SIGNAL_COUNT.fetch_add(1, Ordering::SeqCst);
        assert_eq!(get_signal_count(), 1);
        
        SIGNAL_COUNT.fetch_add(1, Ordering::SeqCst);
        assert_eq!(get_signal_count(), 2);
    }

    #[test]
    fn test_reset_clears_counter() {
        SIGNAL_COUNT.store(5, Ordering::SeqCst);
        assert_eq!(get_signal_count(), 5);
        
        reset_shutdown_flag();
        assert_eq!(get_signal_count(), 0);
        assert!(!is_shutdown_requested());
    }
}
