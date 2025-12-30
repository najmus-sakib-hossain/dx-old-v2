# Design Document: DX Check Production Ready

## Overview

This design transforms dx-check from an isolated prototype into a production-ready, professional linting tool fully integrated with the DX ecosystem. The architecture prioritizes:

1. **Ecosystem Integration** - Seamless connection with dx-cli, dx-serializer, and VS Code extension
2. **Performance** - Sub-millisecond rule loading, parallel file processing, AST caching
3. **Reliability** - Graceful error handling, crash recovery, configuration validation
4. **Developer Experience** - Real-time IDE feedback, clear diagnostics, auto-fixes

## Architecture

```
┌─────────────────────────────────────────────────────────────────────────────┐
│                              DX ECOSYSTEM                                    │
├─────────────────────────────────────────────────────────────────────────────┤
│                                                                             │
│  ┌──────────────┐     ┌──────────────────────────────────────────────────┐ │
│  │   dx-cli     │     │                  dx-check                         │ │
│  │              │     │  ┌────────────┐  ┌────────────┐  ┌────────────┐  │ │
│  │  dx check .  │────▶│  │  Checker   │  │   Rule     │  │   Config   │  │ │
│  │  dx check    │     │  │  Engine    │  │  Registry  │  │   System   │  │ │
│  │    --fix     │     │  └─────┬──────┘  └──────┬─────┘  └──────┬─────┘  │ │
│  └──────────────┘     │        │                │               │        │ │
│                       │        ▼                ▼               ▼        │ │
│  ┌──────────────┐     │  ┌────────────────────────────────────────────┐  │ │
│  │dx-serializer │◀────│  │              Core Services                 │  │ │
│  │              │     │  │  ┌─────────┐  ┌─────────┐  ┌───────────┐   │  │ │
│  │  .dxm rules  │     │  │  │AST Cache│  │Diagnostic│  │  Fixer    │   │  │ │
│  └──────────────┘     │  │  │         │  │ Builder │  │           │   │  │ │
│                       │  │  └─────────┘  └─────────┘  └───────────┘   │  │ │
│                       │  └────────────────────────────────────────────┘  │ │
│                       │                      │                           │ │
│                       │                      ▼                           │ │
│                       │  ┌────────────────────────────────────────────┐  │ │
│                       │  │              LSP Server                     │  │ │
│                       │  │  ┌─────────┐  ┌─────────┐  ┌───────────┐   │  │ │
│                       │  │  │Protocol │  │Document │  │  Code     │   │  │ │
│                       │  │  │Handler  │  │ Manager │  │  Actions  │   │  │ │
│                       │  │  └─────────┘  └─────────┘  └───────────┘   │  │ │
│                       │  └────────────────────────────────────────────┘  │ │
│                       └──────────────────────────────────────────────────┘ │
│                                              │                             │
│                                              ▼                             │
│  ┌─────────────────────────────────────────────────────────────────────┐  │
│  │                       VS Code Extension                              │  │
│  │  ┌─────────────┐  ┌─────────────┐  ┌─────────────┐  ┌───────────┐   │  │
│  │  │ LSP Client  │  │  Status Bar │  │  Commands   │  │ Settings  │   │  │
│  │  │             │  │             │  │ dx.check.*  │  │           │   │  │
│  │  └─────────────┘  └─────────────┘  └─────────────┘  └───────────┘   │  │
│  └─────────────────────────────────────────────────────────────────────┘  │
│                                                                             │
└─────────────────────────────────────────────────────────────────────────────┘
```

## Components and Interfaces

### 1. Workspace Integration Component

**Purpose:** Integrate dx-check into the main DX Cargo workspace.

**Current State (Broken):**
```toml
# crates/check/Cargo.toml
[workspace]  # WRONG: Creates isolated workspace
[package]
edition = "2024"  # WRONG: Invalid edition
```

**Target State:**
```toml
# crates/check/Cargo.toml
[package]
name = "dx-check"
version.workspace = true
edition.workspace = true
authors.workspace = true
license.workspace = true
repository.workspace = true

[dependencies]
dx-serializer = { path = "../serializer", features = ["converters"] }
serde = { workspace = true, features = ["derive"] }
tokio = { workspace = true, features = ["full"] }
```

```toml
# Root Cargo.toml
[workspace]
members = [
    # ... existing members
    "crates/check",
]
```

### 2. CLI Integration Component

**Purpose:** Expose dx-check functionality through the unified `dx` CLI.

**Command Structure:**
```
dx check [paths]           # Check files/directories
dx check --fix             # Apply auto-fixes
dx check --format <fmt>    # Output format (pretty|compact|json|github|junit)
dx check rule list         # List available rules
dx check rule show <name>  # Show rule details
dx check analyze           # Analyze project
dx check cache clear       # Clear AST cache
```

**Interface:**
```rust
// crates/cli/src/commands/check.rs

#[derive(Subcommand)]
pub enum CheckCommands {
    /// Check files for lint issues (default when no subcommand)
    #[command(name = "")]
    Lint {
        #[arg(default_value = ".")]
        paths: Vec<PathBuf>,
        
        #[arg(short, long, help = "Apply auto-fixes")]
        fix: bool,
        
        #[arg(short, long, default_value = "pretty")]
        format: OutputFormat,
        
        #[arg(long, help = "Show timing information")]
        verbose: bool,
    },
    
    /// Rule management
    #[command(subcommand)]
    Rule(RuleCommands),
    
    /// Analyze project structure
    Analyze {
        #[arg(default_value = ".")]
        path: PathBuf,
    },
    
    /// Cache management
    #[command(subcommand)]
    Cache(CacheCommands),
}

#[derive(Clone, ValueEnum)]
pub enum OutputFormat {
    Pretty,
    Compact,
    Json,
    Github,
    Junit,
}
```

### 3. Rule System Component

**Purpose:** Manage rule definitions, loading, and execution.

**Binary Rule Format (.dxm):**
```
┌─────────────────────────────────────────┐
│ Header (32 bytes)                       │
│ - Magic: "DXRULES\0" (8 bytes)          │
│ - Version: u32                          │
│ - Rule count: u32                       │
│ - Index offset: u64                     │
│ - Data offset: u64                      │
│ - Checksum: u32                         │
├─────────────────────────────────────────┤
│ Rule Index                              │
│ - [RuleId, NameOffset, DataOffset, Len] │
├─────────────────────────────────────────┤
│ Rule Data                               │
│ - Name, Category, Severity, Fixable     │
│ - Description, Pattern, Options Schema  │
└─────────────────────────────────────────┘
```

**Interfaces:**
```rust
// crates/check/src/rules/mod.rs

pub trait Rule: Send + Sync {
    fn id(&self) -> &str;
    fn category(&self) -> Category;
    fn severity(&self) -> Severity;
    fn is_fixable(&self) -> bool;
    fn check(&self, ctx: &CheckContext) -> Vec<Diagnostic>;
    fn fix(&self, diagnostic: &Diagnostic) -> Option<Fix>;
    fn documentation(&self) -> &str;
}

pub struct RuleRegistry {
    rules: HashMap<String, Arc<dyn Rule>>,
    config: RuleConfig,
}

impl RuleRegistry {
    pub fn load_from_binary(path: &Path) -> Result<Self, LoadError>;
    pub fn get_enabled_rules(&self) -> Vec<&dyn Rule>;
    pub fn get_rule(&self, id: &str) -> Option<&dyn Rule>;
    pub fn configure(&mut self, config: RuleConfig);
}

#[derive(Clone, Copy)]
pub enum Severity {
    Off,
    Warn,
    Error,
}
```

### 4. Checker Engine Component

**Purpose:** Execute rules against source code efficiently.

**Interface:**
```rust
// crates/check/src/engine.rs

pub struct CheckerEngine {
    registry: RuleRegistry,
    cache: AstCache,
    config: CheckerConfig,
}

impl CheckerEngine {
    pub fn new(config: CheckerConfig) -> Self;
    
    /// Check a single file
    pub fn check_file(&self, path: &Path) -> Result<FileResult, CheckError>;
    
    /// Check multiple files in parallel
    pub fn check_paths(&self, paths: &[PathBuf]) -> Result<CheckResult, CheckError>;
    
    /// Apply fixes to a file
    pub fn fix_file(&self, path: &Path) -> Result<FixResult, CheckError>;
}

pub struct CheckResult {
    pub files: Vec<FileResult>,
    pub total_errors: usize,
    pub total_warnings: usize,
    pub duration: Duration,
}

pub struct FileResult {
    pub path: PathBuf,
    pub diagnostics: Vec<Diagnostic>,
    pub parse_error: Option<ParseError>,
}
```

### 5. LSP Server Component

**Purpose:** Provide real-time IDE integration via Language Server Protocol.

**Interface:**
```rust
// crates/check/src/lsp/server.rs

pub struct DxCheckLspServer {
    engine: CheckerEngine,
    documents: DocumentManager,
    config: LspConfig,
}

impl DxCheckLspServer {
    pub async fn run(self) -> Result<(), LspError>;
}

// Supported LSP methods:
// - initialize / initialized
// - textDocument/didOpen
// - textDocument/didChange
// - textDocument/didSave
// - textDocument/didClose
// - textDocument/publishDiagnostics
// - textDocument/codeAction
// - textDocument/hover
// - workspace/configuration
// - shutdown / exit
```

### 6. Configuration System Component

**Purpose:** Unified configuration across CLI and IDE.

**Configuration Format (dx.toml):**
```toml
[check]
enabled = true

[check.rules]
recommended = true
"no-console" = "warn"
"no-debugger" = "error"
"no-unused-vars" = { severity = "warn", args = "all" }

[check.format]
indent_width = 2
line_width = 100

[check.ignore]
patterns = ["**/node_modules/**", "**/dist/**"]

[check.overrides]
"**/*.test.ts" = { "no-console" = "off" }
```

**Interface:**
```rust
// crates/check/src/config.rs

pub struct CheckerConfig {
    pub enabled: bool,
    pub rules: RuleConfig,
    pub format: FormatConfig,
    pub ignore: IgnoreConfig,
    pub overrides: Vec<OverrideConfig>,
}

impl CheckerConfig {
    pub fn from_dx_toml(root: &Path) -> Result<Self, ConfigError>;
    pub fn from_biome(root: &Path) -> Result<Self, ConfigError>;
    pub fn default() -> Self;
    pub fn validate(&self) -> Result<(), ValidationError>;
    pub fn merge(&mut self, other: &CheckerConfig);
}
```

### 7. VS Code Extension Component

**Purpose:** Seamless IDE integration for VS Code users.

**Extension Structure:**
```typescript
// extension/src/check/index.ts

export async function activate(context: vscode.ExtensionContext) {
    const statusBar = new DxCheckStatusBar();
    const client = await initializeLspClient(context);
    
    registerCommands(context, client);
    registerCodeActions(context, client);
    
    statusBar.show();
}

// Commands registered:
// - dx.check.lintFile
// - dx.check.lintWorkspace
// - dx.check.fixFile
// - dx.check.fixWorkspace
// - dx.check.showRules
// - dx.check.restartServer
```

## Data Models

### Diagnostic
```rust
pub struct Diagnostic {
    pub file: PathBuf,
    pub span: Span,
    pub severity: Severity,
    pub rule_id: String,
    pub message: String,
    pub suggestion: Option<String>,
    pub fix: Option<Fix>,
}

pub struct Span {
    pub start: Position,
    pub end: Position,
}

pub struct Position {
    pub line: u32,
    pub column: u32,
    pub offset: usize,
}
```

### Fix
```rust
pub struct Fix {
    pub description: String,
    pub edits: Vec<TextEdit>,
}

pub struct TextEdit {
    pub span: Span,
    pub new_text: String,
}
```

### Rule Definition
```rust
pub struct RuleDefinition {
    pub id: String,
    pub name: String,
    pub category: Category,
    pub default_severity: Severity,
    pub fixable: bool,
    pub description: String,
    pub documentation: String,
    pub options_schema: Option<serde_json::Value>,
}

pub enum Category {
    Correctness,
    Style,
    Performance,
    Security,
    Complexity,
}
```

## Correctness Properties

*A property is a characteristic or behavior that should hold true across all valid executions of a system—essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.*

### Property 1: Rule Serialization Round-Trip
*For any* valid RuleDefinition, serializing it to Binary_Rule_Format using DX_Serializer and then deserializing it back SHALL produce an equivalent RuleDefinition.

**Validates: Requirements 3.1, 3.7**

### Property 2: Fix Application Correctness
*For any* file with fixable rule violations, applying the generated fixes SHALL result in a file that no longer triggers those specific violations when re-checked.

**Validates: Requirements 2.3, 3.4**

### Property 3: Rule Severity Configuration
*For any* rule and any severity setting (off, warn, error), the rule SHALL behave according to that severity: off produces no diagnostics, warn produces warnings, error produces errors.

**Validates: Requirements 3.5**

### Property 4: Rule Options Configuration
*For any* rule with configurable options, setting those options SHALL affect the rule's behavior according to the option's documented semantics.

**Validates: Requirements 3.6**

### Property 5: Rule Validation
*For any* invalid rule definition (missing required fields, invalid schema), the Rule_Compiler SHALL reject it with a specific validation error.

**Validates: Requirements 3.8**

### Property 6: LSP Diagnostics on Document Open
*For any* document containing rule violations, opening it in the LSP_Server SHALL result in diagnostics being published for all violations.

**Validates: Requirements 4.2**

### Property 7: LSP Code Actions for Fixable Diagnostics
*For any* diagnostic from a fixable rule, requesting code actions SHALL return at least one fix action.

**Validates: Requirements 4.4**

### Property 8: LSP Hover Documentation
*For any* diagnostic, hovering over it SHALL return the rule's documentation.

**Validates: Requirements 4.5**

### Property 9: LSP Error Resilience
*For any* error condition during request processing, the LSP_Server SHALL log the error and continue operating without crashing.

**Validates: Requirements 4.7**

### Property 10: Configuration Parsing Round-Trip
*For any* valid CheckerConfig, serializing it to dx.toml format and parsing it back SHALL produce an equivalent configuration.

**Validates: Requirements 6.1, 6.5**

### Property 11: Biome Config Compatibility
*For any* valid Biome configuration file, the Configuration_System SHALL successfully parse it and produce equivalent CheckerConfig settings.

**Validates: Requirements 6.2**

### Property 12: Glob Pattern Overrides
*For any* file matching a glob pattern in overrides, the Configuration_System SHALL apply the override settings to that file.

**Validates: Requirements 6.4**

### Property 13: Config Validation Errors
*For any* invalid configuration, the Configuration_System SHALL report specific validation errors identifying the invalid fields.

**Validates: Requirements 6.6**

### Property 14: Environment Variable Substitution
*For any* path containing environment variable references (e.g., `$HOME/rules`), the Configuration_System SHALL substitute the actual values.

**Validates: Requirements 6.7**

### Property 15: AST Caching
*For any* unchanged file, the second check SHALL use the cached AST rather than re-parsing.

**Validates: Requirements 7.3, 7.4**

### Property 16: Parse Error Reporting
*For any* file with syntax errors, the Checker_Engine SHALL report errors with accurate file path, line number, and column number.

**Validates: Requirements 8.1**

### Property 17: Diagnostic Format Completeness
*For any* diagnostic, it SHALL include all required fields: file path, span, severity, rule ID, and message. For fixable diagnostics, it SHALL also include fix description and edits.

**Validates: Requirements 8.2, 8.3**

### Property 18: Error Resilience - File Processing
*For any* set of files where one file has parse errors, the Checker_Engine SHALL still process and report diagnostics for all other files.

**Validates: Requirements 8.4**

### Property 19: Error Resilience - Rule Execution
*For any* rule that throws an exception during execution, the Checker_Engine SHALL log the error and continue executing other rules.

**Validates: Requirements 8.5**

### Property 20: CLI Path Checking
*For any* valid file path provided to `dx check`, the CLI SHALL invoke the Checker_Engine and return diagnostics for that path.

**Validates: Requirements 2.2**

### Property 21: Project Analysis
*For any* project directory, `dx check analyze` SHALL return detected framework, language, and style conventions.

**Validates: Requirements 2.6**

### Property 22: Config Application
*For any* valid dx.toml configuration, the CLI SHALL apply those settings when checking files.

**Validates: Requirements 2.7**

## Error Handling

### Error Categories

| Category | Exit Code | Example |
|----------|-----------|---------|
| Success | 0 | No lint errors found |
| Lint Errors | 1 | Files have rule violations |
| System Error | 2 | File not found, permission denied |
| Config Error | 2 | Invalid dx.toml |

### Error Recovery Strategies

1. **Parse Errors**: Log error with location, skip file, continue with others
2. **Rule Exceptions**: Log error with rule ID, disable rule for file, continue
3. **LSP Crashes**: Extension restarts server with exponential backoff
4. **Config Errors**: Report specific validation error, use defaults

### Error Message Format
```
error[E0001]: no-console violation
  --> src/main.ts:42:5
   |
42 |     console.log("debug");
   |     ^^^^^^^^^^^ Unexpected console statement
   |
   = help: Remove console.log or use a logger
   = fix: Remove this line
```

## Testing Strategy

### Unit Tests
- Rule logic tests (each rule in isolation)
- Configuration parsing tests
- Diagnostic formatting tests
- AST cache tests

### Property-Based Tests
- Rule serialization round-trip (Property 1)
- Fix application correctness (Property 2)
- Configuration round-trip (Property 10)
- Glob pattern matching (Property 12)

### Integration Tests
- CLI command tests (`dx check`, `dx check --fix`)
- LSP protocol tests (initialize, didOpen, codeAction)
- End-to-end extension tests

### Performance Benchmarks
- Single file check time
- Multi-file parallel check time
- Rule loading time
- Memory usage under load

### Test Configuration
- Property tests: minimum 100 iterations
- Use `proptest` crate for Rust property-based testing
- Tag format: `Feature: dx-check-production, Property N: <description>`
