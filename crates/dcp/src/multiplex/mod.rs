//! Connection multiplexing for DCP protocol.
//!
//! Provides multiplexed connections supporting concurrent streams over a single
//! TCP connection, with stream ID routing and error isolation.

mod connection;
mod header;
mod pipeline;

pub use connection::{MultiplexedConnection, StreamState, StreamStatus, MultiplexError, MAX_STREAMS};
pub use header::{StreamHeader, StreamFlags, STREAM_HEADER_SIZE};
pub use pipeline::{PipelinedClient, RequestPipeline};
