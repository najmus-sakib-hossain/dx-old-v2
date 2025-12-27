//! DCP (Development Context Protocol)
//!
//! A binary-first protocol designed to replace MCP (Model Context Protocol)
//! with 10-1000x performance improvements while maintaining backward compatibility.

pub mod binary;
pub mod capability;
pub mod compat;
pub mod context;
pub mod dispatch;
pub mod error;
pub mod protocol;
pub mod security;
pub mod stream;
pub mod sync;

pub use capability::CapabilityManifest;
pub use compat::{McpAdapter, JsonRpcRequest, JsonRpcResponse, JsonRpcError, JsonRpcParser};
pub use context::{DcpContext, ToolState, ContextLayout};
pub use error::{DCPError, SecurityError};
