# Design Document: Multi-Language Check Integration

## Overview

This design document describes the architecture for integrating multi-language linting and formatting capabilities into the `crates/check` codebase. The system will create a unified, high-performance linter that supports 16+ programming languages through a modular Language Adapter architecture, while maintaining the existing binary-first performance characteristics.

The design leverages existing Rust-based linter implementations from the submodules (ruff, mago, cpp-linter-rs, gofmt.rs, gold, taplo, rumdl) and integrates them through a common trait-based interface that enables fused execution across all languages.

## Architecture

```
┌─────────────────────────────────────────────────────────────────────────────┐
│                      DX-CHECK MULTI-LANGUAGE ARCHITECTURE                    │
├─────────────────────────────────────────────────────────────────────────────┤
│                                                                             │
│   Source Files ──► Language Detector ──► Language Router                    │
│                           │                    │                            │
│                           ▼                    ▼                            │
│   ┌─────────────────────────────────────────────────────────────────────┐  │
│   │                     LANGUAGE ADAPTERS                                │  │
│   │  ┌─────────┐ ┌─────────┐ ┌─────────┐ ┌─────────┐ ┌─────────┐       │  │
│   │  │   JS    │ │ Python  │ │   PHP   │ │   Go    │ │  Rust   │       │  │
│   │  │  (oxc)  │ │ (ruff)  │ │ (mago)  │ │(gofmt)  │ │(clippy) │       │  │
│   │  └────┬────┘ └────┬────┘ └────┬────┘ └────┬────┘ └────┬────┘       │  │
│   │       │           │           │           │           │             │  │
│   │  ┌─────────┐ ┌─────────┐ ┌─────────┐ ┌─────────┐ ┌─────────┐       │  │
│   │  │  C/C++ │ │ Kotlin  │ │  TOML   │ │Markdown │ │  JSON   │       │  │
│   │  │(cpp-rs)│ │(ktlint) │ │(taplo)  │ │(rumdl)  │ │ (biome) │       │  │
│   │  └────┬────┘ └────┬────┘ └────┬────┘ └────┬────┘ └────┬────┘       │  │
│   └───────┼───────────┼───────────┼───────────┼───────────┼─────────────┘  │
│           │           │           │           │           │                 │
│           └───────────┴───────────┼───────────┴───────────┘                 │
│                                   ▼                                         │
│                        ┌─────────────────────┐                              │
│                        │  Unified AST Node   │                              │
│                        │     Interface       │                              │
│                        └──────────┬──────────┘                              │
│                                   │                                         │
│                                   ▼                                         │
│                        ┌─────────────────────┐                              │
│                        │   Rule Registry     │                              │
│                        │  (Multi-Language)   │                              │
│                        └──────────┬──────────┘                              │
│                                   │                                         │
│                                   ▼                                         │
│                        ┌─────────────────────┐                              │
│                        │  Fused Execution    │                              │
│                        │     Engine          │                              │
│                        └──────────┬──────────┘                              │
│                                   │                                         │
│                                   ▼                                         │
│                        ┌─────────────────────┐                              │
│                        │ Unified Diagnostics │                              │
│                        └──────────┬──────────┘                              │
│                                   │                                         │
│                    ┌──────────────┼──────────────┐                          │
│                    ▼              ▼              ▼                          │
│               Terminal         JSON          SARIF                          │
│                                                                             │
└─────────────────────────────────────────────────────────────────────────────┘
```

## Components and Interfaces

### 1. Language Enum and Detection

```rust
/// Supported programming languages
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Language {
    JavaScript,
    TypeScript,
    JSX,
    TSX,
    Python,
    PHP,
    C,
    Cpp,
    Go,
    Rust,
    Kotlin,
    Toml,
    Markdown,
    Json,
    Yaml,
    Css,
    Html,
    GraphQL,
    Unknown,
}

impl Language {
    /// Detect language from file extension
    pub fn from_extension(ext: &str) -> Self {
        match ext.to_lowercase().as_str() {
            "js" | "mjs" | "cjs" => Language::JavaScript,
            "ts" | "mts" | "cts" => Language::TypeScript,
            "jsx" => Language::JSX,
            "tsx" => Language::TSX,
            "py" | "pyi" | "pyw" => Language::Python,
            "php" | "phtml" | "php3" | "php4" | "php5" | "phps" => Language::PHP,
            "c" | "h" => Language::C,
            "cpp" | "cc" | "cxx" | "hpp" | "hxx" | "hh" => Language::Cpp,
            "go" => Language::Go,
            "rs" => Language::Rust,
            "kt" | "kts" => Language::Kotlin,
            "toml" => Language::Toml,
            "md" | "markdown" => Language::Markdown,
            "json" | "jsonc" => Language::Json,
            "yaml" | "yml" => Language::Yaml,
            "css" | "scss" | "sass" | "less" => Language::Css,
            "html" | "htm" => Language::Html,
            "graphql" | "gql" => Language::GraphQL,
            _ => Language::Unknown,
        }
    }
    
    /// Check if language supports formatting
    pub fn supports_formatting(&self) -> bool {
        matches!(self, 
            Language::JavaScript | Language::TypeScript | Language::JSX | Language::TSX |
            Language::Python | Language::PHP | Language::Go | Language::Rust |
            Language::Toml | Language::Json | Language::Yaml | Language::Css | Language::Html
        )
    }
}
```

### 2. Language Adapter Trait

```rust
/// Trait that all language integrations must implement
pub trait LanguageAdapter: Send + Sync {
    /// Get the language this adapter handles
    fn language(&self) -> Language;
    
    /// Get supported file extensions
    fn extensions(&self) -> &[&str];
    
    /// Parse source code and return diagnostics
    fn check(&self, source: &str, path: &Path, config: &LanguageConfig) -> CheckResult;
    
    /// Format source code (optional)
    fn format(&self, source: &str, config: &FormatConfig) -> Result<String, FormatError>;
    
    /// Get available rules