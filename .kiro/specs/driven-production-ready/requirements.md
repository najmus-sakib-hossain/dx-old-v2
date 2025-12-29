# Requirements Document

## Introduction

This document specifies the requirements for making the `driven` crate production-ready, matching and exceeding the capabilities of BMAD-METHOD and Spec-Kit while fully integrating with the DX ecosystem (DX Serializer, DX Markdown, DCP).

## Glossary

- **Driven**: The AI-assisted development orchestrator crate
- **DCP**: Development Context Protocol - our MCP competitor with 10-1000x performance
- **DX_Serializer**: Our binary-first serializer with 0.70ns field access
- **DX_Markdown**: Our next-generation documentation format
- **Agent_Hook**: Automated trigger that executes agent actions on events
- **Agent_Steering**: Configuration that guides agent behavior and responses
- **System_Information**: Runtime context about the development environment
- **DCP_Server**: Our high-performance alternative to MCP servers
- **BMAD_METHOD**: Reference implementation with 21 agents and 50+ workflows

## Requirements

### Requirement 1: DX Ecosystem Integration

**User Story:** As a developer, I want Driven to use our DX ecosystem components, so that we have consistent, high-performance serialization and documentation across all tools.

#### Acceptance Criteria

1. THE Driven SHALL use DX_Serializer for all configuration file parsing and serialization
2. THE Driven SHALL use DX_Serializer for binary rule format (.drv) encoding/decoding
3. THE Driven SHALL use DX_Markdown for all documentation generation and parsing
4. WHEN loading configuration files, THE Driven SHALL support DX LLM format as the primary format
5. WHEN saving configuration files, THE Driven SHALL output DX LLM format by default
6. THE Driven SHALL maintain backward compatibility with JSON, YAML, and TOML via DX_Serializer converters

### Requirement 2: DCP Server Support

**User Story:** As a developer, I want Driven to support DCP servers as our MCP competitor, so that I can use high-performance binary protocol for AI tool communication.

#### Acceptance Criteria

1. THE Driven SHALL integrate with the DCP crate for server communication
2. THE Driven SHALL support DCP's Binary Message Envelope (BME) protocol
3. THE Driven SHALL support DCP's Zero-Copy Tool Invocation (ZCTI)
4. THE Driven SHALL maintain MCP compatibility via DCP's McpAdapter
5. WHEN a DCP server is available, THE Driven SHALL prefer DCP over MCP for 10-1000x performance
6. THE Driven SHALL support DCP capability manifests for fine-grained permissions
7. THE Driven SHALL support DCP's Ed25519 signing for secure tool definitions

### Requirement 3: Agent Hooks System

**User Story:** As a developer, I want to automate repetitive tasks with smart triggers, so that I can focus on creative work while routine tasks happen automatically.

#### Acceptance Criteria

1. THE Driven SHALL support event-based agent hooks that trigger on file changes
2. THE Driven SHALL support event-based agent hooks that trigger on git operations
3. THE Driven SHALL support event-based agent hooks that trigger on build events
4. THE Driven SHALL support event-based agent hooks that trigger on test results
5. THE Driven SHALL support manual agent hooks triggered by user commands
6. THE Driven SHALL support scheduled agent hooks triggered by time intervals
7. WHEN an agent hook triggers, THE Driven SHALL execute the configured agent action
8. THE Driven SHALL support hook conditions to filter when hooks should fire
9. THE Driven SHALL support hook chaining where one hook can trigger another
10. THE Driven SHALL persist hook configurations in DX LLM format

### Requirement 4: Agent Steering System

**User Story:** As a developer, I want to guide agent behavior and responses, so that AI assistants follow my project's conventions and preferences.

#### Acceptance Criteria

1. THE Driven SHALL support steering files that define agent behavior rules
2. THE Driven SHALL support always-included steering rules that apply to all interactions
3. THE Driven SHALL support conditional steering rules that apply based on file patterns
4. THE Driven SHALL support manual steering rules that users can invoke explicitly
5. WHEN an agent interaction occurs, THE Driven SHALL inject relevant steering rules into context
6. THE Driven SHALL support steering rule inheritance from parent directories
7. THE Driven SHALL support steering rule overrides at project level
8. THE Driven SHALL store steering configurations in `.driven/steering/*.md` format
9. THE Driven SHALL support file references in steering rules via `#[[file:<path>]]` syntax

### Requirement 5: System Information Provider

**User Story:** As a developer, I want Driven to provide comprehensive system information to agents, so that AI assistants understand my development environment.

#### Acceptance Criteria

1. THE System_Information SHALL detect and report operating system details
2. THE System_Information SHALL detect and report shell environment
3. THE System_Information SHALL detect and report installed programming languages and versions
4. THE System_Information SHALL detect and report package managers (cargo, npm, pip, etc.)
5. THE System_Information SHALL detect and report project structure and type
6. THE System_Information SHALL detect and report git repository status
7. THE System_Information SHALL detect and report available build tools
8. THE System_Information SHALL detect and report test frameworks
9. THE System_Information SHALL cache system information with configurable TTL
10. WHEN system information changes, THE System_Information SHALL invalidate relevant cache entries

### Requirement 6: Comprehensive Agent Library

**User Story:** As a developer, I want access to specialized AI agents for different development tasks, so that I get expert assistance for each type of work.

#### Acceptance Criteria

1. THE Driven SHALL provide at least 15 specialized agent personas matching BMAD capabilities
2. THE Driven SHALL provide a PM (Product Manager) agent for requirements and planning
3. THE Driven SHALL provide an Architect agent for system design
4. THE Driven SHALL provide a Developer agent for implementation
5. THE Driven SHALL provide a UX_Designer agent for user experience
6. THE Driven SHALL provide a Test_Architect agent for testing strategy
7. THE Driven SHALL provide an Analyst agent for research and analysis
8. THE Driven SHALL provide a Tech_Writer agent for documentation
9. THE Driven SHALL provide a Scrum_Master agent for agile processes
10. THE Driven SHALL provide a Security_Auditor agent for security review
11. THE Driven SHALL provide a Performance_Engineer agent for optimization
12. THE Driven SHALL support custom agent definitions via YAML configuration
13. THE Driven SHALL support agent composition where agents can delegate to other agents

### Requirement 7: Comprehensive Workflow Library

**User Story:** As a developer, I want access to guided workflows for common development tasks, so that I follow best practices consistently.

#### Acceptance Criteria

1. THE Driven SHALL provide at least 30 guided workflows matching BMAD capabilities
2. THE Driven SHALL provide Analysis phase workflows (brainstorming, research, product brief)
3. THE Driven SHALL provide Planning phase workflows (PRD, UX design, tech spec)
4. THE Driven SHALL provide Solutioning phase workflows (architecture, epics, stories)
5. THE Driven SHALL provide Implementation phase workflows (sprint planning, code review, retrospective)
6. THE Driven SHALL provide Quick Flow workflows for bug fixes and small features
7. THE Driven SHALL support step-based workflow execution with checkpoints
8. THE Driven SHALL support workflow branching based on conditions
9. THE Driven SHALL support workflow templates with variable substitution
10. THE Driven SHALL track workflow progress and allow resumption

### Requirement 8: Scale-Adaptive Intelligence

**User Story:** As a developer, I want Driven to automatically adjust its approach based on project complexity, so that I get appropriate guidance for any task size.

#### Acceptance Criteria

1. THE Driven SHALL detect project scale (bug fix, feature, product, enterprise)
2. WHEN scale is "bug fix", THE Driven SHALL use Quick Flow with minimal planning
3. WHEN scale is "feature", THE Driven SHALL use standard workflow with tech spec
4. WHEN scale is "product", THE Driven SHALL use full BMAD workflow with PRD and architecture
5. WHEN scale is "enterprise", THE Driven SHALL use governance-enhanced workflow with compliance
6. THE Driven SHALL allow manual scale override by user
7. THE Driven SHALL provide scale recommendations based on project analysis

### Requirement 9: Module System

**User Story:** As a developer, I want to create and share custom modules, so that I can extend Driven with domain-specific capabilities.

#### Acceptance Criteria

1. THE Driven SHALL support custom module installation
2. THE Driven SHALL support module dependencies and version management
3. THE Driven SHALL support module manifests in DX LLM format
4. THE Driven SHALL support module agents, workflows, templates, and resources
5. THE Driven SHALL support module uninstallation without affecting core functionality
6. THE Driven SHALL support module updates with backward compatibility
7. THE Driven SHALL isolate module resources to prevent conflicts

### Requirement 10: Production Quality Standards

**User Story:** As a developer, I want Driven to meet production quality standards, so that I can rely on it for professional development work.

#### Acceptance Criteria

1. THE Driven SHALL have at least 80% test coverage
2. THE Driven SHALL pass all clippy lints without warnings
3. THE Driven SHALL have comprehensive documentation for all public APIs
4. THE Driven SHALL have property-based tests for all serialization round-trips
5. THE Driven SHALL have integration tests for all CLI commands
6. THE Driven SHALL have benchmarks for all performance-critical operations
7. THE Driven SHALL remove all `#![allow(dead_code)]` and implement or remove unused code
8. THE Driven SHALL have error messages that are actionable and helpful
