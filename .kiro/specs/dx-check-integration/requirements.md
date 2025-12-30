# DX Check Integration Spec - Requirements

## Brutal Truth Assessment

### Current State Analysis

**The Good:**
- Solid architecture with Binary Rule Fusion Engine concept
- Uses oxc parser (fast, modern)
- Has dx-serializer integration for binary rule loading (0.70ns claim)
- Comprehensive CLI with multiple output formats
- LSP server implementation exists
- VS Code extension integration started
- 270+ rules across 15 languages (impressive scope)
- Parallel execution with rayon
- SIMD pattern scanner concept

**The Bad (Brutal Truths):**

1. **ISOLATED CRATE - NOT INTEGRATED**
   - `crates/check/Cargo.toml` declares `[workspace]` - it's a STANDALONE workspace
   - NOT part of the main dx workspace at root `Cargo.toml`
   - Cannot share dependencies with other dx crates properly
   - dx-cli does NOT include dx-check as a dependency

2. **EDITION 2024 DOESN'T EXIST**
   - `edition = "2024"` in Cargo.toml is INVALID
   - Rust 2024 edition doesn't exist yet (as of Dec 2025)
   - Should be `edition = "2021"`

3. **BENCHMARK CLAIMS UNVERIFIED**
   - "100-200x faster than ESLint" - no reproducible benchmarks
   - "5-8x faster than Biome" - single benchmark file, not comprehensive
   - Performance claims need independent verification

4. **LSP SERVER INCOMPLETE**
   - Feature-gated behind `--features lsp`
   - Basic implementation, missing many LSP capabilities
   - No incremental parsing/analysis
   - No workspace symbol support

5. **RULE SYSTEM HALF-BAKED**
   - Only 8 built-in rules actually implemented
   - 270+ rules claim is from .dxs files, not actual implementations
   - Binary rule loading exists but rules don't execute
   - Rule compiler generates metadata, not executable rules

6. **NO CROSS-FILE ANALYSIS**
   - Each file analyzed in isolation
   - No import/export tracking
   - No type-aware linting
   - No project-wide semantic analysis

7. **CACHE SYSTEM INCOMPLETE**
   - AstCache struct exists but barely used
   - No actual cache invalidation strategy
   - Memory-mapped files mentioned but not implemented

8. **PLUGIN SYSTEM IS PLACEHOLDER**
   - PluginLoader exists but doesn't load anything
   - Marketplace client is stub code
   - Cloud sync is placeholder

9. **CI INTEGRATION BASIC**
   - Generates config files but no actual CI testing
   - No GitHub Actions workflow in repo

10. **EXTENSION INTEGRATION FRAGILE**
    - Looks for binary in specific paths
    - No bundled binary distribution
    - LSP client may fail silently

---

## Requirements for Production-Ready Integration

### REQ-1: Workspace Integration
- [ ] REQ-1.1: Remove standalone `[workspace]` from `crates/check/Cargo.toml`
- [ ] REQ-1.2: Add dx-check to root `Cargo.toml` workspace members
- [ ] REQ-1.3: Fix edition to `2021` (valid Rust edition)
- [ ] REQ-1.4: Share common dependencies via workspace inheritance
- [ ] REQ-1.5: Ensure dx-check builds with main workspace

### REQ-2: CLI Integration
- [ ] REQ-2.1: Add `dx check` subcommand to dx-cli
- [ ] REQ-2.2: Integrate with dx-serializer for rule loading
- [ ] REQ-2.3: Share configuration with other dx tools
- [ ] REQ-2.4: Unified output formatting across dx tools
- [ ] REQ-2.5: Add `dx check` to dx-cli help and documentation

### REQ-3: Extension Integration
- [ ] REQ-3.1: Bundle dx-check binary with extension (or download on first use)
- [ ] REQ-3.2: Improve LSP client error handling
- [ ] REQ-3.3: Add status bar indicator for dx-check status
- [ ] REQ-3.4: Integrate with existing dx extension diagnostics
- [ ] REQ-3.5: Add dx-check settings to extension configuration
- [ ] REQ-3.6: Support workspace-level dx.toml configuration

### REQ-4: Serializer Integration
- [ ] REQ-4.1: Use dx-serializer for all rule metadata storage
- [ ] REQ-4.2: Binary rule format (.dxm) for fast loading
- [ ] REQ-4.3: Human-readable rule format (.dxs) for editing
- [ ] REQ-4.4: Watch mode for rule hot-reloading
- [ ] REQ-4.5: Compression support for rule bundles

### REQ-5: Rule System Completion
- [ ] REQ-5.1: Implement actual rule execution from binary format
- [ ] REQ-5.2: Add rule configuration schema validation
- [ ] REQ-5.3: Support rule severity overrides
- [ ] REQ-5.4: Implement rule auto-fix execution
- [ ] REQ-5.5: Add rule documentation generation

### REQ-6: LSP Server Enhancement
- [ ] REQ-6.1: Implement textDocument/didOpen properly
- [ ] REQ-6.2: Implement textDocument/didChange with debouncing
- [ ] REQ-6.3: Implement textDocument/codeAction for fixes
- [ ] REQ-6.4: Implement textDocument/hover for rule docs
- [ ] REQ-6.5: Add workspace/configuration support
- [ ] REQ-6.6: Implement incremental document sync

### REQ-7: Testing & Quality
- [ ] REQ-7.1: Add integration tests for CLI
- [ ] REQ-7.2: Add LSP protocol tests
- [ ] REQ-7.3: Add benchmark suite with reproducible results
- [ ] REQ-7.4: Add CI workflow for dx-check
- [ ] REQ-7.5: Add code coverage reporting

### REQ-8: Documentation
- [ ] REQ-8.1: Update README with accurate claims
- [ ] REQ-8.2: Add rule documentation
- [ ] REQ-8.3: Add configuration guide
- [ ] REQ-8.4: Add extension usage guide
- [ ] REQ-8.5: Add contribution guide for rules

---

## Priority Matrix

| Priority | Requirement | Effort | Impact |
|----------|-------------|--------|--------|
| P0 | REQ-1.1-1.5 (Workspace) | Medium | Critical |
| P0 | REQ-1.3 (Fix edition) | Low | Critical |
| P1 | REQ-2.1-2.2 (CLI) | Medium | High |
| P1 | REQ-3.1-3.2 (Extension) | Medium | High |
| P2 | REQ-4.1-4.3 (Serializer) | High | Medium |
| P2 | REQ-6.1-6.4 (LSP) | High | High |
| P3 | REQ-5.1-5.4 (Rules) | High | Medium |
| P3 | REQ-7.1-7.4 (Testing) | Medium | Medium |

---

## Success Criteria

1. `cargo build` from root workspace builds dx-check
2. `dx check .` works from dx-cli
3. VS Code extension shows dx-check diagnostics
4. Rules load from dx-serializer binary format
5. All existing tests pass
6. No regression in build times
