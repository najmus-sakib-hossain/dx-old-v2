//! DCP (Development Context Protocol)
//!
//! A binary-first protocol designed to replace MCP (Model Context Protocol)
//! with 10-1000x performance improvements while maintaining backward compatibility.

pub mod bench;
pub mod binary;
pub mod capability;
pub mod cli;
pub mod compat;
pub mod context;
pub mod dispatch;
pub mod error;
pub mod multiplex;
pub mod observability;
pub mod protocol;
pub mod reactor;
pub mod resource;
pub mod security;
pub mod server;
pub mod shutdown;
pub mod stream;
pub mod sync;
pub mod transport;

pub use bench::{
    compare_sizes_auto, estimate_binary_size, measure_dcp_size, measure_json_rpc_size,
    SizeComparison,
};
pub use capability::CapabilityManifest;
pub use cli::{convert_mcp_to_dcp, DcpSchema, McpSchema};
pub use compat::{
    JsonRpcError, JsonRpcParser, JsonRpcRequest, JsonRpcResponse, McpAdapter, SseTransport,
    StdioTransport,
};
pub use context::{ContextLayout, DcpContext, ToolState};
pub use dispatch::ServerCapabilities;
pub use error::{DCPError, SecurityError};
pub use server::{
    DcpServer, Metrics, MetricsSnapshot, ProtocolVersion, ServerConfig, ServerInfo, Session,
};
pub use transport::{
    Connection, FrameCodec, FrameError, FrameHeader, ProtocolMode, TcpConfig, TcpServer,
    TlsConfig, TlsVersion, MAX_MESSAGE_SIZE, PROTOCOL_VERSION,
};
pub use resource::{
    ResourceContent, ResourceError, ResourceHandler, ResourceInfo, ResourceList,
    ResourceRegistry, SubscriptionId,
};
pub use reactor::{
    create_default_reactor, create_reactor, Completion, EpollReactor, Event, Interest,
    IocpReactor, IoUringReactor, KqueueReactor, RawFd, Reactor, ReactorConfig, Token,
};
pub use multiplex::{
    MultiplexedConnection, MultiplexError, StreamFlags, StreamHeader, StreamState, StreamStatus,
    MAX_STREAMS, STREAM_HEADER_SIZE, PipelinedClient, RequestPipeline,
};
pub use shutdown::{
    ShutdownCoordinator, RequestGuard, ShutdownProgress, ShutdownLogger,
    Signal, SignalHandler, setup_default_handlers, wait_for_ctrl_c,
};
pub use observability::{
    PrometheusMetrics, MetricsConfig, RequestMetrics,
    TracingConfig, init_tracing, create_span, RequestSpan, Tracer, Span, SpanStatus, SpanKind,
    StructuredLogger, LogConfig, LogEntry, LogLevel, LogFormat,
};
