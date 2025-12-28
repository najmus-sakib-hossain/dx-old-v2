//! Observability module for DCP server.
//!
//! Provides Prometheus metrics, OpenTelemetry tracing, and structured logging.

mod metrics;
mod tracing;
mod logging;

pub use metrics::{PrometheusMetrics, MetricsConfig, RequestMetrics};
pub use tracing::{TracingConfig, init_tracing, create_span, RequestSpan};
pub use logging::{StructuredLogger, LogConfig, LogEntry, LogLevel};
