# Implementation Plan: DCP (Development Context Protocol)

## Overview

This implementation plan creates a Rust project called `dcp` that implements the Binary Dawn Protocol to replace MCP. The implementation follows a bottom-up approach: core binary types → protocol layer → transport → dispatch → compatibility layer.

## Tasks

- [-] 1. Initialize Rust project and core binary types
  - [x] 1.1 Create new Rust project with Cargo workspace structure
    - Run `cargo new dcp --lib` in workspace root
    - Configure Cargo.toml with workspace members and dependencies
    - Add dependencies: `bytemuck`, `blake3`, `ed25519-dalek`, `proptest`
    - _Requirements: 1.1, 8.2_

  - [-] 1.2 Implement BinaryMessageEnvelope struct
    - Create `src/binary/envelope.rs` with 8-byte packed struct
    - Implement `from_bytes()` with O(1) pointer casting
    - Implement `as_bytes()` for zero-copy serialization
    - Add MessageType enum and Flags constants
    - _Requirements: 1.1, 1.2, 1.3, 1.4_

  - [ ] 1.3 Write property test for BinaryMessageEnvelope round-trip
    - **Property 1: Binary Struct Round-Trip (partial)**
    - **Validates: Requirements 1.1**

  - [ ] 1.4 Implement HbtpHeader struct
    - Create `src/binary/hbtp.rs` with 20-byte packed struct
    - Include magic, version, msg_type, flags, stream_id, length, checksum
    - Implement CRC32 checksum calculation and verification
    - _Requirements: 8.2_

  - [ ] 1.5 Write property test for HbtpHeader round-trip and checksum
    - **Property 1: Binary Struct Round-Trip (partial)**
    - **Property 11: HBTP Checksum Integrity**
    - **Validates: Requirements 8.2, 8.5**

- [ ] 2. Implement tool invocation and schema types
  - [ ] 2.1 Implement ToolInvocation struct
    - Create `src/binary/invocation.rs` with tool_id, arg_layout, args_offset, args_len
    - Implement ArgType enum for argument type encoding
    - Add argument layout bitfield encoding/decoding
    - _Requirements: 2.3_

  - [ ] 2.2 Implement StreamChunk struct
    - Create `src/binary/stream.rs` with sequence, flags, len
    - Add chunk flag constants (FIRST, CONTINUE, LAST, ERROR)
    - _Requirements: 5.3_

  - [ ] 2.3 Implement SignedToolDef and SignedInvocation structs
    - Create `src/binary/signed.rs` with Ed25519 signature fields
    - Include tool_id, schema_hash, capabilities, signature, public_key
    - Add nonce and timestamp for replay protection
    - _Requirements: 7.1, 7.3_

  - [ ] 2.4 Write property test for all binary struct round-trips
    - **Property 1: Binary Struct Round-Trip (complete)**
    - **Validates: Requirements 1.1, 2.3, 5.3, 7.1, 7.3, 8.2**

- [ ] 3. Checkpoint - Core binary types complete
  - Ensure all tests pass, ask the user if questions arise.

- [ ] 4. Implement protocol layer
  - [ ] 4.1 Implement DCPError enum
    - Create `src/error.rs` with all error variants
    - Add SecurityError enum for security-specific errors
    - Implement ErrorResponse binary format
    - _Requirements: 3.5, 4.5_

  - [ ] 4.2 Implement message parsing and validation
    - Create `src/protocol/parser.rs` for envelope parsing
    - Add message type dispatch logic
    - Implement flag extraction helpers
    - _Requirements: 1.2, 1.3, 1.4_

  - [ ] 4.3 Write property test for message parsing correctness
    - **Property 2: Message Parsing Correctness**
    - **Validates: Requirements 1.2, 1.3, 1.4**

  - [ ] 4.4 Implement schema validation
    - Create `src/protocol/schema.rs` with ToolSchema, InputSchema, FieldDef
    - Add bitmask-based required field validation
    - Add range-based enum validation
    - _Requirements: 3.2, 3.3_

  - [ ] 4.5 Write property test for schema validation
    - **Property 5: Schema Validation Correctness**
    - **Validates: Requirements 3.2, 3.3**

- [ ] 5. Implement Binary Trie Router
  - [ ] 5.1 Implement BinaryTrieRouter struct
    - Create `src/dispatch/router.rs` with handler array
    - Add name_to_id HashMap for MCP compatibility
    - Implement O(1) dispatch by tool_id
    - _Requirements: 4.2, 4.3, 4.4_

  - [ ] 5.2 Implement ToolHandler trait
    - Create `src/dispatch/handler.rs` with execute() and schema() methods
    - Add SharedArgs type for zero-copy argument access
    - Implement ToolResult type for responses
    - _Requirements: 2.2, 2.4_

  - [ ] 5.3 Write property test for tool dispatch correctness
    - **Property 6: Tool Dispatch Correctness**
    - **Validates: Requirements 4.2, 4.3, 4.5**

- [ ] 6. Checkpoint - Protocol and dispatch complete
  - Ensure all tests pass, ask the user if questions arise.

- [ ] 7. Implement streaming and state sync
  - [ ] 7.1 Implement StreamRingBuffer
    - Create `src/stream/ring_buffer.rs` with lock-free ring buffer
    - Add AtomicU64 for write_pos and read_pos
    - Implement push/pop with backpressure signaling
    - _Requirements: 5.1, 5.2_

  - [ ] 7.2 Implement DcpStream with Blake3 checksum
    - Create `src/stream/dcp_stream.rs` wrapping ring buffer
    - Add running Blake3 hasher for integrity
    - Implement chunk sequencing and retransmission requests
    - _Requirements: 5.4, 5.5_

  - [ ] 7.3 Write property test for stream ordering and integrity
    - **Property 7: Stream Ordering and Integrity**
    - **Validates: Requirements 5.1, 5.2, 5.4, 5.5**

  - [ ] 7.4 Implement XorDelta for state sync
    - Create `src/sync/delta.rs` with XOR computation
    - Add run-length encoding for sparse changes
    - Implement delta application with hash verification
    - _Requirements: 6.1, 6.2, 6.3, 6.4_

  - [ ] 7.5 Write property test for XOR delta round-trip
    - **Property 8: XOR Delta Round-Trip**
    - **Validates: Requirements 6.1, 6.2, 6.3, 6.4**

- [ ] 8. Implement security layer
  - [ ] 8.1 Implement Ed25519 signing and verification
    - Create `src/security/signing.rs` using ed25519-dalek
    - Add sign() and verify() for SignedToolDef
    - Add sign() and verify() for SignedInvocation
    - _Requirements: 7.2_

  - [ ] 8.2 Write property test for signature verification
    - **Property 9: Ed25519 Signature Verification**
    - **Validates: Requirements 7.2**

  - [ ] 8.3 Implement replay protection
    - Create `src/security/replay.rs` with nonce tracking
    - Add timestamp expiration checking
    - Implement NonceStore with LRU eviction
    - _Requirements: 7.4, 7.5_

  - [ ] 8.4 Write property test for replay and expiration protection
    - **Property 10: Replay and Expiration Protection**
    - **Validates: Requirements 7.4, 7.5**

- [ ] 9. Checkpoint - Streaming and security complete
  - Ensure all tests pass, ask the user if questions arise.

- [ ] 10. Implement capability manifest
  - [ ] 10.1 Implement CapabilityManifest struct
    - Create `src/capability/manifest.rs` with bitset fields
    - Add tools, resources, prompts bitsets (u64 arrays)
    - Implement Ed25519 signing for manifest
    - _Requirements: 9.2, 9.5_

  - [ ] 10.2 Implement capability intersection
    - Add intersect() method using bitwise AND
    - Implement has_tool(), has_resource(), has_prompt() helpers
    - _Requirements: 9.3, 9.4_

  - [ ] 10.3 Write property test for capability intersection
    - **Property 12: Capability Intersection Correctness**
    - **Validates: Requirements 9.3, 9.4**

- [ ] 11. Implement shared memory context
  - [ ] 11.1 Implement DcpContext with SharedArrayBuffer
    - Create `src/context/mod.rs` with shared memory wrapper
    - Define ContextLayout with header, conversation_id, message_count, tool_states
    - Implement get_tool_state() with pointer arithmetic
    - _Requirements: 10.1, 10.2, 10.3_

  - [ ] 11.2 Implement atomic updates and memory fencing
    - Add update_tool_state() with atomic operations
    - Implement memory fencing for cross-thread visibility
    - Add ToolState struct with tool_id, flags, last_invoked, data
    - _Requirements: 10.4, 10.5_

  - [ ] 11.3 Write property test for context memory thread safety
    - **Property 13: Context Memory Thread Safety**
    - **Validates: Requirements 10.1, 10.3, 10.4, 10.5**

- [ ] 12. Checkpoint - Core DCP implementation complete
  - Ensure all tests pass, ask the user if questions arise.

- [ ] 13. Implement MCP compatibility layer
  - [ ] 13.1 Implement JSON-RPC parser
    - Create `src/compat/json_rpc.rs` with JsonRpcRequest/Response types
    - Add parse() for JSON-RPC 2.0 messages
    - Implement format_response() for JSON-RPC output
    - _Requirements: 11.1_

  - [ ] 13.2 Implement McpAdapter
    - Create `src/compat/adapter.rs` with DCP server reference
    - Add tool name to ID resolution cache
    - Implement handle_mcp_request() for translation
    - _Requirements: 11.1, 11.3, 11.4_

  - [ ] 13.3 Write property test for MCP translation round-trip
    - **Property 14: MCP Translation Round-Trip**
    - **Validates: Requirements 11.1, 11.3, 11.4**

  - [ ] 13.4 Implement MCP capability negotiation
    - Add initialize() handler for MCP protocol
    - Implement capability response formatting
    - _Requirements: 11.2_

- [ ] 14. Implement transport adapters
  - [ ] 14.1 Implement stdio transport for MCP
    - Create `src/compat/stdio.rs` with stdin/stdout handling
    - Add line-based JSON-RPC message framing
    - _Requirements: 11.5_

  - [ ] 14.2 Implement SSE transport for MCP
    - Create `src/compat/sse.rs` with HTTP SSE handling
    - Add event stream formatting
    - _Requirements: 11.5_

- [ ] 15. Implement DCP server
  - [ ] 15.1 Implement DcpServer struct
    - Create `src/server/mod.rs` with router, context, and config
    - Add invoke() method for tool execution
    - Implement connection handling for both MCP and DCP
    - _Requirements: 12.1_

  - [ ] 15.2 Implement session state management
    - Add session storage with protocol version tracking
    - Implement protocol upgrade from MCP to DCP
    - Add state preservation during upgrade
    - _Requirements: 12.2, 12.5_

  - [ ] 15.3 Write property test for session state preservation
    - **Property 15: Session State Preservation**
    - **Validates: Requirements 12.2**

  - [ ] 15.4 Implement metrics collection
    - Add performance metrics for MCP vs DCP comparison
    - Track message counts, latencies, sizes by protocol
    - _Requirements: 12.3_

- [ ] 16. Implement CLI tools
  - [ ] 16.1 Implement dcp CLI binary
    - Create `src/bin/dcp.rs` with clap argument parsing
    - Add `serve` command to start DCP server
    - Add `convert` command for MCP schema conversion
    - _Requirements: 12.4_

  - [ ] 16.2 Implement MCP to DCP schema converter
    - Create `src/cli/convert.rs` for schema translation
    - Parse MCP JSON schemas and output DCP binary schemas
    - _Requirements: 12.4_

  - [ ] 16.3 Write property test for schema conversion
    - **Property 16: Schema Conversion Correctness**
    - **Validates: Requirements 12.4**

- [ ] 17. Implement message size comparison
  - [ ] 17.1 Implement JSON-RPC encoder for comparison
    - Create `src/bench/json_rpc.rs` with JSON encoding
    - Add size measurement utilities
    - _Requirements: 1.5_

  - [ ] 17.2 Write property test for message size advantage
    - **Property 3: DCP Message Size Advantage**
    - **Validates: Requirements 1.5**

- [ ] 18. Implement shared memory argument passing
  - [ ] 18.1 Implement SharedArgs type
    - Create `src/memory/shared_args.rs` with bounds-checked access
    - Add read_str_at(), read_i32_at(), read_bytes_at() methods
    - Implement bounds validation before access
    - _Requirements: 2.1, 2.2, 2.4, 2.5_

  - [ ] 18.2 Write property test for shared memory argument integrity
    - **Property 4: Shared Memory Argument Integrity**
    - **Validates: Requirements 2.1, 2.2, 2.4, 2.5**

- [ ] 19. Final checkpoint - Full DCP implementation complete
  - Ensure all tests pass, ask the user if questions arise.
  - Run `cargo test --workspace` to verify all 16 properties pass
  - Run `cargo clippy --workspace` to ensure code quality
  - Run `cargo fmt --all` to ensure consistent formatting

## Notes

- All property-based tests are required for comprehensive correctness validation
- Each task references specific requirements for traceability
- Checkpoints ensure incremental validation
- Property tests validate universal correctness properties using `proptest` with 100+ iterations
- The implementation follows bottom-up order: binary types → protocol → transport → dispatch → compatibility
