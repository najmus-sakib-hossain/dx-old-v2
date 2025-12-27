# Design Document: DCP Production Readiness

## Overview

This design transforms DCP from a prototype binary protocol into a production-ready MCP replacement. The architecture builds on DCP's existing binary message envelope (BME) and dispatch system while adding the critical missing pieces: actual network transport, complete MCP method coverage, client SDKs, and proven performance.

The design follows a layered architecture:
1. **Transport Layer** - TCP, stdio, SSE with platform-native I/O
2. **Framing Layer** - Length-prefixed message boundaries
3. **Protocol Layer** - Complete MCP method support via expanded adapter
4. **SDK Layer** - Python and TypeScript client libraries
5. **Observability Layer** - Metrics, tracing, and structured logging

```
┌─────────────────────────────────────────────────────────────────────────┐
│                    DCP Production Architecture                           │
├─────────────────────────────────────────────────────────────────────────┤
│                                                                          │
│  ┌──────────────┐    ┌──────────────┐    ┌──────────────────────────┐   │
│  │ Python SDK   │    │   TS SDK     │    │     Browser Client       │   │
│  │  (asyncio)   │    │  (Node.js)   │    │     (SSE + fetch)        │   │
│  └──────┬───────┘    └──────┬───────┘    └────────────┬─────────────┘   │
│         │                   │                         │                  │
│         ▼                   ▼                         ▼                  │
│  ┌──────────────────────────────────────────────────────────────────┐   │
│  │                    Transport Layer                                │   │
│  │         TCP | Unix Socket | stdio | SSE/HTTP                      │   │
│  └──────────────────────────────────────────────────────────────────┘   │
│                                    │                                     │
│                                    ▼                                     │
│  ┌──────────────────────────────────────────────────────────────────┐   │
│  │                    Framing Layer                                  │   │
│  │    ┌────────────┬──────────────────────────────────────────┐     │   │
│  │    │ Length (4B)│              Payload                      │     │   │
│  │    └────────────┴──────────────────────────────────────────┘     │   │
│  └──────────────────────────────────────────────────────────────────┘   │
│                                    │                                     │
│                                    ▼                                     │
│  ┌──────────────────────────────────────────────────────────────────┐   │
│  │                Protocol Negotiation                               │   │
│  │         MCP JSON-RPC ←→ DCP Binary (auto-detect)                  │   │
│  └──────────────────────────────────────────────────────────────────┘   │
│                                    │                                     │
│                                    ▼                                     │
│  ┌──────────────────────────────────────────────────────────────────┐   │
│  │                Complete MCP Adapter                               │   │
│  │    initialize | tools/* | resources/* | prompts/* | sampling/*   │   │
│  └──────────────────────────────────────────────────────────────────┘   │
│                                    │                                     │
│                                    ▼                                     │
│  ┌──────────────────────────────────────────────────────────────────┐   │
│  │                Handler Registry                                   │   │
│  │    Tool Handlers | Resource Handlers | Prompt Templates           │   │
│  └──────────────────────────────────────────────────────────────────┘   │
│                                                                          │
└─────────────────────────────────────────────────────────────────────────┘
```


## Components and Interfaces

### 1. TCP Transport

The TCP transport provides the primary network interface for DCP servers.

```rust
/// TCP listener configuration
pub struct TcpConfig {
    /// Bind address (e.g., "0.0.0.0:9000")
    pub bind_addr: SocketAddr,
    /// Maximum concurrent connections
    pub max_connections: usize,
    /// Connection timeout in seconds
    pub connection_timeout_secs: u64,
    /// Read buffer size
    pub read_buffer_size: usize,
    /// Enable TCP_NODELAY
    pub nodelay: bool,
    /// TLS configuration (optional)
    pub tls: Option<TlsConfig>,
}

/// TLS configuration
pub struct TlsConfig {
    /// Path to certificate file
    pub cert_path: PathBuf,
    /// Path to private key file
    pub key_path: PathBuf,
    /// Minimum TLS version (default: 1.2)
    pub min_version: TlsVersion,
}

/// TCP server implementation
pub struct TcpServer {
    config: TcpConfig,
    listener: TcpListener,
    connections: Arc<RwLock<HashMap<u64, Connection>>>,
    connection_counter: AtomicU64,
}

impl TcpServer {
    /// Start accepting connections
    pub async fn run(&self, handler: impl ConnectionHandler) -> io::Result<()>;
    
    /// Graceful shutdown - stop accepting, drain existing
    pub async fn shutdown(&self, timeout: Duration) -> io::Result<()>;
}

/// Connection state
pub struct Connection {
    pub id: u64,
    pub peer_addr: SocketAddr,
    pub protocol: ProtocolMode,
    pub created_at: Instant,
    pub bytes_read: AtomicU64,
    pub bytes_written: AtomicU64,
}

/// Protocol mode after negotiation
pub enum ProtocolMode {
    /// MCP JSON-RPC over newline-delimited JSON
    McpJson,
    /// DCP binary protocol
    DcpBinary,
}
```

### 2. Message Framing

Length-prefixed framing for reliable message boundaries over TCP streams.

```rust
/// Frame header - 5 bytes
#[repr(C, packed)]
pub struct FrameHeader {
    /// Protocol version (1 byte)
    pub version: u8,
    /// Payload length in bytes (4 bytes, big-endian)
    pub length: u32,
}

/// Maximum message size (16MB)
pub const MAX_MESSAGE_SIZE: u32 = 16 * 1024 * 1024;

/// Frame codec for encoding/decoding messages
pub struct FrameCodec {
    /// Read buffer for partial frames
    read_buffer: BytesMut,
    /// Maximum allowed message size
    max_size: u32,
}

impl FrameCodec {
    /// Decode a frame from the buffer
    /// Returns None if incomplete, Some(bytes) if complete
    pub fn decode(&mut self, src: &mut BytesMut) -> Result<Option<Bytes>, FrameError>;
    
    /// Encode a message into a frame
    pub fn encode(&mut self, msg: &[u8], dst: &mut BytesMut) -> Result<(), FrameError>;
}

/// Frame errors
#[derive(Debug, thiserror::Error)]
pub enum FrameError {
    #[error("message too large: {0} bytes (max: {1})")]
    MessageTooLarge(u32, u32),
    #[error("invalid protocol version: {0}")]
    InvalidVersion(u8),
    #[error("incomplete frame")]
    Incomplete,
}
```


### 3. Complete MCP Adapter

Expanded adapter supporting all MCP protocol methods.

```rust
/// Complete MCP method handler
pub struct CompleteMcpAdapter {
    /// Tool registry
    tools: Arc<ToolRegistry>,
    /// Resource registry
    resources: Arc<ResourceRegistry>,
    /// Prompt registry
    prompts: Arc<PromptRegistry>,
    /// Server capabilities
    capabilities: ServerCapabilities,
}

/// All MCP methods
impl CompleteMcpAdapter {
    // Lifecycle
    pub async fn handle_initialize(&self, params: InitializeParams) -> InitializeResult;
    pub async fn handle_initialized(&self) -> ();
    
    // Tools
    pub async fn handle_tools_list(&self) -> ToolsListResult;
    pub async fn handle_tools_call(&self, params: ToolCallParams) -> ToolCallResult;
    
    // Resources
    pub async fn handle_resources_list(&self) -> ResourcesListResult;
    pub async fn handle_resources_read(&self, params: ResourceReadParams) -> ResourceReadResult;
    pub async fn handle_resources_subscribe(&self, params: SubscribeParams) -> ();
    pub async fn handle_resources_unsubscribe(&self, params: UnsubscribeParams) -> ();
    
    // Prompts
    pub async fn handle_prompts_list(&self) -> PromptsListResult;
    pub async fn handle_prompts_get(&self, params: PromptGetParams) -> PromptGetResult;
    
    // Logging
    pub async fn handle_logging_set_level(&self, params: LogLevelParams) -> ();
    
    // Sampling (client → server)
    pub async fn handle_sampling_create_message(&self, params: SamplingParams) -> SamplingResult;
    
    // Completion
    pub async fn handle_completion_complete(&self, params: CompletionParams) -> CompletionResult;
    
    // Dispatch any method
    pub async fn dispatch(&self, method: &str, params: Value) -> Result<Value, McpError>;
}

/// MCP error codes (JSON-RPC 2.0 compatible)
pub struct McpError {
    pub code: i32,
    pub message: String,
    pub data: Option<Value>,
}

impl McpError {
    pub fn parse_error() -> Self { Self { code: -32700, message: "Parse error".into(), data: None } }
    pub fn invalid_request() -> Self { Self { code: -32600, message: "Invalid Request".into(), data: None } }
    pub fn method_not_found() -> Self { Self { code: -32601, message: "Method not found".into(), data: None } }
    pub fn invalid_params() -> Self { Self { code: -32602, message: "Invalid params".into(), data: None } }
    pub fn internal_error() -> Self { Self { code: -32603, message: "Internal error".into(), data: None } }
}
```

### 4. Resource Handler System

```rust
/// Resource handler trait
pub trait ResourceHandler: Send + Sync {
    /// Get resource URI template
    fn uri_template(&self) -> &str;
    
    /// List available resources
    async fn list(&self, cursor: Option<&str>) -> Result<ResourceList, ResourceError>;
    
    /// Read a specific resource
    async fn read(&self, uri: &str) -> Result<ResourceContent, ResourceError>;
    
    /// Check if resource supports subscriptions
    fn supports_subscribe(&self) -> bool { false }
}

/// Resource registry
pub struct ResourceRegistry {
    handlers: Vec<Box<dyn ResourceHandler>>,
    subscriptions: RwLock<HashMap<String, Vec<SubscriptionId>>>,
}

impl ResourceRegistry {
    /// Register a resource handler
    pub fn register(&mut self, handler: impl ResourceHandler + 'static);
    
    /// Match URI to handler
    pub fn match_uri(&self, uri: &str) -> Option<&dyn ResourceHandler>;
    
    /// Subscribe to resource changes
    pub fn subscribe(&self, uri: &str, callback: SubscriptionCallback) -> SubscriptionId;
    
    /// Notify subscribers of change
    pub async fn notify_change(&self, uri: &str);
}

/// Resource content types
pub enum ResourceContent {
    Text { uri: String, mime_type: String, text: String },
    Binary { uri: String, mime_type: String, blob: Vec<u8> },
}

/// Paginated resource list
pub struct ResourceList {
    pub resources: Vec<ResourceInfo>,
    pub next_cursor: Option<String>,
}
```


### 5. Prompt Template System

```rust
/// Prompt template definition
pub struct PromptTemplate {
    /// Unique prompt name
    pub name: String,
    /// Human-readable description
    pub description: String,
    /// Template arguments
    pub arguments: Vec<PromptArgument>,
    /// Template content (with {{arg}} placeholders)
    pub template: String,
}

/// Prompt argument definition
pub struct PromptArgument {
    pub name: String,
    pub description: String,
    pub required: bool,
}

/// Prompt registry
pub struct PromptRegistry {
    prompts: HashMap<String, PromptTemplate>,
}

impl PromptRegistry {
    /// Register a prompt template
    pub fn register(&mut self, template: PromptTemplate);
    
    /// List all prompts
    pub fn list(&self) -> Vec<PromptInfo>;
    
    /// Get and render a prompt with arguments
    pub fn get(&self, name: &str, args: &HashMap<String, String>) -> Result<PromptResult, PromptError>;
}

/// Prompt errors
#[derive(Debug, thiserror::Error)]
pub enum PromptError {
    #[error("prompt not found: {0}")]
    NotFound(String),
    #[error("missing required argument: {0}")]
    MissingArgument(String),
    #[error("invalid argument type for {0}")]
    InvalidArgument(String),
}
```

### 6. Stdio Transport

```rust
/// Stdio transport for CLI tool integration
pub struct StdioTransport {
    stdin: BufReader<Stdin>,
    stdout: BufWriter<Stdout>,
    stderr: Option<BufWriter<Stderr>>,
}

impl StdioTransport {
    /// Create stdio transport
    pub fn new() -> Self;
    
    /// Read next message (newline-delimited JSON)
    pub async fn read_message(&mut self) -> io::Result<Option<String>>;
    
    /// Write response message
    pub async fn write_message(&mut self, msg: &str) -> io::Result<()>;
    
    /// Write diagnostic to stderr
    pub fn log(&mut self, level: LogLevel, msg: &str);
    
    /// Run message loop
    pub async fn run(&mut self, handler: impl MessageHandler) -> io::Result<()>;
}

/// CLI argument parsing
#[derive(clap::Parser)]
pub struct CliArgs {
    /// Run in stdio mode for MCP compatibility
    #[arg(long)]
    pub stdio: bool,
    
    /// TCP bind address
    #[arg(long, default_value = "127.0.0.1:9000")]
    pub bind: SocketAddr,
    
    /// Log level
    #[arg(long, default_value = "info")]
    pub log_level: LogLevel,
}
```

### 7. SSE Transport

```rust
/// Server-Sent Events transport for web clients
pub struct SseTransport {
    /// Active SSE connections
    connections: Arc<RwLock<HashMap<String, SseConnection>>>,
    /// Event buffer for reconnection
    event_buffer: Arc<RwLock<VecDeque<BufferedEvent>>>,
    /// Buffer size limit
    buffer_limit: usize,
}

/// SSE connection state
pub struct SseConnection {
    pub id: String,
    pub last_event_id: Option<String>,
    pub sender: mpsc::Sender<SseEvent>,
}

/// SSE event
pub struct SseEvent {
    pub id: Option<String>,
    pub event: Option<String>,
    pub data: String,
}

impl SseTransport {
    /// Handle new SSE connection (GET /events)
    pub async fn handle_connect(&self, last_event_id: Option<String>) -> impl Stream<Item = SseEvent>;
    
    /// Handle client message (POST /message)
    pub async fn handle_message(&self, connection_id: &str, body: String) -> Result<String, SseError>;
    
    /// Broadcast event to all connections
    pub async fn broadcast(&self, event: SseEvent);
    
    /// Send event to specific connection
    pub async fn send(&self, connection_id: &str, event: SseEvent) -> Result<(), SseError>;
}
```


### 8. Python Client SDK

```python
# dcp_client/client.py
from typing import Optional, Dict, Any, List
import asyncio
import json

class DcpClient:
    """DCP client with async/await support."""
    
    def __init__(self, transport: Transport):
        self.transport = transport
        self._request_id = 0
        self._pending: Dict[int, asyncio.Future] = {}
    
    @classmethod
    async def connect_tcp(cls, host: str, port: int) -> "DcpClient":
        """Connect via TCP."""
        transport = await TcpTransport.connect(host, port)
        return cls(transport)
    
    @classmethod
    async def connect_stdio(cls, command: List[str]) -> "DcpClient":
        """Connect via stdio to subprocess."""
        transport = await StdioTransport.spawn(command)
        return cls(transport)
    
    @classmethod
    async def connect_sse(cls, url: str) -> "DcpClient":
        """Connect via SSE (for browser compatibility)."""
        transport = await SseTransport.connect(url)
        return cls(transport)
    
    async def initialize(self) -> Dict[str, Any]:
        """Initialize connection and negotiate capabilities."""
        return await self._request("initialize", {
            "protocolVersion": "2024-11-05",
            "capabilities": {},
            "clientInfo": {"name": "dcp-python", "version": "0.1.0"}
        })
    
    # Tools
    async def list_tools(self) -> List[Dict[str, Any]]:
        """List available tools."""
        result = await self._request("tools/list", {})
        return result.get("tools", [])
    
    async def call_tool(self, name: str, arguments: Dict[str, Any]) -> Dict[str, Any]:
        """Call a tool by name."""
        return await self._request("tools/call", {"name": name, "arguments": arguments})
    
    # Resources
    async def list_resources(self, cursor: Optional[str] = None) -> Dict[str, Any]:
        """List available resources."""
        params = {"cursor": cursor} if cursor else {}
        return await self._request("resources/list", params)
    
    async def read_resource(self, uri: str) -> Dict[str, Any]:
        """Read a resource by URI."""
        return await self._request("resources/read", {"uri": uri})
    
    async def subscribe_resource(self, uri: str) -> None:
        """Subscribe to resource changes."""
        await self._request("resources/subscribe", {"uri": uri})
    
    # Prompts
    async def list_prompts(self) -> List[Dict[str, Any]]:
        """List available prompts."""
        result = await self._request("prompts/list", {})
        return result.get("prompts", [])
    
    async def get_prompt(self, name: str, arguments: Dict[str, str]) -> Dict[str, Any]:
        """Get a prompt with arguments."""
        return await self._request("prompts/get", {"name": name, "arguments": arguments})
    
    async def close(self) -> None:
        """Close the connection."""
        await self.transport.close()
    
    async def _request(self, method: str, params: Dict[str, Any]) -> Dict[str, Any]:
        """Send JSON-RPC request and wait for response."""
        self._request_id += 1
        request = {
            "jsonrpc": "2.0",
            "id": self._request_id,
            "method": method,
            "params": params
        }
        future = asyncio.get_event_loop().create_future()
        self._pending[self._request_id] = future
        await self.transport.send(json.dumps(request))
        return await future
```


### 9. TypeScript Client SDK

```typescript
// dcp-client/src/client.ts
export interface DcpClientOptions {
  transport: Transport;
  timeout?: number;
}

export class DcpClient {
  private transport: Transport;
  private requestId = 0;
  private pending = new Map<number, { resolve: Function; reject: Function }>();
  
  constructor(options: DcpClientOptions) {
    this.transport = options.transport;
    this.transport.onMessage(this.handleMessage.bind(this));
  }
  
  static async connectTcp(host: string, port: number): Promise<DcpClient> {
    const transport = await TcpTransport.connect(host, port);
    return new DcpClient({ transport });
  }
  
  static async connectStdio(command: string[]): Promise<DcpClient> {
    const transport = await StdioTransport.spawn(command);
    return new DcpClient({ transport });
  }
  
  static async connectSse(url: string): Promise<DcpClient> {
    const transport = await SseTransport.connect(url);
    return new DcpClient({ transport });
  }
  
  async initialize(): Promise<InitializeResult> {
    return this.request('initialize', {
      protocolVersion: '2024-11-05',
      capabilities: {},
      clientInfo: { name: 'dcp-typescript', version: '0.1.0' }
    });
  }
  
  // Tools
  async listTools(): Promise<Tool[]> {
    const result = await this.request<ToolsListResult>('tools/list', {});
    return result.tools;
  }
  
  async callTool(name: string, args: Record<string, unknown>): Promise<ToolResult> {
    return this.request('tools/call', { name, arguments: args });
  }
  
  // Resources
  async listResources(cursor?: string): Promise<ResourcesListResult> {
    return this.request('resources/list', cursor ? { cursor } : {});
  }
  
  async readResource(uri: string): Promise<ResourceContent> {
    return this.request('resources/read', { uri });
  }
  
  async subscribeResource(uri: string): Promise<void> {
    await this.request('resources/subscribe', { uri });
  }
  
  // Prompts
  async listPrompts(): Promise<Prompt[]> {
    const result = await this.request<PromptsListResult>('prompts/list', {});
    return result.prompts;
  }
  
  async getPrompt(name: string, args: Record<string, string>): Promise<PromptResult> {
    return this.request('prompts/get', { name, arguments: args });
  }
  
  async close(): Promise<void> {
    await this.transport.close();
  }
  
  private async request<T>(method: string, params: unknown): Promise<T> {
    const id = ++this.requestId;
    const request = { jsonrpc: '2.0', id, method, params };
    
    return new Promise((resolve, reject) => {
      this.pending.set(id, { resolve, reject });
      this.transport.send(JSON.stringify(request));
    });
  }
  
  private handleMessage(data: string): void {
    const response = JSON.parse(data);
    const pending = this.pending.get(response.id);
    if (pending) {
      this.pending.delete(response.id);
      if (response.error) {
        pending.reject(new McpError(response.error));
      } else {
        pending.resolve(response.result);
      }
    }
  }
}
```


### 10. Platform-Native Reactor

```rust
/// Platform-agnostic reactor trait
pub trait Reactor: Send + Sync + 'static {
    /// Poll for I/O events
    fn poll(&self, timeout: Option<Duration>) -> io::Result<Vec<Event>>;
    
    /// Register interest in a file descriptor
    fn register(&self, fd: RawFd, interest: Interest) -> io::Result<Token>;
    
    /// Deregister a file descriptor
    fn deregister(&self, token: Token) -> io::Result<()>;
    
    /// Submit async read
    fn submit_read(&self, fd: RawFd, buf: &mut [u8]) -> io::Result<Completion>;
    
    /// Submit async write
    fn submit_write(&self, fd: RawFd, buf: &[u8]) -> io::Result<Completion>;
}

/// Linux io_uring reactor
#[cfg(target_os = "linux")]
pub struct IoUringReactor {
    ring: io_uring::IoUring,
    completions: VecDeque<Completion>,
}

#[cfg(target_os = "linux")]
impl IoUringReactor {
    pub fn new(entries: u32) -> io::Result<Self> {
        let ring = io_uring::IoUring::new(entries)?;
        Ok(Self { ring, completions: VecDeque::new() })
    }
}

/// macOS kqueue reactor
#[cfg(target_os = "macos")]
pub struct KqueueReactor {
    kq: RawFd,
    events: Vec<kevent>,
}

/// Windows IOCP reactor
#[cfg(target_os = "windows")]
pub struct IocpReactor {
    port: HANDLE,
    completions: Vec<OVERLAPPED_ENTRY>,
}

/// Fallback epoll reactor (Linux without io_uring)
#[cfg(target_os = "linux")]
pub struct EpollReactor {
    epfd: RawFd,
    events: Vec<epoll_event>,
}

/// Create platform-appropriate reactor
pub fn create_reactor() -> Box<dyn Reactor> {
    #[cfg(target_os = "linux")]
    {
        // Try io_uring first, fall back to epoll
        IoUringReactor::new(256)
            .map(|r| Box::new(r) as Box<dyn Reactor>)
            .unwrap_or_else(|_| Box::new(EpollReactor::new().unwrap()))
    }
    #[cfg(target_os = "macos")]
    {
        Box::new(KqueueReactor::new().unwrap())
    }
    #[cfg(target_os = "windows")]
    {
        Box::new(IocpReactor::new().unwrap())
    }
}
```

### 11. Connection Multiplexing

```rust
/// Multiplexed connection supporting concurrent streams
pub struct MultiplexedConnection {
    /// Underlying transport
    transport: Box<dyn Transport>,
    /// Active streams
    streams: RwLock<HashMap<u16, StreamState>>,
    /// Stream ID counter
    next_stream_id: AtomicU16,
}

/// Stream header for multiplexing
#[repr(C, packed)]
pub struct StreamHeader {
    /// Stream ID (0 = control, 1-65535 = data streams)
    pub stream_id: u16,
    /// Flags: FIN=1, RST=2, ACK=4
    pub flags: u8,
    /// Reserved
    pub reserved: u8,
    /// Payload length
    pub length: u32,
}

/// Stream state
pub struct StreamState {
    pub id: u16,
    pub state: StreamStatus,
    pub send_buffer: VecDeque<Bytes>,
    pub recv_buffer: VecDeque<Bytes>,
    pub window_size: u32,
}

pub enum StreamStatus {
    Open,
    HalfClosedLocal,
    HalfClosedRemote,
    Closed,
}

impl MultiplexedConnection {
    /// Open a new stream
    pub fn open_stream(&self) -> Result<u16, MultiplexError>;
    
    /// Send data on a stream
    pub async fn send(&self, stream_id: u16, data: Bytes) -> Result<(), MultiplexError>;
    
    /// Receive data from a stream
    pub async fn recv(&self, stream_id: u16) -> Result<Bytes, MultiplexError>;
    
    /// Close a stream
    pub fn close_stream(&self, stream_id: u16) -> Result<(), MultiplexError>;
}
```


### 12. Graceful Shutdown

```rust
/// Shutdown coordinator
pub struct ShutdownCoordinator {
    /// Shutdown signal
    shutdown: Arc<AtomicBool>,
    /// In-flight request counter
    in_flight: Arc<AtomicU64>,
    /// Shutdown notify channel
    notify: broadcast::Sender<()>,
}

impl ShutdownCoordinator {
    /// Signal shutdown
    pub fn shutdown(&self) {
        self.shutdown.store(true, Ordering::SeqCst);
        let _ = self.notify.send(());
    }
    
    /// Check if shutdown requested
    pub fn is_shutdown(&self) -> bool {
        self.shutdown.load(Ordering::SeqCst)
    }
    
    /// Wait for all in-flight requests with timeout
    pub async fn wait_drain(&self, timeout: Duration) -> bool {
        let deadline = Instant::now() + timeout;
        while self.in_flight.load(Ordering::Acquire) > 0 {
            if Instant::now() > deadline {
                return false;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        true
    }
    
    /// Track request start
    pub fn request_start(&self) -> RequestGuard {
        self.in_flight.fetch_add(1, Ordering::AcqRel);
        RequestGuard { counter: Arc::clone(&self.in_flight) }
    }
}

/// RAII guard for request tracking
pub struct RequestGuard {
    counter: Arc<AtomicU64>,
}

impl Drop for RequestGuard {
    fn drop(&mut self) {
        self.counter.fetch_sub(1, Ordering::AcqRel);
    }
}

/// Signal handler setup
pub fn setup_signal_handlers(coordinator: Arc<ShutdownCoordinator>) {
    // SIGTERM - graceful shutdown
    tokio::spawn(async move {
        let mut sigterm = signal(SignalKind::terminate()).unwrap();
        sigterm.recv().await;
        coordinator.shutdown();
    });
    
    // SIGHUP - reload configuration
    tokio::spawn(async move {
        let mut sighup = signal(SignalKind::hangup()).unwrap();
        loop {
            sighup.recv().await;
            // Trigger config reload
        }
    });
}
```

### 13. Observability

```rust
/// Prometheus metrics
pub struct PrometheusMetrics {
    /// Request counter by method
    requests_total: IntCounterVec,
    /// Request latency histogram
    request_duration_seconds: HistogramVec,
    /// Active connections gauge
    active_connections: IntGauge,
    /// Bytes transferred counter
    bytes_total: IntCounterVec,
    /// Error counter by type
    errors_total: IntCounterVec,
}

impl PrometheusMetrics {
    pub fn new() -> Self {
        Self {
            requests_total: register_int_counter_vec!(
                "dcp_requests_total",
                "Total requests by method",
                &["method"]
            ).unwrap(),
            request_duration_seconds: register_histogram_vec!(
                "dcp_request_duration_seconds",
                "Request latency",
                &["method"],
                vec![0.001, 0.005, 0.01, 0.05, 0.1, 0.5, 1.0]
            ).unwrap(),
            active_connections: register_int_gauge!(
                "dcp_active_connections",
                "Active connections"
            ).unwrap(),
            bytes_total: register_int_counter_vec!(
                "dcp_bytes_total",
                "Bytes transferred",
                &["direction"]
            ).unwrap(),
            errors_total: register_int_counter_vec!(
                "dcp_errors_total",
                "Errors by type",
                &["type"]
            ).unwrap(),
        }
    }
    
    /// HTTP handler for /metrics endpoint
    pub async fn handle_metrics() -> impl IntoResponse {
        let encoder = TextEncoder::new();
        let metric_families = prometheus::gather();
        let mut buffer = Vec::new();
        encoder.encode(&metric_families, &mut buffer).unwrap();
        (StatusCode::OK, buffer)
    }
}

/// OpenTelemetry tracing
pub fn init_tracing(service_name: &str) {
    let tracer = opentelemetry_otlp::new_pipeline()
        .tracing()
        .with_exporter(opentelemetry_otlp::new_exporter().tonic())
        .with_trace_config(
            trace::config()
                .with_resource(Resource::new(vec![
                    KeyValue::new("service.name", service_name.to_string()),
                ]))
        )
        .install_batch(opentelemetry::runtime::Tokio)
        .unwrap();
    
    let telemetry = tracing_opentelemetry::layer().with_tracer(tracer);
    
    tracing_subscriber::registry()
        .with(telemetry)
        .with(tracing_subscriber::fmt::layer().json())
        .init();
}
```


### 14. Benchmark Suite

```rust
/// Benchmark configuration
pub struct BenchmarkConfig {
    /// Number of iterations
    pub iterations: usize,
    /// Concurrent connections
    pub concurrency: usize,
    /// Message payload sizes to test
    pub payload_sizes: Vec<usize>,
    /// Warmup iterations
    pub warmup: usize,
}

/// Benchmark results
#[derive(Debug, Serialize)]
pub struct BenchmarkResults {
    /// Test name
    pub name: String,
    /// Throughput (messages/second)
    pub throughput: f64,
    /// Latency percentiles
    pub latency: LatencyStats,
    /// Memory usage
    pub memory_bytes: u64,
    /// Protocol comparison
    pub comparison: Option<ProtocolComparison>,
}

#[derive(Debug, Serialize)]
pub struct LatencyStats {
    pub p50_us: u64,
    pub p95_us: u64,
    pub p99_us: u64,
    pub max_us: u64,
}

#[derive(Debug, Serialize)]
pub struct ProtocolComparison {
    /// DCP message size
    pub dcp_size: usize,
    /// MCP JSON size
    pub mcp_size: usize,
    /// Size ratio (MCP/DCP)
    pub size_ratio: f64,
    /// DCP latency
    pub dcp_latency_us: u64,
    /// MCP latency
    pub mcp_latency_us: u64,
    /// Latency ratio (MCP/DCP)
    pub latency_ratio: f64,
}

/// Run benchmark suite
pub async fn run_benchmarks(config: BenchmarkConfig) -> Vec<BenchmarkResults> {
    let mut results = Vec::new();
    
    // Throughput benchmark
    results.push(benchmark_throughput(&config).await);
    
    // Latency benchmark
    results.push(benchmark_latency(&config).await);
    
    // Protocol comparison
    results.push(benchmark_protocol_comparison(&config).await);
    
    // Memory benchmark
    results.push(benchmark_memory(&config).await);
    
    results
}

/// Generate benchmark report
pub fn generate_report(results: &[BenchmarkResults], format: ReportFormat) -> String {
    match format {
        ReportFormat::Json => serde_json::to_string_pretty(results).unwrap(),
        ReportFormat::Markdown => format_markdown_report(results),
        ReportFormat::Console => format_console_report(results),
    }
}
```

### 15. Conformance Test Suite

```rust
/// MCP conformance test suite
pub struct ConformanceTestSuite {
    client: DcpClient,
    results: Vec<TestResult>,
}

impl ConformanceTestSuite {
    /// Run all conformance tests
    pub async fn run_all(&mut self) -> ConformanceReport {
        // Lifecycle tests
        self.test_initialize().await;
        self.test_initialized_notification().await;
        
        // Tool tests
        self.test_tools_list().await;
        self.test_tools_call_success().await;
        self.test_tools_call_not_found().await;
        self.test_tools_call_invalid_params().await;
        
        // Resource tests
        self.test_resources_list().await;
        self.test_resources_read().await;
        self.test_resources_subscribe().await;
        
        // Prompt tests
        self.test_prompts_list().await;
        self.test_prompts_get().await;
        self.test_prompts_missing_arg().await;
        
        // Error handling tests
        self.test_method_not_found().await;
        self.test_invalid_json().await;
        self.test_missing_jsonrpc_version().await;
        
        // Notification tests
        self.test_notification_no_response().await;
        
        self.generate_report()
    }
    
    async fn test_initialize(&mut self) {
        let result = self.client.initialize().await;
        self.assert_ok("initialize", result.is_ok());
        if let Ok(init) = result {
            self.assert_eq("protocol_version", init.protocol_version, "2024-11-05");
            self.assert_true("has_capabilities", init.capabilities.is_some());
        }
    }
    
    // ... additional test methods
}

/// Conformance report
#[derive(Debug, Serialize)]
pub struct ConformanceReport {
    pub total_tests: usize,
    pub passed: usize,
    pub failed: usize,
    pub skipped: usize,
    pub results: Vec<TestResult>,
    pub mcp_compatible: bool,
}
```


## Data Models

### MCP Protocol Types

```rust
/// Initialize request params
#[derive(Debug, Serialize, Deserialize)]
pub struct InitializeParams {
    pub protocol_version: String,
    pub capabilities: ClientCapabilities,
    pub client_info: ClientInfo,
}

/// Initialize result
#[derive(Debug, Serialize, Deserialize)]
pub struct InitializeResult {
    pub protocol_version: String,
    pub capabilities: ServerCapabilities,
    pub server_info: ServerInfo,
}

/// Tool definition
#[derive(Debug, Serialize, Deserialize)]
pub struct Tool {
    pub name: String,
    pub description: Option<String>,
    pub input_schema: serde_json::Value,
}

/// Tool call params
#[derive(Debug, Serialize, Deserialize)]
pub struct ToolCallParams {
    pub name: String,
    pub arguments: Option<serde_json::Value>,
}

/// Tool call result
#[derive(Debug, Serialize, Deserialize)]
pub struct ToolCallResult {
    pub content: Vec<Content>,
    pub is_error: Option<bool>,
}

/// Content types
#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum Content {
    #[serde(rename = "text")]
    Text { text: String },
    #[serde(rename = "image")]
    Image { data: String, mime_type: String },
    #[serde(rename = "resource")]
    Resource { resource: ResourceReference },
}

/// Resource definition
#[derive(Debug, Serialize, Deserialize)]
pub struct Resource {
    pub uri: String,
    pub name: String,
    pub description: Option<String>,
    pub mime_type: Option<String>,
}

/// Prompt definition
#[derive(Debug, Serialize, Deserialize)]
pub struct Prompt {
    pub name: String,
    pub description: Option<String>,
    pub arguments: Option<Vec<PromptArgument>>,
}

/// Server capabilities
#[derive(Debug, Default, Serialize, Deserialize)]
pub struct ServerCapabilities {
    pub tools: Option<ToolsCapability>,
    pub resources: Option<ResourcesCapability>,
    pub prompts: Option<PromptsCapability>,
    pub logging: Option<LoggingCapability>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ToolsCapability {
    pub list_changed: Option<bool>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ResourcesCapability {
    pub subscribe: Option<bool>,
    pub list_changed: Option<bool>,
}
```

### Configuration Schema

```rust
/// Server configuration file format
#[derive(Debug, Serialize, Deserialize)]
pub struct ServerConfigFile {
    /// Server name
    pub name: String,
    /// Bind address
    pub bind: String,
    /// Transport configuration
    pub transport: TransportConfig,
    /// TLS configuration
    pub tls: Option<TlsConfigFile>,
    /// Limits
    pub limits: LimitsConfig,
    /// Logging
    pub logging: LoggingConfig,
    /// Metrics
    pub metrics: MetricsConfig,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct TransportConfig {
    /// Enable TCP transport
    pub tcp: bool,
    /// Enable stdio transport
    pub stdio: bool,
    /// Enable SSE transport
    pub sse: bool,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct LimitsConfig {
    pub max_connections: usize,
    pub max_message_size: usize,
    pub connection_timeout_secs: u64,
    pub request_timeout_secs: u64,
}
```


## Correctness Properties

*A property is a characteristic or behavior that should hold true across all valid executions of a system—essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.*

### Property 1: Frame Round-Trip

*For any* valid message payload (up to 16MB), encoding it into a length-prefixed frame and decoding it back SHALL produce the identical payload, with the protocol version byte preserved.

**Validates: Requirements 2.1, 2.5, 2.6**

### Property 2: Protocol Negotiation

*For any* initial connection bytes, the server SHALL correctly detect MCP JSON-RPC mode (starting with `{`) or DCP binary mode (starting with magic bytes), and route to the appropriate handler.

**Validates: Requirements 1.2**

### Property 3: Connection Limit Enforcement

*For any* configured connection limit N, when N connections are active, the (N+1)th connection attempt SHALL be rejected with an appropriate error.

**Validates: Requirements 1.3**

### Property 4: Disconnect Cleanup

*For any* active session, when the client disconnects unexpectedly (TCP RST, timeout, or EOF), the server SHALL clean up all session state and not crash or leak resources.

**Validates: Requirements 1.4**

### Property 5: Partial Message Buffering

*For any* valid framed message split into arbitrary chunks, the server SHALL correctly reassemble the complete message regardless of chunk boundaries.

**Validates: Requirements 2.2**

### Property 6: Unknown Method Error

*For any* JSON-RPC request with a method name not in the supported set, the server SHALL return error code -32601 (Method not found) with a valid JSON-RPC 2.0 error response.

**Validates: Requirements 3.8**

### Property 7: Notification No-Response

*For any* valid JSON-RPC notification (request without `id` field), the server SHALL process it without sending any response.

**Validates: Requirements 3.9**

### Property 8: Resource URI Routing

*For any* registered resource handler with URI template, and any URI matching that template, the server SHALL route the request to the correct handler and return the expected content.

**Validates: Requirements 4.1, 4.2**

### Property 9: Subscription Notification

*For any* resource with active subscriptions, when the resource changes, ALL subscribers SHALL receive a notification containing the resource URI.

**Validates: Requirements 4.5**

### Property 10: Resource Pagination

*For any* resource list with more items than the page size, pagination with cursor SHALL eventually return all items exactly once with no duplicates or omissions.

**Validates: Requirements 4.6**

### Property 11: Prompt Parameter Substitution

*For any* prompt template with placeholders and valid arguments, rendering the prompt SHALL substitute all placeholders with their corresponding argument values.

**Validates: Requirements 5.2**

### Property 12: Prompt Validation

*For any* prompt template with required parameters, a request missing any required parameter SHALL return a validation error, while optional parameters may be omitted.

**Validates: Requirements 5.3, 5.4, 5.5**

### Property 13: Stdio Newline Framing

*For any* message sent in stdio mode, the output SHALL be valid JSON followed by exactly one newline character, with no embedded newlines in the JSON.

**Validates: Requirements 6.2**

### Property 14: SSE Event Format

*For any* event sent via SSE transport, the event SHALL conform to the SSE specification with `data:` prefix and double-newline terminator, containing valid JSON.

**Validates: Requirements 7.2**

### Property 15: SSE Reconnection Replay

*For any* SSE reconnection with a Last-Event-ID header, the server SHALL replay all buffered events with IDs greater than the provided ID, in order.

**Validates: Requirements 7.4, 7.5**

### Property 16: JSON-RPC 2.0 Compliance

*For any* response from the server, it SHALL be valid JSON-RPC 2.0 with `jsonrpc: "2.0"`, matching `id`, and either `result` or `error` (never both).

**Validates: Requirements 11.2**

### Property 17: Stream Multiplexing Isolation

*For any* multiplexed connection with multiple active streams, an error on one stream SHALL not affect the processing of other streams, and responses SHALL be correctly routed by stream ID.

**Validates: Requirements 13.1, 13.2, 13.4**

### Property 18: Graceful Shutdown Drain

*For any* in-flight request when shutdown is initiated, the server SHALL complete processing that request before terminating, up to the configured timeout.

**Validates: Requirements 14.2**

### Property 19: Metrics Completeness

*For any* request processed by the server, the metrics endpoint SHALL reflect updated request count, latency histogram bucket, and error count (if applicable).

**Validates: Requirements 15.2**

### Property 20: Request ID Propagation

*For any* request processed by the server, a unique request ID SHALL be generated and included in all log entries and trace spans related to that request.

**Validates: Requirements 15.4**

### Property 21: Structured Log Format

*For any* log entry emitted by the server, it SHALL be valid JSON with at minimum: timestamp, level, message, and request_id (when in request context).

**Validates: Requirements 15.5**


## Error Handling

### Error Categories

| Category | Code Range | Description |
|----------|------------|-------------|
| JSON-RPC | -32700 to -32600 | Standard JSON-RPC 2.0 errors |
| Transport | 1000-1999 | Connection, framing, TLS errors |
| Protocol | 2000-2999 | MCP protocol violations |
| Resource | 3000-3999 | Resource handler errors |
| Internal | 4000-4999 | Server internal errors |

### JSON-RPC Standard Errors

| Code | Message | When |
|------|---------|------|
| -32700 | Parse error | Invalid JSON |
| -32600 | Invalid Request | Missing required fields |
| -32601 | Method not found | Unknown method |
| -32602 | Invalid params | Schema validation failed |
| -32603 | Internal error | Server error |

### Transport Errors

| Code | Message | Recovery |
|------|---------|----------|
| 1001 | Connection refused | Retry with backoff |
| 1002 | Connection timeout | Retry with backoff |
| 1003 | TLS handshake failed | Check certificates |
| 1004 | Frame too large | Reduce message size |
| 1005 | Invalid frame | Close connection |

### Error Response Format

```json
{
  "jsonrpc": "2.0",
  "id": 1,
  "error": {
    "code": -32601,
    "message": "Method not found",
    "data": {
      "method": "unknown/method",
      "suggestion": "Did you mean 'tools/list'?"
    }
  }
}
```

### Recovery Strategies

| Error Type | Strategy |
|------------|----------|
| Parse error | Log and respond with error |
| Method not found | Respond with error, suggest alternatives |
| Invalid params | Respond with validation details |
| Internal error | Log full stack, respond with safe message |
| Connection lost | Clean up session, allow reconnect |
| Resource not found | Respond with 404-equivalent error |

## Testing Strategy

### Dual Testing Approach

DCP Production requires both unit tests and property-based tests:

- **Unit tests**: Verify specific examples, edge cases, integration points
- **Property tests**: Verify universal properties across randomized inputs

### Property-Based Testing Configuration

- **Framework**: `proptest` crate for Rust, `hypothesis` for Python, `fast-check` for TypeScript
- **Minimum iterations**: 100 per property test
- **Shrinking**: Enabled for minimal failing examples
- **Tag format**: `Feature: dcp-production, Property {number}: {property_text}`

### Test Categories

1. **Transport Tests**
   - TCP connection lifecycle
   - TLS handshake
   - Stdio message framing
   - SSE event streaming

2. **Protocol Tests**
   - Frame encoding/decoding
   - Protocol negotiation
   - All MCP method handlers
   - Error responses

3. **Handler Tests**
   - Tool registration and dispatch
   - Resource URI matching
   - Prompt template rendering
   - Subscription management

4. **Integration Tests**
   - End-to-end request/response
   - Multi-client scenarios
   - Reconnection handling
   - Graceful shutdown

5. **SDK Tests**
   - Python client all methods
   - TypeScript client all methods
   - Transport switching
   - Error handling

6. **Performance Tests**
   - Throughput benchmarks
   - Latency measurements
   - Memory profiling
   - Comparison with MCP

7. **Conformance Tests**
   - All MCP protocol methods
   - JSON-RPC 2.0 compliance
   - Error code correctness
   - Capability negotiation

### Test File Organization

```
tests/
├── transport/
│   ├── tcp_test.rs
│   ├── stdio_test.rs
│   └── sse_test.rs
├── protocol/
│   ├── framing_test.rs
│   ├── negotiation_test.rs
│   └── mcp_methods_test.rs
├── handlers/
│   ├── tools_test.rs
│   ├── resources_test.rs
│   └── prompts_test.rs
├── integration/
│   ├── e2e_test.rs
│   ├── multi_client_test.rs
│   └── shutdown_test.rs
├── props/
│   ├── frame_props.rs
│   ├── protocol_props.rs
│   ├── handler_props.rs
│   └── observability_props.rs
├── conformance/
│   └── mcp_conformance_test.rs
└── bench/
    ├── throughput_bench.rs
    └── latency_bench.rs

sdk/python/tests/
├── test_client.py
├── test_transports.py
└── test_props.py

sdk/typescript/tests/
├── client.test.ts
├── transports.test.ts
└── props.test.ts
```

### Conformance Test Coverage

The conformance suite must test:

- [ ] `initialize` - capability negotiation
- [ ] `initialized` - notification handling
- [ ] `tools/list` - tool enumeration
- [ ] `tools/call` - tool execution
- [ ] `resources/list` - resource enumeration
- [ ] `resources/read` - resource content
- [ ] `resources/subscribe` - subscription setup
- [ ] `resources/unsubscribe` - subscription teardown
- [ ] `prompts/list` - prompt enumeration
- [ ] `prompts/get` - prompt rendering
- [ ] `logging/setLevel` - log level control
- [ ] `sampling/createMessage` - LLM sampling
- [ ] `completion/complete` - auto-completion
- [ ] Error handling for all methods
- [ ] Notification handling (no response)
- [ ] JSON-RPC 2.0 format validation
