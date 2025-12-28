# Requirements Document

## Introduction

This spec adds support for the latest MCP specification features (2025-03-26 and 2025-06-18) to DCP, ensuring complete compatibility with the evolving MCP ecosystem. The goal is to maintain DCP's position as a drop-in MCP replacement by supporting all current MCP features while preserving DCP's performance advantages.

The MCP specification has evolved since the initial 2024-11-05 release to include new features: Roots (filesystem boundaries), Elicitation (server-initiated user input), Resource Templates (dynamic URI patterns), and enhanced structured output. This spec ensures DCP supports all these features.

## Glossary

- **DCP**: Development Context Protocol - binary-first replacement for MCP
- **MCP**: Model Context Protocol - Anthropic's JSON-RPC based protocol for AI-tool communication
- **Roots**: Filesystem boundaries that define where servers can operate
- **Elicitation**: Server-initiated requests for user input during interactions
- **Resource_Template**: URI pattern with placeholders for dynamic resource access
- **MCP_Adapter**: Compatibility layer that translates MCP to DCP
- **Structured_Output**: Enhanced content types including annotations and metadata
- **JSON_Schema**: Schema format used for elicitation request validation

## Requirements

### Requirement 1: Roots Support

**User Story:** As an MCP client developer, I want DCP to support the roots capability, so that servers can understand filesystem boundaries and operate within permitted directories.

#### Acceptance Criteria

1. THE MCP_Adapter SHALL declare roots capability during initialization when supported
2. THE MCP_Adapter SHALL implement the `roots/list` method returning configured root directories
3. WHEN roots change, THE MCP_Adapter SHALL emit `notifications/roots/list_changed` notification
4. THE Root definition SHALL include uri (file:// URI) and optional name fields
5. IF a client does not support roots, THEN THE MCP_Adapter SHALL return error code -32601

### Requirement 2: Elicitation Support

**User Story:** As an MCP server developer, I want DCP to support elicitation, so that servers can request additional information from users during interactions.

#### Acceptance Criteria

1. THE MCP_Adapter SHALL declare elicitation capability during initialization when supported
2. THE MCP_Adapter SHALL implement the `elicitation/create` method for server-initiated user input requests
3. THE Elicitation request SHALL support a message field and optional requestedSchema field
4. THE requestedSchema SHALL support primitive types: string, number, boolean, and enum
5. THE Elicitation response SHALL use a three-action model: accept, decline, or cancel
6. WHEN action is accept, THE response SHALL include the user-provided content matching the schema
7. THE MCP_Adapter SHALL validate elicitation responses against the provided schema

### Requirement 3: Resource Templates

**User Story:** As a resource provider, I want to define URI templates with parameters, so that clients can dynamically access resources by filling in template variables.

#### Acceptance Criteria

1. THE Resource_Registry SHALL support registering resource templates with URI patterns
2. THE Resource_Template SHALL support placeholder syntax using curly braces (e.g., `{city}`)
3. WHEN listing resources, THE MCP_Adapter SHALL include resource templates with their metadata
4. THE Resource_Template metadata SHALL include uriTemplate, name, description, and mimeType
5. WHEN a client requests a templated resource, THE MCP_Adapter SHALL substitute parameters and route to the handler

### Requirement 4: Resource Unsubscribe

**User Story:** As an MCP client, I want to unsubscribe from resource changes, so that I can stop receiving notifications for resources I no longer need.

#### Acceptance Criteria

1. THE MCP_Adapter SHALL implement the `resources/unsubscribe` method
2. WHEN unsubscribing, THE MCP_Adapter SHALL remove the subscription for the specified URI
3. AFTER unsubscribing, THE client SHALL NOT receive further notifications for that resource
4. IF the subscription does not exist, THEN THE MCP_Adapter SHALL return success (idempotent)

### Requirement 5: Enhanced Structured Output

**User Story:** As an MCP server developer, I want to return structured content with annotations, so that clients can render rich responses with metadata.

#### Acceptance Criteria

1. THE Content type SHALL support annotations field for additional metadata
2. THE Annotations SHALL support audience (list of roles) and priority (0.0-1.0) fields
3. THE MCP_Adapter SHALL preserve annotations when translating between MCP and DCP formats
4. WHEN returning tool results, THE MCP_Adapter SHALL support isError field for error indication

### Requirement 6: Protocol Version Negotiation

**User Story:** As an MCP client, I want DCP to negotiate protocol versions, so that I can use the appropriate feature set for my client version.

#### Acceptance Criteria

1. THE MCP_Adapter SHALL accept protocolVersion in initialize request
2. THE MCP_Adapter SHALL support protocol versions: 2024-11-05, 2025-03-26, 2025-06-18
3. WHEN a client requests an unsupported version, THE MCP_Adapter SHALL respond with the latest supported version
4. THE MCP_Adapter SHALL only expose features available in the negotiated protocol version
5. THE initialize response SHALL include the negotiated protocolVersion

### Requirement 7: List Changed Notifications

**User Story:** As an MCP client, I want to receive notifications when server capabilities change, so that I can update my UI and available actions.

#### Acceptance Criteria

1. THE MCP_Adapter SHALL support `notifications/tools/list_changed` when tools are added or removed
2. THE MCP_Adapter SHALL support `notifications/resources/list_changed` when resources change
3. THE MCP_Adapter SHALL support `notifications/prompts/list_changed` when prompts change
4. THE capability declaration SHALL indicate listChanged support for each feature
5. WHEN a list changes, THE MCP_Adapter SHALL emit the appropriate notification to all connected clients

### Requirement 8: Cancellation Support

**User Story:** As an MCP client, I want to cancel in-progress requests, so that I can abort long-running operations.

#### Acceptance Criteria

1. THE MCP_Adapter SHALL implement the `notifications/cancelled` notification
2. WHEN a cancellation is received, THE MCP_Adapter SHALL attempt to abort the in-progress request
3. THE Cancellation notification SHALL include the requestId of the request to cancel
4. THE MCP_Adapter SHALL include an optional reason field in cancellation notifications
5. IF the request has already completed, THE MCP_Adapter SHALL ignore the cancellation

### Requirement 9: Progress Notifications

**User Story:** As an MCP client, I want to receive progress updates for long-running operations, so that I can display progress to users.

#### Acceptance Criteria

1. THE MCP_Adapter SHALL support `notifications/progress` for long-running operations
2. THE Progress notification SHALL include progressToken, progress (0.0-1.0), and optional total
3. WHEN a request includes _meta.progressToken, THE MCP_Adapter SHALL send progress notifications
4. THE MCP_Adapter SHALL send a final progress notification when the operation completes

### Requirement 10: Ping/Pong Keep-Alive

**User Story:** As an MCP client, I want to verify server connectivity, so that I can detect connection issues early.

#### Acceptance Criteria

1. THE MCP_Adapter SHALL implement the `ping` method
2. WHEN a ping is received, THE MCP_Adapter SHALL respond with an empty result object
3. THE ping/pong exchange SHALL complete within a configurable timeout
4. THE MCP_Adapter SHALL use ping for connection health monitoring

