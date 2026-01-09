//! Telemetry utilities
//!
//! Provides timing and formatting utilities for performance measurement
//! and human-readable output.

/// Format a duration for human-readable display.
///
/// Automatically selects the appropriate unit (microseconds or milliseconds)
/// based on the duration magnitude.
///
/// # Examples
///
/// ```
/// use std::time::Duration;
/// use style::telemetry::format_duration;
///
/// let short = Duration::from_micros(500);
/// assert_eq!(format_duration(short), "500µs");
///
/// let long = Duration::from_micros(1500);
/// assert_eq!(format_duration(long), "1.50ms");
/// ```
pub fn format_duration(duration: std::time::Duration) -> String {
    let micros = duration.as_micros();
    if micros > 999 {
        format!("{:.2}ms", micros as f64 / 1000.0)
    } else {
        format!("{}µs", micros)
    }
}
