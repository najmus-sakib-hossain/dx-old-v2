# Design Document: DX Unified Tooling Integration

## Overview

This design document describes the integration of three core DX crates—**Driven**, **Generator**, and **DCP**—into the main `dx-cli` binary and VS Code extension. The architecture follows DX's binary-first philosophy, emphasizing zero-copy operations, SIMD optimization, and seamless cross-crate integration.

### Goals

1. **Unified CLI**: Single `dx` command with subcommands for driven, generator, and dcp
2. **VS Code Integration**: Three accordion panels providing visual management for each tool
3. **Production Quality**: Comprehensive testing, documentation, and error handling
4. **Cross-Crate Synergy**: Shared binary formats and seamless inter-crate communication

### Non-Goals

1. Replacing existing standalone binaries (they remain for backward compatibility)
2. Supporting non-VS Code editors in the extension (CLI handles other editors)
3. Implementing AI/LLM functionality directly (that's the agent's responsibility)

## Architecture

```
┌─────────────────────────────────────────────────────────────────────────────┐
│                              DX Ecosystem                                    │
├─────────────────────────────────────────────────────────────────────────────┤
│                                                                              │
│  ┌─────────────────────────────────────────────────────────────────────┐    │
│  │                         dx-cli Binary                                │    │
│  │  ┌──────────┐  ┌──────────┐  ┌──────────┐  ┌──────────────────┐    │    │
│  │  │  driven  │  │   gen    │  │   dcp    │  │  existing cmds   │    │    │
│  │  │ commands │  │ commands │  │ commands │  │ (forge, style..) │    │    │
│  │  └────┬─────┘  └────┬─────┘  └────┬─────┘  └──────────────────┘    │    │
│  └───────┼─────────────┼─────────────┼────────────────────────────────┘    │
│          │             │             │                                      │
│  ┌───────▼─────────────▼─────────────▼────────────────────────────────┐    │
│  │                      Shared Infrastructure                          │    │
│  │  ┌─────────────┐  ┌─────────────┐  ┌─────────────┐                 │    │
│  │  │ DX ∞ Format │  │ Blake3 Hash │  │ Ed25519 Sig │                 │    │
│  │  └─────────────┘  └─────────────┘  └─────────────┘                 │    │
│  └────────────────────────────────────────────────────────────────────┘    │
│                                                                              │
│  ┌─────────────────────────────────────────────────────────────────────┐    │
│  │                       VS Code Extension                              │    │
│  │  ┌──────────────┐  ┌──────────────┐  ┌──────────────┐              │    │
│  │  │ Driven Panel │  │Generator Panel│  │  DCP Panel   │              │    │
│  │  │  - Rules     │  │  - Templates │  │  - Servers   │              │    │
│  │  │  - Specs     │  │  - Triggers  │  │  - Tools     │              │    │
│  │  │  - Hooks     │  │  - Stats     │  │  - Resources │              │    │
│  │  │  - Steering  │  │              │  │              │              │    │
│  │  │  - Templates │  │              │  │              │              │    │
│  │  └──────────────┘  └──────────────┘  └──────────────┘              │    │
│  └─────────────────────────────────────────────────────────────────────┘    │
│                                                                              │
└─────────────────────────────────────────────────────────────────────────────┘
```

## Components and Interfaces

### 1. CLI Command Structure

```
dx
├── driven                    # AI rule orchestration
│   ├── init [-i]            # Initialize driven config
│   ├── sync [--watch]       # Sync rules to editors
│   ├── convert <in> <out>   # Convert between formats
│   ├── template             # Template management
│   │   ├── list
│   │   ├── apply <name>
│   │   └── search <query>
│   ├── analyze              # Project analysis
│   ├── validate             # Rule validation
│   ├── sign <file>          # Sign .drv files
│   ├── spec                 # Spec-driven development
│   │   ├── init
│   │   ├── specify <desc>
│   │   ├── plan <stack>
│   │   ├── tasks
│   │   ├── implement
│   │   ├── clarify
│   │   └── analyze
│   ├── hooks                # Agent hooks
│   │   ├── list
│   │   ├── create <name>
│   │   ├── enable <name>
│   │   └── disable <name>
│   └── steering             # Steering files
│       ├── list
│       ├── create <name>
│       └── edit <name>
├── gen                      # Code generation (existing)
│   ├── run <template>
│   ├── list [--category]
│   ├── compile <in> -o <out>
│   ├── scaffold <bundle>
│   ├── watch
│   ├── stats
│   └── registry
│       ├── search <query>
│       └── install <template>
└── dcp                      # Development Context Protocol
    ├── serve [--port]
    ├── convert <in> <out>
    ├── info
    ├── validate <message>
    ├── bench
    └── tools
        ├── list
        ├── register <schema>
        ├── invoke <tool> <args>
        └── sign <tool>
```

### 2. Driven Module Architecture

```rust
// crates/driven/src/lib.rs
pub mod cli;           // CLI command handlers
pub mod sync;          // Multi-editor synchronization
pub mod parser;        // Rule format parsers
pub mod emitter;       // Editor-specific emitters
pub mod templates;     // Template system
pub mod context;       // Project analysis
pub mod validation;    // Rule validation
pub mod spec;          // Spec-driven development
pub mod hooks;         // Agent hooks system
pub mod steering;      // Steering file management
pub mod format;        // Binary .drv format
pub mod security;      // Ed25519 signing
```

#### Key Interfaces

```rust
/// Rule synchronization engine
pub trait SyncEngine {
    /// Sync rules to all configured editors
    fn sync(&self, config: &DrivenConfig) -> Result<SyncReport>;
    
    /// Watch for changes and auto-sync
    fn watch(&self, config: &DrivenConfig) -> Result<WatchHandle>;
}

/// Spec-driven development workflow
pub trait SpecWorkflow {
    /// Initialize a new specification
    fn init(&self, name: &str) -> Result<SpecHandle>;
    
    /// Generate specification from description
    fn specify(&self, description: &str) -> Result<Specification>;
    
    /// Create implementation plan
    fn plan(&self, spec: &Specification, tech_stack: &str) -> Result<Plan>;
    
    /// Generate task list from plan
    fn tasks(&self, plan: &Plan) -> Result<TaskList>;
}

/// Agent hook system
pub trait HookSystem {
    /// Register a new hook
    fn register(&mut self, hook: Hook) -> Result<HookId>;
    
    /// Trigger hooks for an event
    fn trigger(&self, event: HookEvent) -> Result<Vec<HookResult>>;
}

/// Steering file manager
pub trait SteeringManager {
    /// Get steering content for context
    fn get_steering(&self, context: &SteeringContext) -> Result<String>;
    
    /// Resolve file references
    fn resolve_references(&self, content: &str) -> Result<String>;
}
```

### 3. Generator Module Architecture

The generator module is already well-structured. Key additions for integration:

```rust
// crates/generator/src/lib.rs - additions
pub mod triggers;      // Trigger pattern system
pub mod integration;   // Cross-crate integration

/// Trigger pattern matcher
pub trait TriggerMatcher {
    /// Match trigger patterns in content
    fn match_triggers(&self, content: &str) -> Vec<TriggerMatch>;
    
    /// Extract parameters from trigger
    fn extract_params(&self, trigger: &TriggerMatch) -> Parameters;
}

/// Integration with driven
pub trait DrivenIntegration {
    /// Generate from driven template
    fn generate_driven_template(&self, template: &str, params: &Parameters) -> Result<String>;
}
```

### 4. DCP Module Architecture

```rust
// crates/dcp/src/lib.rs - key interfaces
pub mod binary;        // Binary message envelope
pub mod protocol;      // Protocol handling
pub mod dispatch;      // Tool dispatch
pub mod server;        // DCP server
pub mod compat;        // MCP compatibility
pub mod security;      // Ed25519 + replay protection
pub mod capability;    // Capability manifests

/// DCP Server interface
pub trait DcpServer {
    /// Start the server
    fn start(&mut self, config: ServerConfig) -> Result<()>;
    
    /// Register a tool
    fn register_tool(&mut self, tool: ToolDefinition) -> Result<ToolId>;
    
    /// Invoke a tool
    fn invoke(&self, tool_id: ToolId, args: &[u8]) -> Result<Vec<u8>>;
}

/// MCP Compatibility adapter
pub trait McpAdapter {
    /// Handle MCP JSON-RPC request
    fn handle_request(&self, request: &str) -> Result<String>;
    
    /// Convert MCP schema to DCP
    fn convert_schema(&self, mcp_schema: &str) -> Result<DcpSchema>;
}
```

### 5. VS Code Extension Architecture

```typescript
// extension/src/driven/
├── drivenPanel.ts        // Main panel provider
├── rulesView.ts          // Rules section
├── specsView.ts          // Specs section
├── hooksView.ts          // Hooks section
├── steeringView.ts       // Steering section
├── templatesView.ts      // Templates section
└── drivenClient.ts       // CLI communication

// extension/src/generator/
├── generatorPanel.ts     // Main panel provider
├── templatesView.ts      // Templates section
├── triggersView.ts       // Triggers section
├── statsView.ts          // Stats section
└── triggerProvider.ts    // Inline trigger detection

// extension/src/dcp/
├── dcpPanel.ts           // Main panel provider
├── serversView.ts        // Servers section
├── toolsView.ts          // Tools section
├── resourcesView.ts      // Resources section
└── dcpClient.ts          // DCP communication
```

## Data Models

### Driven Configuration

```toml
# .driven/config.toml
[editors]
cursor = true
copilot = true
windsurf = false
claude = true
aider = false
cline = false

[sync]
source_of_truth = ".driven/rules.drv"
watch = true
debounce_ms = 500

[templates]
project = "rust-workspace"
personas = ["architect"]
standards = ["rust-idioms"]

[spec]
directory = ".driven/specs"
auto_branch = true
constitution = ".driven/constitution.md"

[hooks]
directory = ".driven/hooks"
enabled = true
```

### Hook Definition

```toml
# .driven/hooks/update-tests.toml
[hook]
name = "update-tests"
description = "Update tests when source files change"
enabled = true

[trigger]
type = "file-save"
pattern = "src/**/*.rs"

[action]
type = "shell"
command = "cargo test --no-run"
# OR
# type = "message"
# content = "Please update tests for the changed file"
```

### Steering File

```markdown
---
inclusion: fileMatch
fileMatchPattern: "**/*.rs"
---

# Rust Development Guidelines

When working with Rust files, follow these conventions:

- Use `thiserror` for library errors
- Use `anyhow` for application errors
- Prefer `&str` over `String` for function parameters

## Referenced Standards

#[[file:.driven/standards/rust-idioms.md]]
```

### DCP Tool Definition

```rust
#[repr(C)]
pub struct ToolDefinition {
    pub id: u32,
    pub name_offset: u32,
    pub name_len: u16,
    pub schema_offset: u32,
    pub schema_len: u32,
    pub capabilities: u64,  // Bitset
    pub signature: [u8; 64], // Ed25519
}
```

### Generator Trigger Configuration

```toml
# dx.toml
[generator.triggers]
enabled = true

[[generator.triggers.patterns]]
pattern = "//gen:(\\w+)"
template = "$1"
extract_params = true

[[generator.triggers.patterns]]
pattern = "// @scaffold:(\\w+)"
template = "scaffold-$1"
output_dir = "src/generated"

[[generator.triggers.file]]
pattern = "src/schemas/*.json"
template = "model"
output = "src/models/{{ name | pascal_case }}.rs"
```

## Correctness Properties

*A property is a characteristic or behavior that should hold true across all valid executions of a system—essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.*

### Property 1: Rule Sync Round-Trip

*For any* valid rule set in any supported format (markdown, .drv, editor-specific), converting to another format and back SHALL produce semantically equivalent rules.

**Validates: Requirements 1.3, 1.5**

### Property 2: Hook State Consistency

*For any* hook, enabling then disabling (or vice versa) SHALL result in the hook being in the final requested state, and the state SHALL persist across CLI invocations.

**Validates: Requirements 3.3, 3.4, 3.10**

### Property 3: Hook Trigger Execution

*For any* configured hook with a matching trigger event, the hook's action SHALL be executed exactly once per trigger occurrence.

**Validates: Requirements 3.5, 3.6, 3.7, 3.8, 3.9**

### Property 4: Steering Inclusion Modes

*For any* steering file, the file SHALL be included in context if and only if its inclusion mode criteria are satisfied (always: always included, fileMatch: pattern matches, manual: explicitly requested).

**Validates: Requirements 4.4, 4.5, 4.6, 4.7**

### Property 5: Template Generation Determinism

*For any* template and parameter set, generation SHALL produce identical output across multiple invocations with the same inputs.

**Validates: Requirements 5.1, 5.2**

### Property 6: Trigger Pattern Matching

*For any* trigger pattern configuration and source content, all matching patterns SHALL be detected and correctly mapped to their corresponding templates with extracted parameters.

**Validates: Requirements 6.1, 6.2, 6.3, 6.4, 6.5**

### Property 7: Protected Region Preservation

*For any* file with protected regions (`// @dx:preserve`), regeneration SHALL preserve the content within protected regions exactly.

**Validates: Requirements 6.7**

### Property 8: MCP Compatibility

*For any* valid MCP JSON-RPC request, the DCP adapter SHALL produce a valid response that is semantically equivalent to what an MCP server would produce.

**Validates: Requirements 7.6, 7.7**

### Property 9: DCP Message Validation

*For any* byte sequence, the DCP validator SHALL correctly identify whether it is a valid DCP message and provide specific error information for invalid messages.

**Validates: Requirements 7.4**

### Property 10: DCP Security

*For any* signed tool definition, verification SHALL succeed if and only if the signature was created with the corresponding private key and the definition has not been modified. Replayed messages SHALL be rejected.

**Validates: Requirements 8.4, 8.5, 8.6**

### Property 11: Configuration Loading

*For any* valid configuration file (dx.toml), all settings SHALL be correctly parsed and applied, with environment variables taking precedence over file values.

**Validates: Requirements 13.1, 13.2, 13.3, 13.4, 13.5, 13.6**

### Property 12: Configuration Validation

*For any* configuration input, validation SHALL correctly identify all invalid settings and provide actionable error messages.

**Validates: Requirements 13.7, 13.8**

### Property 13: Cross-Crate Integration

*For any* operation that spans multiple crates (driven using generator, hooks using DCP), the operation SHALL complete successfully with correct data passing between crates.

**Validates: Requirements 14.1, 14.2, 14.3, 14.4, 14.5, 14.6, 14.7**

### Property 14: Spec Artifact Traceability

*For any* specification with plan and tasks, all references between artifacts SHALL be valid and bidirectional (requirements trace to design, design traces to tasks).

**Validates: Requirements 2.7, 2.10**

### Property 15: Error Handling Consistency

*For any* error condition in any crate, the error SHALL be properly propagated with a descriptive message and SHALL not cause panics in library code.

**Validates: Requirements 12.8**

## Error Handling

### Error Types

```rust
// Shared error types across crates
#[derive(Debug, thiserror::Error)]
pub enum DxError {
    #[error("Configuration error: {0}")]
    Config(#[from] ConfigError),
    
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    
    #[error("Parse error at {location}: {message}")]
    Parse { location: String, message: String },
    
    #[error("Validation error: {0}")]
    Validation(String),
    
    #[error("Sync error for {editor}: {message}")]
    Sync { editor: String, message: String },
    
    #[error("Template error: {0}")]
    Template(String),
    
    #[error("DCP protocol error: {0}")]
    Protocol(String),
    
    #[error("Security error: {0}")]
    Security(String),
}
```

### Error Recovery Strategies

1. **Configuration Errors**: Provide default values where safe, suggest fixes
2. **Sync Errors**: Continue with other editors, report failures at end
3. **Template Errors**: Show preview of error location, suggest corrections
4. **DCP Errors**: Fall back to MCP compatibility mode if available

## Testing Strategy

### Unit Tests

- Test individual functions and modules in isolation
- Focus on edge cases and error conditions
- Use mock implementations for external dependencies

### Property-Based Tests

Using `proptest` for Rust and `fast-check` for TypeScript:

```rust
// Example property test for rule sync
proptest! {
    #[test]
    fn rule_sync_roundtrip(rules in arb_ruleset()) {
        // Feature: dx-unified-tooling, Property 1: Rule Sync Round-Trip
        let drv = rules.to_drv()?;
        let markdown = drv.to_markdown()?;
        let roundtrip = markdown.to_drv()?.to_ruleset()?;
        prop_assert_eq!(rules, roundtrip);
    }
}
```

### Integration Tests

- Test CLI commands end-to-end
- Test VS Code extension with mock CLI
- Test cross-crate operations

### Test Configuration

- Minimum 100 iterations per property test
- Each property test tagged with design document reference
- CI runs full test suite on every PR

## Performance Considerations

### Binary Formats

- Use DX ∞ format for all persistent data (73% smaller than JSON)
- Zero-copy parsing via memory mapping
- SIMD-accelerated string operations

### Caching

- Template compilation cached in `.dx/cache/`
- Rule sync state cached to avoid redundant writes
- DCP tool schemas cached for O(1) dispatch

### Benchmarks

```rust
// Required benchmarks
criterion_group!(
    benches,
    bench_rule_sync,
    bench_template_generation,
    bench_dcp_dispatch,
    bench_trigger_matching,
);
```

## Migration Path

### From Standalone Binaries

1. Existing `driven`, `dx-generator`, and `dcp` binaries continue to work
2. `dx` CLI provides unified interface
3. Configuration files are compatible

### From MCP to DCP

1. Use `dx dcp convert` to migrate schemas
2. Run in hybrid mode during transition
3. Gradually migrate clients to native DCP

## File Structure

```
.driven/
├── config.toml           # Main configuration
├── rules.drv             # Binary rules (source of truth)
├── rules.md              # Human-readable rules
├── constitution.md       # Project governance
├── specs/
│   └── 001-feature/
│       ├── spec.md
│       ├── plan.md
│       └── tasks.md
├── hooks/
│   └── update-tests.toml
├── steering/
│   └── rust-guidelines.md
└── templates/
    └── custom/

.dx/
├── templates/            # Generator templates
├── cache/                # Compiled templates, sync state
└── stats.json            # Generation metrics
```
