//! Transport layer for DCP protocol.
//!
//! Provides TCP, TLS, and other network transports for DCP servers.

pub mod tcp;
pub mod framing;

pub use tcp::{TcpConfig, TcpServer, TlsConfig, TlsVersion, Connection, ProtocolMode};
pub use framing::{FrameCodec, FrameHeader, FrameError, MAX_MESSAGE_SIZE, PROTOCOL_VERSION};
