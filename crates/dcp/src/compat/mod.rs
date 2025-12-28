//! MCP compatibility layer for DCP protocol.
//!
//! Provides JSON-RPC 2.0 translation for backward compatibility with MCP clients.

pub mod adapter;
pub mod complete_adapter;
pub mod json_rpc;
pub mod mcp2025;
pub mod sse;
pub mod stdio;

pub use adapter::McpAdapter;
pub use complete_adapter::{CompleteMcpAdapter, CompleteAdapterError, PromptTemplate, PromptArgument, LogLevel};
pub use json_rpc::{JsonRpcError, JsonRpcParser, JsonRpcRequest, JsonRpcResponse};
pub use mcp2025::{
    ProtocolVersion, VersionNegotiator,
    Root, RootsRegistry,
    ElicitationRequest, ElicitationSchema, PropertySchema, ElicitationAction, ElicitationResponse, ElicitationError, ElicitationHandler,
    ResourceTemplate, TemplateParam, ResourceTemplateRegistry,
    Annotations, Content, AnnotatedContent, EnhancedToolResult,
    ProgressNotification, CancellationNotification, Notification, NotificationManager,
    SubscriptionTracker,
    CancellationState, CancellationToken, CancellationManager,
    ProgressState, ProgressTracker,
    PingConfig, ExtendedMcpAdapter,
};
pub use sse::{SseEvent, SseEventType, SseTransport};
pub use stdio::{MessageFramer, StdioTransport};
