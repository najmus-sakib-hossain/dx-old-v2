# Design Document: dx-generator Production Ready

## Overview

This design transforms dx-generator from a prototype into a production-ready template engine integrated with dx-cli and dx-extension. The architecture follows the Binary Dawn philosophy: "Generate Binary. Cache Binary. Diff Binary. Zero Parse."

The system consists of three main integration points:
1. **CLI Module** (`crates/cli/src/commands/gen.rs`) - Command-line interface
2. **Extension Module** (`extension/src/generator/`) - VS Code integration
3. **Core Generator** (`crates/generator/`) - The template engine itself

## Architecture

```
┌─────────────────────────────────────────────────────────────────────────┐
│                         dx-generator Ecosystem                           │
├─────────────────────────────────────────────────────────────────────────┤
│                                                                          │
│  ┌──────────────┐    ┌──────────────┐    ┌──────────────┐              │
│  │   dx-cli     │    │ dx-extension │    │  AI Agents   │              │
│  │  `dx gen`    │    │  Triggers    │    │  @dx:gen()   │              │
│  └──────┬───────┘    └──────┬───────┘    └──────┬───────┘              │
│         │                   │                   │                       │
│         └───────────────────┼───────────────────┘                       │
│                             ▼                                           │
│  ┌──────────────────────────────────────────────────────────────────┐  │
│  │                    Generator API Layer                            │  │
│  │  ┌─────────────┐  ┌─────────────┐  ┌─────────────┐              │  │
│  │  │ JSON-RPC    │  │ Native FFI  │  │ WASM Bindings│              │  │
│  │  │ Interface   │  │ Interface   │  │ (Extension)  │              │  │
│  │  └─────────────┘  └─────────────┘  └─────────────┘              │  │
│  └──────────────────────────┬───────────────────────────────────────┘  │
│                             ▼                                           │
│  ┌──────────────────────────────────────────────────────────────────┐  │
│  │                    Core Generator Engine                          │  │
│  │                                                                    │  │
│  │  ┌─────────────┐  ┌─────────────┐  ┌─────────────┐              │  │
│  │  │  Template   │  │   Smart     │  │   Render    │              │  │
│  │  │  Compiler   │  │ Placeholder │  │   Engine    │              │  │
│  │  └─────────────┘  └─────────────┘  └─────────────┘              │  │
│  │                                                                    │  │
│  │  ┌─────────────┐  ┌─────────────┐  ┌─────────────┐              │  │
│  │  │   XOR      │  │   Fusion    │  │   Metrics   │              │  │
│  │  │  Patcher   │  │   Bundler   │  │   Tracker   │              │  │
│  │  └─────────────┘  └─────────────┘  └─────────────┘              │  │
│  └──────────────────────────┬───────────────────────────────────────┘  │
│                             ▼                                           │
│  ┌──────────────────────────────────────────────────────────────────┐  │
│  │                    Storage Layer                                  │  │
│  │  ┌─────────────┐  ┌─────────────┐  ┌─────────────┐              │  │
│  │  │  Template   │  │   Binary    │  │   Stats     │              │  │
│  │  │  Registry   │  │   Cache     │  │   Store     │              │  │
│  │  │ .dx/templates│ │ .dx/cache   │  │ .dx/stats   │              │  │
│  │  └─────────────┘  └─────────────┘  └─────────────┘              │  │
│  └──────────────────────────────────────────────────────────────────┘  │
└─────────────────────────────────────────────────────────────────────────┘
```

## Components and Interfaces

### 1. CLI Command Module (`gen.rs`)

```rust
/// CLI subcommands for dx gen
#[derive(Subcommand, Debug)]
pub enum GenCommands {
    /// Generate from a template
    Run {
        /// Template name or path
        template: String,
        /// Output path (optional, uses template default)
        #[arg(short, long)]
        output: Option<PathBuf>,
        /// Parameters as key=value pairs
        #[arg(short, long, value_parser = parse_param)]
        param: Vec<(String, String)>,
        /// Dry run - preview without writing
        #[arg(long)]
        dry_run: bool,
        /// Force overwrite existing files
        #[arg(short, long)]
        force: bool,
    },
    /// List available templates
    List {
        /// Filter by category
        #[arg(short, long)]
        category: Option<String>,
        /// Output format
        #[arg(short, long, default_value = "table")]
        format: OutputFormat,
    },
    /// Initialize template directory
    Init {
        /// Include example templates
        #[arg(long)]
        examples: bool,
    },
    /// Compile a template to binary format
    Compile {
        /// Source template file (.hbs, .dxt.hbs)
        source: PathBuf,
        /// Output binary file (.dxt)
        #[arg(short, long)]
        output: Option<PathBuf>,
        /// Validate only, don't write
        #[arg(long)]
        check: bool,
    },
    /// Scaffold a multi-file project
    Scaffold {
        /// Bundle name
        bundle: String,
        /// Target directory
        #[arg(short, long, default_value = ".")]
        target: PathBuf,
        /// Parameters
        #[arg(short, long, value_parser = parse_param)]
        param: Vec<(String, String)>,
    },
    /// Watch for file changes and regenerate
    Watch {
        /// Config file (default: dx.toml)
        #[arg(short, long)]
        config: Option<PathBuf>,
    },
    /// Show generation statistics
    Stats {
        /// Reset statistics
        #[arg(long)]
        reset: bool,
        /// Output format
        #[arg(short, long, default_value = "table")]
        format: OutputFormat,
    },
    /// Registry operations
    #[command(subcommand)]
    Registry(RegistryCommands),
}
```

### 2. Smart Placeholder System

```rust
/// Placeholder with type information and transforms
#[derive(Clone, Debug)]
pub struct SmartPlaceholder {
    /// Variable name
    pub name: String,
    /// Expected type
    pub value_type: PlaceholderValueType,
    /// Transform pipeline
    pub transforms: Vec<Transform>,
    /// Default value (if any)
    pub default: Option<ParamValue<'static>>,
    /// Whether this placeholder is required
    pub required: bool,
    /// Dependencies on other placeholders
    pub dependencies: Vec<String>,
}

/// Supported placeholder value types
#[derive(Clone, Debug, PartialEq)]
pub enum PlaceholderValueType {
    String,
    PascalCase,
    CamelCase,
    SnakeCase,
    KebabCase,
    UpperCase,
    LowerCase,
    Integer,
    Float,
    Boolean,
    Date,
    Array(Box<PlaceholderValueType>),
    Optional(Box<PlaceholderValueType>),
}

/// Transform operations for placeholder values
#[derive(Clone, Debug)]
pub enum Transform {
    Lowercase,
    Uppercase,
    PascalCase,
    CamelCase,
    SnakeCase,
    KebabCase,
    Pluralize,
    Singularize,
    Trim,
    Replace { from: String, to: String },
    Prefix(String),
    Suffix(String),
    Slice { start: usize, end: Option<usize> },
}
```

### 3. Template Registry

```rust
/// Template metadata for registry
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TemplateMetadata {
    /// Unique template identifier
    pub id: String,
    /// Human-readable name
    pub name: String,
    /// Description
    pub description: String,
    /// Version (semver)
    pub version: String,
    /// Author information
    pub author: Option<String>,
    /// Category tags
    pub tags: Vec<String>,
    /// Parameter schema
    pub parameters: Vec<ParameterSchema>,
    /// Output file pattern
    pub output_pattern: String,
    /// Dependencies on other templates
    pub dependencies: Vec<String>,
    /// Ed25519 signature
    pub signature: Option<[u8; 64]>,
}

/// Parameter schema for documentation and validation
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ParameterSchema {
    pub name: String,
    pub description: String,
    pub value_type: String,
    pub required: bool,
    pub default: Option<serde_json::Value>,
    pub examples: Vec<String>,
}

/// Local template registry
pub struct TemplateRegistry {
    /// Base directory (.dx/templates)
    base_dir: PathBuf,
    /// Cached metadata
    templates: HashMap<String, TemplateMetadata>,
    /// Remote registry URL
    remote_url: Option<String>,
}
```

### 4. Extension Trigger System

```typescript
// extension/src/generator/triggerProvider.ts

interface TriggerDefinition {
    pattern: RegExp;           // e.g., /\/\/gen:(\w+)/
    templateId: string;        // Template to invoke
    paramExtractor?: (match: RegExpMatchArray) => Record<string, string>;
}

interface GeneratorTriggerProvider {
    // Register a trigger pattern
    registerTrigger(trigger: TriggerDefinition): void;
    
    // Check if line contains a trigger
    detectTrigger(line: string): TriggerMatch | null;
    
    // Execute generation for a trigger
    executeTrigger(
        document: vscode.TextDocument,
        position: vscode.Position,
        match: TriggerMatch
    ): Promise<void>;
    
    // Show parameter input dialog
    promptForParameters(
        template: TemplateMetadata
    ): Promise<Record<string, string> | undefined>;
}
```

### 5. AI Agent Protocol

```rust
/// JSON-RPC request for AI agent integration
#[derive(Debug, Serialize, Deserialize)]
pub struct GenerateRequest {
    /// JSON-RPC version
    pub jsonrpc: String,
    /// Request ID
    pub id: u64,
    /// Method name
    pub method: String, // "generate", "list", "schema"
    /// Parameters
    pub params: GenerateParams,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct GenerateParams {
    /// Template identifier
    pub template: String,
    /// Template parameters
    pub parameters: HashMap<String, serde_json::Value>,
    /// Output path (optional)
    pub output: Option<String>,
    /// Dry run flag
    pub dry_run: bool,
}

/// Response with generation result
#[derive(Debug, Serialize, Deserialize)]
pub struct GenerateResponse {
    pub jsonrpc: String,
    pub id: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<GenerateResult>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<RpcError>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct GenerateResult {
    /// Generated content
    pub content: String,
    /// Output path (if written)
    pub output_path: Option<String>,
    /// Bytes generated
    pub bytes: usize,
    /// Time taken (microseconds)
    pub time_us: u64,
    /// Estimated tokens saved
    pub tokens_saved: u64,
}
```

### 6. XOR Patcher for Incremental Updates

```rust
/// XOR-based differential patcher
pub struct XorPatcher {
    /// Cache of previous outputs
    cache: HashMap<PathBuf, Vec<u8>>,
    /// Cache directory
    cache_dir: PathBuf,
}

impl XorPatcher {
    /// Compute XOR patch between old and new content
    pub fn compute_patch(&self, old: &[u8], new: &[u8]) -> Patch {
        // Find differing regions
        let mut patches = Vec::new();
        let mut i = 0;
        
        while i < old.len().min(new.len()) {
            if old[i] != new[i] {
                let start = i;
                while i < old.len().min(new.len()) && old[i] != new[i] {
                    i += 1;
                }
                patches.push(PatchRegion {
                    offset: start,
                    old_len: i - start,
                    new_data: new[start..i].to_vec(),
                });
            }
            i += 1;
        }
        
        // Handle length differences
        if new.len() > old.len() {
            patches.push(PatchRegion {
                offset: old.len(),
                old_len: 0,
                new_data: new[old.len()..].to_vec(),
            });
        }
        
        Patch { regions: patches }
    }
    
    /// Apply patch to existing file
    pub fn apply_patch(&self, path: &Path, patch: &Patch) -> Result<()>;
    
    /// Check if patching is more efficient than full write
    pub fn should_patch(&self, patch: &Patch, full_size: usize) -> bool {
        patch.size() < full_size / 2 // Patch if less than 50% of full size
    }
}
```

### 7. Metrics Tracker

```rust
/// Generation metrics for tracking efficiency
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct GenerationMetrics {
    /// Total generations performed
    pub total_generations: u64,
    /// Total bytes generated
    pub total_bytes: u64,
    /// Total time spent (microseconds)
    pub total_time_us: u64,
    /// Cache hits
    pub cache_hits: u64,
    /// Cache misses
    pub cache_misses: u64,
    /// Bytes saved via XOR patching
    pub bytes_saved_patching: u64,
    /// Estimated tokens saved (vs manual writing)
    pub estimated_tokens_saved: u64,
    /// Per-template statistics
    pub per_template: HashMap<String, TemplateStats>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct TemplateStats {
    pub uses: u64,
    pub total_bytes: u64,
    pub avg_time_us: u64,
}

impl GenerationMetrics {
    /// Estimate tokens saved based on output size
    /// Assumes ~4 characters per token average
    pub fn estimate_tokens_saved(output_bytes: usize, template_bytes: usize) -> u64 {
        let expansion = output_bytes.saturating_sub(template_bytes);
        (expansion / 4) as u64
    }
}
```

## Data Models

### Template Configuration (`dx.toml`)

```toml
[generator]
# Template search paths
template_paths = [".dx/templates", "~/.dx/templates"]

# Default output directory
output_dir = "src/generated"

# Enable XOR patching
enable_patching = true

# Watch mode configuration
[generator.watch]
enabled = false
debounce_ms = 500
patterns = ["src/**/*.schema.json"]

# Hook definitions
[[generator.hooks]]
trigger = "src/schemas/*.json"
template = "model"
output = "src/models/{{ name | pascal_case }}.rs"

[[generator.hooks]]
trigger = "src/api/*.yaml"
template = "api-client"
output = "src/clients/{{ name }}.ts"
```

### Binary Template Format Extension

```
┌─────────────────────────────────────────────────────────────────┐
│  HEADER (16 bytes) - Existing                                    │
├─────────────────────────────────────────────────────────────────┤
│  STRING TABLE - Existing                                         │
├─────────────────────────────────────────────────────────────────┤
│  PLACEHOLDER TABLE - Extended                                    │
│  - Now includes SmartPlaceholder metadata                        │
│  - Type information (u8)                                         │
│  - Transform chain (variable length)                             │
│  - Default value reference (u32 -> string table)                 │
├─────────────────────────────────────────────────────────────────┤
│  INSTRUCTION STREAM - Existing                                   │
├─────────────────────────────────────────────────────────────────┤
│  METADATA BLOCK - Extended                                       │
│  - Template name                                                 │
│  - Version string                                                │
│  - Parameter schemas (JSON)                                      │
│  - Output pattern                                                │
│  - Dependencies list                                             │
├─────────────────────────────────────────────────────────────────┤
│  SIGNATURE BLOCK (Optional, 64 bytes)                            │
│  - Ed25519 signature over all previous blocks                    │
└─────────────────────────────────────────────────────────────────┘
```

## Correctness Properties

*A property is a characteristic or behavior that should hold true across all valid executions of a system—essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.*



### Property 1: Template Compilation Round-Trip

*For any* valid template source file, compiling to .dxt format and then loading the .dxt file SHALL produce a template that renders identically to direct interpretation of the source.

**Validates: Requirements 9.1, 9.4**

### Property 2: Placeholder Resolution Correctness

*For any* template with placeholders and *for any* valid parameter set, the Generator SHALL:
- Replace all placeholders with their resolved values
- Apply type transformations correctly (PascalCase, snake_case, etc.)
- Use default values when parameters are omitted
- Resolve dependencies in topological order

**Validates: Requirements 4.1, 4.2, 4.3, 4.6**

### Property 3: XOR Patch Equivalence

*For any* file content A and B, applying `compute_patch(A, B)` to A SHALL produce content identical to B.

**Validates: Requirements 8.1, 8.2**

### Property 4: Registry Search Completeness

*For any* template registry and *for any* search query, the search results SHALL include all templates whose name or tags contain the query string (case-insensitive).

**Validates: Requirements 5.1, 5.4**

### Property 5: Scaffold Bundle Completeness

*For any* scaffold bundle definition and *for any* valid parameter set, executing the scaffold SHALL create exactly the files specified in the bundle (accounting for conditionals).

**Validates: Requirements 7.1, 7.2, 7.3**

### Property 6: Metrics Accuracy

*For any* generation operation, the recorded metrics SHALL satisfy:
- `bytes_generated` equals the actual output size
- `time_us` is within 10% of actual elapsed time
- `tokens_saved` equals `(output_bytes - template_bytes) / 4`

**Validates: Requirements 10.1, 10.2, 10.5**

### Property 7: Protected Region Preservation

*For any* file containing `// @dx:preserve` markers, regeneration SHALL preserve the content between preserve markers exactly.

**Validates: Requirements 8.4**

### Property 8: AI Protocol Request-Response Consistency

*For any* valid JSON-RPC generate request, the response SHALL contain either a successful result with content matching direct generation, or an error with a non-empty message.

**Validates: Requirements 3.1, 3.4**

### Property 9: Type Validation Correctness

*For any* placeholder with a specified type and *for any* input value:
- If the value matches the type, transformation succeeds
- If the value doesn't match, a descriptive error is returned

**Validates: Requirements 4.1, 1.4**

### Property 10: Watch Mode Debounce Behavior

*For any* sequence of N file changes within the debounce window, the Generator SHALL trigger exactly 1 regeneration (not N).

**Validates: Requirements 6.5**

### Property 11: Signature Verification

*For any* signed template, verification SHALL pass if and only if the signature matches the Ed25519 signature of the template content with the claimed public key.

**Validates: Requirements 5.5**

### Property 12: Default Value Application

*For any* template with default values and *for any* parameter set missing those parameters, the output SHALL be identical to providing the default values explicitly.

**Validates: Requirements 4.3, 3.3**

## Error Handling

### CLI Errors

| Error | Code | Message | Recovery |
|-------|------|---------|----------|
| Template not found | E001 | `Template '{name}' not found. Run 'dx gen --list' to see available templates.` | List templates |
| Invalid parameter | E002 | `Parameter '{name}' expects {type}, got '{value}'` | Show expected type |
| Output exists | E003 | `Output file '{path}' already exists. Use --force to overwrite.` | Suggest --force |
| Compilation error | E004 | `Syntax error at line {line}, column {col}: {message}` | Show location |
| Registry error | E005 | `Failed to connect to registry: {reason}` | Retry or offline mode |

### Generator Errors

| Error | Code | Recovery |
|-------|------|----------|
| Missing required parameter | G001 | Return error with parameter name and type |
| Circular dependency | G002 | Return error with dependency cycle |
| Patch application failed | G003 | Fall back to full file write |
| Cache corruption | G004 | Clear cache and regenerate |

## Testing Strategy

### Unit Tests

- Test each transform function (lowercase, PascalCase, etc.) with edge cases
- Test placeholder parsing with various type annotations
- Test XOR patch computation with identical, similar, and different content
- Test metrics calculation formulas

### Property-Based Tests

Using `proptest` for Rust and `fast-check` for TypeScript:

1. **Compilation Round-Trip**: Generate random valid templates, compile, load, verify equivalence
2. **Placeholder Resolution**: Generate random params, verify all placeholders resolved
3. **XOR Patch Equivalence**: Generate random byte sequences, verify patch application
4. **Search Completeness**: Generate random registries and queries, verify results
5. **Metrics Accuracy**: Generate operations, verify metric calculations

### Integration Tests

- End-to-end CLI command tests
- VS Code extension trigger tests (using VS Code test framework)
- Watch mode tests with file system events
- Registry publish/install cycle tests

### Configuration

- Property tests: minimum 100 iterations
- Tag format: `Feature: dx-generator-production, Property {N}: {description}`

