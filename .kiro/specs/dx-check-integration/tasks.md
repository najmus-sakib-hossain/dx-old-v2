# DX Check Integration Spec - Implementation Tasks

## Task Overview

```
Total Tasks: 25
Estimated Effort: 5 weeks
Priority: P0 (Critical for ecosystem coherence)
```

---

## Phase 1: Foundation (Critical Fixes)

### Task 1: Fix Cargo.toml Edition
- **File:** `crates/check/Cargo.toml`
- **Change:** `edition = "2024"` → `edition = "2021"`
- **Reason:** Rust 2024 edition doesn't exist
- **Effort:** 5 minutes
- **Risk:** None

### Task 2: Remove Standalone Workspace Declaration
- **File:** `crates/check/Cargo.toml`
- **Change:** Remove `[workspace]` section
- **Reason:** Prevents integration with main workspace
- **Effort:** 5 minutes
- **Risk:** Low - may need dependency adjustments

### Task 3: Add dx-check to Root Workspace
- **File:** `Cargo.toml` (root)
- **Change:** Add `"crates/check"` to workspace members
- **Effort:** 10 minutes
- **Risk:** Medium - may expose dependency conflicts

### Task 4: Update Dependencies to Workspace Inheritance
- **File:** `crates/check/Cargo.toml`
- **Changes:**
  ```toml
  version.workspace = true
  edition.workspace = true
  authors.workspace = true
  license.workspace = true
  repository.workspace = true
  
  [dependencies]
  serde = { workspace = true, features = ["derive"] }
  tokio = { workspace = true, features = ["full"] }
  # etc.
  ```
- **Effort:** 30 minutes
- **Risk:** Medium - version mismatches possible

### Task 5: Verify Build from Root
- **Command:** `cargo build -p dx-check`
- **Acceptance:** Build succeeds without errors
- **Effort:** 15 minutes (debugging if needed)

---

## Phase 2: CLI Integration

### Task 6: Create Check Commands Module
- **File:** `crates/cli/src/commands/check.rs` (new)
- **Content:**
  ```rust
  use clap::Subcommand;
  use anyhow::Result;
  use std::path::PathBuf;
  
  #[derive(Subcommand)]
  pub enum CheckCommands {
      /// Check files for lint issues
      Lint {
          #[arg(default_value = ".")]
          paths: Vec<PathBuf>,
          #[arg(short, long)]
          fix: bool,
          #[arg(short, long, default_value = "pretty")]
          format: String,
      },
      /// List available rules
      Rules,
      /// Show rule details
      Rule {
          name: String,
      },
      /// Analyze project
      Analyze {
          #[arg(default_value = ".")]
          path: PathBuf,
      },
  }
  
  impl CheckCommands {
      pub async fn execute(self) -> Result<()> {
          match self {
              Self::Lint { paths, fix, format } => {
                  // Delegate to dx-check library
                  todo!()
              }
              Self::Rules => {
                  // List rules
                  todo!()
              }
              Self::Rule { name } => {
                  // Show rule
                  todo!()
              }
              Self::Analyze { path } => {
                  // Analyze project
                  todo!()
              }
          }
      }
  }
  ```
- **Effort:** 2 hours

### Task 7: Add dx-check Dependency to CLI
- **File:** `crates/cli/Cargo.toml`
- **Change:** Add `dx-check = { path = "../check" }`
- **Effort:** 5 minutes

### Task 8: Register Check Commands in Main
- **File:** `crates/cli/src/main.rs`
- **Changes:**
  ```rust
  // Add to imports
  use commands::check::CheckCommands;
  
  // Add to Commands enum
  #[command(subcommand)]
  Check(CheckCommands),
  
  // Add to match
  Commands::Check(cmd) => cmd.execute().await,
  ```
- **Effort:** 15 minutes

### Task 9: Implement Check Command Execution
- **File:** `crates/cli/src/commands/check.rs`
- **Implementation:** Wire up to dx_check::Checker
- **Effort:** 2 hours

### Task 10: Add Output Formatting
- **File:** `crates/cli/src/commands/check.rs`
- **Features:**
  - Pretty terminal output (colored)
  - JSON output
  - GitHub Actions annotations
- **Effort:** 1 hour

---

## Phase 3: Extension Enhancement

### Task 11: Create Status Bar Component
- **File:** `extension/src/check/statusBar.ts` (new)
- **Features:**
  - Show dx-check status (running/stopped/error)
  - Show diagnostic counts
  - Click to show rules panel
- **Effort:** 2 hours

### Task 12: Improve LSP Client Error Handling
- **File:** `extension/src/check/client.ts`
- **Changes:**
  - Add retry logic for server start
  - Show user-friendly error messages
  - Add "Install dx-check" prompt
  - Handle server crashes gracefully
- **Effort:** 3 hours

### Task 13: Add Binary Download/Bundle Logic
- **File:** `extension/src/check/binary.ts` (new)
- **Features:**
  - Check for bundled binary first
  - Download from GitHub releases if missing
  - Platform detection (win32, darwin, linux)
  - Progress indicator during download
- **Effort:** 4 hours

### Task 14: Integrate with Extension Diagnostics
- **File:** `extension/src/check/diagnostics.ts` (new)
- **Features:**
  - Convert LSP diagnostics to VS Code format
  - Add code actions for fixes
  - Show rule documentation on hover
- **Effort:** 3 hours

### Task 15: Add Extension Settings
- **File:** `extension/package.json`
- **Changes:** Add/update settings:
  ```json
  "dx.check.enable": true,
  "dx.check.executablePath": "",
  "dx.check.lintOnSave": true,
  "dx.check.lintOnType": true,
  "dx.check.lintDelay": 300,
  "dx.check.autoFix": false,
  "dx.check.severity.error": ["no-eval", "no-debugger"],
  "dx.check.severity.warn": ["no-console"],
  "dx.check.severity.off": []
  ```
- **Effort:** 1 hour

---

## Phase 4: Serializer Integration

### Task 16: Define Binary Rule Schema
- **File:** `crates/check/src/rules/schema.rs`
- **Content:** Define DX format for rules
- **Effort:** 2 hours

### Task 17: Implement Rule Loader
- **File:** `crates/check/src/rules/loader.rs` (new)
- **Features:**
  - Load rules from .dxm binary format
  - Use dx-serializer for zero-copy access
  - Cache loaded rules in memory
- **Effort:** 4 hours

### Task 18: Update Rule Compiler
- **File:** `crates/check/src/rules/compiler.rs`
- **Changes:**
  - Output to dx-serializer machine format
  - Generate rule index for fast lookup
  - Include rule metadata
- **Effort:** 3 hours

### Task 19: Add Rule Hot-Reload
- **File:** `crates/check/src/watch.rs`
- **Features:**
  - Watch .dxs files for changes
  - Recompile on change
  - Notify LSP server of rule updates
- **Effort:** 2 hours

---

## Phase 5: Testing & Documentation

### Task 20: Add CLI Integration Tests
- **File:** `crates/cli/tests/check_integration.rs` (new)
- **Tests:**
  - `dx check` on clean project
  - `dx check` with errors
  - `dx check --fix`
  - `dx check --format json`
- **Effort:** 3 hours

### Task 21: Add LSP Protocol Tests
- **File:** `crates/check/tests/lsp_tests.rs` (new)
- **Tests:**
  - Initialize handshake
  - textDocument/didOpen
  - textDocument/publishDiagnostics
  - textDocument/codeAction
- **Effort:** 4 hours

### Task 22: Create Benchmark Suite
- **File:** `crates/check/benches/comparison.rs` (new)
- **Benchmarks:**
  - Single file lint time
  - Multi-file lint time
  - Rule loading time
  - Memory usage
- **Effort:** 3 hours

### Task 23: Update README
- **File:** `crates/check/README.md`
- **Changes:**
  - Remove unverified performance claims
  - Add accurate benchmarks
  - Document CLI integration
  - Document extension integration
- **Effort:** 2 hours

### Task 24: Add Configuration Guide
- **File:** `crates/check/docs/CONFIGURATION.md` (new)
- **Content:**
  - dx.toml format
  - Rule configuration
  - Extension settings
  - CLI options
- **Effort:** 2 hours

### Task 25: Add CI Workflow
- **File:** `.github/workflows/check.yml` (new)
- **Jobs:**
  - Build dx-check
  - Run tests
  - Run benchmarks
  - Build extension
- **Effort:** 2 hours

---

## Task Dependencies

```
Task 1 ─┬─► Task 2 ─┬─► Task 3 ─► Task 4 ─► Task 5
        │           │
        │           └─► Task 7 ─► Task 6 ─► Task 8 ─► Task 9 ─► Task 10
        │
        └─► Task 11 ─► Task 12 ─► Task 13 ─► Task 14 ─► Task 15
        
Task 5 ─► Task 16 ─► Task 17 ─► Task 18 ─► Task 19

Task 10 ─┬─► Task 20
         ├─► Task 21
         ├─► Task 22
         └─► Task 23 ─► Task 24 ─► Task 25
```

---

## Acceptance Criteria

### Phase 1 Complete When:
- [ ] `cargo build` from root succeeds
- [ ] `cargo test -p dx-check` passes
- [ ] No edition warnings

### Phase 2 Complete When:
- [ ] `dx check .` runs and produces output
- [ ] `dx check --fix` applies fixes
- [ ] `dx check --format json` outputs valid JSON

### Phase 3 Complete When:
- [ ] Extension shows dx-check status in status bar
- [ ] Diagnostics appear in Problems panel
- [ ] Code actions work for fixable rules

### Phase 4 Complete When:
- [ ] Rules load from .dxm format
- [ ] Rule hot-reload works in watch mode
- [ ] dx-serializer integration verified

### Phase 5 Complete When:
- [ ] All tests pass
- [ ] Benchmarks documented
- [ ] CI workflow green
- [ ] Documentation complete

---

## Estimated Timeline

| Week | Phase | Tasks | Deliverable |
|------|-------|-------|-------------|
| 1 | Foundation | 1-5 | dx-check builds with workspace |
| 2 | CLI | 6-10 | `dx check` command works |
| 3 | Extension | 11-15 | VS Code integration complete |
| 4 | Serializer | 16-19 | Binary rule loading works |
| 5 | Polish | 20-25 | Tests, docs, CI complete |
