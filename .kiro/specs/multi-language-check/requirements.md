# Requirements Document

## Introduction

This document specifies the requirements for migrating multi-language linting and formatting capabilities from the `integrations/check/submodules` folder into the main `crates/check` codebase. The goal is to create a unified, high-performance, multi-language linter and formatter that surpasses Biome by integrating support for Python, PHP, C/C++, Go, Rust, Kotlin, TOML, Markdown, and other languages into the existing dx-check architecture.

## Glossary

- **DX_Check**: The main binary-first linter and formatter crate located at `crates/check`
- **Language_Adapter**: A module that bridges language-specific parsers/linters to the unified DX_Check engine
- **Rule_Registry**: The central registry that manages all lint rules across languages
- **Binary_Rule_Format**: The optimized binary format for rule storage and loading (0.70ns loading)
- **Fused_Execution**: Single AST traversal that executes all applicable rules simultaneously
- **Parser_Backend**: Language-specific parsing implementation (e.g., ruff for Python, mago for PHP)
- **Formatter_Backend**: Language-specific formatting implementation
- **Diagnostic**: A lint warning or error with location, message, and optional fix
- **Language_Detector**: Component that identifies file language from extension and content

## Requirements

### Requirement 1: Language Detection and Routing

**User Story:** As a developer, I want DX_Check to automatically detect the programming language of my files, so that the correct linter and formatter rules are applied.

#### Acceptance Criteria

1. WHEN a file is processed, THE Language_Detector SHALL identify the language from file extension
2. WHEN a file has an ambiguous extension, THE Language_Detector SHALL analyze file content to determine language
3. THE Language_Detector SHALL support at minimum: JavaScript, TypeScript, Python, PHP, C, C++, Go, Rust, Kotlin, TOML, Markdown, JSON, YAML, CSS, HTML, GraphQL
4. WHEN an unsupported language is detected, THE DX_Check SHALL skip the file and log a debug message
5. WHEN language is detected, THE DX_Check SHALL route the file to the appropriate Parser_Backend

### Requirement 2: Python Linting and Formatting Integration

**User Story:** As a Python developer, I want DX_Check to lint and format my Python code, so that I have a single tool for all my projects.

#### Acceptance Criteria

1. THE DX_Check SHALL integrate Python parsing capabilities from the ruff crate architecture
2. WHEN a Python file is processed, THE DX_Check SHALL parse it into an AST compatible with the Fused_Execution engine
3. THE DX_Check SHALL support Python lint rules covering: correctness, style, performance, security, and imports
4. WHEN formatting Python code, THE DX_Check SHALL produce output consistent with PEP 8 and Black formatting standards
5. THE DX_Check SHALL support Python 3.8+ syntax including type hints, match statements, and walrus operator
6. WHEN a Python syntax error is encountered, THE DX_Check SHALL report a clear diagnostic with line and column

### Requirement 3: PHP Linting and Formatting Integration

**User Story:** As a PHP developer, I want DX_Check to lint and format my PHP code, so that I can maintain code quality.

#### Acceptance Criteria

1. THE DX_Check SHALL integrate PHP parsing capabilities from the mago crate architecture
2. WHEN a PHP file is processed, THE DX_Check SHALL parse it into an AST compatible with the Fused_Execution engine
3. THE DX_Check SHALL support PHP lint rules covering: correctness, style, security, and deprecated patterns
4. WHEN formatting PHP code, THE DX_Check SHALL produce output consistent with PSR-12 standards
5. THE DX_Check SHALL support PHP 7.4+ syntax including typed properties, arrow functions, and attributes
6. WHEN a PHP syntax error is encountered, THE DX_Check SHALL report a clear diagnostic with line and column

### Requirement 4: C/C++ Linting Integration

**User Story:** As a C/C++ developer, I want DX_Check to lint my code, so that I can catch common errors and style issues.

#### Acceptance Criteria

1. THE DX_Check SHALL integrate C/C++ linting capabilities from the cpp-linter-rs architecture
2. WHEN a C or C++ file is processed, THE DX_Check SHALL analyze it for common issues
3. THE DX_Check SHALL support lint rules covering: memory safety, undefined behavior, style, and performance
4. THE DX_Check SHALL support C11 and C++17 standards at minimum
5. WHEN a C/C++ syntax error is encountered, THE DX_Check SHALL report a clear diagnostic with line and column

### Requirement 5: Go Linting and Formatting Integration

**User Story:** As a Go developer, I want DX_Check to lint and format my Go code, so that I maintain idiomatic Go style.

#### Acceptance Criteria

1. THE DX_Check SHALL integrate Go parsing and formatting from the gofmt.rs and gold crate architectures
2. WHEN a Go file is processed, THE DX_Check SHALL parse it into an AST compatible with the Fused_Execution engine
3. THE DX_Check SHALL support Go lint rules covering: correctness, style, and performance
4. WHEN formatting Go code, THE DX_Check SHALL produce output identical to gofmt
5. THE DX_Check SHALL support Go 1.18+ syntax including generics
6. WHEN a Go syntax error is encountered, THE DX_Check SHALL report a clear diagnostic with line and column

### Requirement 6: Rust Linting Integration

**User Story:** As a Rust developer, I want DX_Check to provide additional linting beyond clippy, so that I can catch more issues.

#### Acceptance Criteria

1. THE DX_Check SHALL integrate Rust linting capabilities from the rustfmt and rust-clippy architectures
2. WHEN a Rust file is processed, THE DX_Check SHALL analyze it for common issues
3. THE DX_Check SHALL support lint rules that complement existing clippy rules
4. THE DX_Check SHALL support Rust 2021 edition syntax
5. WHEN a Rust syntax error is encountered, THE DX_Check SHALL report a clear diagnostic with line and column

### Requirement 7: Kotlin Linting Integration

**User Story:** As a Kotlin developer, I want DX_Check to lint my Kotlin code, so that I maintain code quality.

#### Acceptance Criteria

1. THE DX_Check SHALL integrate Kotlin linting capabilities from the ktlint architecture
2. WHEN a Kotlin file is processed, THE DX_Check SHALL analyze it for style and correctness issues
3. THE DX_Check SHALL support lint rules consistent with Kotlin coding conventions
4. THE DX_Check SHALL support Kotlin 1.8+ syntax
5. WHEN a Kotlin syntax error is encountered, THE DX_Check SHALL report a clear diagnostic with line and column

### Requirement 8: TOML Linting and Formatting Integration

**User Story:** As a developer, I want DX_Check to lint and format my TOML configuration files, so that they remain valid and readable.

#### Acceptance Criteria

1. THE DX_Check SHALL integrate TOML parsing and formatting from the taplo crate architecture
2. WHEN a TOML file is processed, THE DX_Check SHALL validate syntax and structure
3. THE DX_Check SHALL support lint rules for TOML best practices
4. WHEN formatting TOML files, THE DX_Check SHALL produce consistent, readable output
5. WHEN a TOML syntax error is encountered, THE DX_Check SHALL report a clear diagnostic with line and column

### Requirement 9: Markdown Linting Integration

**User Story:** As a documentation author, I want DX_Check to lint my Markdown files, so that they follow consistent formatting.

#### Acceptance Criteria

1. THE DX_Check SHALL integrate Markdown linting from the rumdl crate architecture
2. WHEN a Markdown file is processed, THE DX_Check SHALL check for style and structure issues
3. THE DX_Check SHALL support lint rules covering: headings, links, lists, code blocks, and formatting
4. WHEN a Markdown issue is found, THE DX_Check SHALL report a clear diagnostic with line and column

### Requirement 10: Unified Rule Registry

**User Story:** As a developer, I want all language rules to be managed through a single registry, so that configuration is consistent.

#### Acceptance Criteria

1. THE Rule_Registry SHALL support rules from all integrated languages
2. WHEN a rule is registered, THE Rule_Registry SHALL assign a unique RuleId across all languages
3. THE Rule_Registry SHALL support enabling/disabling rules per language
4. THE Rule_Registry SHALL support rule severity configuration (off, warn, error)
5. WHEN loading rules, THE Rule_Registry SHALL use the Binary_Rule_Format for sub-microsecond loading
6. THE Rule_Registry SHALL support rule categories: correctness, suspicious, style, performance, security, complexity, a11y, imports

### Requirement 11: Unified Diagnostic Format

**User Story:** As a developer, I want consistent diagnostic output regardless of language, so that I can easily understand issues.

#### Acceptance Criteria

1. THE DX_Check SHALL produce diagnostics in a unified format for all languages
2. WHEN a diagnostic is created, THE Diagnostic SHALL include: file path, span (start/end), rule ID, message, severity
3. WHEN a diagnostic has a fix, THE Diagnostic SHALL include the fix information
4. THE DX_Check SHALL support output formats: terminal (colored), JSON, SARIF
5. WHEN multiple diagnostics exist, THE DX_Check SHALL sort them by file path then by position

### Requirement 12: Configuration System

**User Story:** As a developer, I want to configure DX_Check for my project, so that it matches my team's standards.

#### Acceptance Criteria

1. THE DX_Check SHALL support configuration via `dx-check.toml` or `dx-check.json`
2. WHEN configuration specifies language-specific rules, THE DX_Check SHALL apply them only to that language
3. THE DX_Check SHALL support glob patterns for file inclusion/exclusion
4. THE DX_Check SHALL support extending from preset configurations
5. WHEN no configuration is found, THE DX_Check SHALL use sensible defaults for all languages
6. THE DX_Check SHALL support per-directory configuration overrides

### Requirement 13: Performance Requirements

**User Story:** As a developer, I want DX_Check to be extremely fast, so that it doesn't slow down my workflow.

#### Acceptance Criteria

1. THE DX_Check SHALL process files at a rate of at least 50,000 files per second on modern hardware
2. WHEN processing a single file, THE DX_Check SHALL complete within 5ms
3. THE DX_Check SHALL use parallel processing across all available CPU cores
4. THE DX_Check SHALL cache parsed ASTs to avoid re-parsing unchanged files
5. WHEN memory usage exceeds 100MB for million-line codebases, THE DX_Check SHALL optimize memory allocation
6. THE DX_Check SHALL support incremental checking for watch mode

### Requirement 14: Language Adapter Architecture

**User Story:** As a maintainer, I want a clean architecture for adding new languages, so that the codebase remains maintainable.

#### Acceptance Criteria

1. THE DX_Check SHALL define a Language_Adapter trait that all language integrations implement
2. WHEN a new language is added, THE Language_Adapter SHALL provide: parser, rule definitions, and optional formatter
3. THE Language_Adapter SHALL convert language-specific AST nodes to a common diagnostic format
4. THE Language_Adapter SHALL support the Fused_Execution model for single-pass rule checking
5. WHEN a Language_Adapter fails to load, THE DX_Check SHALL continue with other languages and log the error
