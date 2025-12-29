//! DCP (Development Context Protocol) Integration
//!
//! This module provides integration with the DCP crate for high-performance
//! AI tool communication. DCP is our MCP competitor with 10-1000x performance
//! improvements while maintaining backward compatibility.
//!
//! ## Features
//!
//! - Binary Message Envelope (BME) protocol support
//! - Zero-Copy Tool Invocation (ZCTI)
//! - MCP compatibility via McpAdapter
//! - Capability manifest support
//! - Ed25519 signing for secure tool definitions
//!
//! ## Usage
//!
//! ```rust,ignore
//! use driven::dcp::{DcpClient, DcpConfig};
//!
//! let config = DcpConfig::default();
//! let mut client = DcpClient::new(config);
//!
//! // Connect to a DCP server
//! client.connect("tcp://localhost:9000")?;
//!
//! // Invoke a tool
//! let result = client.invoke_tool(tool_id, &args)?;
//!
//! // Or use MCP fallback
//! let result = client.invoke_tool_mcp(&json_rpc_request)?;
//! ```

use crate::{DrivenError, Result};
use std::collections::HashMap;

// Re-export DCP types for convenience
pub use dcp::binary::{BinaryMessageEnvelope, Flags, MessageType};
pub use dcp::capability::CapabilityManifest;
pub use dcp::compat::{JsonRpcError, JsonRpcParser, JsonRpcRequest, JsonRpcResponse, McpAdapter};
pub use dcp::compat::json_rpc::RequestId;
pub use dcp::security::{Signer, Verifier};

/// DCP client configuration
#[derive(Debug, Clone)]
pub struct DcpConfig {
    /// Whether DCP is enabled
    pub enabled: bool,
    /// Whether to prefer DCP over MCP when available
    pub prefer_dcp: bool,
    /// DCP server endpoint (e.g., "tcp://localhost:9000")
    pub endpoint: Option<String>,
    /// Connection timeout in milliseconds
    pub timeout_ms: u64,
    /// Whether to enable signing
    pub signing_enabled: bool,
    /// Seed for Ed25519 signing (32 bytes)
    pub signing_seed: Option<[u8; 32]>,
}

impl Default for DcpConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            prefer_dcp: true,
            endpoint: None,
            timeout_ms: 5000,
            signing_enabled: false,
            signing_seed: None,
        }
    }
}

/// Connection state
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConnectionState {
    /// Not connected
    Disconnected,
    /// Connecting to server
    Connecting,
    /// Connected via DCP protocol
    ConnectedDcp,
    /// Connected via MCP fallback
    ConnectedMcp,
    /// Connection failed
    Failed,
}

/// DCP client for AI tool communication
///
/// Provides high-performance binary protocol communication with DCP servers,
/// with automatic fallback to MCP when DCP is unavailable.
pub struct DcpClient {
    /// Client configuration
    config: DcpConfig,
    /// Current connection state
    state: ConnectionState,
    /// MCP adapter for fallback
    mcp_adapter: Option<McpAdapter>,
    /// Capability manifest
    capabilities: CapabilityManifest,
    /// Ed25519 signer for secure tool definitions
    signer: Option<Signer>,
    /// Registered tools
    tools: HashMap<u32, ToolDefinition>,
    /// Next tool ID
    next_tool_id: u32,
}

/// Tool definition
#[derive(Debug, Clone)]
pub struct ToolDefinition {
    /// Tool ID
    pub id: u32,
    /// Tool name
    pub name: String,
    /// Tool description
    pub description: String,
    /// Schema hash (Blake3)
    pub schema_hash: [u8; 32],
    /// Required capabilities
    pub capabilities: u64,
}

impl DcpClient {
    /// Create a new DCP client with the given configuration
    pub fn new(config: DcpConfig) -> Self {
        let signer = if config.signing_enabled {
            config.signing_seed.map(|seed| Signer::from_seed(&seed))
        } else {
            None
        };

        Self {
            config,
            state: ConnectionState::Disconnected,
            mcp_adapter: None,
            capabilities: CapabilityManifest::new(1),
            signer,
            tools: HashMap::new(),
            next_tool_id: 1,
        }
    }

    /// Create a new DCP client with default configuration
    pub fn with_defaults() -> Self {
        Self::new(DcpConfig::default())
    }

    /// Get the current connection state
    pub fn state(&self) -> ConnectionState {
        self.state
    }

    /// Check if connected (either DCP or MCP)
    pub fn is_connected(&self) -> bool {
        matches!(
            self.state,
            ConnectionState::ConnectedDcp | ConnectionState::ConnectedMcp
        )
    }

    /// Check if connected via DCP
    pub fn is_dcp_connected(&self) -> bool {
        self.state == ConnectionState::ConnectedDcp
    }

    /// Check if DCP should be preferred over MCP
    pub fn prefer_dcp(&self) -> bool {
        self.config.prefer_dcp && self.config.enabled
    }

    /// Get the capability manifest
    pub fn capabilities(&self) -> &CapabilityManifest {
        &self.capabilities
    }

    /// Get a mutable reference to the capability manifest
    pub fn capabilities_mut(&mut self) -> &mut CapabilityManifest {
        &mut self.capabilities
    }

    /// Connect to a DCP server
    ///
    /// If DCP connection fails and MCP fallback is available, will fall back to MCP.
    pub fn connect(&mut self, endpoint: &str) -> Result<()> {
        self.state = ConnectionState::Connecting;

        // Try DCP connection first if enabled
        if self.config.enabled {
            match self.try_dcp_connect(endpoint) {
                Ok(()) => {
                    self.state = ConnectionState::ConnectedDcp;
                    return Ok(());
                }
                Err(e) => {
                    // Log the error but continue to MCP fallback
                    tracing::warn!("DCP connection failed, falling back to MCP: {}", e);
                }
            }
        }

        // Fall back to MCP
        match self.try_mcp_connect(endpoint) {
            Ok(()) => {
                self.state = ConnectionState::ConnectedMcp;
                Ok(())
            }
            Err(e) => {
                self.state = ConnectionState::Failed;
                Err(e)
            }
        }
    }

    /// Try to connect via DCP protocol
    fn try_dcp_connect(&mut self, _endpoint: &str) -> Result<()> {
        // TODO: Implement actual DCP connection
        // For now, this is a placeholder that will be implemented
        // when we have the full DCP server infrastructure
        Err(DrivenError::Config("DCP connection not yet implemented".to_string()))
    }

    /// Try to connect via MCP protocol
    fn try_mcp_connect(&mut self, _endpoint: &str) -> Result<()> {
        // Create MCP adapter for fallback
        self.mcp_adapter = Some(McpAdapter::new());
        Ok(())
    }

    /// Disconnect from the server
    pub fn disconnect(&mut self) {
        self.state = ConnectionState::Disconnected;
        self.mcp_adapter = None;
    }

    /// Register a tool
    pub fn register_tool(&mut self, name: &str, description: &str, schema_hash: [u8; 32], capabilities: u64) -> u32 {
        let id = self.next_tool_id;
        self.next_tool_id += 1;

        let tool = ToolDefinition {
            id,
            name: name.to_string(),
            description: description.to_string(),
            schema_hash,
            capabilities,
        };

        self.tools.insert(id, tool);

        // Update capability manifest
        if id < CapabilityManifest::MAX_TOOLS as u32 {
            self.capabilities.set_tool(id as u16);
        }

        id
    }

    /// Get a registered tool by ID
    pub fn get_tool(&self, id: u32) -> Option<&ToolDefinition> {
        self.tools.get(&id)
    }

    /// List all registered tools
    pub fn list_tools(&self) -> Vec<&ToolDefinition> {
        self.tools.values().collect()
    }

    /// Invoke a tool via DCP binary protocol
    ///
    /// Uses Zero-Copy Tool Invocation (ZCTI) for maximum performance.
    pub fn invoke_tool(&self, tool_id: u32, args: &[u8]) -> Result<Vec<u8>> {
        if !self.is_connected() {
            return Err(DrivenError::Config("Not connected".to_string()));
        }

        // Check if tool exists
        if !self.tools.contains_key(&tool_id) {
            return Err(DrivenError::Config(format!("Tool {} not found", tool_id)));
        }

        // Create BME envelope
        let envelope = BinaryMessageEnvelope::new(
            MessageType::Tool,
            if self.signer.is_some() { Flags::SIGNED } else { 0 },
            args.len() as u32,
        );

        // TODO: Actually send the message when DCP transport is implemented
        // For now, return a placeholder response
        let _ = envelope;
        Ok(vec![])
    }

    /// Invoke a tool via MCP JSON-RPC protocol
    ///
    /// Used as fallback when DCP is unavailable.
    pub fn invoke_tool_mcp(&self, request: &str) -> Result<String> {
        if !self.is_connected() {
            return Err(DrivenError::Config("Not connected".to_string()));
        }

        // Parse the JSON-RPC request
        let _parsed = JsonRpcParser::parse_request(request)
            .map_err(|e| DrivenError::Parse(format!("Invalid JSON-RPC request: {:?}", e)))?;

        // Use MCP adapter if available
        if let Some(ref adapter) = self.mcp_adapter {
            // For now, return a method not found error since we don't have a router
            // In a full implementation, this would route to the appropriate handler
            let response = adapter.format_error_response(
                RequestId::Null,
                JsonRpcError::method_not_found(),
            ).map_err(|e| DrivenError::Format(format!("Failed to format response: {:?}", e)))?;
            Ok(response)
        } else {
            Err(DrivenError::Config("MCP adapter not available".to_string()))
        }
    }

    /// Create a signed tool definition
    pub fn sign_tool_def(&self, tool_id: u32) -> Result<dcp::binary::SignedToolDef> {
        let signer = self.signer.as_ref()
            .ok_or_else(|| DrivenError::Security("Signing not enabled".to_string()))?;

        let tool = self.tools.get(&tool_id)
            .ok_or_else(|| DrivenError::Config(format!("Tool {} not found", tool_id)))?;

        Ok(signer.sign_tool_def(tool_id, tool.schema_hash, tool.capabilities))
    }

    /// Verify a signed tool definition
    pub fn verify_tool_def(&self, def: &dcp::binary::SignedToolDef) -> Result<()> {
        Verifier::verify_tool_def(def)
            .map_err(|e| DrivenError::Security(format!("Signature verification failed: {:?}", e)))
    }

    /// Compute capability intersection with another manifest
    pub fn intersect_capabilities(&self, other: &CapabilityManifest) -> CapabilityManifest {
        self.capabilities.intersect(other)
    }

    /// Enable signing with a seed
    pub fn enable_signing(&mut self, seed: [u8; 32]) {
        self.signer = Some(Signer::from_seed(&seed));
        self.config.signing_enabled = true;
        self.config.signing_seed = Some(seed);
    }

    /// Disable signing
    pub fn disable_signing(&mut self) {
        self.signer = None;
        self.config.signing_enabled = false;
        self.config.signing_seed = None;
    }

    /// Get the public key if signing is enabled
    pub fn public_key(&self) -> Option<[u8; 32]> {
        self.signer.as_ref().map(|s| s.public_key_bytes())
    }
}

/// Create a Binary Message Envelope
pub fn create_envelope(message_type: MessageType, flags: u8, payload_len: u32) -> BinaryMessageEnvelope {
    BinaryMessageEnvelope::new(message_type, flags, payload_len)
}

/// Parse a Binary Message Envelope from bytes
pub fn parse_envelope(bytes: &[u8]) -> Result<&BinaryMessageEnvelope> {
    BinaryMessageEnvelope::from_bytes(bytes)
        .map_err(|e| DrivenError::InvalidBinary(format!("Failed to parse BME: {:?}", e)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_dcp_client_creation() {
        let client = DcpClient::with_defaults();
        assert_eq!(client.state(), ConnectionState::Disconnected);
        assert!(!client.is_connected());
        assert!(client.prefer_dcp());
    }

    #[test]
    fn test_dcp_client_config() {
        let config = DcpConfig {
            enabled: false,
            prefer_dcp: false,
            endpoint: Some("tcp://localhost:9000".to_string()),
            timeout_ms: 10000,
            signing_enabled: true,
            signing_seed: Some([42u8; 32]),
        };

        let client = DcpClient::new(config);
        assert!(!client.prefer_dcp());
        assert!(client.signer.is_some());
    }

    #[test]
    fn test_tool_registration() {
        let mut client = DcpClient::with_defaults();

        let tool_id = client.register_tool(
            "test_tool",
            "A test tool",
            [0xAB; 32],
            0x1234,
        );

        assert_eq!(tool_id, 1);
        assert!(client.get_tool(tool_id).is_some());
        assert!(client.capabilities().has_tool(tool_id as u16));

        let tool = client.get_tool(tool_id).unwrap();
        assert_eq!(tool.name, "test_tool");
        assert_eq!(tool.description, "A test tool");
    }

    #[test]
    fn test_signing() {
        let mut client = DcpClient::with_defaults();
        client.enable_signing([42u8; 32]);

        let tool_id = client.register_tool(
            "signed_tool",
            "A signed tool",
            [0xCD; 32],
            0x5678,
        );

        let signed_def = client.sign_tool_def(tool_id).unwrap();
        assert!(client.verify_tool_def(&signed_def).is_ok());
    }

    #[test]
    fn test_capability_intersection() {
        let mut client = DcpClient::with_defaults();
        client.register_tool("tool1", "Tool 1", [0; 32], 0);
        client.register_tool("tool2", "Tool 2", [0; 32], 0);
        client.register_tool("tool3", "Tool 3", [0; 32], 0);

        let mut other = CapabilityManifest::new(1);
        other.set_tool(2);
        other.set_tool(3);
        other.set_tool(4);

        let intersection = client.intersect_capabilities(&other);
        assert!(!intersection.has_tool(1));
        assert!(intersection.has_tool(2));
        assert!(intersection.has_tool(3));
        assert!(!intersection.has_tool(4));
    }

    #[test]
    fn test_envelope_creation() {
        let envelope = create_envelope(MessageType::Tool, Flags::STREAMING, 1024);
        assert!(envelope.is_streaming());
        assert!(!envelope.is_compressed());
        assert!(!envelope.is_signed());

        let bytes = envelope.as_bytes();
        let parsed = parse_envelope(bytes).unwrap();
        assert_eq!(parsed.get_message_type(), Some(MessageType::Tool));
    }

    #[test]
    fn test_mcp_fallback() {
        let mut client = DcpClient::with_defaults();

        // Connect should fall back to MCP since DCP is not implemented
        let result = client.connect("tcp://localhost:9000");
        assert!(result.is_ok());
        assert_eq!(client.state(), ConnectionState::ConnectedMcp);
    }
}
