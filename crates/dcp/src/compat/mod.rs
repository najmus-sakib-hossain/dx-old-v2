//! MCP compatibility layer for DCP protocol.
//!
//! Provides JSON-RPC 2.0 translation for backward compatibility with MCP clients.

pub mod adapter;
pub mod json_rpc;
pub mod sse;
pub mod stdio;

pub use adapter::McpAdapter;
pub use json_rpc::{JsonRpcError, JsonRpcParser, JsonRpcRequest, JsonRpcResponse};
pub use sse::{SseEvent, SseEventType, SseTransport};
pub use stdio::{MessageFramer, StdioTransport};
