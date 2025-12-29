# Requirements Document

## Introduction

This specification defines the integration of three core DX crates—**Driven** (AI-assisted development orchestrator), **Generator** (binary template engine), and **DCP** (Development Context Protocol)—into the main `dx-cli` binary and the root VS Code extension. The goal is to create a unified, production-ready tooling ecosystem that provides:

1. **Driven**: Universal AI rule synchronization across editors, spec-driven development workflows (inspired by BMAD-METHOD and spec-kit), agent hooks, and steering capabilities
2. **Generator**: Trigger-based code generation with binary templates, watch mode, and VS Code UI integration
3. **DCP**: High-performance binary protocol for AI tool communication, replacing MCP with 10-1000x performance improvements

## Glossary

- **Driven**: AI-assisted development orchestrator that synchronizes AI rules across multiple editors and provides spec-driven development workflows
- **Generator**: Binary template engine for code generation with SIMD scanning and XOR patching
- **DCP**: Development Context Protocol - a binary-first protocol designed to replace MCP (Model Context Protocol)
- **DX_CLI**: The unified command-line interface for the DX ecosystem
- **DX_Extension**: The VS Code extension providing UI for DX tools
- **BMAD_METHOD**: Build More, Architect Dreams - a methodology with specialized AI agents and guided workflows
- **Spec_Kit**: GitHub's specification-driven development toolkit
- **Agent_Hook**: Automated triggers that execute agent actions based on events
- **Steering_File**: Configuration files that provide context and instructions for AI interactions
- **MCP**: Model Context Protocol - the JSON-RPC based protocol that DCP replaces
- **BME**: Binary Message Envelope - DCP's 8-byte fixed header format
- **Template_Trigger**: A pattern in code that triggers automatic generation

## Requirements

### Requirement 1: Driven CLI Integration

**User Story:** As a developer, I want to use driven commands through the dx-cli, so that I can manage AI rules and spec-driven workflows from a single unified interface.

#### Acceptance Criteria

1. WHEN a user runs `dx driven init`, THE DX_CLI SHALL initialize a driven configuration in the current project with default settings
2. WHEN a user runs `dx driven init -i`, THE DX_CLI SHALL launch an interactive setup wizard for driven configuration
3. WHEN a user runs `dx driven sync`, THE DX_CLI SHALL synchronize rules to all configured editors (Cursor, Copilot, Windsurf, Claude, Aider, Cline)
4. WHEN a user runs `dx driven sync --watch`, THE DX_CLI SHALL continuously watch for rule changes and auto-sync to editors
5. WHEN a user runs `dx driven convert <input> <output>`, THE DX_CLI SHALL convert between rule formats (markdown, binary .drv, editor-specific)
6. WHEN a user runs `dx driven template list`, THE DX_CLI SHALL display all available templates (personas, projects, standards, workflows)
7. WHEN a user runs `dx driven template apply <name>`, THE DX_CLI SHALL apply the specified template to the current project
8. WHEN a user runs `dx driven analyze`, THE DX_CLI SHALL perform project analysis and generate context rules
9. WHEN a user runs `dx driven validate`, THE DX_CLI SHALL validate rules for quality and consistency
10. WHEN a user runs `dx driven sign <file>`, THE DX_CLI SHALL sign a .drv file with Ed25519 for integrity verification

### Requirement 2: Driven Spec-Driven Development (BMAD/Spec-Kit Integration)

**User Story:** As a developer, I want spec-driven development workflows similar to BMAD-METHOD and spec-kit, so that I can build high-quality software with structured AI assistance.

#### Acceptance Criteria

1. WHEN a user runs `dx driven spec init`, THE DX_CLI SHALL create a new specification with automatic feature numbering and branch creation
2. WHEN a user runs `dx driven spec specify <description>`, THE DX_CLI SHALL generate a structured specification from the description
3. WHEN a user runs `dx driven spec plan <tech-stack>`, THE DX_CLI SHALL create a technical implementation plan based on the specification
4. WHEN a user runs `dx driven spec tasks`, THE DX_CLI SHALL generate an executable task list from the implementation plan
5. WHEN a user runs `dx driven spec implement`, THE DX_CLI SHALL execute tasks according to the plan
6. WHEN a user runs `dx driven spec clarify`, THE DX_CLI SHALL run structured clarification workflow for underspecified areas
7. WHEN a user runs `dx driven spec analyze`, THE DX_CLI SHALL perform cross-artifact consistency and coverage analysis
8. THE Driven_Spec_System SHALL support constitution files for project governance principles
9. THE Driven_Spec_System SHALL enforce template-driven quality through structured prompts
10. THE Driven_Spec_System SHALL maintain traceability between requirements, design, and implementation

### Requirement 3: Driven Agent Hooks

**User Story:** As a developer, I want to create agent hooks that trigger automated actions, so that I can automate repetitive AI-assisted tasks.

#### Acceptance Criteria

1. WHEN a user runs `dx driven hooks list`, THE DX_CLI SHALL display all configured agent hooks
2. WHEN a user runs `dx driven hooks create <name>`, THE DX_CLI SHALL create a new agent hook with interactive configuration
3. WHEN a user runs `dx driven hooks enable <name>`, THE DX_CLI SHALL enable the specified hook
4. WHEN a user runs `dx driven hooks disable <name>`, THE DX_CLI SHALL disable the specified hook
5. THE Agent_Hook_System SHALL support file-save triggers that execute on specific file patterns
6. THE Agent_Hook_System SHALL support manual triggers activated by user action
7. THE Agent_Hook_System SHALL support session triggers that execute on new chat sessions
8. THE Agent_Hook_System SHALL support message triggers that execute on agent messages
9. WHEN a hook is triggered, THE Agent_Hook_System SHALL execute the configured action (shell command or agent message)
10. THE Agent_Hook_System SHALL persist hook configurations in `.driven/hooks/` directory

### Requirement 4: Driven Steering Files

**User Story:** As a developer, I want to manage steering files that provide context to AI interactions, so that I can maintain consistent AI behavior across my project.

#### Acceptance Criteria

1. WHEN a user runs `dx driven steering list`, THE DX_CLI SHALL display all steering files with their inclusion mode
2. WHEN a user runs `dx driven steering create <name>`, THE DX_CLI SHALL create a new steering file with template
3. WHEN a user runs `dx driven steering edit <name>`, THE DX_CLI SHALL open the steering file for editing
4. THE Steering_System SHALL support "always" inclusion mode for files included in all interactions
5. THE Steering_System SHALL support "fileMatch" inclusion mode with glob patterns
6. THE Steering_System SHALL support "manual" inclusion mode for user-triggered inclusion
7. THE Steering_System SHALL support file references via `#[[file:<path>]]` syntax
8. THE Steering_System SHALL store steering files in `.driven/steering/` directory

### Requirement 5: Generator CLI Integration

**User Story:** As a developer, I want to use generator commands through the dx-cli, so that I can generate code from templates efficiently.

#### Acceptance Criteria

1. WHEN a user runs `dx gen run <template> --param key=value`, THE DX_CLI SHALL generate code from the specified template with parameters
2. WHEN a user runs `dx gen run <template> --dry-run`, THE DX_CLI SHALL preview generation without writing files
3. WHEN a user runs `dx gen list`, THE DX_CLI SHALL display all available templates with metadata
4. WHEN a user runs `dx gen list --category <cat>`, THE DX_CLI SHALL filter templates by category
5. WHEN a user runs `dx gen compile <input> -o <output>`, THE DX_CLI SHALL compile a template to binary .dxt format
6. WHEN a user runs `dx gen scaffold <bundle>`, THE DX_CLI SHALL generate multi-file project scaffolds
7. WHEN a user runs `dx gen watch`, THE DX_CLI SHALL watch for trigger patterns and auto-generate
8. WHEN a user runs `dx gen stats`, THE DX_CLI SHALL display generation metrics and token savings
9. WHEN a user runs `dx gen registry search <query>`, THE DX_CLI SHALL search the template registry
10. WHEN a user runs `dx gen registry install <template>`, THE DX_CLI SHALL install a template from the registry

### Requirement 6: Generator Trigger System

**User Story:** As a developer, I want trigger-based code generation, so that I can generate code by typing patterns in my editor.

#### Acceptance Criteria

1. WHEN a trigger pattern (e.g., `//gen:component`) is detected, THE Generator SHALL invoke the corresponding template
2. THE Trigger_System SHALL support configurable trigger patterns via `dx.toml`
3. THE Trigger_System SHALL support parameter extraction from trigger patterns
4. THE Trigger_System SHALL support file-based triggers that generate on file creation
5. THE Trigger_System SHALL support schema-based triggers that generate from JSON/YAML schemas
6. WHEN a trigger is processed, THE Generator SHALL apply XOR patching for incremental updates
7. THE Trigger_System SHALL preserve protected regions marked with `// @dx:preserve`

### Requirement 7: DCP CLI Integration

**User Story:** As a developer, I want to use DCP commands through the dx-cli, so that I can manage high-performance AI tool communication.

#### Acceptance Criteria

1. WHEN a user runs `dx dcp serve --port <port>`, THE DX_CLI SHALL start a DCP server on the specified port
2. WHEN a user runs `dx dcp convert --input <mcp> --output <dcp>`, THE DX_CLI SHALL convert MCP schemas to DCP format
3. WHEN a user runs `dx dcp info`, THE DX_CLI SHALL display protocol information and capabilities
4. WHEN a user runs `dx dcp validate <message>`, THE DX_CLI SHALL validate a DCP message
5. WHEN a user runs `dx dcp bench`, THE DX_CLI SHALL run performance benchmarks comparing DCP vs MCP
6. THE DCP_Server SHALL maintain full MCP backward compatibility via JSON-RPC adapter
7. THE DCP_Server SHALL support hybrid mode running both protocols simultaneously
8. THE DCP_Server SHALL provide O(1) tool dispatch via binary trie router

### Requirement 8: DCP Tool Management

**User Story:** As a developer, I want to manage DCP tools and capabilities, so that I can configure AI tool communication for my project.

#### Acceptance Criteria

1. WHEN a user runs `dx dcp tools list`, THE DX_CLI SHALL display all registered tools with their capabilities
2. WHEN a user runs `dx dcp tools register <schema>`, THE DX_CLI SHALL register a new tool from schema
3. WHEN a user runs `dx dcp tools invoke <tool> <args>`, THE DX_CLI SHALL invoke a tool with zero-copy invocation
4. WHEN a user runs `dx dcp tools sign <tool>`, THE DX_CLI SHALL sign a tool definition with Ed25519
5. THE DCP_Tool_System SHALL support capability manifests with bitset-based permissions
6. THE DCP_Tool_System SHALL support replay protection with nonce-based validation
7. THE DCP_Tool_System SHALL provide lock-free streaming via ring buffer

### Requirement 9: VS Code Extension - Driven Panel

**User Story:** As a developer, I want a VS Code panel for driven features, so that I can manage AI rules and specs through a visual interface.

#### Acceptance Criteria

1. WHEN the DX_Extension is activated, THE Extension SHALL display a "Driven" accordion panel in the explorer
2. THE Driven_Panel SHALL display five sections: Rules, Specs, Hooks, Steering, and Templates
3. WHEN a user clicks on Rules section, THE Extension SHALL show rule sync status for each editor
4. WHEN a user clicks on Specs section, THE Extension SHALL show active specifications with workflow status
5. WHEN a user clicks on Hooks section, THE Extension SHALL show configured hooks with enable/disable toggles
6. WHEN a user clicks on Steering section, THE Extension SHALL show steering files with inclusion mode indicators
7. WHEN a user clicks on Templates section, THE Extension SHALL show available templates with apply buttons
8. THE Driven_Panel SHALL provide quick actions for init, sync, and validate operations
9. WHEN a user right-clicks a spec, THE Extension SHALL show context menu with specify, plan, tasks, implement actions
10. THE Driven_Panel SHALL display real-time sync status in the status bar

### Requirement 10: VS Code Extension - Generator Panel

**User Story:** As a developer, I want a VS Code panel for generator features, so that I can manage templates and triggers through a visual interface.

#### Acceptance Criteria

1. WHEN the DX_Extension is activated, THE Extension SHALL display a "Generator" accordion panel in the explorer
2. THE Generator_Panel SHALL display sections: Templates, Triggers, and Stats
3. WHEN a user clicks on Templates section, THE Extension SHALL show available templates with generate buttons
4. WHEN a user clicks on Triggers section, THE Extension SHALL show configured triggers with their patterns and target templates
5. WHEN a user clicks on Stats section, THE Extension SHALL show generation metrics (count, tokens saved, time)
6. THE Generator_Panel SHALL support drag-and-drop template application to folders
7. WHEN a user hovers over a trigger pattern in code, THE Extension SHALL show preview of generated output
8. THE Generator_Panel SHALL provide inline code actions for trigger patterns
9. WHEN generation completes, THE Extension SHALL show token savings notification
10. THE Generator_Panel SHALL support template parameter input via quick pick UI

### Requirement 11: VS Code Extension - DCP Panel

**User Story:** As a developer, I want a VS Code panel for DCP features, so that I can manage AI tool communication through a visual interface similar to MCP.

#### Acceptance Criteria

1. WHEN the DX_Extension is activated, THE Extension SHALL display a "DCP" accordion panel in the explorer
2. THE DCP_Panel SHALL display sections: Servers, Tools, and Resources
3. WHEN a user clicks on Servers section, THE Extension SHALL show DCP server status with start/stop controls
4. WHEN a user clicks on Tools section, THE Extension SHALL show registered tools with invoke buttons
5. WHEN a user clicks on Resources section, THE Extension SHALL show available resources with access controls
6. THE DCP_Panel SHALL display real-time performance metrics (latency, message size, throughput)
7. WHEN a user clicks a tool, THE Extension SHALL show tool schema and parameter input form
8. THE DCP_Panel SHALL support tool invocation with result preview
9. THE DCP_Panel SHALL show MCP compatibility status and migration suggestions
10. THE DCP_Panel SHALL provide quick actions for server management and tool registration

### Requirement 12: Production-Ready Codebase Quality

**User Story:** As a maintainer, I want the driven, generator, and dcp crates to be production-ready, so that they can be reliably used in professional environments.

#### Acceptance Criteria

1. THE Driven_Crate SHALL have comprehensive test coverage with unit tests and property-based tests
2. THE Generator_Crate SHALL have comprehensive test coverage with unit tests and property-based tests
3. THE DCP_Crate SHALL have comprehensive test coverage with unit tests and property-based tests
4. THE Crates SHALL follow Rust idioms and best practices (no unwrap in library code, proper error handling)
5. THE Crates SHALL have complete API documentation with examples
6. THE Crates SHALL pass clippy with no warnings
7. THE Crates SHALL have benchmarks for performance-critical operations
8. THE Crates SHALL support graceful error handling with descriptive error messages
9. THE Crates SHALL have CHANGELOG.md documenting all changes
10. THE Crates SHALL have README.md with usage examples and API reference

### Requirement 13: Configuration and Persistence

**User Story:** As a developer, I want unified configuration for driven, generator, and dcp, so that I can manage all settings in one place.

#### Acceptance Criteria

1. THE DX_CLI SHALL support configuration via `dx.toml` in project root
2. THE Configuration_System SHALL support driven settings under `[driven]` section
3. THE Configuration_System SHALL support generator settings under `[generator]` section
4. THE Configuration_System SHALL support dcp settings under `[dcp]` section
5. THE Configuration_System SHALL support environment variable overrides
6. THE Configuration_System SHALL support user-level configuration in `~/.dx/config.toml`
7. WHEN configuration is invalid, THE DX_CLI SHALL provide clear error messages with suggestions
8. THE Configuration_System SHALL support configuration validation via `dx config validate`

### Requirement 14: Cross-Crate Integration

**User Story:** As a developer, I want driven, generator, and dcp to work together seamlessly, so that I can use them as an integrated toolchain.

#### Acceptance Criteria

1. THE Driven_Crate SHALL use Generator for template-based rule generation
2. THE Driven_Crate SHALL use DCP for high-performance agent communication
3. THE Generator_Crate SHALL support driven templates for spec generation
4. THE DCP_Crate SHALL support driven tool definitions for AI rule management
5. WHEN a spec is created, THE System SHALL optionally generate scaffolding via Generator
6. WHEN an agent hook executes, THE System SHALL use DCP for efficient message passing
7. THE Integration SHALL share common binary formats (DX ∞) across crates
