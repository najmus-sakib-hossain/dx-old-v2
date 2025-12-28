//! Observability module for DCP server.
//!
//! Provides Prometheus metrics, OpenTelemetry tracing, and structured logging.

mod metrics;
mod tracing;
mod logging;

pub use metrics::{
    PrometheusMetrics, MetricsConfig, RequestMetrics,
    Counter, Histogram, LabeledCounter, LabeledHistogram,
};
pub use tracing::{
    TracingConfig, init_tracing, create_span, RequestSpan, Tracer,
    Span, SpanStatus, SpanKind, SpanValue, SpanEvent, SpanCollector,
    RequestIdGenerator,
};
pub use logging::{
    StructuredLogger, LogConfig, LogEntry, LogLevel, LogFormat,
    LogValue, LogEntryBuilder,
};
