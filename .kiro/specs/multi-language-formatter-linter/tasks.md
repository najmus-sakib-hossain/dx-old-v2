# Implementation Plan: Multi-Language Formatter and Linter

## Overview

This implementation plan migrates multi-language formatter and linter integrations from the biome-based codebase to the new `crates/check` (dx-check) project. The implementation follows an incremental approach, building core infrastructure first, then adding language handlers one by one.

## Tasks

- [x] 1. Set up language module infrastructure
  - [x] 1.1 Create `src/languages/mod.rs` with LanguageHandler trait and FileProcessor
    - Define the `LanguageHandler` trait with `extensions()`, `format()`, `lint()`, `check()` methods
    - Define `FileStatus` enum (Changed, Unchanged, Ignored, Error)
    - Implement `FileProcessor` struct with handler registration and routing
    - _Requirements: 1.1, 1.2_
  - [x] 1.2 Create `src/languages/diagnostic.rs` with unified Diagnostic structure
    - Define `Diagnostic` struct with file_path, message, line, column, severity, category, rule
    - Define `Severity` enum (Error, Warning, Info)
    - Implement Display trait for formatted output
    - _Requirements: 11.1, 11.2, 11.3, 11.4_
  - [x] 1.3 Write property test for diagnostic structure completeness
    - **Property 4: Diagnostic Structure Completeness**
    - **Validates: Requirements 1.4, 2.4, 6.4, 9.4, 11.1-11.4**

- [x] 2. Create external tool manager
  - [x] 2.1 Create `src/languages/external_tools.rs` with tool discovery and installation
    - Implement `find_tool()` to search PATH and common locations
    - Implement `install_tool()` with platform-specific package manager support
    - Implement `get_install_instructions()` for manual installation guidance
    - Support Windows (Chocolatey, Scoop), macOS (Homebrew), Linux (apt, dnf, pacman)
    - _Requirements: 12.1, 12.2, 12.3, 12.4, 12.5, 12.6_

- [x] 3. Implement Python handler
  - [x] 3.1 Create `src/languages/python.rs` with PythonHandler
    - Add ruff_python_formatter and ruff_python_ast dependencies to Cargo.toml
    - Implement LanguageHandler trait for .py and .pyi extensions
    - Use PySourceType::Stub for .pyi files, PySourceType::Python for .py
    - Implement format using format_module_source
    - Implement lint using syntax validation via parsing
    - _Requirements: 2.1, 2.2, 2.3, 2.4, 2.5_
  - [x] 3.2 Write property test for Python formatting idempotence
    - **Property 2: Formatting Round-Trip Consistency (Python)**
    - **Validates: Requirements 2.2**
  - [x] 3.3 Write property test for Python syntax validation
    - **Property 3: Syntax Validation Correctness (Python)**
    - **Validates: Requirements 2.3**

- [x] 4. Implement C/C++ handler
  - [x] 4.1 Create `src/languages/cpp.rs` with CppHandler
    - Implement LanguageHandler trait for .c, .cpp, .cc, .cxx, .h, .hpp, .hxx extensions
    - Use ExternalToolManager to find/install clang-format and clang-tidy
    - Implement format using clang-format with style detection (.clang-format or Google default)
    - Implement lint using clang-tidy with appropriate language standard flags
    - Use C11 for C files, C++17 for C++ files
    - _Requirements: 3.1, 3.2, 3.3, 3.4, 3.5, 3.6, 3.7_
  - [x] 4.2 Write property test for C/C++ language standard selection
    - **Property 10: Language Standard Selection**
    - **Validates: Requirements 3.7**
  - [x] 4.3 Write property test for config file detection
    - **Property 9: Config File Detection (C/C++)**
    - **Validates: Requirements 3.6**

- [x] 5. Implement Go handler
  - [x] 5.1 Create `src/languages/go.rs` with GoHandler
    - Add gofmt and gold dependencies to Cargo.toml
    - Implement LanguageHandler trait for .go extension
    - Implement format using gofmt::formatter::format
    - Implement lint using gofmt parser for syntax validation
    - Attempt gold linter when go.mod exists, fall back to syntax-only
    - _Requirements: 4.1, 4.2, 4.3, 4.4, 4.5_
  - [x] 5.2 Write property test for Go formatting idempotence
    - **Property 2: Formatting Round-Trip Consistency (Go)**
    - **Validates: Requirements 4.2**

- [-] 6. Implement Rust handler
  - [-] 6.1 Create `src/languages/rust_lang.rs` with RustHandler
    - Implement LanguageHandler trait for .rs extension
    - Use ExternalToolManager to find/install rustfmt and clippy
    - Implement format using rustfmt with config detection (rustfmt.toml)
    - Default to edition 2021 when no config found
    - Implement lint using cargo clippy
    - _Requirements: 5.1, 5.2, 5.3, 5.4, 5.5, 5.6, 5.7_
  - [ ] 6.2 Write property test for Rust config file detection
    - **Property 9: Config File Detection (Rust)**
    - **Validates: Requirements 5.6**

- [ ] 7. Implement PHP handler
  - [ ] 7.1 Create `src/languages/php.rs` with PhpHandler
    - Add mago-formatter, mago-linter, mago-database, mago-syntax, mago-names, mago-semantics, mago-php-version dependencies
    - Implement LanguageHandler trait for .php extension
    - Implement format using mago_formatter::Formatter
    - Implement lint using mago_syntax::parser, mago_semantics::SemanticsChecker, mago_linter::Linter
    - Report parse errors and semantic issues
    - _Requirements: 6.1, 6.2, 6.3, 6.4, 6.5_
  - [ ] 7.2 Write property test for PHP formatting idempotence
    - **Property 2: Formatting Round-Trip Consistency (PHP)**
    - **Validates: Requirements 6.2**

- [ ] 8. Implement Kotlin handler
  - [ ] 8.1 Create `src/languages/kotlin.rs` with KotlinHandler
    - Implement LanguageHandler trait for .kt and .kts extensions
    - Use ExternalToolManager to find/install ktlint
    - Implement format using ktlint --format
    - Implement lint using ktlint (without --format)
    - Handle ktlint shell script execution on Windows via bash
    - _Requirements: 7.1, 7.2, 7.3, 7.4, 7.5_
  - [ ] 8.2 Write property test for Kotlin formatting idempotence
    - **Property 2: Formatting Round-Trip Consistency (Kotlin)**
    - **Validates: Requirements 7.2**

- [ ] 9. Implement Markdown handler
  - [ ] 9.1 Create `src/languages/markdown.rs` with MarkdownHandler
    - Add rumdl dependency to Cargo.toml
    - Implement LanguageHandler trait for .md and .markdown extensions
    - Detect and preserve original line endings
    - Implement format using rumdl rules and FixCoordinator
    - Implement lint using rumdl rules
    - _Requirements: 8.1, 8.2, 8.3, 8.4, 8.5_
  - [ ] 9.2 Write property test for line ending preservation
    - **Property 8: Line Ending Preservation**
    - **Validates: Requirements 8.4**
  - [ ] 9.3 Write property test for Markdown formatting idempotence
    - **Property 2: Formatting Round-Trip Consistency (Markdown)**
    - **Validates: Requirements 8.2**

- [ ] 10. Implement TOML handler
  - [ ] 10.1 Create `src/languages/toml.rs` with TomlHandler
    - Add taplo dependency to Cargo.toml
    - Implement LanguageHandler trait for .toml extension
    - Implement format using taplo::formatter::format
    - Implement lint using taplo::parser::parse and DOM validation
    - Report parse errors and semantic errors
    - _Requirements: 9.1, 9.2, 9.3, 9.4, 9.5_
  - [ ] 10.2 Write property test for TOML formatting idempotence
    - **Property 2: Formatting Round-Trip Consistency (TOML)**
    - **Validates: Requirements 9.2**
  - [ ] 10.3 Write property test for TOML syntax validation
    - **Property 3: Syntax Validation Correctness (TOML)**
    - **Validates: Requirements 9.3**

- [ ] 11. Integrate with CLI
  - [ ] 11.1 Update `src/cli.rs` to add format, lint, check subcommands
    - Add --write flag for write mode
    - Add file/directory arguments
    - Wire commands to FileProcessor
    - _Requirements: 1.1, 10.1, 10.2_
  - [ ] 11.2 Update `src/engine.rs` to use FileProcessor for multi-language support
    - Integrate language handlers with existing engine
    - Support parallel file processing with rayon
    - _Requirements: 1.3_

- [ ] 12. Implement check/write mode logic
  - [ ] 12.1 Add check mode and write mode support to all handlers
    - In check mode: display diffs without modifying files
    - In write mode: apply changes to files
    - Track changed/unchanged status
    - _Requirements: 10.1, 10.2, 10.3, 10.4_
  - [ ] 12.2 Write property test for check mode file preservation
    - **Property 5: Check Mode File Preservation**
    - **Validates: Requirements 10.1**
  - [ ] 12.3 Write property test for write mode file modification
    - **Property 6: Write Mode File Modification**
    - **Validates: Requirements 10.2**
  - [ ] 12.4 Write property test for unchanged file detection
    - **Property 7: Unchanged File Detection**
    - **Validates: Requirements 10.3**

- [ ] 13. Add file extension routing tests
  - [ ] 13.1 Write property test for file extension routing
    - **Property 1: File Extension Routing**
    - **Validates: Requirements 1.2**

- [ ] 14. Checkpoint - Ensure all tests pass
  - Ensure all tests pass, ask the user if questions arise.

- [ ] 15. Final integration and documentation
  - [ ] 15.1 Update README.md with multi-language support documentation
    - Document supported languages and extensions
    - Document CLI usage for format, lint, check commands
    - Document external tool requirements
    - _Requirements: All_
  - [ ] 15.2 Add sample files for testing each language
    - Create playground/ directory with sample files for each language
    - _Requirements: All_

- [ ] 16. Final checkpoint - Ensure all tests pass
  - Ensure all tests pass, ask the user if questions arise.

## Notes

- All tasks are required for comprehensive implementation
- Each task references specific requirements for traceability
- Checkpoints ensure incremental validation
- Property tests validate universal correctness properties
- Unit tests validate specific examples and edge cases
- External tool handlers (C/C++, Rust, Kotlin) require system tools to be installed or auto-installed
- Library integrations (Python, PHP, Go, Markdown, TOML) are self-contained Rust crates
