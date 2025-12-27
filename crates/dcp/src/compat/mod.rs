//! MCP compatibility layer for DCP protocol.
//!
//! Provides JSON-RPC 2.0 translation for backward compatibility with MCP clients.

pub mod json_rpc;
pub mod adapter;

pub use json_rpc::{JsonRpcRequest, JsonRpcResponse, JsonRpcError, JsonRpcParser};
pub use adapter::McpAdapter;
