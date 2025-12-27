//! Streaming support for DCP protocol.

pub mod ring_buffer;
pub mod dcp_stream;

pub use ring_buffer::{StreamRingBuffer, Backpressure};
pub use dcp_stream::DcpStream;
