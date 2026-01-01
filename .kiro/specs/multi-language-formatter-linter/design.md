# Design Document: Multi-Language Formatter and Linter

## Overview

This design document describes the architecture for migrating multi-language formatter and linter integrations from the biome-based codebase (`integrations/check/submodules/biome`) to the new standalone `crates/check` (dx-check) project. The system will support Python, C/C++, Go, Rust, PHP, Kotlin, Markdown, and TOML alongside the existing JavaScript/TypeScript support.

The architecture follows a CLI-level bypass pattern where language-specific handlers are invoked directly based on file extension, avoiding the need for a complex service layer abstraction.

## Architecture

```
┌─────────────────────────────────────────────────────────────┐
│                      DX-Check CLI                            │
│                    (src/main.rs)                             │
└─────────────────────────────────────────────────────────────┘
                           │
                           ▼
┌─────────────────────────────────────────────────────────────┐
│                   Command Router                             │
│         (format / lint / check commands)                     │
└─────────────────────────────────────────────────────────────┘
                           │
                           ▼
┌─────────────────────────────────────────────────────────────┐
│                   File Processor                             │
│              (src/languages/mod.rs)                          │
└─────────────────────────────────────────────────────────────┘
                           │
        ┌──────────────────┼──────────────────┐
        ▼                  ▼                  ▼
┌──────────────┐  ┌──────────────┐  ┌──────────────┐
│   Library    │  │   External   │  │   Native     │
│ Integrations │  │    Tools     │  │   (oxc)      │
└──────────────┘  └──────────────┘  └──────────────┘
│ Python (ruff)│  │ C/C++ (clang)│  │ JS/TS        │
│ PHP (mago)   │  │ Rust (rustfmt│  │              │
│ Go (gofmt.rs)│  │ Kotlin(ktlint│  │              │
│ Markdown     │  │              │  │              │
│ TOML (taplo) │  │              │  │              │
└──────────────┘  └──────────────┘  └──────────────┘
                           │
                           ▼
┌─────────────────────────────────────────────────────────────┐
│                   Diagnostic Reporter                        │
│              (src/diagnostics.rs)                            │
└─────────────────────────────────────────────────────────────┘
```

## Components and Interfaces

### 1. Language Module Trait

All language handlers implement a common trait for consistency:

```rust
/// Result type for file processing operations
pub enum FileStatus {
    /// File was changed (formatted/fixed)
    Changed,
    /// File was unchanged
    Unchanged,
    /// File was ignored (unsupported or excluded)
    Ignored,
    /// Processing failed with error
    Error(Diagnostic),
}

/// Trait for language-specific handlers
pub trait LanguageHandler: Send + Sync {
    /// Returns the file extensions this handler supports
    fn extensions(&self) -> &[&str];
    
    /// Format a file, returning the formatted content
    fn format(&self, path: &Path, content: &str, write: bool) -> Result<FileStatus, Diagnostic>;
    
    /// Lint a file, returning diagnostics
    fn lint(&self, path: &Path, content: &str) -> Result<Vec<Diagnostic>, Diagnostic>;
    
    /// Check a file (lint + format)
    fn check(&self, path: &Path, content: &str, write: bool) -> Result<FileStatus, Diagnostic>;
}
```

### 2. File Processor

The file processor routes files to appropriate handlers:

```rust
pub struct FileProcessor {
    handlers: Vec<Box<dyn LanguageHandler>>,
}

impl FileProcessor {
    pub fn new() -> Self {
        Self {
            handlers: vec![
                Box::new(PythonHandler::new()),
                Box::new(CppHandler::new()),
                Box::new(GoHandler::new()),
                Box::new(RustHandler::new()),
                Box::new(PhpHandler::new()),
                Box::new(KotlinHandler::new()),
                Box::new(MarkdownHandler::new()),
                Box::new(TomlHandler::new()),
            ],
        }
    }
    
    pub fn get_handler(&self, path: &Path) -> Option<&dyn LanguageHandler> {
        let ext = path.extension()?.to_str()?;
        self.handlers.iter()
            .find(|h| h.extensions().contains(&ext))
            .map(|h| h.as_ref())
    }
}
```

### 3. Diagnostic Structure

Unified diagnostic format across all languages:

```rust
#[derive(Debug, Clone)]
pub struct Diagnostic {
    /// File path where the diagnostic occurred
    pub file_path: String,
    /// Diagnostic message
    pub message: String,
    /// Line number (1-indexed)
    pub line: Option<usize>,
    /// Column number (1-indexed)
    pub column: Option<usize>,
    /// Severity level
    pub severity: Severity,
    /// Category (e.g., "format/python", "lint/cpp")
    pub category: String,
    /// Rule name (for lint diagnostics)
    pub rule: Option<String>,
}

#[derive(Debug, Clone, Copy)]
pub enum Severity {
    Error,
    Warning,
    Info,
}
```

### 4. External Tool Manager

Handles discovery and installation of external tools:

```rust
pub struct ExternalToolManager;

impl ExternalToolManager {
    /// Find a tool in PATH or common locations
    pub fn find_tool(name: &str) -> Option<PathBuf>;
    
    /// Attempt automatic installation
    pub fn install_tool(name: &str) -> Result<PathBuf, InstallError>;
    
    /// Get platform-specific installation instructions
    pub fn get_install_instructions(name: &str) -> String;
}
```

## Data Models

### Language Handler Implementations

#### Python Handler
```rust
pub struct PythonHandler;

impl LanguageHandler for PythonHandler {
    fn extensions(&self) -> &[&str] { &["py", "pyi"] }
    
    fn format(&self, path: &Path, content: &str, write: bool) -> Result<FileStatus, Diagnostic> {
        let source_type = if path.extension() == Some("pyi") {
            PySourceType::Stub
        } else {
            PySourceType::Python
        };
        let options = PyFormatOptions::from_source_type(source_type);
        let formatted = format_module_source(content, options)?;
        // ... handle write mode and return status
    }
}
```

#### C/C++ Handler
```rust
pub struct CppHandler {
    clang_format: Option<PathBuf>,
    clang_tidy: Option<PathBuf>,
}

impl CppHandler {
    pub fn new() -> Self {
        Self {
            clang_format: ExternalToolManager::find_tool("clang-format"),
            clang_tidy: ExternalToolManager::find_tool("clang-tidy"),
        }
    }
}

impl LanguageHandler for CppHandler {
    fn extensions(&self) -> &[&str] { 
        &["c", "cpp", "cc", "cxx", "h", "hpp", "hxx"] 
    }
    
    fn format(&self, path: &Path, content: &str, write: bool) -> Result<FileStatus, Diagnostic> {
        let clang_format = self.ensure_clang_format()?;
        let style = self.detect_style(path);
        // Run clang-format and handle output
    }
}
```

## Correctness Properties

*A property is a characteristic or behavior that should hold true across all valid executions of a system-essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.*

### Property 1: File Extension Routing

*For any* file with a known extension (py, pyi, c, cpp, cc, cxx, h, hpp, hxx, go, rs, php, kt, kts, md, markdown, toml), the File_Processor SHALL route it to the correct Language_Handler.

**Validates: Requirements 1.2**

### Property 2: Formatting Round-Trip Consistency

*For any* valid source file in a supported language, formatting the file and then formatting the result again SHALL produce identical output (idempotence: format(format(x)) == format(x)).

**Validates: Requirements 2.2, 3.2, 4.2, 5.2, 6.2, 7.2, 8.2, 9.2**

### Property 3: Syntax Validation Correctness

*For any* source file, if the file contains valid syntax for its language, linting SHALL NOT report syntax errors. If the file contains invalid syntax, linting SHALL report at least one syntax error.

**Validates: Requirements 2.3, 4.3, 9.3**

### Property 4: Diagnostic Structure Completeness

*For any* diagnostic produced by the system, it SHALL contain a non-empty file_path, a non-empty message, and a valid category string matching the pattern "{operation}/{language}".

**Validates: Requirements 1.4, 2.4, 6.4, 9.4, 11.1, 11.2, 11.3, 11.4**

### Property 5: Check Mode File Preservation

*For any* file processed in check mode (write=false), the file's content on disk SHALL remain unchanged after processing.

**Validates: Requirements 10.1**

### Property 6: Write Mode File Modification

*For any* file that requires formatting changes and is processed in write mode (write=true), the file's content on disk SHALL be updated to match the formatted output.

**Validates: Requirements 10.2**

### Property 7: Unchanged File Detection

*For any* file where the formatted output equals the original content, the FileStatus SHALL be Unchanged.

**Validates: Requirements 10.3**

### Property 8: Line Ending Preservation

*For any* Markdown file, the line ending style (LF, CRLF, or CR) in the formatted output SHALL match the line ending style of the original file.

**Validates: Requirements 8.4**

### Property 9: Config File Detection

*For any* project directory containing a formatter config file (.clang-format, rustfmt.toml, .rustfmt.toml), the corresponding Language_Handler SHALL use that config for formatting style.

**Validates: Requirements 3.6, 5.6**

### Property 10: Language Standard Selection

*For any* C file (.c, .h), the C11 standard SHALL be used. *For any* C++ file (.cpp, .cc, .cxx, .hpp, .hxx), the C++17 standard SHALL be used.

**Validates: Requirements 3.7**

## Error Handling

### IO Errors
- File read failures: Return Diagnostic with category "io/read" and file path
- File write failures: Return Diagnostic with category "io/write" and file path
- Permission errors: Return Diagnostic with category "io/permission"

### Format Errors
- Parse failures: Return Diagnostic with category "format/{language}" and location
- Formatter crashes: Return Diagnostic with category "format/{language}/internal"

### Lint Errors
- Rule violations: Return Diagnostic with category "lint/{language}", rule name, and location
- Semantic errors: Return Diagnostic with category "lint/{language}/semantic"

### External Tool Errors
- Tool not found: Attempt installation, then return instructions if failed
- Tool execution failure: Return Diagnostic with stderr content
- Tool timeout: Return Diagnostic with timeout message

## Testing Strategy

### Unit Tests
- Test each Language_Handler in isolation with sample files
- Test FileProcessor routing logic with various extensions
- Test ExternalToolManager discovery logic
- Test Diagnostic formatting and serialization

### Property-Based Tests
Using the `proptest` crate (already in dev-dependencies):

1. **Formatting Idempotence**: Generate random valid source code, verify format(format(x)) == format(x)
2. **Extension Routing**: Generate random file paths, verify correct handler selection
3. **Diagnostic Structure**: Generate random diagnostics, verify all required fields present
4. **Check Mode Preservation**: Generate files, run check mode, verify no modifications
5. **Line Ending Preservation**: Generate Markdown with various line endings, verify preservation

### Integration Tests
- End-to-end CLI tests for format, lint, and check commands
- Tests with real project structures containing config files
- Tests for external tool installation flow (mocked)

### Test Configuration
- Minimum 100 iterations per property test
- Each property test tagged with: **Feature: multi-language-formatter-linter, Property {N}: {description}**
