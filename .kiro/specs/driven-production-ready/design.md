# Design Document: Driven Production Ready

## Overview

This design transforms the `driven` crate from a 30% complete prototype into a production-ready AI-assisted development orchestrator that matches and exceeds BMAD-METHOD capabilities while fully integrating with the DX ecosystem.

The key architectural changes are:
1. Replace all serialization with DX Serializer
2. Integrate DCP for high-performance AI tool communication
3. Add Agent Hooks for automation
4. Add Agent Steering for behavior guidance
5. Expand agent library from 6 to 15+ specialized agents
6. Expand workflow library from 5 to 30+ guided workflows
7. Add scale-adaptive intelligence
8. Add module system for extensibility

## Architecture

```
┌─────────────────────────────────────────────────────────────────────────────┐
│                           Driven Architecture                                │
├─────────────────────────────────────────────────────────────────────────────┤
│                                                                              │
│  ┌─────────────────────────────────────────────────────────────────────┐    │
│  │                         CLI Layer (clap)                             │    │
│  │  init | sync | convert | template | analyze | validate | hook | steer│    │
│  └─────────────────────────────────────────────────────────────────────┘    │
│                                    │                                         │
│  ┌─────────────────────────────────┴─────────────────────────────────┐      │
│  │                         Core Engine                                │      │
│  │  ┌──────────┐ ┌──────────┐ ┌──────────┐ ┌──────────┐ ┌──────────┐ │      │
│  │  │  Parser  │ │ Emitter  │ │Templates │ │   Sync   │ │Validation│ │      │
│  │  └──────────┘ └──────────┘ └──────────┘ └──────────┘ └──────────┘ │      │
│  └───────────────────────────────────────────────────────────────────┘      │
│                                    │                                         │
│  ┌─────────────────────────────────┴─────────────────────────────────┐      │
│  │                      NEW: Agent System                             │      │
│  │  ┌──────────┐ ┌──────────┐ ┌──────────┐ ┌──────────┐ ┌──────────┐ │      │
│  │  │  Hooks   │ │ Steering │ │  Agents  │ │Workflows │ │  Scale   │ │      │
│  │  │  System  │ │  System  │ │  Library │ │  Library │ │ Adaptive │ │      │
│  │  └──────────┘ └──────────┘ └──────────┘ └──────────┘ └──────────┘ │      │
│  └───────────────────────────────────────────────────────────────────┘      │
│                                    │                                         │
│  ┌─────────────────────────────────┴─────────────────────────────────┐      │
│  │                      NEW: DX Integration                           │      │
│  │  ┌──────────────┐ ┌──────────────┐ ┌──────────────┐               │      │
│  │  │ DX Serializer│ │ DX Markdown  │ │     DCP      │               │      │
│  │  │  (dx-ser)    │ │   (dx-md)    │ │   Servers    │               │      │
│  │  └──────────────┘ └──────────────┘ └──────────────┘               │      │
│  └───────────────────────────────────────────────────────────────────┘      │
│                                    │                                         │
│  ┌─────────────────────────────────┴─────────────────────────────────┐      │
│  │                      Context & State                               │      │
│  │  ┌──────────┐ ┌──────────┐ ┌──────────┐ ┌──────────┐              │      │
│  │  │  System  │ │ Project  │ │  Module  │ │  Binary  │              │      │
│  │  │   Info   │ │ Context  │ │  System  │ │  Cache   │              │      │
│  │  └──────────┘ └──────────┘ └──────────┘ └──────────┘              │      │
│  └───────────────────────────────────────────────────────────────────┘      │
│                                                                              │
└─────────────────────────────────────────────────────────────────────────────┘
```

## Components and Interfaces

### 1. DX Serializer Integration

Replace all serialization dependencies with DX Serializer:

```rust
// Before (current)
use serde_json;
use serde_yaml;
use toml;

// After (new)
use dx_serializer::{
    DxDocument, DxLlmValue, DxSection,
    document_to_llm, llm_to_document,
    document_to_machine, machine_to_document,
};
```

**Interface:**

```rust
pub trait DxSerializable {
    fn to_dx_llm(&self) -> Result<String>;
    fn from_dx_llm(content: &str) -> Result<Self> where Self: Sized;
    fn to_dx_machine(&self) -> Result<Vec<u8>>;
    fn from_dx_machine(data: &[u8]) -> Result<Self> where Self: Sized;
}

impl DxSerializable for DrivenConfig { ... }
impl DxSerializable for RuleSet { ... }
impl DxSerializable for AgentHook { ... }
impl DxSerializable for SteeringRule { ... }
```

### 2. DCP Server Integration

```rust
pub mod dcp {
    use dcp::{
        DcpServer, ServerConfig, McpAdapter,
        BinaryMessageEnvelope, MessageType, Flags,
        CapabilityManifest, Ed25519Signer,
    };

    pub struct DcpClient {
        server: Option<DcpServer>,
        mcp_adapter: McpAdapter,
        capabilities: CapabilityManifest,
        signer: Option<Ed25519Signer>,
    }

    impl DcpClient {
        pub fn new() -> Self;
        pub fn connect(&mut self, endpoint: &str) -> Result<()>;
        pub fn invoke_tool(&self, tool_id: u32, args: &[u8]) -> Result<Vec<u8>>;
        pub fn invoke_tool_mcp(&self, request: &str) -> Result<String>;
        pub fn prefer_dcp(&self) -> bool;
    }
}
```

### 3. Agent Hooks System

```rust
pub mod hooks {
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct AgentHook {
        pub id: String,
        pub name: String,
        pub trigger: HookTrigger,
        pub condition: Option<HookCondition>,
        pub action: HookAction,
        pub enabled: bool,
        pub chain: Option<Vec<String>>, // IDs of hooks to trigger after
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub enum HookTrigger {
        FileChange { patterns: Vec<String> },
        GitOperation { operations: Vec<GitOp> },
        BuildEvent { events: Vec<BuildEvent> },
        TestResult { filter: TestFilter },
        Manual { command: String },
        Scheduled { cron: String },
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub enum GitOp {
        Commit, Push, Pull, Merge, Checkout, Stash,
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub enum BuildEvent {
        Start, Success, Failure, Warning,
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct HookCondition {
        pub expression: String, // e.g., "file.ext == 'rs' && file.path.contains('src')"
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct HookAction {
        pub agent: String,
        pub workflow: Option<String>,
        pub message: String,
        pub context: HashMap<String, String>,
    }

    pub struct HookEngine {
        hooks: Vec<AgentHook>,
        watcher: FileWatcher,
        executor: HookExecutor,
    }

    impl HookEngine {
        pub fn new() -> Self;
        pub fn load_hooks(&mut self, path: &Path) -> Result<()>;
        pub fn register_hook(&mut self, hook: AgentHook) -> Result<()>;
        pub fn unregister_hook(&mut self, id: &str) -> Result<()>;
        pub fn start(&mut self) -> Result<()>;
        pub fn stop(&mut self);
        pub fn trigger_manual(&self, command: &str) -> Result<()>;
    }
}
```

### 4. Agent Steering System

```rust
pub mod steering {
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct SteeringRule {
        pub id: String,
        pub name: String,
        pub inclusion: SteeringInclusion,
        pub content: String,
        pub file_references: Vec<FileReference>,
        pub priority: u8,
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub enum SteeringInclusion {
        Always,
        FileMatch { pattern: String },
        Manual { key: String },
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct FileReference {
        pub syntax: String, // "#[[file:<path>]]"
        pub path: PathBuf,
        pub resolved_content: Option<String>,
    }

    pub struct SteeringEngine {
        rules: Vec<SteeringRule>,
        inheritance_cache: HashMap<PathBuf, Vec<SteeringRule>>,
    }

    impl SteeringEngine {
        pub fn new() -> Self;
        pub fn load_steering(&mut self, project_root: &Path) -> Result<()>;
        pub fn get_rules_for_context(&self, context: &AgentContext) -> Vec<&SteeringRule>;
        pub fn resolve_file_references(&self, rule: &mut SteeringRule) -> Result<()>;
        pub fn inject_into_context(&self, context: &mut AgentContext) -> Result<()>;
    }
}
```

### 5. System Information Provider

```rust
pub mod sysinfo {
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct SystemInfo {
        pub os: OsInfo,
        pub shell: ShellInfo,
        pub languages: Vec<LanguageInfo>,
        pub package_managers: Vec<PackageManagerInfo>,
        pub project: ProjectInfo,
        pub git: Option<GitInfo>,
        pub build_tools: Vec<BuildToolInfo>,
        pub test_frameworks: Vec<TestFrameworkInfo>,
        pub cached_at: DateTime<Utc>,
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct OsInfo {
        pub name: String,
        pub version: String,
        pub arch: String,
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct LanguageInfo {
        pub name: String,
        pub version: String,
        pub path: PathBuf,
    }

    pub struct SystemInfoProvider {
        cache: Option<SystemInfo>,
        ttl: Duration,
    }

    impl SystemInfoProvider {
        pub fn new(ttl: Duration) -> Self;
        pub fn get(&mut self) -> Result<&SystemInfo>;
        pub fn refresh(&mut self) -> Result<()>;
        pub fn invalidate(&mut self);
        pub fn detect_os(&self) -> Result<OsInfo>;
        pub fn detect_shell(&self) -> Result<ShellInfo>;
        pub fn detect_languages(&self) -> Result<Vec<LanguageInfo>>;
        pub fn detect_project(&self, path: &Path) -> Result<ProjectInfo>;
    }
}
```

### 6. Expanded Agent Library

```rust
pub mod agents {
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct Agent {
        pub id: String,
        pub name: String,
        pub title: String,
        pub icon: String,
        pub persona: AgentPersona,
        pub capabilities: Vec<String>,
        pub workflows: Vec<String>,
        pub delegates_to: Vec<String>,
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct AgentPersona {
        pub role: String,
        pub identity: String,
        pub communication_style: String,
        pub principles: Vec<String>,
        pub traits: Vec<String>,
    }

    pub struct AgentRegistry {
        agents: HashMap<String, Agent>,
    }

    impl AgentRegistry {
        pub fn new() -> Self;
        pub fn load_builtin(&mut self);
        pub fn load_custom(&mut self, path: &Path) -> Result<()>;
        pub fn get(&self, id: &str) -> Option<&Agent>;
        pub fn list(&self) -> Vec<&Agent>;
        pub fn list_by_capability(&self, capability: &str) -> Vec<&Agent>;
    }

    // Built-in agents (15+)
    pub mod builtin {
        pub fn pm() -> Agent;           // Product Manager
        pub fn architect() -> Agent;    // System Architect
        pub fn developer() -> Agent;    // Developer
        pub fn ux_designer() -> Agent;  // UX Designer
        pub fn test_architect() -> Agent; // Test Architect
        pub fn analyst() -> Agent;      // Business Analyst
        pub fn tech_writer() -> Agent;  // Technical Writer
        pub fn scrum_master() -> Agent; // Scrum Master
        pub fn security() -> Agent;     // Security Auditor
        pub fn performance() -> Agent;  // Performance Engineer
        pub fn devops() -> Agent;       // DevOps Engineer
        pub fn data_engineer() -> Agent; // Data Engineer
        pub fn reviewer() -> Agent;     // Code Reviewer
        pub fn mentor() -> Agent;       // Technical Mentor
        pub fn bmad_master() -> Agent;  // BMad Master (orchestrator)
    }
}
```

### 7. Expanded Workflow Library

```rust
pub mod workflows {
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct Workflow {
        pub id: String,
        pub name: String,
        pub phase: WorkflowPhase,
        pub description: String,
        pub steps: Vec<WorkflowStep>,
        pub variables: HashMap<String, String>,
        pub checkpoints: Vec<String>,
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub enum WorkflowPhase {
        Analysis,
        Planning,
        Solutioning,
        Implementation,
        QuickFlow,
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct WorkflowStep {
        pub id: String,
        pub name: String,
        pub description: String,
        pub agent: String,
        pub actions: Vec<String>,
        pub condition: Option<String>,
        pub branches: Vec<WorkflowBranch>,
        pub is_checkpoint: bool,
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct WorkflowBranch {
        pub condition: String,
        pub next_step: String,
    }

    pub struct WorkflowEngine {
        workflows: HashMap<String, Workflow>,
        progress: HashMap<String, WorkflowProgress>,
    }

    impl WorkflowEngine {
        pub fn new() -> Self;
        pub fn load_builtin(&mut self);
        pub fn start(&mut self, workflow_id: &str) -> Result<WorkflowSession>;
        pub fn resume(&mut self, session_id: &str) -> Result<WorkflowSession>;
        pub fn execute_step(&mut self, session: &mut WorkflowSession) -> Result<StepResult>;
        pub fn get_progress(&self, session_id: &str) -> Option<&WorkflowProgress>;
    }

    // Built-in workflows (30+)
    pub mod builtin {
        // Analysis Phase
        pub fn brainstorming() -> Workflow;
        pub fn research() -> Workflow;
        pub fn product_brief() -> Workflow;
        pub fn competitive_analysis() -> Workflow;

        // Planning Phase
        pub fn prd() -> Workflow;
        pub fn ux_design() -> Workflow;
        pub fn tech_spec() -> Workflow;
        pub fn api_design() -> Workflow;

        // Solutioning Phase
        pub fn architecture() -> Workflow;
        pub fn epics_and_stories() -> Workflow;
        pub fn implementation_readiness() -> Workflow;
        pub fn data_model() -> Workflow;

        // Implementation Phase
        pub fn sprint_planning() -> Workflow;
        pub fn dev_story() -> Workflow;
        pub fn code_review() -> Workflow;
        pub fn retrospective() -> Workflow;
        pub fn sprint_status() -> Workflow;

        // Quick Flow
        pub fn quick_bug_fix() -> Workflow;
        pub fn quick_feature() -> Workflow;
        pub fn quick_refactor() -> Workflow;

        // Testing
        pub fn test_design() -> Workflow;
        pub fn test_automation() -> Workflow;
        pub fn test_review() -> Workflow;

        // Documentation
        pub fn document_project() -> Workflow;
        pub fn api_documentation() -> Workflow;

        // DevOps
        pub fn ci_setup() -> Workflow;
        pub fn deployment() -> Workflow;

        // And more...
    }
}
```

### 8. Scale-Adaptive Intelligence

```rust
pub mod scale {
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum ProjectScale {
        BugFix,      // Quick fix, minimal planning
        Feature,     // Standard feature, tech spec
        Product,     // Full product, PRD + architecture
        Enterprise,  // Governance, compliance
    }

    pub struct ScaleDetector {
        analyzers: Vec<Box<dyn ScaleAnalyzer>>,
    }

    impl ScaleDetector {
        pub fn new() -> Self;
        pub fn detect(&self, context: &ProjectContext) -> ProjectScale;
        pub fn recommend(&self, context: &ProjectContext) -> ScaleRecommendation;
    }

    pub struct ScaleRecommendation {
        pub detected_scale: ProjectScale,
        pub confidence: f32,
        pub reasoning: Vec<String>,
        pub suggested_workflows: Vec<String>,
    }

    pub trait ScaleAnalyzer {
        fn analyze(&self, context: &ProjectContext) -> Option<(ProjectScale, f32)>;
    }

    // Analyzers
    pub struct FileSizeAnalyzer;      // Lines of code, file count
    pub struct ComplexityAnalyzer;    // Cyclomatic complexity
    pub struct DependencyAnalyzer;    // Dependency count
    pub struct TeamSizeAnalyzer;      // Git contributors
    pub struct HistoryAnalyzer;       // Commit history patterns
}
```

### 9. Module System

```rust
pub mod modules {
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct Module {
        pub id: String,
        pub name: String,
        pub version: String,
        pub description: String,
        pub dependencies: Vec<ModuleDependency>,
        pub agents: Vec<String>,
        pub workflows: Vec<String>,
        pub templates: Vec<String>,
        pub resources: Vec<String>,
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct ModuleDependency {
        pub module_id: String,
        pub version_req: String,
    }

    pub struct ModuleManager {
        installed: HashMap<String, Module>,
        registry_path: PathBuf,
    }

    impl ModuleManager {
        pub fn new(registry_path: PathBuf) -> Self;
        pub fn install(&mut self, module_path: &Path) -> Result<()>;
        pub fn uninstall(&mut self, module_id: &str) -> Result<()>;
        pub fn update(&mut self, module_id: &str) -> Result<()>;
        pub fn list_installed(&self) -> Vec<&Module>;
        pub fn resolve_dependencies(&self, module: &Module) -> Result<Vec<&Module>>;
    }
}
```

## Data Models

### Configuration (DX LLM Format)

```
# .driven/config.dx
nm|driven-config
v|1.0

# Editors
ed.cursor|+
ed.copilot|+
ed.windsurf|-
ed.claude|+

# Sync
sync.watch|+
sync.source|.driven/rules.drv

# Scale
scale.auto|+
scale.default|feature

# DCP
dcp.enabled|+
dcp.prefer|+
dcp.endpoint|~
```

### Agent Hook (DX LLM Format)

```
# .driven/hooks/on-save.dx
nm|on-save-lint
trigger|file_change
patterns|*src/**/*.rs

condition|file.ext == 'rs'

action.agent|reviewer
action.workflow|quick-review
action.message|Review the changed file for issues

chain|*format-check,test-run
```

### Steering Rule (Markdown with Front Matter)

```markdown
---
inclusion: fileMatch
fileMatchPattern: "**/*.rs"
priority: 10
---

# Rust Code Standards

When working with Rust files:

- Use `thiserror` for library errors
- Use `anyhow` for application errors
- No `unwrap()` in library code
- Prefer `?` operator over `match` for error propagation

## References

#[[file:docs/rust-style-guide.md]]
#[[file:Cargo.toml]]
```

## Correctness Properties

*A property is a characteristic or behavior that should hold true across all valid executions of a system—essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.*

### Property 1: DX Serializer Round-Trip Consistency
*For any* valid DrivenConfig, RuleSet, AgentHook, or SteeringRule, serializing to DX LLM format and deserializing back SHALL produce an equivalent object.
**Validates: Requirements 1.1, 1.2, 1.4, 1.5**

### Property 2: DX Machine Format Round-Trip Consistency
*For any* valid binary rule set, encoding to DX Machine format and decoding back SHALL produce an equivalent rule set.
**Validates: Requirements 1.2**

### Property 3: Legacy Format Backward Compatibility
*For any* valid JSON, YAML, or TOML configuration, parsing via DX Serializer converters SHALL produce a valid DrivenConfig.
**Validates: Requirements 1.6**

### Property 4: DCP Binary Message Envelope Round-Trip
*For any* valid DCP message, encoding to BME format and decoding back SHALL produce an equivalent message.
**Validates: Requirements 2.2**

### Property 5: DCP MCP Compatibility
*For any* valid MCP JSON-RPC request, the McpAdapter SHALL produce a valid response that matches MCP protocol semantics.
**Validates: Requirements 2.4**

### Property 6: DCP Capability Manifest Intersection
*For any* two capability manifests, their intersection SHALL contain only capabilities present in both.
**Validates: Requirements 2.6**

### Property 7: Ed25519 Signature Verification
*For any* signed tool definition, verification with the correct public key SHALL succeed, and verification with any other key SHALL fail.
**Validates: Requirements 2.7**

### Property 8: Event-Based Hook Triggering
*For any* file change, git operation, build event, or test result that matches a hook's trigger pattern, the hook SHALL be triggered exactly once.
**Validates: Requirements 3.1, 3.2, 3.3, 3.4**

### Property 9: Hook Condition Filtering
*For any* hook with a condition, the hook action SHALL execute if and only if the condition evaluates to true.
**Validates: Requirements 3.8**

### Property 10: Hook Chaining Execution Order
*For any* hook chain, hooks SHALL execute in the specified order, and each subsequent hook SHALL only execute after the previous completes.
**Validates: Requirements 3.9**

### Property 11: Hook Configuration Persistence
*For any* hook configuration, saving and loading SHALL produce an equivalent configuration.
**Validates: Requirements 3.10**

### Property 12: Steering Rule Application
*For any* agent context, the steering engine SHALL inject all applicable rules based on inclusion type (always, fileMatch, manual).
**Validates: Requirements 4.1, 4.2, 4.3, 4.5**

### Property 13: Steering Rule Inheritance
*For any* directory hierarchy, steering rules SHALL inherit from parent directories with child rules taking precedence.
**Validates: Requirements 4.6, 4.7**

### Property 14: Steering File Reference Resolution
*For any* steering rule with file references, all `#[[file:<path>]]` references SHALL be resolved to their file contents.
**Validates: Requirements 4.9**

### Property 15: System Information Caching
*For any* system information request within TTL, the cached value SHALL be returned without re-detection.
**Validates: Requirements 5.9**

### Property 16: System Information Cache Invalidation
*For any* system change (e.g., new language installed), the relevant cache entries SHALL be invalidated on next access.
**Validates: Requirements 5.10**

### Property 17: Project Type Detection Accuracy
*For any* project with standard structure markers (Cargo.toml, package.json, etc.), the project type SHALL be correctly detected.
**Validates: Requirements 5.5**

### Property 18: Custom Agent Definition Loading
*For any* valid agent YAML definition, loading SHALL produce a functional Agent with all specified properties.
**Validates: Requirements 6.12**

### Property 19: Agent Delegation
*For any* agent with delegates_to configuration, delegation requests SHALL be routed to the specified agents.
**Validates: Requirements 6.13**

### Property 20: Workflow Step Execution
*For any* workflow, steps SHALL execute in order, respecting conditions and checkpoints.
**Validates: Requirements 7.7**

### Property 21: Workflow Branching
*For any* workflow step with branches, the correct branch SHALL be taken based on condition evaluation.
**Validates: Requirements 7.8**

### Property 22: Workflow Variable Substitution
*For any* workflow template with variables, all `{variable}` placeholders SHALL be replaced with their values.
**Validates: Requirements 7.9**

### Property 23: Workflow Progress Persistence
*For any* workflow session, progress SHALL be persisted and resumable after interruption.
**Validates: Requirements 7.10**

### Property 24: Scale Detection Consistency
*For any* project context, scale detection SHALL return a consistent scale based on project characteristics.
**Validates: Requirements 8.1**

### Property 25: Scale-Adaptive Workflow Selection
*For any* detected scale, the appropriate workflow set SHALL be selected (Quick Flow for bug fix, full BMAD for product, etc.).
**Validates: Requirements 8.2, 8.3, 8.4, 8.5**

### Property 26: Module Installation Isolation
*For any* installed module, its resources SHALL be isolated and not conflict with other modules or core functionality.
**Validates: Requirements 9.7**

### Property 27: Module Dependency Resolution
*For any* module with dependencies, all dependencies SHALL be resolved and installed before the module.
**Validates: Requirements 9.2**

## Error Handling

| Error Type | Handling Strategy |
|------------|-------------------|
| `DxSerializerError` | Wrap with context, suggest format fixes |
| `DcpConnectionError` | Fall back to MCP, log warning |
| `HookExecutionError` | Log error, continue with other hooks |
| `SteeringResolutionError` | Skip unresolvable references, warn user |
| `SystemInfoError` | Return partial info, mark missing fields |
| `WorkflowError` | Save progress, allow resume |
| `ModuleError` | Rollback installation, preserve state |

## Testing Strategy

### Unit Tests
- Test each component in isolation
- Focus on edge cases and error conditions
- Use mock implementations for external dependencies

### Property-Based Tests (proptest)
- All 27 correctness properties implemented as property tests
- Minimum 100 iterations per property
- Custom generators for complex types (Agent, Workflow, Hook)

### Integration Tests
- CLI command integration tests
- DCP server communication tests
- File system operations tests
- End-to-end workflow execution tests

### Benchmarks
- DX Serializer vs serde_json performance
- DCP vs MCP latency comparison
- Hook trigger latency
- Workflow execution time
