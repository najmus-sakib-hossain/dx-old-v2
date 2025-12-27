//! DCP (Development Context Protocol)
//!
//! A binary-first protocol designed to replace MCP (Model Context Protocol)
//! with 10-1000x performance improvements while maintaining backward compatibility.

pub mod binary;
pub mod dispatch;
pub mod error;
pub mod protocol;

pub use error::{DCPError, SecurityError};
