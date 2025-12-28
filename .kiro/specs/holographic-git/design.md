# Design Document: Holographic Git

## Overview

Holographic Git enables a "Phantom Mode" workflow where developers work with rich `.dxm` files locally while GitHub and legacy systems see standard `.md` files. The system uses Git's native clean/smudge filter mechanism to automatically convert between formats during git operations, providing full DX power locally while maintaining perfect backward compatibility.

The implementation spans three components:
1. **dx-cli** (crates/cli) - Git filter commands (`dx dxm clean`, `dx dxm smudge`, `dx dxm init`)
2. **dx-markdown** (crates/markdown) - Core conversion logic between DXM and Markdown
3. **VSCode Extension** (extension/) - Phantom Mode file hiding and Hologram View

## Architecture

```
┌─────────────────────────────────────────────────────────────────────────────────┐
│                     HOLOGRAPHIC GIT ARCHITECTURE                                 │
├─────────────────────────────────────────────────────────────────────────────────┤
│                                                                                 │
│  ┌─────────────────────────────────────────────────────────────────────────┐   │
│  │                         LOCAL MACHINE                                    │   │
│  │                                                                         │   │
│  │    README.dxm ←──── You see this, you edit this                        │   │
│  │         │                                                               │   │
│  │         │  ┌─────────────────────────────────────────────────────────┐ │   │
│  │         │  │ VSCode Extension (Hologram View)                        │ │   │
│  │         │  │ • Syntax highlighting                                   │ │   │
│  │         │  │ • Live preview                                          │ │   │
│  │         │  │ • Token counter                                         │ │   │
│  │         │  │ • Phantom Mode (hides .md files)                        │ │   │
│  │         │  │ • Binary cache generation (.dx/cache/)                  │ │   │
│  │         │  └─────────────────────────────────────────────────────────┘ │   │
│  │         │                                                               │   │
│  │         ▼                                                               │   │
│  │    git add / git commit                                                 │   │
│  │         │                                                               │   │
│  │         │  ┌─────────────────────────────────────────────────────────┐ │   │
│  │         └──│ Git Clean Filter (`dx dxm clean`)                       │ │   │
│  │            │ • Reads DXM from stdin                                  │ │   │
│  │            │ • Converts to CommonMark Markdown                       │ │   │
│  │            │ • Writes MD to stdout                                   │ │   │
│  │            │ • Git stores MD in index                                │ │   │
│  │            └─────────────────────────────────────────────────────────┘ │   │
│  │                                                                         │   │
│  └─────────────────────────────────────────────────────────────────────────┘   │
│                                          │                                      │
│                                     git push                                    │
│                                          │                                      │
│                                          ▼                                      │
│  ┌─────────────────────────────────────────────────────────────────────────┐   │
│  │                            GITHUB                                        │   │
│  │                                                                         │   │
│  │    README.md ←──── GitHub only sees this!                              │   │
│  │         │                                                               │   │
│  │         │  • Standard CommonMark Markdown                              │   │
│  │         │  • Renders perfectly                                         │   │
│  │         │  • No special support needed                                 │   │
│  │         │  • Works with all GitHub features                            │   │
│  │                                                                         │   │
│  └─────────────────────────────────────────────────────────────────────────┘   │
│                                          │                                      │
│                                     git clone                                   │
│                                          │                                      │
│                                          ▼                                      │
│  ┌─────────────────────────────────────────────────────────────────────────┐   │
│  │                      ANOTHER DEVELOPER                                   │   │
│  │                                                                         │   │
│  │    With DX:                                                             │   │
│  │         │  ┌─────────────────────────────────────────────────────────┐ │   │
│  │         └──│ Git Smudge Filter (`dx dxm smudge`)                     │ │   │
│  │            │ • Reads MD from git                                     │ │   │
│  │            │ • Converts to DXM format                                │ │   │
│  │            │ • Writes DXM to working directory                       │ │   │
│  │            └─────────────────────────────────────────────────────────┘ │   │
│  │         README.dxm ←── Full DX experience!                             │   │
│  │                                                                         │   │
│  │    Without DX:                                                          │   │
│  │         README.md ←── Standard markdown (still works!)                 │   │
│  │                                                                         │   │
│  └─────────────────────────────────────────────────────────────────────────┘   │
│                                                                                 │
└─────────────────────────────────────────────────────────────────────────────────┘
```

## Components and Interfaces

### CLI Commands (`crates/cli/src/commands/dxm.rs`)

```rust
/// DXM subcommands for Holographic Git
#[derive(Subcommand)]
pub enum DxmCommand {
    /// Git clean filter: DXM → Markdown (for staging)
    Clean {
        /// Read from file instead of stdin
        #[arg(short, long)]
        input: Option<PathBuf>,
    },
    
    /// Git smudge filter: Markdown → DXM (for checkout)
    Smudge {
        /// Read from file instead of stdin
        #[arg(short, long)]
        input: Option<PathBuf>,
    },
    
    /// Initialize DXM support in repository
    Init {
        /// Configure at user level (global)
        #[arg(long)]
        global: bool,
        /// Install pre-commit hooks
        #[arg(long)]
        hooks: bool,
    },
    
    /// Sync all .dxm files to .md shadows
    Sync {
        /// Specific files to sync
        files: Vec<PathBuf>,
    },
    
    /// Show DXM configuration status
    Status,
    
    /// Diagnose configuration issues
    Doctor,
    
    /// Convert DXM to human-readable text (for git diff)
    TextView {
        /// Input file
        input: Option<PathBuf>,
    },
}
```

### Clean Filter Module (`crates/markdown/src/git/clean.rs`)

```rust
/// Clean filter: converts DXM to Markdown for git storage
pub struct CleanFilter {
    /// Maximum input size (default: 100MB)
    pub max_size: usize,
}

impl CleanFilter {
    /// Create new clean filter with default settings
    pub fn new() -> Self;
    
    /// Process input from reader, write to writer
    pub fn process<R: Read, W: Write>(
        &self,
        input: R,
        output: W,
    ) -> Result<(), FilterError>;
    
    /// Convert DXM content to Markdown
    pub fn dxm_to_markdown(&self, dxm: &str) -> Result<String, FilterError>;
}

/// Filter processing errors
#[derive(Debug, thiserror::Error)]
pub enum FilterError {
    #[error("Input too large: {size} bytes (max: {max})")]
    InputTooLarge { size: usize, max: usize },
    
    #[error("Parse error: {0}")]
    ParseError(#[from] ParseError),
    
    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),
    
    #[error("Invalid UTF-8: {0}")]
    Utf8Error(#[from] std::str::Utf8Error),
}
```

### Smudge Filter Module (`crates/markdown/src/git/smudge.rs`)

```rust
/// Smudge filter: converts Markdown to DXM on checkout
pub struct SmudgeFilter {
    /// Maximum input size (default: 100MB)
    pub max_size: usize,
    /// Auto-generate references for repeated URLs
    pub auto_refs: bool,
}

impl SmudgeFilter {
    /// Create new smudge filter with default settings
    pub fn new() -> Self;
    
    /// Process input from reader, write to writer
    /// On error, passes through original content (graceful degradation)
    pub fn process<R: Read, W: Write>(
        &self,
        input: R,
        output: W,
    ) -> Result<(), FilterError>;
    
    /// Convert Markdown content to DXM
    pub fn markdown_to_dxm(&self, md: &str) -> Result<String, FilterError>;
}
```

### Format Detector (`crates/markdown/src/git/detect.rs`)

```rust
/// Detected format type
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DetectedFormat {
    /// DXM LLM format (starts with @dxm| or N|)
    Dxm,
    /// Standard Markdown
    Markdown,
    /// Binary DXM format (starts with DXMB)
    Binary,
    /// Unknown format
    Unknown,
}

/// Detect the format of input content
pub fn detect_format(content: &[u8]) -> DetectedFormat;

/// Check if content is already in target format
pub fn is_format(content: &[u8], format: DetectedFormat) -> bool;
```

### Repository Initializer (`crates/markdown/src/git/init.rs`)

```rust
/// Initialize DXM support in a git repository
pub struct RepoInitializer {
    /// Repository root path
    pub repo_root: PathBuf,
    /// Whether to configure globally
    pub global: bool,
    /// Whether to install hooks
    pub install_hooks: bool,
}

impl RepoInitializer {
    /// Initialize DXM support
    pub fn init(&self) -> Result<InitResult, InitError>;
    
    /// Configure git filters
    fn configure_filters(&self) -> Result<(), InitError>;
    
    /// Update .gitattributes
    fn update_gitattributes(&self) -> Result<(), InitError>;
    
    /// Create .dx/config
    fn create_dx_config(&self) -> Result<(), InitError>;
    
    /// Install pre-commit hook
    fn install_hooks(&self) -> Result<(), InitError>;
}

/// Initialization result
pub struct InitResult {
    pub filters_configured: bool,
    pub gitattributes_updated: bool,
    pub dx_config_created: bool,
    pub hooks_installed: bool,
}
```

### VSCode Extension - Phantom Mode (`extension/src/phantomMode.ts`)

```typescript
/**
 * Phantom Mode: hides shadow .md files from file explorer
 */
export class PhantomModeManager {
    private enabled: boolean;
    private excludePatterns: Map<string, boolean>;
    
    constructor(context: vscode.ExtensionContext);
    
    /**
     * Enable phantom mode - hide .md files with .dxm counterparts
     */
    enable(): Promise<void>;
    
    /**
     * Disable phantom mode - show all files
     */
    disable(): Promise<void>;
    
    /**
     * Toggle phantom mode
     */
    toggle(): Promise<void>;
    
    /**
     * Update exclusions when files change
     */
    private updateExclusions(): Promise<void>;
    
    /**
     * Get files.exclude patterns for workspace settings
     */
    private getExcludePatterns(): Record<string, boolean>;
}
```

### VSCode Extension - Binary Cache (`extension/src/binaryCache.ts`)

```typescript
/**
 * Manages binary cache generation for DXM files
 */
export class BinaryCacheManager {
    private cacheDir: string;
    
    constructor(workspaceRoot: string);
    
    /**
     * Generate cache files for a DXM document
     */
    async generateCache(dxmPath: string): Promise<CacheResult>;
    
    /**
     * Generate .dxb binary format
     */
    private async generateBinary(doc: DxmDocument, outputPath: string): Promise<void>;
    
    /**
     * Generate .llm token-optimized format
     */
    private async generateLlm(doc: DxmDocument, outputPath: string): Promise<void>;
    
    /**
     * Ensure .dx/cache directory exists and is gitignored
     */
    private ensureCacheDir(): Promise<void>;
}

interface CacheResult {
    binaryPath: string;
    llmPath: string;
    tokenCount: number;
    tokenSavings: number;
}
```

### VSCode Extension - Hologram View (`extension/src/hologramView.ts`)

```typescript
/**
 * Hologram View: enhanced DXM editing experience
 */
export class HologramViewProvider implements vscode.WebviewViewProvider {
    private view?: vscode.WebviewView;
    
    constructor(
        private readonly extensionUri: vscode.Uri,
        private readonly cacheManager: BinaryCacheManager
    );
    
    /**
     * Resolve webview view
     */
    resolveWebviewView(
        webviewView: vscode.WebviewView,
        context: vscode.WebviewViewResolveContext,
        token: vscode.CancellationToken
    ): void;
    
    /**
     * Update preview with current document
     */
    updatePreview(document: vscode.TextDocument): void;
    
    /**
     * Get HTML content for webview
     */
    private getHtmlContent(doc: DxmDocument): string;
}

/**
 * Token counter status bar item
 */
export class TokenCounterStatusBar {
    private statusBarItem: vscode.StatusBarItem;
    
    constructor();
    
    /**
     * Update token count display
     */
    update(dxmTokens: number, mdTokens: number): void;
    
    /**
     * Show status bar item
     */
    show(): void;
    
    /**
     * Hide status bar item
     */
    hide(): void;
}
```

## Data Models

### Git Configuration Files

**.gitattributes**:
```gitattributes
# DXM files use clean/smudge filters
*.dxm filter=dxm diff=dxm text

# Mark as text files for proper line ending handling
*.dxm text
```

**.gitconfig** (local or global):
```ini
[filter "dxm"]
    clean = dx dxm clean
    smudge = dx dxm smudge
    required = true

[diff "dxm"]
    textconv = dx dxm text-view
    cachetextconv = true
```

**.dx/config**:
```toml
[dxm]
enabled = true
auto_refs = true
phantom_mode = true

[cache]
enabled = true
directory = ".dx/cache"
```

### Pre-Commit Hook

**.git/hooks/pre-commit**:
```bash
#!/bin/bash
# DXM Pre-Commit Hook: Sync shadow files

# Check if dx is installed
if ! command -v dx &> /dev/null; then
    # DX not installed, skip sync
    exit 0
fi

# Sync all staged .dxm files
for dxm in $(git diff --cached --name-only | grep '\.dxm$'); do
    md="${dxm%.dxm}.md"
    dx dxm clean --input "$dxm" > "$md"
    git add "$md"
done

exit 0
```

## Correctness Properties

*A property is a characteristic or behavior that should hold true across all valid executions of a system—essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.*

### Property 1: Clean-Smudge Round Trip

*For any* valid DXM document, applying the clean filter (DXM → MD) and then the smudge filter (MD → DXM) SHALL produce a document that is semantically equivalent to the original.

**Validates: Requirements 1.2, 2.2, 1.3-1.8, 2.3-2.7**

### Property 2: Smudge-Clean Round Trip

*For any* valid Markdown document, applying the smudge filter (MD → DXM) and then the clean filter (DXM → MD) SHALL produce a document that is semantically equivalent to the original.

**Validates: Requirements 1.2, 2.2, 9.3**

### Property 3: Format Detection Idempotence

*For any* content that is already in the target format, the filter SHALL pass it through unchanged. Specifically:
- Clean filter on Markdown input → unchanged Markdown output
- Smudge filter on DXM input → unchanged DXM output

**Validates: Requirements 1.9, 2.8**

### Property 4: Reference Expansion Completeness

*For any* DXM document with reference definitions and usages, the clean filter output SHALL contain no `^key` references—all references SHALL be expanded to their full values inline.

**Validates: Requirements 1.6**

### Property 5: Reference Auto-Generation

*For any* Markdown document with URLs appearing 2 or more times, the smudge filter with auto_refs enabled SHALL generate reference definitions and replace repeated URLs with `^key` references.

**Validates: Requirements 2.6**

### Property 6: Token Efficiency

*For any* document with repeated URLs (appearing 2+ times), the DXM format SHALL have fewer tokens than the equivalent Markdown format.

**Validates: Requirements 6.4**

### Property 7: CommonMark Validity

*For any* DXM document, the clean filter output SHALL be valid CommonMark Markdown that can be parsed by any CommonMark-compliant parser.

**Validates: Requirements 9.3**

### Property 8: Filter Input Validation

*For any* input to the clean or smudge filter:
- Invalid UTF-8 sequences SHALL be rejected with an error
- Input exceeding the size limit SHALL be rejected with an error
- No code execution SHALL occur from document content

**Validates: Requirements 14.1, 14.2, 14.3, 14.4**

### Property 9: Binary Cache Safety

*For any* generated binary cache file (.dxb), the file SHALL NOT contain executable code or scripts that could be executed by loading the cache.

**Validates: Requirements 14.5**

### Property 10: Header Level Preservation

*For any* header in a DXM document with level N (1-6), after clean filter conversion, the Markdown output SHALL have exactly N `#` characters, and after smudge filter conversion back, the header SHALL have level N.

**Validates: Requirements 1.3, 2.3**

### Property 11: Code Block Content Preservation

*For any* code block in a document, the content inside the code block SHALL be preserved exactly through clean and smudge filter conversions, with no modifications to whitespace, indentation, or characters.

**Validates: Requirements 1.5, 2.5**

## Error Handling

### Filter Errors

```rust
/// Errors that can occur during filter processing
#[derive(Debug, thiserror::Error)]
pub enum FilterError {
    /// Input exceeds maximum allowed size
    #[error("Input too large: {size} bytes exceeds maximum of {max} bytes")]
    InputTooLarge { size: usize, max: usize },
    
    /// Failed to parse input content
    #[error("Parse error at line {line}, column {column}: {message}")]
    ParseError {
        message: String,
        line: usize,
        column: usize,
    },
    
    /// Invalid UTF-8 encoding
    #[error("Invalid UTF-8 at byte position {position}")]
    InvalidUtf8 { position: usize },
    
    /// IO error during read/write
    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),
    
    /// Format detection failed
    #[error("Unable to detect input format")]
    UnknownFormat,
}
```

### Initialization Errors

```rust
/// Errors that can occur during repository initialization
#[derive(Debug, thiserror::Error)]
pub enum InitError {
    /// Not in a git repository
    #[error("Not in a git repository")]
    NotGitRepo,
    
    /// Failed to configure git
    #[error("Failed to configure git: {0}")]
    GitConfigError(String),
    
    /// Failed to write .gitattributes
    #[error("Failed to update .gitattributes: {0}")]
    GitattributesError(String),
    
    /// Failed to create .dx directory
    #[error("Failed to create .dx directory: {0}")]
    DxDirError(String),
    
    /// Failed to install hooks
    #[error("Failed to install hooks: {0}")]
    HookError(String),
    
    /// Permission denied
    #[error("Permission denied: {0}")]
    PermissionDenied(String),
}
```

### Graceful Degradation Strategy

The smudge filter implements graceful degradation:

1. **On parse error**: Pass through original content unchanged, log warning to stderr
2. **On conversion error**: Pass through original content unchanged, log warning to stderr
3. **On DX not installed**: Git filter not configured, files pass through as-is

This ensures that:
- Repositories always remain functional
- Developers without DX can still work with the codebase
- Partial failures don't break the entire workflow

## Testing Strategy

### Unit Tests

Unit tests will cover specific examples and edge cases:

- Empty documents
- Documents with only headers
- Documents with all inline style types
- Documents with nested structures
- Code blocks with various languages
- Tables with different column counts
- Reference definitions and usages
- Malformed inputs (for error handling)
- Large inputs (for size limit testing)
- Invalid UTF-8 sequences

### Property-Based Tests

Property-based tests will use the `proptest` crate (Rust) and `fast-check` (TypeScript) with minimum 100 iterations per property:

1. **Round-trip properties** (Properties 1, 2, 10, 11)
   - Generate random valid documents
   - Apply filter chain
   - Verify semantic equivalence

2. **Idempotence properties** (Property 3)
   - Generate documents in target format
   - Apply filter
   - Verify unchanged output

3. **Reference properties** (Properties 4, 5)
   - Generate documents with references
   - Verify expansion/generation behavior

4. **Validation properties** (Properties 7, 8, 9)
   - Generate various inputs
   - Verify output validity and safety

### Integration Tests

Integration tests will verify end-to-end workflows:

- `dx dxm init` creates correct configuration
- Git operations with filters work correctly
- VSCode extension commands function properly
- Pre-commit hook syncs files correctly

### Benchmark Tests

Performance benchmarks using `criterion` (Rust):

- Clean filter throughput (target: 10MB/s)
- Smudge filter throughput (target: 10MB/s)
- Format detection speed (target: <1ms)
- Binary cache generation (target: <500ms for 100KB)

## File Structure

```
crates/markdown/src/git/
├── mod.rs           # Module exports
├── clean.rs         # Clean filter implementation
├── smudge.rs        # Smudge filter implementation
├── detect.rs        # Format detection
├── init.rs          # Repository initialization
└── sync.rs          # Shadow file synchronization

crates/cli/src/commands/
└── dxm.rs           # DXM CLI commands (extended)

extension/src/
├── phantomMode.ts   # Phantom mode file hiding
├── binaryCache.ts   # Binary cache generation
├── hologramView.ts  # Hologram view provider
└── tokenCounter.ts  # Token counter status bar
```

