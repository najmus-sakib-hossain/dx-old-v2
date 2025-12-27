//! Benchmarking utilities for DCP vs MCP comparison.

pub mod json_rpc;

pub use json_rpc::{encode_json_rpc, measure_json_rpc_size, measure_dcp_size, SizeComparison};
