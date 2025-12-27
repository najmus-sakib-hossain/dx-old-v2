# Design Document: DCP (Development Context Protocol)

## Overview

DCP is a binary-first protocol designed to replace MCP (Model Context Protocol) by providing 10-1000x performance improvements while maintaining backward compatibility. The architecture leverages Rust's zero-cost abstractions, compile-time code generation, and platform-native I/O to achieve unprecedented performance.

The design follows a layered architecture:
1. **Transport Layer (HBTP)** - Platform-native I/O with io_uring/kqueue/IOCP
2. **Protocol Layer (BME)** - 8-byte binary message envelopes
3. **Dispatch Layer (Binary Trie)** - O(1) tool routing
4. **Execution Layer (ZCTI)** - Zero-copy tool invocation
5. **Compatibility Layer (MCP Adapter)** - JSON-RPC translation for migration

## Architecture

```
┌─────────────────────────────────────────────────────────────────────────┐
│                           DCP Architecture                               │
├─────────────────────────────────────────────────────────────────────────┤
│                                                                          │
│  ┌──────────────┐    ┌──────────────┐    ┌──────────────────────────┐   │
│  │  MCP Client  │    │  DCP Client  │    │     Native DCP Client    │   │
│  │  (JSON-RPC)  │    │  (Hybrid)    │    │     (Full Binary)        │   │
│  └──────┬───────┘    └──────┬───────┘    └────────────┬─────────────┘   │
│         │                   │                         │                  │
│         ▼                   ▼                         ▼                  │
│  ┌──────────────────────────────────────────────────────────────────┐   │
│  │                    MCP Compatibility Adapter                      │   │
│  │              (JSON-RPC ↔ Binary Translation)                      │   │
│  └──────────────────────────────────────────────────────────────────┘   │
│                                    │                                     │
│                                    ▼                                     │
│  ┌──────────────────────────────────────────────────────────────────┐   │
│  │                    HBTP Transport Layer                           │   │
│  │         io_uring (Linux) | kqueue (macOS) | IOCP (Windows)        │   │
│  └──────────────────────────────────────────────────────────────────┘   │
│                                    │                                     │
│                                    ▼                                     │
│  ┌──────────────────────────────────────────────────────────────────┐   │
│  │                Binary Message Envelope (BME)                      │   │
│  │    ┌────────┬──────────┬───────┬─────────────┐                   │   │
│  │    │ Magic  │ MsgType  │ Flags │ PayloadLen  │ → Payload         │   │
│  │    │ 2B     │ 1B       │ 1B    │ 4B          │                   │   │
│  │    └────────┴──────────┴───────┴─────────────┘                   │   │
│  └──────────────────────────────────────────────────────────────────┘   │
│                                    │                                     │
│                                    ▼                                     │
│  ┌──────────────────────────────────────────────────────────────────┐   │
│  │                  O(1) Binary Trie Router                          │   │
│  │              tool_id (u16) → Handler (direct index)               │   │
│  └──────────────────────────────────────────────────────────────────┘   │
│                                    │                                     │
│                                    ▼                                     │
│  ┌──────────────────────────────────────────────────────────────────┐   │
│  │              Zero-Copy Tool Invocation (ZCTI)                     │   │
│  │         SharedArrayBuffer | Compile-Time Schema Validation        │   │
│  └──────────────────────────────────────────────────────────────────┘   │
│                                    │                                     │
│                                    ▼                                     │
│  ┌──────────────────────────────────────────────────────────────────┐   │
│  │                      Tool Handlers                                │   │
│  │    read_file | write_file | execute | query | ... (65535 max)    │   │
│  └──────────────────────────────────────────────────────────────────┘   │
│                                                                          │
└─────────────────────────────────────────────────────────────────────────┘
```

## Components and Interfaces

### 1. Binary Message Envelope (BME)

The BME provides a fixed 8-byte header for all DCP messages, enabling O(1) parsing through direct memory casting.

```rust
/// Binary Message Envelope - 8 bytes fixed header
#[repr(C, packed)]
pub struct BinaryMessageEnvelope {
    /// Magic number: 0xDC01 for DCP v1
    pub magic: u16,
    /// Message type (Tool=1, Resource=2, Prompt=3, Response=4, Error=5, Stream=6)
    pub message_type: u8,
    /// Flags: bit 0=streaming, bit 1=compressed, bit 2=signed
    pub flags: u8,
    /// Payload length in bytes
    pub payload_len: u32,
}

/// Message types enumeration
#[repr(u8)]
pub enum MessageType {
    Tool = 1,
    Resource = 2,
    Prompt = 3,
    Response = 4,
    Error = 5,
    Stream = 6,
}

/// Flag bits
pub mod Flags {
    pub const STREAMING: u8 = 0b0000_0001;
    pub const COMPRESSED: u8 = 0b0000_0010;
    pub const SIGNED: u8 = 0b0000_0100;
}

impl BinaryMessageEnvelope {
    /// Parse envelope from bytes - O(1) via pointer cast
    #[inline(always)]
    pub fn from_bytes(bytes: &[u8]) -> Result<&Self, DCPError> {
        if bytes.len() < 8 {
            return Err(DCPError::InsufficientData);
        }
        let envelope = unsafe { &*(bytes.as_ptr() as *const Self) };
        if envelope.magic != 0xDC01 {
            return Err(DCPError::InvalidMagic);
        }
        Ok(envelope)
    }
    
    /// Serialize envelope to bytes - zero allocation
    #[inline(always)]
    pub fn as_bytes(&self) -> &[u8] {
        unsafe {
            std::slice::from_raw_parts(
                self as *const Self as *const u8,
                std::mem::size_of::<Self>()
            )
        }
    }
}
```

### 2. Tool Invocation Structure

```rust
/// Zero-copy tool invocation
#[repr(C)]
pub struct ToolInvocation {
    /// Pre-resolved tool ID (compile-time lookup)
    pub tool_id: u32,
    /// Bitfield describing argument positions and types
    pub arg_layout: u64,
    /// Offset into shared memory for arguments
    pub args_offset: u32,
    /// Length of arguments in shared memory
    pub args_len: u32,
}

/// Argument types encoded in arg_layout
#[repr(u8)]
pub enum ArgType {
    Null = 0,
    Bool = 1,
    I32 = 2,
    I64 = 3,
    F64 = 4,
    String = 5,
    Bytes = 6,
    Array = 7,
    Object = 8,
}
```

### 3. Binary Trie Router

```rust
/// Compile-time generated tool router
pub struct BinaryTrieRouter {
    /// Direct dispatch table - tool_id is array index
    handlers: Vec<Box<dyn ToolHandler>>,
    /// Tool name to ID mapping (for MCP compatibility)
    name_to_id: HashMap<&'static str, u16>,
    /// Maximum registered tool ID
    max_tool_id: u16,
}

/// Tool handler trait
pub trait ToolHandler: Send + Sync {
    /// Execute the tool with zero-copy arguments
    fn execute(&self, args: &SharedArgs) -> Result<ToolResult, DCPError>;
    
    /// Get tool schema for validation
    fn schema(&self) -> &'static ToolSchema;
}

impl BinaryTrieRouter {
    /// O(1) dispatch by tool ID
    #[inline(always)]
    pub fn dispatch(&self, tool_id: u16) -> Option<&dyn ToolHandler> {
        self.handlers.get(tool_id as usize).map(|h| h.as_ref())
    }
    
    /// Resolve tool name to ID (for MCP compatibility)
    pub fn resolve_name(&self, name: &str) -> Option<u16> {
        self.name_to_id.get(name).copied()
    }
}
```

### 4. HBTP Transport

```rust
/// HBTP header - 20 bytes
#[repr(C, packed)]
pub struct HbtpHeader {
    /// Magic: 0x48425450 ("HBTP")
    pub magic: u32,
    /// Protocol version
    pub version: u8,
    /// Message type
    pub msg_type: u8,
    /// Flags (compression, priority, etc.)
    pub flags: u16,
    /// Multiplexed stream ID
    pub stream_id: u32,
    /// Payload length
    pub length: u32,
    /// CRC32 checksum
    pub checksum: u32,
}

/// Platform-specific reactor trait
pub trait Reactor: Send + Sync {
    /// Submit read operation
    fn read(&self, fd: RawFd, buf: &mut [u8]) -> impl Future<Output = io::Result<usize>>;
    
    /// Submit write operation  
    fn write(&self, fd: RawFd, buf: &[u8]) -> impl Future<Output = io::Result<usize>>;
    
    /// Submit vectored write (scatter-gather)
    fn writev(&self, fd: RawFd, bufs: &[IoSlice]) -> impl Future<Output = io::Result<usize>>;
}

/// Linux io_uring implementation
#[cfg(target_os = "linux")]
pub struct IoUringReactor { /* ... */ }

/// macOS kqueue implementation
#[cfg(target_os = "macos")]
pub struct KqueueReactor { /* ... */ }

/// Windows IOCP implementation
#[cfg(target_os = "windows")]
pub struct IocpReactor { /* ... */ }
```

### 5. Streaming Support

```rust
/// Binary stream chunk
#[repr(C, packed)]
pub struct StreamChunk {
    /// Sequence number for ordering
    pub sequence: u32,
    /// Flags: FIRST=1, CONTINUE=2, LAST=4, ERROR=8
    pub flags: u8,
    /// Chunk payload length
    pub len: u16,
    // Payload follows
}

/// Lock-free ring buffer for streaming
pub struct StreamRingBuffer {
    /// Ring buffer storage
    buffer: Box<[u8]>,
    /// Write position (producer)
    write_pos: AtomicU64,
    /// Read position (consumer)
    read_pos: AtomicU64,
    /// Capacity
    capacity: usize,
}

/// Backpressure signal
pub struct Backpressure {
    /// Available capacity
    available: AtomicU32,
}
```

### 6. State Synchronization

```rust
/// XOR delta for state sync
pub struct XorDelta {
    /// Hash of previous state
    pub prev_hash: [u8; 32],
    /// Hash of new state
    pub new_hash: [u8; 32],
    /// Run-length encoded XOR patch
    pub patch: Vec<u8>,
}

impl XorDelta {
    /// Compute delta between states
    pub fn compute(prev: &[u8], new: &[u8]) -> Self {
        let mut xor = Vec::with_capacity(new.len());
        for (i, &b) in new.iter().enumerate() {
            let prev_byte = prev.get(i).copied().unwrap_or(0);
            xor.push(b ^ prev_byte);
        }
        
        Self {
            prev_hash: blake3::hash(prev).into(),
            new_hash: blake3::hash(new).into(),
            patch: rle_compress(&xor),
        }
    }
    
    /// Apply delta to state
    pub fn apply(&self, state: &mut [u8]) -> Result<(), DCPError> {
        let current_hash: [u8; 32] = blake3::hash(state).into();
        if current_hash != self.prev_hash {
            return Err(DCPError::HashMismatch);
        }
        
        let xor = rle_decompress(&self.patch);
        for (i, &b) in xor.iter().enumerate() {
            if i < state.len() {
                state[i] ^= b;
            }
        }
        Ok(())
    }
}
```

### 7. Security Layer

```rust
/// Ed25519 signed tool definition
#[repr(C)]
pub struct SignedToolDef {
    /// Tool identifier
    pub tool_id: u32,
    /// Blake3 hash of schema
    pub schema_hash: [u8; 32],
    /// Required capabilities bitfield
    pub capabilities: u64,
    /// Ed25519 signature
    pub signature: [u8; 64],
    /// Signer's public key
    pub public_key: [u8; 32],
}

/// Signed invocation with replay protection
#[repr(C)]
pub struct SignedInvocation {
    /// Tool identifier
    pub tool_id: u32,
    /// Unique nonce for replay protection
    pub nonce: u64,
    /// Timestamp for expiration
    pub timestamp: u64,
    /// Blake3 hash of arguments
    pub args_hash: [u8; 32],
    /// Ed25519 signature
    pub signature: [u8; 64],
}

impl SignedToolDef {
    /// Verify signature using SIMD-accelerated Ed25519
    pub fn verify(&self) -> Result<(), SecurityError> {
        let message = &self.as_bytes()[..68]; // Everything before signature
        ed25519_dalek::verify(&self.public_key, message, &self.signature)
            .map_err(|_| SecurityError::InvalidSignature)
    }
}
```

### 8. Capability Manifest

```rust
/// Pre-computed capability manifest
#[repr(C)]
pub struct CapabilityManifest {
    /// Protocol version
    pub version: u16,
    /// Supported tools bitset (8192 bits = 1024 bytes)
    pub tools: [u64; 128],
    /// Supported resources bitset
    pub resources: [u64; 16],
    /// Supported prompts bitset
    pub prompts: [u64; 8],
    /// Extension flags
    pub extensions: u64,
    /// Ed25519 signature
    pub signature: [u8; 64],
}

impl CapabilityManifest {
    /// Compute capability intersection - single CPU instruction per word
    #[inline(always)]
    pub fn intersect(&self, other: &Self) -> Self {
        let mut result = Self::default();
        for i in 0..128 {
            result.tools[i] = self.tools[i] & other.tools[i];
        }
        for i in 0..16 {
            result.resources[i] = self.resources[i] & other.resources[i];
        }
        for i in 0..8 {
            result.prompts[i] = self.prompts[i] & other.prompts[i];
        }
        result.extensions = self.extensions & other.extensions;
        result
    }
}
```

### 9. MCP Compatibility Adapter

```rust
/// MCP to DCP adapter
pub struct McpAdapter {
    /// DCP server reference
    dcp_server: Arc<DcpServer>,
    /// Tool name to ID cache
    tool_cache: HashMap<String, u16>,
    /// JSON-RPC parser
    json_parser: JsonRpcParser,
}

impl McpAdapter {
    /// Handle MCP JSON-RPC request
    pub async fn handle_mcp_request(&self, json: &str) -> Result<String, AdapterError> {
        // Parse JSON-RPC
        let request = self.json_parser.parse(json)?;
        
        // Translate to DCP
        let tool_id = self.resolve_tool_name(&request.method)?;
        let args = self.translate_args(&request.params)?;
        
        // Execute via DCP
        let result = self.dcp_server.invoke(tool_id, args).await?;
        
        // Translate response back to JSON-RPC
        self.format_json_response(request.id, result)
    }
    
    /// Resolve MCP tool name to DCP tool_id
    fn resolve_tool_name(&self, name: &str) -> Result<u16, AdapterError> {
        self.tool_cache.get(name)
            .copied()
            .or_else(|| self.dcp_server.router.resolve_name(name))
            .ok_or(AdapterError::UnknownTool(name.to_string()))
    }
}
```

### 10. Shared Memory Context

```rust
/// Memory-mapped context for zero-copy sharing
pub struct DcpContext {
    /// Shared memory buffer
    shared: SharedArrayBuffer,
    /// Memory layout version
    version: u32,
}

/// Context memory layout
#[repr(C)]
pub struct ContextLayout {
    /// Magic + version (8 bytes)
    pub header: u64,
    /// Conversation ID (8 bytes)
    pub conversation_id: u64,
    /// Message count (8 bytes)
    pub message_count: u64,
    /// Tool states: 25 tools × 40 bytes = 1000 bytes
    pub tool_states: [ToolState; 25],
    // Dynamic content follows at offset 1024
}

#[repr(C)]
pub struct ToolState {
    /// Tool ID
    pub tool_id: u32,
    /// State flags
    pub flags: u32,
    /// Last invocation timestamp
    pub last_invoked: u64,
    /// State data (24 bytes)
    pub data: [u8; 24],
}

impl DcpContext {
    /// Zero-copy access to tool state
    #[inline(always)]
    pub fn get_tool_state(&self, tool_id: u16) -> Option<&ToolState> {
        let layout = self.as_layout();
        layout.tool_states.iter().find(|s| s.tool_id == tool_id as u32)
    }
    
    /// Atomic update with memory fence
    pub fn update_tool_state(&self, tool_id: u16, state: &ToolState) {
        let offset = self.tool_state_offset(tool_id);
        unsafe {
            std::ptr::copy_nonoverlapping(
                state as *const ToolState as *const u8,
                self.shared.as_mut_ptr().add(offset),
                std::mem::size_of::<ToolState>()
            );
        }
        std::sync::atomic::fence(Ordering::Release);
    }
}
```

## Data Models

### Tool Definition Schema

```rust
/// Compile-time tool schema
#[derive(DcpSchema)]
pub struct ToolSchema {
    /// Tool name (for MCP compatibility)
    pub name: &'static str,
    /// Tool ID (for DCP native)
    pub id: u16,
    /// Description
    pub description: &'static str,
    /// Input schema
    pub input: &'static InputSchema,
    /// Output schema  
    pub output: &'static OutputSchema,
}

/// Input parameter schema
pub struct InputSchema {
    /// Required fields bitmask
    pub required: u64,
    /// Field definitions
    pub fields: &'static [FieldDef],
}

/// Field definition
pub struct FieldDef {
    /// Field name
    pub name: &'static str,
    /// Field type
    pub field_type: ArgType,
    /// Offset in binary layout
    pub offset: u16,
    /// Size in bytes
    pub size: u16,
}
```

### Error Types

```rust
/// DCP error types
#[repr(u8)]
pub enum DCPError {
    /// Insufficient data for parsing
    InsufficientData = 1,
    /// Invalid magic number
    InvalidMagic = 2,
    /// Unknown message type
    UnknownMessageType = 3,
    /// Tool not found
    ToolNotFound = 4,
    /// Schema validation failed
    ValidationFailed = 5,
    /// Hash mismatch in delta sync
    HashMismatch = 6,
    /// Signature verification failed
    SignatureInvalid = 7,
    /// Nonce reused (replay attack)
    NonceReused = 8,
    /// Timestamp expired
    TimestampExpired = 9,
    /// Checksum mismatch
    ChecksumMismatch = 10,
    /// Backpressure - consumer too slow
    Backpressure = 11,
    /// Memory bounds violation
    OutOfBounds = 12,
}

/// Security-specific errors
#[repr(u8)]
pub enum SecurityError {
    InvalidSignature = 1,
    ExpiredTimestamp = 2,
    ReplayAttack = 3,
    InsufficientCapabilities = 4,
}
```



## Correctness Properties

*A property is a characteristic or behavior that should hold true across all valid executions of a system—essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.*

### Property 1: Binary Struct Round-Trip

*For any* valid DCP struct (BinaryMessageEnvelope, ToolInvocation, StreamChunk, SignedToolDef, SignedInvocation, HbtpHeader, CapabilityManifest, ContextLayout), serializing to bytes and deserializing back SHALL produce an equivalent struct.

**Validates: Requirements 1.1, 2.3, 5.3, 7.1, 7.3, 8.2, 9.2, 10.2, 3.4**

### Property 2: Message Parsing Correctness

*For any* valid BinaryMessageEnvelope with any combination of message type (Tool, Resource, Prompt, Response, Error, Stream) and flags (streaming, compressed, signed), parsing the envelope SHALL correctly extract all fields and the magic number SHALL be 0xDC01.

**Validates: Requirements 1.2, 1.3, 1.4**

### Property 3: DCP Message Size Advantage

*For any* tool invocation with arguments, the DCP binary encoding SHALL be at least 6x smaller than the equivalent JSON-RPC 2.0 encoding.

**Validates: Requirements 1.5**

### Property 4: Shared Memory Argument Integrity

*For any* arguments written to SharedArrayBuffer, reading those arguments from the server side SHALL return identical values, and out-of-bounds access SHALL return an error rather than panicking.

**Validates: Requirements 2.1, 2.2, 2.4, 2.5**

### Property 5: Schema Validation Correctness

*For any* schema with required fields and enum constraints, validation SHALL reject inputs missing required fields and inputs with out-of-range enum values, returning typed errors.

**Validates: Requirements 3.2, 3.3**

### Property 6: Tool Dispatch Correctness

*For any* valid tool_id in range [0, max_registered_id], the Binary_Trie_Router SHALL dispatch to the correct handler, and for any invalid tool_id, it SHALL return an error without panicking.

**Validates: Requirements 4.2, 4.3, 4.5**

### Property 7: Stream Ordering and Integrity

*For any* sequence of chunks written to a DCP_Stream, the consumer SHALL receive them in sequence order, backpressure SHALL be signaled when the buffer is full, and the Blake3 checksum SHALL detect any corruption.

**Validates: Requirements 5.1, 5.2, 5.4, 5.5**

### Property 8: XOR Delta Round-Trip

*For any* two states (previous and new), computing an XOR delta and applying it to the previous state SHALL produce the new state, and the delta size SHALL be smaller than the full state for sparse changes.

**Validates: Requirements 6.1, 6.2, 6.3, 6.4**

### Property 9: Ed25519 Signature Verification

*For any* SignedToolDef or SignedInvocation, a valid signature SHALL verify successfully, and any modification to the signed data SHALL cause verification to fail.

**Validates: Requirements 7.2**

### Property 10: Replay and Expiration Protection

*For any* SignedInvocation, reusing the same nonce SHALL be rejected as a replay attack, and timestamps older than the expiration window SHALL be rejected.

**Validates: Requirements 7.4, 7.5**

### Property 11: HBTP Checksum Integrity

*For any* HBTP message, the CRC32 checksum SHALL detect single-bit errors and common corruption patterns, triggering retransmission requests.

**Validates: Requirements 8.5**

### Property 12: Capability Intersection Correctness

*For any* two CapabilityManifests, the intersection SHALL contain exactly the capabilities present in both manifests (bitwise AND), and the operation SHALL complete in O(1) time relative to capability count.

**Validates: Requirements 9.3, 9.4**

### Property 13: Context Memory Thread Safety

*For any* concurrent read and write operations on DCP_Context, updates SHALL be atomic and visible across threads after memory fencing, without data races or corruption.

**Validates: Requirements 10.1, 10.3, 10.4, 10.5**

### Property 14: MCP Translation Round-Trip

*For any* valid MCP JSON-RPC request, translating to DCP, executing, and translating the response back to JSON-RPC SHALL preserve the semantic meaning of the request and response.

**Validates: Requirements 11.1, 11.3, 11.4**

### Property 15: Session State Preservation

*For any* client session with state, upgrading from MCP to DCP protocol SHALL preserve all session state without data loss.

**Validates: Requirements 12.2**

### Property 16: Schema Conversion Correctness

*For any* valid MCP tool schema, converting to DCP format and back SHALL produce an equivalent schema with all fields preserved.

**Validates: Requirements 12.4**

## Error Handling

### Error Categories

1. **Protocol Errors** - Invalid magic numbers, unknown message types, malformed headers
2. **Validation Errors** - Schema validation failures, missing required fields, invalid enum values
3. **Security Errors** - Invalid signatures, replay attacks, expired timestamps, insufficient capabilities
4. **Transport Errors** - Checksum failures, connection drops, timeout
5. **Resource Errors** - Out of memory, buffer overflow, backpressure

### Error Response Format

```rust
/// Binary error response
#[repr(C, packed)]
pub struct ErrorResponse {
    /// Error category (1 byte)
    pub category: u8,
    /// Error code within category (1 byte)
    pub code: u8,
    /// Additional context length (2 bytes)
    pub context_len: u16,
    // Context bytes follow (optional)
}
```

### Error Recovery Strategies

| Error Type | Recovery Strategy |
|------------|-------------------|
| Invalid Magic | Close connection, log attempt |
| Schema Validation | Return typed error, no retry |
| Signature Invalid | Reject request, log security event |
| Replay Attack | Reject request, increment counter |
| Checksum Failure | Request retransmission |
| Backpressure | Wait and retry with exponential backoff |
| Hash Mismatch | Request full state resync |

## Testing Strategy

### Dual Testing Approach

DCP requires both unit tests and property-based tests for comprehensive coverage:

- **Unit tests**: Verify specific examples, edge cases, error conditions, and integration points
- **Property tests**: Verify universal properties across all valid inputs using randomized testing

### Property-Based Testing Configuration

- **Framework**: `proptest` crate for Rust
- **Minimum iterations**: 100 per property test
- **Shrinking**: Enabled for minimal failing examples
- **Tag format**: `Feature: dcp-protocol, Property {number}: {property_text}`

### Test Categories

1. **Binary Format Tests**
   - Struct serialization/deserialization round-trips
   - Field offset and size verification
   - Endianness handling

2. **Protocol Tests**
   - Message parsing correctness
   - Flag handling
   - Message type dispatch

3. **Security Tests**
   - Ed25519 signature verification
   - Replay attack detection
   - Timestamp expiration

4. **Performance Tests**
   - Message size comparisons (DCP vs JSON-RPC)
   - Parsing latency benchmarks
   - Throughput measurements

5. **Compatibility Tests**
   - MCP translation round-trips
   - Protocol upgrade scenarios
   - Hybrid mode operation

### Test File Organization

```
tests/
├── binary/
│   ├── envelope_test.rs      # BME round-trip tests
│   ├── structs_test.rs       # All struct layout tests
│   └── size_test.rs          # Size comparison tests
├── protocol/
│   ├── dispatch_test.rs      # Router tests
│   ├── streaming_test.rs     # Stream tests
│   └── delta_test.rs         # XOR delta tests
├── security/
│   ├── signing_test.rs       # Ed25519 tests
│   └── replay_test.rs        # Replay protection tests
├── compat/
│   ├── mcp_adapter_test.rs   # MCP translation tests
│   └── migration_test.rs     # Upgrade tests
└── props/
    ├── binary_props.rs       # Property 1-3
    ├── memory_props.rs       # Property 4, 13
    ├── validation_props.rs   # Property 5-6
    ├── stream_props.rs       # Property 7-8
    ├── security_props.rs     # Property 9-11
    ├── capability_props.rs   # Property 12
    └── compat_props.rs       # Property 14-16
```
