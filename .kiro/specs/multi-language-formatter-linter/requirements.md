# Requirements Document

## Introduction

This document specifies the requirements for migrating multi-language formatter and linter integrations from the existing `integrations/check/submodules/biome` codebase to the new standalone `crates/check` (dx-check) project. The goal is to create an independent, high-performance multi-language code formatter and linter that surpasses Biome by integrating support for Python, C/C++, Go, Rust, PHP, Kotlin, Markdown, and TOML alongside the existing JavaScript/TypeScript support.

## Glossary

- **DX_Check**: The new standalone formatter/linter tool being built in `crates/check`
- **Language_Module**: A Rust module that handles formatting and linting for a specific programming language
- **External_Tool**: A system binary (like clang-format, rustfmt) used for formatting/linting
- **Library_Integration**: Direct Rust crate integration for formatting/linting (like ruff, taplo)
- **File_Processor**: The component that routes files to appropriate language handlers based on extension
- **Diagnostic**: An error, warning, or info message produced during linting or formatting

## Requirements

### Requirement 1: Core Architecture

**User Story:** As a developer, I want a unified CLI tool that can format and lint multiple programming languages, so that I can use a single tool for all my code quality needs.

#### Acceptance Criteria

1. THE DX_Check SHALL provide a unified CLI interface for format, lint, and check commands
2. WHEN a file is processed, THE File_Processor SHALL route it to the appropriate Language_Module based on file extension
3. THE DX_Check SHALL support parallel file processing using rayon for performance
4. WHEN processing files, THE DX_Check SHALL report diagnostics in a consistent format across all languages

### Requirement 2: Python Support

**User Story:** As a Python developer, I want to format and lint my Python code, so that I can maintain consistent code style.

#### Acceptance Criteria

1. THE DX_Check SHALL support `.py` and `.pyi` file extensions for Python
2. WHEN formatting Python files, THE DX_Check SHALL use ruff_python_formatter for code formatting
3. WHEN linting Python files, THE DX_Check SHALL validate syntax by attempting to parse the code
4. WHEN a Python syntax error is detected, THE DX_Check SHALL report the error with file path and location
5. THE DX_Check SHALL distinguish between Python source files (.py) and stub files (.pyi)

### Requirement 3: C/C++ Support

**User Story:** As a C/C++ developer, I want to format and lint my C/C++ code, so that I can maintain consistent code style.

#### Acceptance Criteria

1. THE DX_Check SHALL support `.c`, `.cpp`, `.cc`, `.cxx`, `.h`, `.hpp`, `.hxx` file extensions
2. WHEN formatting C/C++ files, THE DX_Check SHALL use clang-format External_Tool
3. WHEN linting C/C++ files, THE DX_Check SHALL use clang-tidy External_Tool
4. IF clang-format is not installed, THEN THE DX_Check SHALL attempt automatic installation via system package managers
5. IF automatic installation fails, THEN THE DX_Check SHALL display platform-specific installation instructions
6. WHEN a .clang-format config file exists in the project, THE DX_Check SHALL use it for formatting style
7. THE DX_Check SHALL use appropriate language standard flags (C11 for C, C++17 for C++)

### Requirement 4: Go Support

**User Story:** As a Go developer, I want to format and lint my Go code, so that I can maintain consistent code style.

#### Acceptance Criteria

1. THE DX_Check SHALL support `.go` file extension
2. WHEN formatting Go files, THE DX_Check SHALL use gofmt.rs (pure Rust implementation)
3. WHEN linting Go files, THE DX_Check SHALL validate syntax using gofmt parser
4. WHEN a Go module exists, THE DX_Check SHALL attempt to use gold linter for additional checks
5. IF gold linter is unavailable, THEN THE DX_Check SHALL fall back to syntax validation only

### Requirement 5: Rust Support

**User Story:** As a Rust developer, I want to format and lint my Rust code, so that I can maintain consistent code style.

#### Acceptance Criteria

1. THE DX_Check SHALL support `.rs` file extension
2. WHEN formatting Rust files, THE DX_Check SHALL use rustfmt External_Tool
3. WHEN linting Rust files, THE DX_Check SHALL use cargo clippy External_Tool
4. IF rustfmt is not installed, THEN THE DX_Check SHALL attempt automatic installation via rustup
5. IF automatic installation fails, THEN THE DX_Check SHALL display installation instructions
6. WHEN a rustfmt.toml config file exists, THE DX_Check SHALL use it for formatting style
7. THE DX_Check SHALL default to Rust edition 2021 when no config is found

### Requirement 6: PHP Support

**User Story:** As a PHP developer, I want to format and lint my PHP code, so that I can maintain consistent code style.

#### Acceptance Criteria

1. THE DX_Check SHALL support `.php` file extension
2. WHEN formatting PHP files, THE DX_Check SHALL use mago-formatter Library_Integration
3. WHEN linting PHP files, THE DX_Check SHALL use mago-linter and mago-semantics for comprehensive analysis
4. WHEN a PHP parse error is detected, THE DX_Check SHALL report the error with location
5. THE DX_Check SHALL report semantic issues detected by mago-semantics

### Requirement 7: Kotlin Support

**User Story:** As a Kotlin developer, I want to format and lint my Kotlin code, so that I can maintain consistent code style.

#### Acceptance Criteria

1. THE DX_Check SHALL support `.kt` and `.kts` file extensions
2. WHEN formatting Kotlin files, THE DX_Check SHALL use ktlint External_Tool with --format flag
3. WHEN linting Kotlin files, THE DX_Check SHALL use ktlint External_Tool without --format flag
4. IF ktlint is not installed, THEN THE DX_Check SHALL attempt automatic installation
5. IF automatic installation fails, THEN THE DX_Check SHALL display platform-specific installation instructions

### Requirement 8: Markdown Support

**User Story:** As a documentation author, I want to format and lint my Markdown files, so that I can maintain consistent documentation style.

#### Acceptance Criteria

1. THE DX_Check SHALL support `.md` and `.markdown` file extensions
2. WHEN formatting Markdown files, THE DX_Check SHALL use rumdl Library_Integration
3. WHEN linting Markdown files, THE DX_Check SHALL apply rumdl's 50+ Markdown rules
4. THE DX_Check SHALL preserve original line endings when formatting Markdown
5. WHEN auto-fixing Markdown issues, THE DX_Check SHALL use rumdl's FixCoordinator

### Requirement 9: TOML Support

**User Story:** As a developer, I want to format and lint my TOML configuration files, so that I can maintain consistent config file style.

#### Acceptance Criteria

1. THE DX_Check SHALL support `.toml` file extension
2. WHEN formatting TOML files, THE DX_Check SHALL use taplo Library_Integration
3. WHEN linting TOML files, THE DX_Check SHALL validate syntax and semantics using taplo parser
4. WHEN a TOML parse error is detected, THE DX_Check SHALL report the error with location
5. THE DX_Check SHALL validate TOML DOM for semantic errors

### Requirement 10: Check Mode vs Write Mode

**User Story:** As a developer, I want to preview changes before applying them, so that I can review formatting changes.

#### Acceptance Criteria

1. WHEN running in check mode (default), THE DX_Check SHALL display diffs without modifying files
2. WHEN running in write mode (--write flag), THE DX_Check SHALL apply changes to files
3. WHEN a file is unchanged after formatting, THE DX_Check SHALL report it as unchanged
4. WHEN a file is changed, THE DX_Check SHALL display a diff showing old and new content

### Requirement 11: Error Handling and Diagnostics

**User Story:** As a developer, I want clear error messages, so that I can understand and fix issues in my code.

#### Acceptance Criteria

1. WHEN a file cannot be read, THE DX_Check SHALL report an IO error with the file path
2. WHEN a formatting error occurs, THE DX_Check SHALL report the error with context
3. WHEN a linting error occurs, THE DX_Check SHALL report the rule name, message, and location
4. THE DX_Check SHALL categorize diagnostics by language (e.g., format/python, lint/cpp)

### Requirement 12: External Tool Management

**User Story:** As a developer, I want external tools to be automatically installed when needed, so that I can use the tool without manual setup.

#### Acceptance Criteria

1. WHEN an External_Tool is not found, THE DX_Check SHALL attempt automatic installation
2. THE DX_Check SHALL detect the operating system and use appropriate package managers
3. WHILE on Windows, THE DX_Check SHALL try Chocolatey, Scoop, or direct download
4. WHILE on macOS, THE DX_Check SHALL try Homebrew or direct download
5. WHILE on Linux, THE DX_Check SHALL try apt-get, dnf, pacman, or direct download
6. IF automatic installation fails, THEN THE DX_Check SHALL display clear manual installation instructions
