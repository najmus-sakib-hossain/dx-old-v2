# dx-style Architecture

This document describes the architecture of the `dx-style` crate, a binary-first CSS engine with zero-copy parsing and DX Serializer output.

## Overview

dx-style is a high-performance CSS generation engine that transforms utility class names into CSS rules. It features:

- **Incremental parsing** for efficient re-processing of changed content
- **Auto-grouping** for automatic class deduplication
- **Binary Dawn format** for zero-copy CSS loading in production
- **Pipeline architecture** for testable, maintainable code

## Module Structure

```
crates/style/src/
├── lib.rs              # Crate root, StyleError, compile() function
├── main.rs             # CLI entry point
├── animation/          # CSS animation utilities
├── binary/             # Binary format encoding/decoding
│   ├── dawn.rs         # Binary Dawn zero-copy format
│   ├── values.rs       # CSS property encoding
│   └── ...
├── cache/              # CSS rule caching
├── config/             # Configuration management
│   ├── mod.rs          # Config loading from .dxs/.toml
│   └── rebuild_config.rs # RebuildConfig struct
├── core/               # Core style engine
│   ├── mod.rs          # AppState, rebuild_styles()
│   ├── engine/         # StyleEngine implementation
│   ├── group/          # GroupRegistry for auto-grouping
│   ├── pipeline/       # Decomposed rebuild pipeline
│   │   ├── types.rs    # Pipeline data structures
│   │   ├── html_parser.rs
│   │   ├── group_analyzer.rs
│   │   ├── html_rewriter.rs
│   │   ├── css_generator.rs
│   │   └── output_writer.rs
│   ├── color/          # Color manipulation
│   ├── formatter.rs    # CSS formatting
│   ├── mutex_ext.rs    # Safe mutex handling
│   └── output.rs       # CssOutput writer
├── datasource/         # File I/O abstraction
├── generator/          # CSS rule generation
├── grouping/           # Class grouping logic
├── header/             # CSS header generation
├── integration/        # External integrations
├── migration/          # Migration utilities
├── parser/             # HTML parsing
│   ├── mod.rs          # extract_classes_fast()
│   ├── incremental.rs  # IncrementalParser
│   └── arbitrary.rs    # Arbitrary value parsing
├── platform/           # Platform-specific code
├── remote/             # Remote style loading
├── serializer/         # DX Serializer integration
├── similarity/         # String similarity for grouping
├── telemetry/          # Performance metrics
├── theme/              # Theme generation
└── watcher/            # File watching
```

## Data Flow

```mermaid
flowchart TD
    subgraph Input
        HTML[HTML File]
        ENV[Environment Variables]
    end

    subgraph Configuration
        RC[RebuildConfig]
        ENV --> RC
    end

    subgraph Pipeline["Rebuild Pipeline"]
        direction TB
        HP[HTML Parser]
        GA[Group Analyzer]
        HR[HTML Rewriter]
        CG[CSS Generator]
        OW[Output Writer]
        
        HP --> |ExtractedContent| GA
        GA --> |GroupAnalysis| HR
        GA --> |GroupAnalysis| CG
        HR --> |RewritePlan| HTML2[Updated HTML]
        CG --> |GeneratedCss| OW
    end

    subgraph State
        AS[AppState]
        GR[GroupRegistry]
        SE[StyleEngine]
    end

    subgraph Output
        CSS[CSS File]
        BD[Binary Dawn]
    end

    HTML --> HP
    RC --> Pipeline
    AS --> Pipeline
    SE --> CG
    GR --> GA
    OW --> CSS
    OW --> BD
```

## Pipeline Phases

The rebuild pipeline is decomposed into distinct phases for testability and maintainability:

### 1. HTML Parser (`html_parser.rs`)

**Input:** Raw HTML bytes, IncrementalParser instance, capacity hint

**Output:** `ExtractedContent` containing:
- `classes`: Set of unique class names
- `group_events`: Events for auto-grouping analysis
- `content_hash`: Hash for change detection

**Responsibility:** Extract all class names from HTML using SIMD-accelerated parsing. Supports grouping syntax like `@group(class1 class2)`.

### 2. Group Analyzer (`group_analyzer.rs`)

**Input:** `ExtractedContent`, StyleEngine, RebuildConfig

**Output:** `GroupAnalysis` containing:
- `registry`: GroupRegistry with analyzed groups
- `processed_classes`: Classes after group processing
- `suggested_renames`: Optimization suggestions

**Responsibility:** Analyze class patterns and suggest group optimizations based on similarity thresholds.

### 3. HTML Rewriter (`html_rewriter.rs`)

**Input:** HTML bytes, `GroupAnalysis`, RebuildConfig

**Output:** `Option<RewritePlan>` containing:
- `html`: Rewritten HTML bytes
- `groups`: Modified group information
- `modified`: Whether changes were made

**Responsibility:** Apply group renames and optimizations to HTML. Returns `None` if no changes needed.

### 4. CSS Generator (`css_generator.rs`)

**Input:** Class set, GroupRegistry, StyleEngine

**Output:** `GeneratedCss` containing:
- `rules`: Vector of `CssRule` (class_name, css)
- `total_bytes`: Total CSS size

**Responsibility:** Generate CSS rules for all classes using the style engine and group registry.

### 5. Output Writer (`output_writer.rs`)

**Input:** `GeneratedCss`, WriteMode (Full or Incremental)

**Output:** CSS bytes, `WriteStats`

**Responsibility:** Prepare CSS content for writing. Supports full rebuild or incremental updates.

## Key Components

### AppState

Runtime state for the CSS generation pipeline:

```rust
pub struct AppState {
    pub html_hash: u64,           // Change detection
    pub class_cache: AHashSet<String>,
    pub css_out: CssOutput,
    pub css_index: AHashMap<String, RuleMeta>,
    pub group_registry: GroupRegistry,
    pub incremental_parser: IncrementalParser,
    // State flags (moved from global statics)
    pub base_layer_present: bool,
    pub properties_layer_present: bool,
    pub first_log_done: bool,
}
```

### RebuildConfig

Typed configuration replacing environment variables:

```rust
pub struct RebuildConfig {
    pub force_full: bool,
    pub force_format: bool,
    pub debug: bool,
    pub silent: bool,
    pub disable_incremental: bool,
    pub group_rename_threshold: f64,
    pub aggressive_rewrite: bool,
    pub utility_overlap_threshold: f64,
    pub cache_dir: String,
    pub style_bin_path: String,
}
```

### StyleEngine

The core engine for generating CSS from utility classes. Lazily initialized via `AppState::engine()`.

### GroupRegistry

Registry for auto-grouped classnames. Manages group definitions and generates CSS for grouped classes.

## Error Handling

All errors flow through `StyleError`:

```rust
pub enum StyleError {
    InputReadError { path: PathBuf, source: io::Error },
    OutputWriteError { path: PathBuf, source: io::Error },
    EngineNotInitialized,
    ParseError { message: String, line: usize, column: usize },
    BinaryError(BinaryDawnError),
    ThemeError(String),
    InvalidPropertyByte(u8),
    ConfigError { message: String },
    MutexPoisoned,
    HtmlParseError { message: String },
}
```

## Binary Dawn Format

Zero-copy CSS format for production deployments:

- Sub-microsecond style lookups
- Binary search for O(log n) access
- Compact encoding with varint compression

## Thread Safety

- `AppState` is wrapped in `Arc<Mutex<AppState>>`
- `StyleEngine` uses `OnceLock` for lazy initialization
- `MutexExt` trait provides safe mutex handling with poison recovery

## Configuration

Configuration is loaded from:
1. `.dx/config.dxs` (DX Serializer format, preferred)
2. `.dx/config.toml` (legacy TOML format)

Environment variables are converted to `RebuildConfig` at the CLI entry point only.
