# Design Document: MCP 2025 Compatibility

## Overview

This design extends DCP's MCP compatibility layer to support the latest MCP specification features from 2025-03-26 and 2025-06-18. The architecture builds on the existing `CompleteMcpAdapter` by adding new method handlers, capability negotiation, and notification support.

The design follows a modular approach where each new feature is implemented as an extension to the existing adapter, maintaining backward compatibility with MCP 2024-11-05 clients while enabling new features for updated clients.

```
┌─────────────────────────────────────────────────────────────────────────┐
│                    MCP 2025 Compatibility Architecture                   │
├─────────────────────────────────────────────────────────────────────────┤
│                                                                          │
│  ┌──────────────────────────────────────────────────────────────────┐   │
│  │                    Protocol Version Negotiation                   │   │
│  │         2024-11-05 | 2025-03-26 | 2025-06-18                      │   │
│  └──────────────────────────────────────────────────────────────────┘   │
│                                    │                                     │
│                                    ▼                                     │
│  ┌──────────────────────────────────────────────────────────────────┐   │
│  │                    Extended MCP Adapter                           │   │
│  │  ┌────────────┐ ┌────────────┐ ┌────────────┐ ┌────────────┐     │   │
│  │  │   Roots    │ │ Elicitation│ │  Templates │ │  Progress  │     │   │
│  │  │  Handler   │ │  Handler   │ │  Handler   │ │  Handler   │     │   │
│  │  └────────────┘ └────────────┘ └────────────┘ └────────────┘     │   │
│  └──────────────────────────────────────────────────────────────────┘   │
│                                    │                                     │
│                                    ▼                                     │
│  ┌──────────────────────────────────────────────────────────────────┐   │
│  │                    Notification Manager                           │   │
│  │    list_changed | progress | cancelled | roots/list_changed       │   │
│  └──────────────────────────────────────────────────────────────────┘   │
│                                                                          │
└─────────────────────────────────────────────────────────────────────────┘
```

## Components and Interfaces

### 1. Protocol Version Manager

Handles protocol version negotiation and feature availability.

```rust
/// Supported MCP protocol versions
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum ProtocolVersion {
    /// Original MCP specification
    V2024_11_05,
    /// Added roots support
    V2025_03_26,
    /// Added elicitation, structured output
    V2025_06_18,
}

impl ProtocolVersion {
    /// Parse from version string
    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "2024-11-05" => Some(Self::V2024_11_05),
            "2025-03-26" => Some(Self::V2025_03_26),
            "2025-06-18" => Some(Self::V2025_06_18),
            _ => None,
        }
    }
    
    /// Get version string
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::V2024_11_05 => "2024-11-05",
            Self::V2025_03_26 => "2025-03-26",
            Self::V2025_06_18 => "2025-06-18",
        }
    }
    
    /// Check if feature is available
    pub fn supports_roots(&self) -> bool {
        *self >= Self::V2025_03_26
    }
    
    pub fn supports_elicitation(&self) -> bool {
        *self >= Self::V2025_06_18
    }
    
    pub fn supports_progress(&self) -> bool {
        *self >= Self::V2025_03_26
    }
}

/// Protocol version negotiator
pub struct VersionNegotiator {
    /// Latest supported version
    latest: ProtocolVersion,
}

impl VersionNegotiator {
    pub fn new() -> Self {
        Self { latest: ProtocolVersion::V2025_06_18 }
    }
    
    /// Negotiate version with client
    pub fn negotiate(&self, requested: &str) -> ProtocolVersion {
        ProtocolVersion::from_str(requested)
            .filter(|v| *v <= self.latest)
            .unwrap_or(self.latest)
    }
}
```

### 2. Roots Handler

Manages filesystem root boundaries for servers.

```rust
/// Root definition
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Root {
    /// File URI (e.g., "file:///home/user/project")
    pub uri: String,
    /// Optional display name
    pub name: Option<String>,
}

/// Roots registry
pub struct RootsRegistry {
    /// Configured roots
    roots: RwLock<Vec<Root>>,
    /// Change notification subscribers
    subscribers: RwLock<Vec<mpsc::Sender<()>>>,
}

impl RootsRegistry {
    pub fn new() -> Self {
        Self {
            roots: RwLock::new(Vec::new()),
            subscribers: RwLock::new(Vec::new()),
        }
    }
    
    /// Add a root
    pub async fn add_root(&self, root: Root) {
        self.roots.write().await.push(root);
        self.notify_change().await;
    }
    
    /// Remove a root by URI
    pub async fn remove_root(&self, uri: &str) {
        self.roots.write().await.retain(|r| r.uri != uri);
        self.notify_change().await;
    }
    
    /// List all roots
    pub async fn list(&self) -> Vec<Root> {
        self.roots.read().await.clone()
    }
    
    /// Subscribe to changes
    pub async fn subscribe(&self) -> mpsc::Receiver<()> {
        let (tx, rx) = mpsc::channel(1);
        self.subscribers.write().await.push(tx);
        rx
    }
    
    /// Notify all subscribers of change
    async fn notify_change(&self) {
        let subscribers = self.subscribers.read().await;
        for sub in subscribers.iter() {
            let _ = sub.try_send(());
        }
    }
}
```

### 3. Elicitation Handler

Handles server-initiated user input requests.

```rust
/// Elicitation request
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ElicitationRequest {
    /// Message to display to user
    pub message: String,
    /// Optional JSON schema for structured input
    #[serde(rename = "requestedSchema")]
    pub requested_schema: Option<ElicitationSchema>,
}

/// Restricted JSON schema for elicitation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ElicitationSchema {
    #[serde(rename = "type")]
    pub schema_type: String,
    pub properties: Option<HashMap<String, PropertySchema>>,
    pub required: Option<Vec<String>>,
}

/// Property schema (primitives only)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PropertySchema {
    #[serde(rename = "type")]
    pub prop_type: String,
    pub description: Option<String>,
    pub format: Option<String>,      // email, uri, date, date-time
    pub minimum: Option<f64>,
    pub maximum: Option<f64>,
    #[serde(rename = "enum")]
    pub enum_values: Option<Vec<String>>,
}

/// Elicitation response action
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ElicitationAction {
    Accept,
    Decline,
    Cancel,
}

/// Elicitation response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ElicitationResponse {
    pub action: ElicitationAction,
    pub content: Option<Value>,
}

/// Elicitation handler
pub struct ElicitationHandler {
    /// Pending elicitation requests
    pending: RwLock<HashMap<String, oneshot::Sender<ElicitationResponse>>>,
}

impl ElicitationHandler {
    pub fn new() -> Self {
        Self { pending: RwLock::new(HashMap::new()) }
    }
    
    /// Create elicitation request
    pub async fn create(&self, request: ElicitationRequest) -> Result<ElicitationResponse, ElicitationError> {
        let id = uuid::Uuid::new_v4().to_string();
        let (tx, rx) = oneshot::channel();
        
        self.pending.write().await.insert(id.clone(), tx);
        
        // Wait for response with timeout
        match tokio::time::timeout(Duration::from_secs(300), rx).await {
            Ok(Ok(response)) => {
                // Validate response against schema if provided
                if let (Some(schema), Some(content)) = (&request.requested_schema, &response.content) {
                    self.validate_response(schema, content)?;
                }
                Ok(response)
            }
            Ok(Err(_)) => Err(ElicitationError::Cancelled),
            Err(_) => Err(ElicitationError::Timeout),
        }
    }
    
    /// Validate response against schema
    fn validate_response(&self, schema: &ElicitationSchema, content: &Value) -> Result<(), ElicitationError> {
        // Validate required fields
        if let Some(required) = &schema.required {
            for field in required {
                if content.get(field).is_none() {
                    return Err(ElicitationError::ValidationFailed(
                        format!("missing required field: {}", field)
                    ));
                }
            }
        }
        Ok(())
    }
}

#[derive(Debug, thiserror::Error)]
pub enum ElicitationError {
    #[error("elicitation cancelled")]
    Cancelled,
    #[error("elicitation timeout")]
    Timeout,
    #[error("validation failed: {0}")]
    ValidationFailed(String),
}
```

### 4. Resource Template Handler

Supports dynamic URI templates for resources.

```rust
/// Resource template definition
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResourceTemplate {
    /// URI template with placeholders (e.g., "file:///{path}")
    #[serde(rename = "uriTemplate")]
    pub uri_template: String,
    /// Display name
    pub name: String,
    /// Description
    pub description: Option<String>,
    /// MIME type
    #[serde(rename = "mimeType")]
    pub mime_type: Option<String>,
}

/// Template parameter
#[derive(Debug, Clone)]
pub struct TemplateParam {
    pub name: String,
    pub value: String,
}

/// Resource template registry
pub struct ResourceTemplateRegistry {
    templates: RwLock<Vec<ResourceTemplate>>,
    handlers: RwLock<HashMap<String, Box<dyn TemplateHandler>>>,
}

/// Template handler trait
pub trait TemplateHandler: Send + Sync {
    /// Handle templated resource request
    fn handle(&self, params: &[TemplateParam]) -> Result<ResourceContent, ResourceError>;
}

impl ResourceTemplateRegistry {
    pub fn new() -> Self {
        Self {
            templates: RwLock::new(Vec::new()),
            handlers: RwLock::new(HashMap::new()),
        }
    }
    
    /// Register a template
    pub async fn register(&self, template: ResourceTemplate, handler: Box<dyn TemplateHandler>) {
        let key = template.uri_template.clone();
        self.templates.write().await.push(template);
        self.handlers.write().await.insert(key, handler);
    }
    
    /// List all templates
    pub async fn list(&self) -> Vec<ResourceTemplate> {
        self.templates.read().await.clone()
    }
    
    /// Match URI to template and extract parameters
    pub fn match_uri(&self, uri: &str, template: &str) -> Option<Vec<TemplateParam>> {
        let mut params = Vec::new();
        let mut uri_parts = uri.split('/');
        let mut template_parts = template.split('/');
        
        loop {
            match (uri_parts.next(), template_parts.next()) {
                (Some(u), Some(t)) => {
                    if t.starts_with('{') && t.ends_with('}') {
                        let name = &t[1..t.len()-1];
                        params.push(TemplateParam {
                            name: name.to_string(),
                            value: u.to_string(),
                        });
                    } else if u != t {
                        return None;
                    }
                }
                (None, None) => return Some(params),
                _ => return None,
            }
        }
    }
}
```

### 5. Progress Notification Handler

Manages progress notifications for long-running operations.

```rust
/// Progress notification
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProgressNotification {
    /// Progress token from request _meta
    #[serde(rename = "progressToken")]
    pub progress_token: String,
    /// Progress value (0.0 to 1.0)
    pub progress: f64,
    /// Optional total for absolute progress
    pub total: Option<u64>,
}

/// Progress tracker
pub struct ProgressTracker {
    /// Active progress tokens
    active: RwLock<HashMap<String, ProgressState>>,
    /// Notification sender
    notify_tx: broadcast::Sender<ProgressNotification>,
}

struct ProgressState {
    current: f64,
    total: Option<u64>,
}

impl ProgressTracker {
    pub fn new() -> Self {
        let (tx, _) = broadcast::channel(100);
        Self {
            active: RwLock::new(HashMap::new()),
            notify_tx: tx,
        }
    }
    
    /// Start tracking progress
    pub async fn start(&self, token: &str, total: Option<u64>) {
        self.active.write().await.insert(
            token.to_string(),
            ProgressState { current: 0.0, total }
        );
    }
    
    /// Update progress
    pub async fn update(&self, token: &str, progress: f64) {
        if let Some(state) = self.active.write().await.get_mut(token) {
            state.current = progress;
            let _ = self.notify_tx.send(ProgressNotification {
                progress_token: token.to_string(),
                progress,
                total: state.total,
            });
        }
    }
    
    /// Complete progress
    pub async fn complete(&self, token: &str) {
        self.active.write().await.remove(token);
        let _ = self.notify_tx.send(ProgressNotification {
            progress_token: token.to_string(),
            progress: 1.0,
            total: None,
        });
    }
    
    /// Subscribe to progress notifications
    pub fn subscribe(&self) -> broadcast::Receiver<ProgressNotification> {
        self.notify_tx.subscribe()
    }
}
```

### 6. Cancellation Handler

Handles request cancellation.

```rust
/// Cancellation notification
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CancellationNotification {
    /// Request ID to cancel
    #[serde(rename = "requestId")]
    pub request_id: RequestId,
    /// Optional reason
    pub reason: Option<String>,
}

/// Cancellation manager
pub struct CancellationManager {
    /// Cancellation tokens by request ID
    tokens: RwLock<HashMap<String, CancellationToken>>,
}

/// Cancellation token
pub struct CancellationToken {
    cancelled: AtomicBool,
    notify: broadcast::Sender<()>,
}

impl CancellationToken {
    pub fn new() -> Self {
        let (tx, _) = broadcast::channel(1);
        Self {
            cancelled: AtomicBool::new(false),
            notify: tx,
        }
    }
    
    pub fn cancel(&self) {
        self.cancelled.store(true, Ordering::SeqCst);
        let _ = self.notify.send(());
    }
    
    pub fn is_cancelled(&self) -> bool {
        self.cancelled.load(Ordering::SeqCst)
    }
    
    pub fn subscribe(&self) -> broadcast::Receiver<()> {
        self.notify.subscribe()
    }
}

impl CancellationManager {
    pub fn new() -> Self {
        Self { tokens: RwLock::new(HashMap::new()) }
    }
    
    /// Create token for request
    pub async fn create_token(&self, request_id: &str) -> Arc<CancellationToken> {
        let token = Arc::new(CancellationToken::new());
        self.tokens.write().await.insert(request_id.to_string(), (*token).clone());
        token
    }
    
    /// Cancel a request
    pub async fn cancel(&self, request_id: &str, _reason: Option<String>) {
        if let Some(token) = self.tokens.read().await.get(request_id) {
            token.cancel();
        }
    }
    
    /// Remove token when request completes
    pub async fn remove(&self, request_id: &str) {
        self.tokens.write().await.remove(request_id);
    }
}
```

### 7. Enhanced Content Types

Structured output with annotations.

```rust
/// Content with annotations
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnnotatedContent {
    /// Content type and data
    #[serde(flatten)]
    pub content: Content,
    /// Optional annotations
    pub annotations: Option<Annotations>,
}

/// Content annotations
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Annotations {
    /// Target audience roles
    pub audience: Option<Vec<String>>,
    /// Priority (0.0 to 1.0)
    pub priority: Option<f64>,
}

/// Enhanced tool result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EnhancedToolResult {
    /// Content items
    pub content: Vec<AnnotatedContent>,
    /// Whether this is an error result
    #[serde(rename = "isError")]
    pub is_error: Option<bool>,
}

impl EnhancedToolResult {
    pub fn success(content: Vec<AnnotatedContent>) -> Self {
        Self { content, is_error: None }
    }
    
    pub fn error(message: String) -> Self {
        Self {
            content: vec![AnnotatedContent {
                content: Content::Text { text: message },
                annotations: Some(Annotations {
                    audience: None,
                    priority: Some(1.0),
                }),
            }],
            is_error: Some(true),
        }
    }
}
```

### 8. Notification Manager

Centralized notification handling.

```rust
/// Notification types
#[derive(Debug, Clone, Serialize)]
#[serde(tag = "method", content = "params")]
pub enum Notification {
    #[serde(rename = "notifications/tools/list_changed")]
    ToolsListChanged,
    #[serde(rename = "notifications/resources/list_changed")]
    ResourcesListChanged,
    #[serde(rename = "notifications/prompts/list_changed")]
    PromptsListChanged,
    #[serde(rename = "notifications/roots/list_changed")]
    RootsListChanged,
    #[serde(rename = "notifications/progress")]
    Progress(ProgressNotification),
    #[serde(rename = "notifications/cancelled")]
    Cancelled(CancellationNotification),
}

/// Notification manager
pub struct NotificationManager {
    /// Broadcast channel for notifications
    tx: broadcast::Sender<Notification>,
}

impl NotificationManager {
    pub fn new() -> Self {
        let (tx, _) = broadcast::channel(256);
        Self { tx }
    }
    
    /// Send notification
    pub fn notify(&self, notification: Notification) {
        let _ = self.tx.send(notification);
    }
    
    /// Subscribe to notifications
    pub fn subscribe(&self) -> broadcast::Receiver<Notification> {
        self.tx.subscribe()
    }
    
    /// Format notification as JSON-RPC
    pub fn format_notification(notification: &Notification) -> String {
        let json = match notification {
            Notification::ToolsListChanged => serde_json::json!({
                "jsonrpc": "2.0",
                "method": "notifications/tools/list_changed"
            }),
            Notification::ResourcesListChanged => serde_json::json!({
                "jsonrpc": "2.0",
                "method": "notifications/resources/list_changed"
            }),
            Notification::PromptsListChanged => serde_json::json!({
                "jsonrpc": "2.0",
                "method": "notifications/prompts/list_changed"
            }),
            Notification::RootsListChanged => serde_json::json!({
                "jsonrpc": "2.0",
                "method": "notifications/roots/list_changed"
            }),
            Notification::Progress(p) => serde_json::json!({
                "jsonrpc": "2.0",
                "method": "notifications/progress",
                "params": p
            }),
            Notification::Cancelled(c) => serde_json::json!({
                "jsonrpc": "2.0",
                "method": "notifications/cancelled",
                "params": c
            }),
        };
        serde_json::to_string(&json).unwrap()
    }
}
```

### 9. Extended MCP Adapter

Updated adapter with all new features.

```rust
/// Extended MCP adapter with 2025 features
pub struct ExtendedMcpAdapter {
    /// Base adapter
    base: CompleteMcpAdapter,
    /// Negotiated protocol version
    version: RwLock<ProtocolVersion>,
    /// Roots registry
    roots: Arc<RootsRegistry>,
    /// Elicitation handler
    elicitation: Arc<ElicitationHandler>,
    /// Resource templates
    templates: Arc<ResourceTemplateRegistry>,
    /// Progress tracker
    progress: Arc<ProgressTracker>,
    /// Cancellation manager
    cancellation: Arc<CancellationManager>,
    /// Notification manager
    notifications: Arc<NotificationManager>,
}

impl ExtendedMcpAdapter {
    pub fn new() -> Self {
        Self {
            base: CompleteMcpAdapter::new(),
            version: RwLock::new(ProtocolVersion::V2025_06_18),
            roots: Arc::new(RootsRegistry::new()),
            elicitation: Arc::new(ElicitationHandler::new()),
            templates: Arc::new(ResourceTemplateRegistry::new()),
            progress: Arc::new(ProgressTracker::new()),
            cancellation: Arc::new(CancellationManager::new()),
            notifications: Arc::new(NotificationManager::new()),
        }
    }
    
    /// Handle initialize with version negotiation
    pub async fn handle_initialize(&self, request: &JsonRpcRequest) -> Result<String, CompleteAdapterError> {
        let requested_version = request.params.as_ref()
            .and_then(|p| p.get("protocolVersion"))
            .and_then(|v| v.as_str())
            .unwrap_or("2024-11-05");
        
        let negotiated = VersionNegotiator::new().negotiate(requested_version);
        *self.version.write().await = negotiated;
        
        let mut capabilities = serde_json::json!({
            "tools": { "listChanged": true },
            "resources": { "subscribe": true, "listChanged": true },
            "prompts": { "listChanged": true },
            "logging": {}
        });
        
        // Add version-specific capabilities
        if negotiated.supports_roots() {
            capabilities["roots"] = serde_json::json!({ "listChanged": true });
        }
        if negotiated.supports_elicitation() {
            capabilities["elicitation"] = serde_json::json!({});
        }
        
        let result = serde_json::json!({
            "protocolVersion": negotiated.as_str(),
            "capabilities": capabilities,
            "serverInfo": {
                "name": "dcp-server",
                "version": env!("CARGO_PKG_VERSION")
            }
        });
        
        self.base.format_success(request.id.clone(), result)
    }
    
    /// Handle roots/list
    pub async fn handle_roots_list(&self, request: &JsonRpcRequest) -> Result<String, CompleteAdapterError> {
        let roots = self.roots.list().await;
        let result = serde_json::json!({ "roots": roots });
        self.base.format_success(request.id.clone(), result)
    }
    
    /// Handle elicitation/create
    pub async fn handle_elicitation_create(&self, request: &JsonRpcRequest) -> Result<String, CompleteAdapterError> {
        let params = request.params.as_ref()
            .ok_or(CompleteAdapterError::InvalidParams("missing params".into()))?;
        
        let elicitation_request: ElicitationRequest = serde_json::from_value(params.clone())
            .map_err(|e| CompleteAdapterError::InvalidParams(e.to_string()))?;
        
        let response = self.elicitation.create(elicitation_request).await
            .map_err(|e| CompleteAdapterError::PromptError(e.to_string()))?;
        
        let result = serde_json::to_value(&response)
            .map_err(|e| CompleteAdapterError::SerializationError(e.to_string()))?;
        
        self.base.format_success(request.id.clone(), result)
    }
    
    /// Handle ping
    pub fn handle_ping(&self, request: &JsonRpcRequest) -> Result<String, CompleteAdapterError> {
        self.base.format_success(request.id.clone(), serde_json::json!({}))
    }
    
    /// Handle resources/unsubscribe
    pub async fn handle_resources_unsubscribe(&self, request: &JsonRpcRequest) -> Result<String, CompleteAdapterError> {
        // Unsubscribe is idempotent - always succeeds
        self.base.format_success(request.id.clone(), serde_json::json!({}))
    }
    
    /// Main dispatch with all methods
    pub async fn handle_request(&self, json: &str, router: &BinaryTrieRouter) -> Result<Option<String>, CompleteAdapterError> {
        let request = self.base.parse_request(json)?;
        let is_notification = request.is_notification();
        let version = *self.version.read().await;
        
        let result = match request.method.as_str() {
            // Lifecycle
            "initialize" => Some(self.handle_initialize(&request).await?),
            "ping" => Some(self.handle_ping(&request)?),
            
            // Roots (2025-03-26+)
            "roots/list" if version.supports_roots() => Some(self.handle_roots_list(&request).await?),
            
            // Elicitation (2025-06-18+)
            "elicitation/create" if version.supports_elicitation() => {
                Some(self.handle_elicitation_create(&request).await?)
            }
            
            // Resources
            "resources/unsubscribe" => Some(self.handle_resources_unsubscribe(&request).await?),
            
            // Delegate to base adapter
            _ => return self.base.handle_request(json, router).await,
        };
        
        if is_notification {
            Ok(None)
        } else {
            Ok(result)
        }
    }
}
```


## Data Models

### MCP 2025 Protocol Types

```rust
/// Client capabilities (extended)
#[derive(Debug, Default, Serialize, Deserialize)]
pub struct ExtendedClientCapabilities {
    /// Roots capability
    pub roots: Option<RootsCapability>,
    /// Elicitation capability
    pub elicitation: Option<ElicitationCapability>,
    /// Sampling capability
    pub sampling: Option<SamplingCapability>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct RootsCapability {
    /// Whether client emits list_changed notifications
    #[serde(rename = "listChanged")]
    pub list_changed: Option<bool>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ElicitationCapability {}

/// Server capabilities (extended)
#[derive(Debug, Default, Serialize, Deserialize)]
pub struct ExtendedServerCapabilities {
    pub tools: Option<ToolsCapability>,
    pub resources: Option<ResourcesCapability>,
    pub prompts: Option<PromptsCapability>,
    pub logging: Option<LoggingCapability>,
    pub roots: Option<RootsCapability>,
    pub elicitation: Option<ElicitationCapability>,
}

/// Request metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RequestMeta {
    /// Progress token for progress notifications
    #[serde(rename = "progressToken")]
    pub progress_token: Option<String>,
}
```

## Correctness Properties

*A property is a characteristic or behavior that should hold true across all valid executions of a system—essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.*


### Property 1: Protocol Version Negotiation

*For any* initialize request with a protocolVersion field, the server SHALL negotiate to the requested version if supported, or fall back to the latest supported version, and the response SHALL include the negotiated version with only features available in that version exposed.

**Validates: Requirements 6.1, 6.2, 6.3, 6.4, 6.5**

### Property 2: Capability Declaration

*For any* negotiated protocol version, the server SHALL declare capabilities appropriate for that version: roots capability for 2025-03-26+, elicitation capability for 2025-06-18+, with listChanged indicators where applicable.

**Validates: Requirements 1.1, 2.1, 7.4**

### Property 3: Roots List Round-Trip

*For any* set of configured roots, calling roots/list SHALL return all configured roots with their uri and optional name fields preserved exactly.

**Validates: Requirements 1.2, 1.4**

### Property 4: Roots Change Notification

*For any* change to the roots configuration (add or remove), the server SHALL emit a `notifications/roots/list_changed` notification to all subscribed clients.

**Validates: Requirements 1.3**

### Property 5: Elicitation Request Handling

*For any* valid elicitation request with message and optional requestedSchema, the server SHALL process it and return a response with one of three actions (accept, decline, cancel), with accept responses including content that validates against the provided schema.

**Validates: Requirements 2.2, 2.3, 2.4, 2.5, 2.6, 2.7**

### Property 6: Resource Template Registration and Matching

*For any* registered resource template with URI pattern containing placeholders, the template SHALL appear in resource listings with all metadata (uriTemplate, name, description, mimeType), and requests matching the pattern SHALL have parameters extracted and routed to the correct handler.

**Validates: Requirements 3.1, 3.2, 3.3, 3.4, 3.5**

### Property 7: Unsubscribe Idempotence

*For any* resources/unsubscribe request, the server SHALL return success regardless of whether the subscription exists, and after unsubscribing, no further notifications SHALL be sent for that resource.

**Validates: Requirements 4.1, 4.2, 4.3**

### Property 8: Annotation Preservation

*For any* content with annotations (audience and priority fields), translating between MCP and DCP formats SHALL preserve all annotation data exactly, and tool results SHALL support the isError field for error indication.

**Validates: Requirements 5.1, 5.2, 5.3, 5.4**

### Property 9: List Changed Notifications

*For any* change to tools, resources, or prompts, the server SHALL emit the appropriate list_changed notification to all connected clients that declared the corresponding capability.

**Validates: Requirements 7.1, 7.2, 7.3, 7.5**

### Property 10: Cancellation Handling

*For any* cancellation notification with requestId and optional reason, the server SHALL attempt to abort the in-progress request if it exists, and ignore the cancellation if the request has already completed.

**Validates: Requirements 8.1, 8.2, 8.3, 8.4**

### Property 11: Progress Notifications

*For any* request that includes _meta.progressToken, the server SHALL send progress notifications with progressToken, progress (0.0-1.0), and optional total, culminating in a final notification with progress=1.0 when complete.

**Validates: Requirements 9.1, 9.2, 9.3, 9.4**

### Property 12: Ping Response

*For any* ping request, the server SHALL respond with an empty result object within the configured timeout.

**Validates: Requirements 10.1, 10.2, 10.3**


## Error Handling

### Error Categories

| Category | Code Range | Description |
|----------|------------|-------------|
| JSON-RPC | -32700 to -32600 | Standard JSON-RPC 2.0 errors |
| Capability | -32601 | Method not found (unsupported capability) |
| Validation | -32602 | Invalid params (schema validation failed) |
| Elicitation | 3000-3099 | Elicitation-specific errors |

### Elicitation Errors

| Code | Message | When |
|------|---------|------|
| 3001 | Elicitation cancelled | User cancelled the request |
| 3002 | Elicitation timeout | Request timed out |
| 3003 | Validation failed | Response doesn't match schema |

### Version-Specific Error Handling

When a client calls a method not available in their negotiated version:
- Return error code -32601 (Method not found)
- Include helpful message indicating required version

```json
{
  "jsonrpc": "2.0",
  "id": 1,
  "error": {
    "code": -32601,
    "message": "Method not found",
    "data": {
      "method": "elicitation/create",
      "requiredVersion": "2025-06-18",
      "negotiatedVersion": "2024-11-05"
    }
  }
}
```


## Testing Strategy

### Dual Testing Approach

- **Unit tests**: Verify specific examples, edge cases, version-specific behavior
- **Property tests**: Verify universal properties across randomized inputs

### Property-Based Testing Configuration

- **Framework**: `proptest` crate for Rust
- **Minimum iterations**: 100 per property test
- **Tag format**: `Feature: mcp-2025-compatibility, Property {number}: {property_text}`

### Test Categories

1. **Version Negotiation Tests**
   - All supported versions
   - Unsupported version fallback
   - Feature availability per version

2. **Roots Tests**
   - Registration and listing
   - Change notifications
   - Error handling for unsupported clients

3. **Elicitation Tests**
   - Request/response flow
   - Schema validation
   - All action types (accept, decline, cancel)

4. **Resource Template Tests**
   - Template registration
   - Parameter extraction
   - Handler routing

5. **Notification Tests**
   - List changed notifications
   - Progress notifications
   - Cancellation handling

6. **Integration Tests**
   - Full protocol flow with version negotiation
   - Multi-client scenarios
   - Mixed version clients

