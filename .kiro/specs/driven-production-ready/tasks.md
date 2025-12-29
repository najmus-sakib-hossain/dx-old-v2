# Implementation Plan: Driven Production Ready

## Overview

This implementation plan transforms the `driven` crate into a production-ready AI-assisted development orchestrator. Tasks are organized by component with property-based tests integrated throughout.

## Tasks

- [x] 1. DX Ecosystem Integration
  - [x] 1.1 Add DX Serializer dependency and remove legacy serializers
    - Update Cargo.toml to add `dx-serializer` dependency
    - Remove `serde_json`, `serde_yaml`, `toml` dependencies (keep serde for derive)
    - _Requirements: 1.1, 1.2_

  - [x] 1.2 Implement DxSerializable trait for core types
    - Create `src/dx_integration/mod.rs` with DxSerializable trait
    - Implement for DrivenConfig, RuleSet, EditorConfig
    - _Requirements: 1.1, 1.4, 1.5_

  - [x] 1.3 Write property test for DX LLM round-trip
    - **Property 1: DX Serializer Round-Trip Consistency**
    - **Validates: Requirements 1.1, 1.2, 1.4, 1.5**

  - [x] 1.4 Implement DX Machine format for binary rules
    - Update `src/format/encoder.rs` to use DX Machine format
    - Update `src/format/decoder.rs` to use DX Machine format
    - _Requirements: 1.2_

  - [x] 1.5 Write property test for DX Machine round-trip
    - **Property 2: DX Machine Format Round-Trip Consistency**
    - **Validates: Requirements 1.2**

  - [x] 1.6 Add DX Markdown dependency and integrate
    - Update Cargo.toml to add `dx-markdown` dependency
    - Update documentation generation to use DX Markdown
    - _Requirements: 1.3_

  - [x] 1.7 Implement legacy format converters
    - Create converters for JSON, YAML, TOML via DX Serializer
    - Maintain backward compatibility for existing configs
    - _Requirements: 1.6_

  - [x] 1.8 Write property test for legacy format compatibility
    - **Property 3: Legacy Format Backward Compatibility**
    - **Validates: Requirements 1.6**

- [x] 2. Checkpoint - DX Integration Complete
  - Ensure all DX integration tests pass, ask the user if questions arise.

- [x] 3. DCP Server Integration
  - [x] 3.1 Add DCP dependency and create client module
    - Update Cargo.toml to add `dcp` dependency
    - Create `src/dcp/mod.rs` with DcpClient struct
    - _Requirements: 2.1_

  - [x] 3.2 Implement Binary Message Envelope support
    - Implement BME encoding/decoding in DcpClient
    - Support all message types (Tool, Resource, Prompt, Response, Error, Stream)
    - _Requirements: 2.2_

  - [x] 3.3 Write property test for BME round-trip
    - **Property 4: DCP Binary Message Envelope Round-Trip**
    - **Validates: Requirements 2.2**

  - [x] 3.4 Implement Zero-Copy Tool Invocation
    - Add ZCTI support for tool calls
    - Use SharedArrayBuffer for argument passing
    - _Requirements: 2.3_

  - [x] 3.5 Implement MCP compatibility adapter
    - Integrate DCP's McpAdapter for JSON-RPC handling
    - Support seamless fallback to MCP when DCP unavailable
    - _Requirements: 2.4_

  - [x] 3.6 Write property test for MCP compatibility
    - **Property 5: DCP MCP Compatibility**
    - **Validates: Requirements 2.4**

  - [x] 3.7 Implement capability manifest support
    - Add CapabilityManifest parsing and enforcement
    - Support capability intersection for negotiation
    - _Requirements: 2.6_

  - [x] 3.8 Write property test for capability intersection
    - **Property 6: DCP Capability Manifest Intersection**
    - **Validates: Requirements 2.6**

  - [x] 3.9 Implement Ed25519 signing support
    - Add Ed25519Signer for tool definition signing
    - Support signature verification
    - _Requirements: 2.7_

  - [x] 3.10 Write property test for signature verification
    - **Property 7: Ed25519 Signature Verification**
    - **Validates: Requirements 2.7**

  - [x] 3.11 Implement DCP preference logic
    - Add logic to prefer DCP over MCP when available
    - Implement automatic fallback
    - _Requirements: 2.5_

- [x] 4. Checkpoint - DCP Integration Complete
  - Ensure all DCP tests pass, ask the user if questions arise.

- [ ] 5. Agent Hooks System
  - [x] 5.1 Create hooks module structure
    - Create `src/hooks/mod.rs` with AgentHook, HookTrigger, HookAction types
    - Define HookEngine struct
    - _Requirements: 3.1, 3.2, 3.3, 3.4, 3.5, 3.6_

  - [x] 5.2 Implement file change trigger
    - Integrate with notify crate for file watching
    - Support glob patterns for file matching
    - _Requirements: 3.1_

  - [x] 5.3 Implement git operation trigger
    - Detect git operations (commit, push, pull, merge, checkout, stash)
    - Use git hooks or file watching on .git directory
    - _Requirements: 3.2_

  - [x] 5.4 Implement build and test event triggers
    - Support build start/success/failure/warning events
    - Support test result filtering
    - _Requirements: 3.3, 3.4_

  - [x] 5.5 Implement manual and scheduled triggers
    - Add CLI command for manual hook triggering
    - Implement cron-based scheduling
    - _Requirements: 3.5, 3.6_

  - [x] 5.6 Write property test for event-based triggering
    - **Property 8: Event-Based Hook Triggering**
    - **Validates: Requirements 3.1, 3.2, 3.3, 3.4**

  - [x] 5.7 Implement hook conditions
    - Add expression parser for conditions
    - Support file properties (ext, path, size, etc.)
    - _Requirements: 3.8_

  - [x] 5.8 Write property test for condition filtering
    - **Property 9: Hook Condition Filtering**
    - **Validates: Requirements 3.8**

  - [x] 5.9 Implement hook chaining
    - Support chain field for sequential hook execution
    - Ensure proper ordering and error handling
    - _Requirements: 3.9_

  - [x] 5.10 Write property test for hook chaining
    - **Property 10: Hook Chaining Execution Order**
    - **Validates: Requirements 3.9**

  - [x] 5.11 Implement hook persistence in DX LLM format
    - Save hooks to `.driven/hooks/*.dx`
    - Load hooks on startup
    - _Requirements: 3.10_

  - [x] 5.12 Write property test for hook persistence
    - **Property 11: Hook Configuration Persistence**
    - **Validates: Requirements 3.10**

  - [ ] 5.13 Add CLI commands for hook management
    - `driven hook list` - List all hooks
    - `driven hook add` - Add new hook
    - `driven hook remove` - Remove hook
    - `driven hook trigger` - Manually trigger hook
    - _Requirements: 3.5, 3.7_

- [ ] 6. Checkpoint - Hooks System Complete
  - Ensure all hooks tests pass, ask the user if questions arise.

- [ ] 7. Agent Steering System
  - [ ] 7.1 Create steering module structure
    - Create `src/steering/mod.rs` with SteeringRule, SteeringInclusion types
    - Define SteeringEngine struct
    - _Requirements: 4.1_

  - [ ] 7.2 Implement steering rule loading
    - Load rules from `.driven/steering/*.md`
    - Parse front matter for inclusion type and pattern
    - _Requirements: 4.1, 4.8_

  - [ ] 7.3 Implement always-included rules
    - Rules with `inclusion: always` apply to all contexts
    - _Requirements: 4.2_

  - [ ] 7.4 Implement conditional rules (fileMatch)
    - Rules with `inclusion: fileMatch` apply based on pattern
    - Support glob patterns
    - _Requirements: 4.3_

  - [ ] 7.5 Implement manual rules
    - Rules with `inclusion: manual` invoked via `#key` syntax
    - _Requirements: 4.4_

  - [ ] 7.6 Write property test for steering rule application
    - **Property 12: Steering Rule Application**
    - **Validates: Requirements 4.1, 4.2, 4.3, 4.5**

  - [ ] 7.7 Implement rule inheritance
    - Walk up directory tree to find parent steering rules
    - Merge rules with child taking precedence
    - _Requirements: 4.6, 4.7_

  - [ ] 7.8 Write property test for rule inheritance
    - **Property 13: Steering Rule Inheritance**
    - **Validates: Requirements 4.6, 4.7**

  - [ ] 7.9 Implement file reference resolution
    - Parse `#[[file:<path>]]` syntax
    - Resolve and inline file contents
    - _Requirements: 4.9_

  - [ ] 7.10 Write property test for file reference resolution
    - **Property 14: Steering File Reference Resolution**
    - **Validates: Requirements 4.9**

  - [ ] 7.11 Implement context injection
    - Inject applicable steering rules into agent context
    - _Requirements: 4.5_

  - [ ] 7.12 Add CLI commands for steering management
    - `driven steer list` - List all steering rules
    - `driven steer add` - Add new steering rule
    - `driven steer test` - Test which rules apply to a file
    - _Requirements: 4.1_

- [ ] 8. Checkpoint - Steering System Complete
  - Ensure all steering tests pass, ask the user if questions arise.

- [ ] 9. System Information Provider
  - [ ] 9.1 Create sysinfo module structure
    - Create `src/sysinfo/mod.rs` with SystemInfo and related types
    - Define SystemInfoProvider struct
    - _Requirements: 5.1-5.8_

  - [ ] 9.2 Implement OS and shell detection
    - Detect OS name, version, architecture
    - Detect current shell environment
    - _Requirements: 5.1, 5.2_

  - [ ] 9.3 Implement language detection
    - Detect installed languages (Rust, Python, Node, Go, etc.)
    - Get version information
    - _Requirements: 5.3_

  - [ ] 9.4 Implement package manager detection
    - Detect cargo, npm, pip, go mod, etc.
    - _Requirements: 5.4_

  - [ ] 9.5 Implement project structure detection
    - Detect project type from marker files
    - Analyze directory structure
    - _Requirements: 5.5_

  - [ ] 9.6 Write property test for project type detection
    - **Property 17: Project Type Detection Accuracy**
    - **Validates: Requirements 5.5**

  - [ ] 9.7 Implement git status detection
    - Detect git repository status
    - Get branch, remote, dirty state
    - _Requirements: 5.6_

  - [ ] 9.8 Implement build tool and test framework detection
    - Detect available build tools
    - Detect test frameworks
    - _Requirements: 5.7, 5.8_

  - [ ] 9.9 Implement caching with TTL
    - Cache system info with configurable TTL
    - Return cached value within TTL
    - _Requirements: 5.9_

  - [ ] 9.10 Write property test for caching
    - **Property 15: System Information Caching**
    - **Validates: Requirements 5.9**

  - [ ] 9.11 Implement cache invalidation
    - Invalidate cache on relevant system changes
    - _Requirements: 5.10_

  - [ ] 9.12 Write property test for cache invalidation
    - **Property 16: System Information Cache Invalidation**
    - **Validates: Requirements 5.10**

- [ ] 10. Checkpoint - System Info Complete
  - Ensure all sysinfo tests pass, ask the user if questions arise.

- [ ] 11. Expanded Agent Library
  - [ ] 11.1 Refactor agent module structure
    - Create `src/agents/mod.rs` with Agent, AgentPersona types
    - Define AgentRegistry struct
    - _Requirements: 6.1_

  - [ ] 11.2 Implement 15 built-in agents
    - PM, Architect, Developer, UX Designer, Test Architect
    - Analyst, Tech Writer, Scrum Master, Security, Performance
    - DevOps, Data Engineer, Reviewer, Mentor, BMad Master
    - _Requirements: 6.2-6.11_

  - [ ] 11.3 Implement custom agent loading from YAML
    - Parse agent YAML definitions
    - Register custom agents in registry
    - _Requirements: 6.12_

  - [ ] 11.4 Write property test for custom agent loading
    - **Property 18: Custom Agent Definition Loading**
    - **Validates: Requirements 6.12**

  - [ ] 11.5 Implement agent delegation
    - Support delegates_to field for agent composition
    - Route delegation requests to specified agents
    - _Requirements: 6.13_

  - [ ] 11.6 Write property test for agent delegation
    - **Property 19: Agent Delegation**
    - **Validates: Requirements 6.13**

- [ ] 12. Checkpoint - Agent Library Complete
  - Ensure all agent tests pass, ask the user if questions arise.

- [ ] 13. Expanded Workflow Library
  - [ ] 13.1 Refactor workflow module structure
    - Create `src/workflows/mod.rs` with Workflow, WorkflowStep types
    - Define WorkflowEngine struct
    - _Requirements: 7.1_

  - [ ] 13.2 Implement Analysis phase workflows (4)
    - Brainstorming, Research, Product Brief, Competitive Analysis
    - _Requirements: 7.2_

  - [ ] 13.3 Implement Planning phase workflows (4)
    - PRD, UX Design, Tech Spec, API Design
    - _Requirements: 7.3_

  - [ ] 13.4 Implement Solutioning phase workflows (4)
    - Architecture, Epics and Stories, Implementation Readiness, Data Model
    - _Requirements: 7.4_

  - [ ] 13.5 Implement Implementation phase workflows (5)
    - Sprint Planning, Dev Story, Code Review, Retrospective, Sprint Status
    - _Requirements: 7.5_

  - [ ] 13.6 Implement Quick Flow workflows (3)
    - Quick Bug Fix, Quick Feature, Quick Refactor
    - _Requirements: 7.6_

  - [ ] 13.7 Implement additional workflows (10+)
    - Testing: Test Design, Test Automation, Test Review
    - Documentation: Document Project, API Documentation
    - DevOps: CI Setup, Deployment
    - And more to reach 30+ total
    - _Requirements: 7.1_

  - [ ] 13.8 Implement step-based execution with checkpoints
    - Execute workflow steps in order
    - Support checkpoint steps for user review
    - _Requirements: 7.7_

  - [ ] 13.9 Write property test for workflow execution
    - **Property 20: Workflow Step Execution**
    - **Validates: Requirements 7.7**

  - [ ] 13.10 Implement workflow branching
    - Support conditional branches in workflow steps
    - Evaluate conditions to determine next step
    - _Requirements: 7.8_

  - [ ] 13.11 Write property test for workflow branching
    - **Property 21: Workflow Branching**
    - **Validates: Requirements 7.8**

  - [ ] 13.12 Implement variable substitution
    - Support `{variable}` placeholders in templates
    - Substitute with workflow context values
    - _Requirements: 7.9_

  - [ ] 13.13 Write property test for variable substitution
    - **Property 22: Workflow Variable Substitution**
    - **Validates: Requirements 7.9**

  - [ ] 13.14 Implement progress tracking and resumption
    - Persist workflow progress to disk
    - Allow resumption from last checkpoint
    - _Requirements: 7.10_

  - [ ] 13.15 Write property test for progress persistence
    - **Property 23: Workflow Progress Persistence**
    - **Validates: Requirements 7.10**

- [ ] 14. Checkpoint - Workflow Library Complete
  - Ensure all workflow tests pass, ask the user if questions arise.

- [ ] 15. Scale-Adaptive Intelligence
  - [ ] 15.1 Create scale module structure
    - Create `src/scale/mod.rs` with ProjectScale, ScaleDetector types
    - _Requirements: 8.1_

  - [ ] 15.2 Implement scale analyzers
    - FileSizeAnalyzer, ComplexityAnalyzer, DependencyAnalyzer
    - TeamSizeAnalyzer, HistoryAnalyzer
    - _Requirements: 8.1_

  - [ ] 15.3 Implement scale detection logic
    - Combine analyzer results to determine scale
    - Return confidence score and reasoning
    - _Requirements: 8.1_

  - [ ] 15.4 Write property test for scale detection
    - **Property 24: Scale Detection Consistency**
    - **Validates: Requirements 8.1**

  - [ ] 15.5 Implement scale-adaptive workflow selection
    - Bug fix → Quick Flow
    - Feature → Standard workflow with tech spec
    - Product → Full BMAD with PRD and architecture
    - Enterprise → Governance-enhanced workflow
    - _Requirements: 8.2, 8.3, 8.4, 8.5_

  - [ ] 15.6 Write property test for workflow selection
    - **Property 25: Scale-Adaptive Workflow Selection**
    - **Validates: Requirements 8.2, 8.3, 8.4, 8.5**

  - [ ] 15.7 Implement manual scale override
    - Allow user to override detected scale
    - _Requirements: 8.6_

  - [ ] 15.8 Implement scale recommendations
    - Generate recommendations based on project analysis
    - _Requirements: 8.7_

- [ ] 16. Checkpoint - Scale Intelligence Complete
  - Ensure all scale tests pass, ask the user if questions arise.

- [ ] 17. Module System
  - [ ] 17.1 Create modules module structure
    - Create `src/modules/mod.rs` with Module, ModuleDependency types
    - Define ModuleManager struct
    - _Requirements: 9.1_

  - [ ] 17.2 Implement module manifest parsing
    - Parse module manifests in DX LLM format
    - Validate manifest structure
    - _Requirements: 9.3_

  - [ ] 17.3 Implement module installation
    - Install module from path or URL
    - Copy resources to `.driven/modules/`
    - _Requirements: 9.1_

  - [ ] 17.4 Implement dependency resolution
    - Resolve module dependencies
    - Install dependencies before module
    - _Requirements: 9.2_

  - [ ] 17.5 Write property test for dependency resolution
    - **Property 27: Module Dependency Resolution**
    - **Validates: Requirements 9.2**

  - [ ] 17.6 Implement module uninstallation
    - Remove module resources
    - Preserve core functionality
    - _Requirements: 9.5_

  - [ ] 17.7 Implement module updates
    - Update module to new version
    - Maintain backward compatibility
    - _Requirements: 9.6_

  - [ ] 17.8 Implement resource isolation
    - Isolate module resources to prevent conflicts
    - Namespace module agents, workflows, templates
    - _Requirements: 9.7_

  - [ ] 17.9 Write property test for module isolation
    - **Property 26: Module Installation Isolation**
    - **Validates: Requirements 9.7**

  - [ ] 17.10 Add CLI commands for module management
    - `driven module install` - Install module
    - `driven module uninstall` - Uninstall module
    - `driven module list` - List installed modules
    - `driven module update` - Update module
    - _Requirements: 9.1, 9.5, 9.6_

- [ ] 18. Checkpoint - Module System Complete
  - Ensure all module tests pass, ask the user if questions arise.

- [ ] 19. Production Quality Cleanup
  - [ ] 19.1 Remove all `#![allow(dead_code)]` directives
    - Implement or remove all unused code
    - _Requirements: 10.7_

  - [ ] 19.2 Add comprehensive documentation
    - Document all public APIs
    - Add examples to documentation
    - _Requirements: 10.3_

  - [ ] 19.3 Add integration tests for CLI commands
    - Test all CLI commands end-to-end
    - _Requirements: 10.5_

  - [ ] 19.4 Add benchmarks for performance-critical operations
    - Benchmark serialization, DCP communication, hook triggering
    - _Requirements: 10.6_

  - [ ] 19.5 Improve error messages
    - Make all error messages actionable and helpful
    - _Requirements: 10.8_

  - [ ] 19.6 Run clippy and fix all warnings
    - Ensure clean clippy output
    - _Requirements: 10.2_

  - [ ] 19.7 Verify test coverage
    - Ensure at least 80% test coverage
    - _Requirements: 10.1_

- [ ] 20. Final Checkpoint - Production Ready
  - Ensure all tests pass, all clippy warnings resolved, documentation complete.
  - Ask the user for final review.

## Notes

- All tasks including property-based tests are required for comprehensive coverage
- Each task references specific requirements for traceability
- Checkpoints ensure incremental validation
- Property tests validate universal correctness properties (27 total)
- Unit tests validate specific examples and edge cases
