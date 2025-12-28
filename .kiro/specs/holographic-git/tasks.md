# Implementation Plan: Holographic Git

## Overview

This implementation plan breaks down the Holographic Git feature into discrete, incremental tasks. The implementation spans three components: dx-markdown (Rust), dx-cli (Rust), and the VSCode extension (TypeScript). Each task builds on previous work, ensuring no orphaned code.

## Tasks

- [x] 1. Git Module Setup in dx-markdown
  - [x] 1.1 Create git module structure in `crates/markdown/src/git/`
    - Create `mod.rs` with submodule declarations
    - Create `clean.rs`, `smudge.rs`, `detect.rs`, `init.rs`, `sync.rs` files
    - Add `git` module export to `crates/markdown/src/lib.rs`
    - _Requirements: 1.1, 2.1_

  - [x] 1.2 Implement format detection in `detect.rs`
    - Define `DetectedFormat` enum (Dxm, Markdown, Binary, Unknown)
    - Implement `detect_format()` function checking magic bytes and patterns
    - Check for DXMB magic bytes (Binary)
    - Check for `@dxm|` or `N|` patterns (DXM)
    - Check for `#` or `[` patterns (Markdown)
    - _Requirements: 1.9, 2.8_

  - [x] 1.3 Write property test for format detection
    - **Property 3: Format Detection Idempotence**
    - **Validates: Requirements 1.9, 2.8**

- [x] 2. Clean Filter Implementation
  - [x] 2.1 Implement CleanFilter struct in `clean.rs`
    - Define `CleanFilter` struct with `max_size` field
    - Define `FilterError` enum with all error variants
    - Implement `new()` constructor with default 100MB limit
    - _Requirements: 1.1, 14.4_

  - [x] 2.2 Implement DXM to Markdown conversion
    - Implement `dxm_to_markdown()` method
    - Convert headers: `N|Title` → `# Title` (N # characters)
    - Convert inline styles: `text!` → `**text**`, `text/` → `*text*`, etc.
    - Convert code blocks: `@lang ... @` → triple backticks
    - Convert tables: `#t(schema)` → GFM pipe tables
    - Convert semantic blocks to GitHub admonition syntax
    - _Requirements: 1.3, 1.4, 1.5, 1.7, 1.8_

  - [x] 2.3 Implement reference expansion
    - Expand all `^key` references to full URLs inline
    - Remove reference definition section from output
    - _Requirements: 1.6_

  - [x] 2.4 Write property test for reference expansion
    - **Property 4: Reference Expansion Completeness**
    - **Validates: Requirements 1.6**

  - [x] 2.5 Implement stdin/stdout processing
    - Implement `process()` method reading from stdin
    - Validate input size against max_size limit
    - Validate UTF-8 encoding
    - Write converted output to stdout
    - _Requirements: 1.1, 1.2, 14.1, 14.4_

  - [x] 2.6 Write property test for clean filter round trip
    - **Property 1: Clean-Smudge Round Trip** (clean direction)
    - **Validates: Requirements 1.2, 1.3-1.8**

- [x] 3. Checkpoint - Clean Filter Complete
  - Ensure all clean filter tests pass, ask the user if questions arise.

- [x] 4. Smudge Filter Implementation
  - [x] 4.1 Implement SmudgeFilter struct in `smudge.rs`
    - Define `SmudgeFilter` struct with `max_size` and `auto_refs` fields
    - Implement `new()` constructor with defaults
    - _Requirements: 2.1_

  - [x] 4.2 Implement Markdown to DXM conversion
    - Implement `markdown_to_dxm()` method
    - Convert headers: `# Title` → `1|Title`
    - Convert inline styles: `**text**` → `text!`, `*text*` → `text/`, etc.
    - Convert code blocks: triple backticks → `@lang ... @`
    - Convert tables: GFM pipe tables → `#t(schema)` format
    - _Requirements: 2.3, 2.4, 2.5, 2.7_

  - [x] 4.3 Implement reference auto-generation
    - Detect repeated URLs (appearing 2+ times)
    - Generate sequential reference keys (A, B, C, ...)
    - Replace repeated URLs with `^key` references
    - Add reference definitions section
    - _Requirements: 2.6_

  - [x] 4.4 Write property test for reference auto-generation
    - **Property 5: Reference Auto-Generation**
    - **Validates: Requirements 2.6**

  - [x] 4.5 Implement graceful degradation
    - On parse error, pass through original content
    - Log warning to stderr
    - Return success (don't break git operations)
    - _Requirements: 2.9_

  - [x] 4.6 Implement stdin/stdout processing
    - Implement `process()` method reading from stdin
    - Validate input size and UTF-8
    - Write converted output to stdout
    - _Requirements: 2.1, 2.2, 14.2_

  - [x] 4.7 Write property test for smudge filter round trip
    - **Property 2: Smudge-Clean Round Trip**
    - **Validates: Requirements 2.2, 9.3**

- [x] 5. Checkpoint - Smudge Filter Complete
  - Ensure all smudge filter tests pass, ask the user if questions arise.

- [x] 6. Round Trip and Validation Properties
  - [x] 6.1 Write property test for header level preservation
    - **Property 10: Header Level Preservation**
    - **Validates: Requirements 1.3, 2.3**

  - [x] 6.2 Write property test for code block preservation
    - **Property 11: Code Block Content Preservation**
    - **Validates: Requirements 1.5, 2.5**

  - [x] 6.3 Write property test for CommonMark validity
    - **Property 7: CommonMark Validity**
    - **Validates: Requirements 9.3**

  - [x] 6.4 Write property test for filter input validation
    - **Property 8: Filter Input Validation**
    - **Validates: Requirements 14.1, 14.2, 14.3, 14.4**

- [x] 7. Repository Initialization
  - [x] 7.1 Implement RepoInitializer in `init.rs`
    - Define `RepoInitializer` struct with config fields
    - Define `InitResult` and `InitError` types
    - Implement `new()` constructor
    - _Requirements: 3.1-3.7_

  - [x] 7.2 Implement git filter configuration
    - Implement `configure_filters()` method
    - Run `git config filter.dxm.clean "dx dxm clean"`
    - Run `git config filter.dxm.smudge "dx dxm smudge"`
    - Run `git config diff.dxm.textconv "dx dxm text-view"`
    - Support `--global` flag for user-level config
    - _Requirements: 3.1, 3.2, 3.5, 11.1, 11.2_

  - [x] 7.3 Implement .gitattributes update
    - Implement `update_gitattributes()` method
    - Append `*.dxm filter=dxm diff=dxm text` if not present
    - Preserve existing content
    - _Requirements: 3.3, 3.6_

  - [x] 7.4 Implement .dx/config creation
    - Implement `create_dx_config()` method
    - Create `.dx/` directory if not exists
    - Write config with `dxm_enabled=true`
    - _Requirements: 3.4_

  - [x] 7.5 Implement pre-commit hook installation
    - Implement `install_hooks()` method
    - Create `.git/hooks/pre-commit` script
    - Make script executable
    - _Requirements: 8.5_

- [x] 8. Sync Command
  - [x] 8.1 Implement sync functionality in `sync.rs`
    - Define `SyncManager` struct
    - Implement `sync_all()` to find all .dxm files
    - Implement `sync_file()` to convert single file
    - Generate .md shadow file next to .dxm source
    - _Requirements: 8.1_

- [x] 9. CLI Commands
  - [x] 9.1 Add DXM commands to dx-cli
    - Add `DxmCommand` enum to `crates/cli/src/commands/dxm.rs`
    - Implement `clean` subcommand (stdin → stdout)
    - Implement `smudge` subcommand (stdin → stdout)
    - Implement `init` subcommand with `--global` and `--hooks` flags
    - Implement `sync` subcommand
    - _Requirements: 1.1, 2.1, 3.1-3.7, 8.1_

  - [x] 9.2 Implement text-view command
    - Implement `text-view` subcommand for semantic diffs
    - Convert DXM to human-readable format
    - Support colorized output when terminal supports it
    - _Requirements: 4.2, 4.3, 4.4_

  - [x] 9.3 Implement status command
    - Implement `status` subcommand
    - Check if git filters are configured
    - Check if .gitattributes has DXM rules
    - Report configuration status
    - _Requirements: 12.5_

  - [x] 9.4 Implement doctor command
    - Implement `doctor` subcommand
    - Diagnose common configuration issues
    - Check dx binary is in PATH
    - Check git version compatibility
    - _Requirements: 12.6_

- [x] 10. Checkpoint - CLI Complete
  - Ensure all CLI commands work correctly, ask the user if questions arise.

- [x] 11. VSCode Extension - Phantom Mode
  - [x] 11.1 Create `extension/src/phantomMode.ts`
    - Define `PhantomModeManager` class
    - Implement `enable()` method to hide .md files
    - Implement `disable()` method to show all files
    - Implement `toggle()` method
    - _Requirements: 5.1, 5.2, 5.4_

  - [x] 11.2 Implement file exclusion logic
    - Scan workspace for .dxm files
    - Build exclusion patterns for corresponding .md files
    - Update workspace `files.exclude` settings
    - Preserve user's existing exclusions
    - _Requirements: 5.3, 5.6_

  - [x] 11.3 Implement file watcher
    - Watch for .dxm file creation/deletion
    - Update exclusions when files change
    - Unhide .md when .dxm is deleted
    - _Requirements: 5.5_

  - [x] 11.4 Register phantom mode command
    - Register `dx.togglePhantomMode` command
    - Add command to command palette
    - _Requirements: 5.4_

- [x] 12. VSCode Extension - Binary Cache
  - [x] 12.1 Create `extension/src/binaryCache.ts`
    - Define `BinaryCacheManager` class
    - Implement `generateCache()` method
    - Create `.dx/cache/` directory
    - _Requirements: 7.1, 7.2, 7.3_

  - [x] 12.2 Implement cache generation on save
    - Hook into `onDidSaveTextDocument` event
    - Generate .dxb binary format
    - Generate .llm token-optimized format
    - _Requirements: 7.1, 7.2, 7.5_

  - [x] 12.3 Implement gitignore update
    - Add `.dx/cache/` to .gitignore if not present
    - _Requirements: 7.4_

  - [x] 12.4 Write property test for binary cache safety
    - **Property 9: Binary Cache Safety**
    - **Validates: Requirements 14.5**

- [x] 13. VSCode Extension - Hologram View
  - [x] 13.1 Create `extension/src/hologramView.ts`
    - Define `HologramViewProvider` class
    - Implement `resolveWebviewView()` method
    - Create HTML template for preview
    - _Requirements: 6.1, 6.2_

  - [x] 13.2 Implement live preview
    - Parse DXM document
    - Render to HTML
    - Update on document change
    - _Requirements: 6.2, 6.5_

  - [x] 13.3 Create `extension/src/tokenCounter.ts`
    - Define `TokenCounterStatusBar` class
    - Calculate DXM token count
    - Calculate equivalent MD token count
    - Display savings percentage
    - _Requirements: 6.3, 6.4_

  - [x] 13.4 Write property test for token efficiency
    - **Property 6: Token Efficiency**
    - **Validates: Requirements 6.4**

  - [x] 13.5 Implement code folding
    - Register folding range provider for .dxm files
    - Fold sections (headers)
    - Fold code blocks
    - _Requirements: 6.6_

- [x] 14. VSCode Extension - Settings
  - [x] 14.1 Add extension settings
    - Add `dx.phantomMode.enabled` setting
    - Add `dx.cache.enabled` setting
    - Add `dx.hologramView.mode` setting
    - _Requirements: 11.3, 11.4, 11.5_

  - [x] 14.2 Implement settings change handler
    - Watch for configuration changes
    - Apply changes without restart
    - _Requirements: 11.6_

- [-] 15. VSCode Extension - Integration
  - [x] 15.1 Wire up extension activation
    - Initialize PhantomModeManager
    - Initialize BinaryCacheManager
    - Initialize HologramViewProvider
    - Initialize TokenCounterStatusBar
    - Register all commands
    - _Requirements: All VSCode requirements_

  - [-] 15.2 Add error diagnostics
    - Parse DXM documents for errors
    - Display errors in Problems panel
    - Update on document change
    - _Requirements: 12.4_

- [ ] 16. Checkpoint - VSCode Extension Complete
  - Ensure all extension features work correctly, ask the user if questions arise.

- [ ] 17. Integration Testing
  - [ ] 17.1 Create integration test for full workflow
    - Test `dx dxm init` creates correct configuration
    - Test clean filter converts DXM to MD correctly
    - Test smudge filter converts MD to DXM correctly
    - Test pre-commit hook syncs files
    - _Requirements: 3.1-3.7, 8.1-8.4_

  - [ ] 17.2 Test graceful degradation
    - Test repository works without DX installed
    - Test filters pass through when DX not available
    - _Requirements: 9.1-9.5_

- [ ] 18. Final Checkpoint
  - Ensure all tests pass, ask the user if questions arise.
  - Run benchmarks to verify performance targets
  - Test end-to-end workflow with real git repository

## Notes

- All tasks including property-based tests are required
- Each task references specific requirements for traceability
- Checkpoints ensure incremental validation
- Property tests validate universal correctness properties
- Unit tests validate specific examples and edge cases
- The implementation uses Rust for core functionality and TypeScript for VSCode extension

