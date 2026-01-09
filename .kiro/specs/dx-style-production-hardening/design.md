# Design Document: dx-style Production Hardening

## Overview

This design addresses critical architectural issues in the `crates/style` codebase to achieve true production readiness. The primary goals are:

1. **Safety**: Eliminate all unsafe patterns that could cause undefined behavior
2. **Maintainability**: Break monolithic code into focused, testable components
3. **Predictability**: Remove global mutable state in favor of explicit state passing
4. **Consistency**: Establish uniform error handling and configuration patterns

The design follows Rust best practices and prioritizes correctness over performance optimizations.

## Architecture

### Current State (Problems)

```
┌─────────────────────────────────────────────────────────────────┐
│                    rebuild_styles() - 1,377 lines               │
│  ┌─────────────────────────────────────────────────────────┐   │
│  │ HTML Parsing + Group Analysis + HTML Rewriting +        │   │
│  │ CSS Generation + Caching + File I/O + Logging           │   │
│  │ ALL MIXED TOGETHER                                      │   │
│  └─────────────────────────────────────────────────────────┘   │
│                              │                                  │
│                              ▼                                  │
│  ┌──────────────────┐  ┌──────────────────┐                    │
│  │ Global AtomicBool│  │ Environment Vars │                    │
│  │ Flags (4x)       │  │ for Config (15+) │                    │
│  └──────────────────┘  └──────────────────┘                    │
└─────────────────────────────────────────────────────────────────┘
```

### Target State (Solution)

```
┌─────────────────────────────────────────────────────────────────┐
│                    RebuildPipeline (<100 lines)                 │
│                              │                                  │
│         ┌────────────────────┼────────────────────┐            │
│         ▼                    ▼                    ▼            │
│  ┌─────────────┐    ┌─────────────┐    ┌─────────────┐        │
│  │ HtmlParser  │───▶│GroupAnalyzer│───▶│ HtmlRewriter│        │
│  └─────────────┘    └─────────────┘    └─────────────┘        │
│         │                                     │                │
│         ▼                                     ▼                │
│  ┌─────────────┐                      ┌─────────────┐         │
│  │CssGenerator │◀─────────────────────│             │         │
│  └─────────────┘                      └─────────────┘         │
│         │                                                      │
│         ▼                                                      │
│  ┌─────────────┐    ┌─────────────┐                           │
│  │OutputWriter │    │RebuildConfig│ (typed, passed explicitly)│
│  └─────────────┘    └─────────────┘                           │
└─────────────────────────────────────────────────────────────────┘
```

## Components and Interfaces

### 1. Safe CSS Property Converter

**Location**: `crates/style/src/binary/values.rs`

**Current Problem**:
```rust
// DANGEROUS: Undefined behavior if prop_byte is invalid
let prop = unsafe { std::mem::transmute::<u8, CssProperty>(prop_byte) };
```

**Solution**:
```rust
/// Error returned when converting an invalid byte to CssProperty
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("Invalid CSS property byte: 0x{0:02X}")]
pub struct InvalidPropertyError(pub u8);

impl TryFrom<u8> for CssProperty {
    type Error = InvalidPropertyError;
    
    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            0x01 => Ok(CssProperty::Display),
            0x02 => Ok(CssProperty::FlexDirection),
            0x03 => Ok(CssProperty::FlexWrap),
            0x04 => Ok(CssProperty::JustifyContent),
            0x05 => Ok(CssProperty::AlignItems),
            0x06 => Ok(CssProperty::AlignSelf),
            0x07 => Ok(CssProperty::Position),
            0x08 => Ok(CssProperty::Padding),
            0x09 => Ok(CssProperty::PaddingTop),
            0x0A => Ok(CssProperty::PaddingRight),
            0x0B => Ok(CssProperty::PaddingBottom),
            0x0C => Ok(CssProperty::PaddingLeft),
            0x0D => Ok(CssProperty::Margin),
            0x0E => Ok(CssProperty::MarginTop),
            0x0F => Ok(CssProperty::MarginRight),
            0x10 => Ok(CssProperty::MarginBottom),
            0x11 => Ok(CssProperty::MarginLeft),
            0x12 => Ok(CssProperty::Width),
            0x13 => Ok(CssProperty::Height),
            0x14 => Ok(CssProperty::Color),
            0x15 => Ok(CssProperty::Background),
            0x16 => Ok(CssProperty::Border),
            0x17 => Ok(CssProperty::BorderWidth),
            0x18 => Ok(CssProperty::BorderRadius),
            0x19 => Ok(CssProperty::FontSize),
            0x1A => Ok(CssProperty::FontWeight),
            0x1B => Ok(CssProperty::LineHeight),
            0x1C => Ok(CssProperty::TextAlign),
            0x1D => Ok(CssProperty::BoxShadow),
            0x1E => Ok(CssProperty::Overflow),
            0x1F => Ok(CssProperty::OverflowX),
            0x20 => Ok(CssProperty::OverflowY),
            0x21 => Ok(CssProperty::Top),
            0x22 => Ok(CssProperty::Right),
            0x23 => Ok(CssProperty::Bottom),
            0x24 => Ok(CssProperty::Left),
            0x25 => Ok(CssProperty::ZIndex),
            _ => Err(InvalidPropertyError(value)),
        }
    }
}

impl From<CssProperty> for u8 {
    fn from(prop: CssProperty) -> Self {
        prop as u8
    }
}
```

### 2. Configuration Manager

**Location**: `crates/style/src/config/rebuild_config.rs` (new file)

```rust
/// Configuration for the rebuild pipeline
#[derive(Debug, Clone)]
pub struct RebuildConfig {
    /// Force full rebuild even if HTML unchanged
    pub force_full: bool,
    /// Force CSS formatting
    pub force_format: bool,
    /// Enable debug logging
    pub debug: bool,
    /// Suppress output logging
    pub silent: bool,
    /// Disable incremental parsing
    pub disable_incremental: bool,
    /// Group rename similarity threshold (0.0 - 1.0)
    pub group_rename_threshold: f64,
    /// Enable aggressive group rewriting
    pub aggressive_rewrite: bool,
    /// Utility overlap threshold for group rewriting
    pub utility_overlap_threshold: f64,
}

impl Default for RebuildConfig {
    fn default() -> Self {
        Self {
            force_full: false,
            force_format: false,
            debug: false,
            silent: false,
            disable_incremental: false,
            group_rename_threshold: 0.6,
            aggressive_rewrite: false,
            utility_overlap_threshold: 0.5,
        }
    }
}

impl RebuildConfig {
    /// Create a new builder for RebuildConfig
    pub fn builder() -> RebuildConfigBuilder {
        RebuildConfigBuilder::default()
    }
    
    /// Create RebuildConfig from environment variables (CLI entry point only)
    pub fn from_env() -> Self {
        Self {
            force_full: std::env::var("DX_FORCE_FULL").ok().as_deref() == Some("1"),
            force_format: std::env::var("DX_FORCE_FORMAT").ok().as_deref() == Some("1"),
            debug: std::env::var("DX_DEBUG").ok().as_deref() == Some("1"),
            silent: std::env::var("DX_SILENT_FORMAT").ok().as_deref() == Some("1"),
            disable_incremental: std::env::var("DX_DISABLE_INCREMENTAL").ok().as_deref() == Some("1"),
            group_rename_threshold: std::env::var("DX_GROUP_RENAME_SIMILARITY")
                .ok()
                .and_then(|s| s.parse().ok())
                .unwrap_or(0.6),
            aggressive_rewrite: std::env::var("DX_GROUP_AGGRESSIVE_REWRITE").ok().as_deref() == Some("1"),
            utility_overlap_threshold: std::env::var("DX_GROUP_REWRITE_UTILITY_OVERLAP")
                .ok()
                .and_then(|s| s.parse().ok())
                .unwrap_or(0.5),
        }
    }
}

#[derive(Debug, Default)]
pub struct RebuildConfigBuilder {
    config: RebuildConfig,
}

impl RebuildConfigBuilder {
    pub fn force_full(mut self, value: bool) -> Self {
        self.config.force_full = value;
        self
    }
    
    pub fn force_format(mut self, value: bool) -> Self {
        self.config.force_format = value;
        self
    }
    
    pub fn debug(mut self, value: bool) -> Self {
        self.config.debug = value;
        self
    }
    
    pub fn silent(mut self, value: bool) -> Self {
        self.config.silent = value;
        self
    }
    
    pub fn build(self) -> RebuildConfig {
        self.config
    }
}
```

### 3. Pipeline Phase Components

**Location**: `crates/style/src/core/pipeline/` (new module)

#### 3.1 Phase Data Structures

```rust
// crates/style/src/core/pipeline/types.rs

/// Result of HTML parsing phase
#[derive(Debug, Clone)]
pub struct ExtractedContent {
    /// Set of unique class names found
    pub classes: AHashSet<String>,
    /// Group events for auto-grouping analysis
    pub group_events: Vec<GroupEvent>,
    /// Hash of the parsed HTML content
    pub content_hash: u64,
}

/// Result of group analysis phase
#[derive(Debug, Clone)]
pub struct GroupAnalysis {
    /// The group registry with analyzed groups
    pub registry: GroupRegistry,
    /// Classes after group processing
    pub processed_classes: AHashSet<String>,
    /// Suggested renames (old_name -> new_name)
    pub suggested_renames: Vec<(String, String)>,
}

/// Plan for HTML rewriting
#[derive(Debug, Clone)]
pub struct RewritePlan {
    /// The rewritten HTML bytes
    pub html: Vec<u8>,
    /// Groups that were created/modified
    pub groups: Vec<GroupInfo>,
    /// Whether any changes were made
    pub modified: bool,
}

/// Result of CSS generation phase
#[derive(Debug, Clone)]
pub struct GeneratedCss {
    /// The generated CSS rules
    pub rules: Vec<CssRule>,
    /// Total bytes of CSS generated
    pub total_bytes: usize,
}

/// A single CSS rule
#[derive(Debug, Clone)]
pub struct CssRule {
    /// The class name (selector)
    pub class_name: String,
    /// The CSS content
    pub css: String,
}

/// Result of the entire rebuild operation
#[derive(Debug)]
pub struct RebuildResult {
    /// Whether HTML was modified during this rebuild
    pub html_modified: bool,
    /// Number of classes added
    pub classes_added: usize,
    /// Number of classes removed
    pub classes_removed: usize,
    /// Processing statistics
    pub stats: RebuildStats,
}

/// Statistics from rebuild operation
#[derive(Debug, Default)]
pub struct RebuildStats {
    pub hash_duration: Duration,
    pub parse_duration: Duration,
    pub diff_duration: Duration,
    pub cache_duration: Duration,
    pub write_duration: Duration,
}
```

#### 3.2 Phase Implementations

```rust
// crates/style/src/core/pipeline/html_parser.rs

/// Parse HTML and extract class information
pub fn parse_html(
    html_bytes: &[u8],
    incremental_parser: &mut IncrementalParser,
    capacity_hint: usize,
) -> ExtractedContent {
    let extracted = incremental_parser.parse_incremental(html_bytes, capacity_hint);
    
    let content_hash = {
        let mut hasher = AHasher::default();
        hasher.write(html_bytes);
        hasher.finish()
    };
    
    ExtractedContent {
        classes: extracted.classes,
        group_events: extracted.group_events,
        content_hash,
    }
}
```

```rust
// crates/style/src/core/pipeline/group_analyzer.rs

/// Analyze groups from extracted content
pub fn analyze_groups(
    content: &ExtractedContent,
    engine: &StyleEngine,
    config: &RebuildConfig,
) -> GroupAnalysis {
    let mut classes = content.classes.clone();
    let registry = GroupRegistry::analyze(
        &content.group_events,
        &mut classes,
        Some(engine),
    );
    
    let suggested_renames = compute_suggested_renames(
        &registry,
        config.group_rename_threshold,
    );
    
    GroupAnalysis {
        registry,
        processed_classes: classes,
        suggested_renames,
    }
}

fn compute_suggested_renames(
    registry: &GroupRegistry,
    threshold: f64,
) -> Vec<(String, String)> {
    // Extract rename logic from rebuild_styles
    // Return list of (old_name, new_name) pairs
    Vec::new() // Implementation extracted from existing code
}
```

```rust
// crates/style/src/core/pipeline/html_rewriter.rs

/// Rewrite HTML based on group analysis
pub fn rewrite_html(
    html_bytes: &[u8],
    analysis: &GroupAnalysis,
    config: &RebuildConfig,
) -> Option<RewritePlan> {
    // Extract HTML rewriting logic from rebuild_styles
    // Return None if no changes needed
    None // Implementation extracted from existing code
}
```

```rust
// crates/style/src/core/pipeline/css_generator.rs

/// Generate CSS for the given classes
pub fn generate_css(
    classes: &AHashSet<String>,
    registry: &GroupRegistry,
    engine: &StyleEngine,
) -> GeneratedCss {
    let mut rules = Vec::with_capacity(classes.len());
    let mut total_bytes = 0;
    
    for class in classes {
        if registry.is_internal_token(class) {
            continue;
        }
        
        let css = if let Some(alias_css) = registry.generate_css_for(class, engine) {
            alias_css.to_string()
        } else if let Some(css) = engine.css_for_class(class) {
            css
        } else {
            continue;
        };
        
        total_bytes += css.len();
        rules.push(CssRule {
            class_name: class.clone(),
            css,
        });
    }
    
    GeneratedCss { rules, total_bytes }
}
```

```rust
// crates/style/src/core/pipeline/output_writer.rs

/// Write CSS output to the configured destination
pub fn write_output(
    css: &GeneratedCss,
    state: &mut AppState,
    mode: WriteMode,
) -> Result<WriteStats, StyleError> {
    // Extract output writing logic from rebuild_styles
    Ok(WriteStats::default())
}

pub enum WriteMode {
    Full,
    Incremental { added: Vec<String>, removed: Vec<String> },
}
```

#### 3.3 Orchestrator

```rust
// crates/style/src/core/pipeline/mod.rs

pub mod types;
pub mod html_parser;
pub mod group_analyzer;
pub mod html_rewriter;
pub mod css_generator;
pub mod output_writer;

use types::*;

/// Main rebuild pipeline orchestrator
/// 
/// This function coordinates the rebuild phases but delegates
/// all actual work to focused phase functions.
pub fn rebuild_styles(
    state: Arc<Mutex<AppState>>,
    index_path: &str,
    config: &RebuildConfig,
    is_initial_run: bool,
) -> Result<RebuildResult, StyleError> {
    let mut stats = RebuildStats::default();
    
    // Phase 1: Read and parse HTML
    let html_bytes = datasource::read_file(index_path)
        .map_err(|e| StyleError::InputReadError { 
            path: index_path.into(), 
            source: e 
        })?;
    
    let parse_start = Instant::now();
    let content = {
        let mut guard = state.lock().map_err(|_| StyleError::MutexPoisoned)?;
        let hint = guard.class_cache.len().next_power_of_two();
        html_parser::parse_html(&html_bytes, &mut guard.incremental_parser, hint)
    };
    stats.parse_duration = parse_start.elapsed();
    
    // Early exit if unchanged
    if !config.force_full && !is_initial_run {
        let guard = state.lock().map_err(|_| StyleError::MutexPoisoned)?;
        if guard.html_hash == content.content_hash {
            return Ok(RebuildResult {
                html_modified: false,
                classes_added: 0,
                classes_removed: 0,
                stats,
            });
        }
    }
    
    // Phase 2: Analyze groups
    let engine = AppState::engine();
    let analysis = group_analyzer::analyze_groups(&content, engine, config);
    
    // Phase 3: Rewrite HTML if needed
    let html_modified = if let Some(plan) = html_rewriter::rewrite_html(
        &html_bytes, 
        &analysis, 
        config
    ) {
        if plan.modified {
            std::fs::write(index_path, &plan.html)
                .map_err(|e| StyleError::OutputWriteError { 
                    path: index_path.into(), 
                    source: e 
                })?;
            true
        } else {
            false
        }
    } else {
        false
    };
    
    // Phase 4: Compute diff
    let diff_start = Instant::now();
    let (added, removed) = {
        let guard = state.lock().map_err(|_| StyleError::MutexPoisoned)?;
        compute_class_diff(&guard.class_cache, &analysis.processed_classes)
    };
    stats.diff_duration = diff_start.elapsed();
    
    // Phase 5: Generate CSS
    let css = css_generator::generate_css(
        &analysis.processed_classes,
        &analysis.registry,
        engine,
    );
    
    // Phase 6: Write output
    let write_start = Instant::now();
    {
        let mut guard = state.lock().map_err(|_| StyleError::MutexPoisoned)?;
        let mode = if config.force_full {
            WriteMode::Full
        } else {
            WriteMode::Incremental { 
                added: added.clone(), 
                removed: removed.clone() 
            }
        };
        output_writer::write_output(&css, &mut guard, mode)?;
        
        // Update state
        guard.html_hash = content.content_hash;
        guard.class_cache = analysis.processed_classes.clone();
        guard.group_registry = analysis.registry;
    }
    stats.write_duration = write_start.elapsed();
    
    Ok(RebuildResult {
        html_modified,
        classes_added: added.len(),
        classes_removed: removed.len(),
        stats,
    })
}

fn compute_class_diff(
    old: &AHashSet<String>,
    new: &AHashSet<String>,
) -> (Vec<String>, Vec<String>) {
    let added: Vec<String> = new.difference(old).cloned().collect();
    let removed: Vec<String> = old.difference(new).cloned().collect();
    (added, removed)
}
```

### 4. State Management Without Globals

**Changes to AppState**:

```rust
// crates/style/src/core/mod.rs

/// Application state for the dx-style engine.
pub struct AppState {
    // Existing fields...
    pub html_hash: u64,
    pub class_cache: AHashSet<String>,
    pub css_out: CssOutput,
    pub last_css_hash: u64,
    pub css_buffer: Vec<u8>,
    pub class_list_checksum: u64,
    pub css_index: AHashMap<String, RuleMeta>,
    pub utilities_offset: usize,
    pub group_registry: GroupRegistry,
    pub group_log_hash: u64,
    pub incremental_parser: IncrementalParser,
    
    // NEW: State that was previously global
    pub base_layer_present: bool,
    pub properties_layer_present: bool,
    pub first_log_done: bool,
}

// REMOVE these global statics:
// static BASE_LAYER_PRESENT: AtomicBool = ...
// static PROPERTIES_LAYER_PRESENT: AtomicBool = ...
// static FIRST_LOG_DONE: AtomicBool = ...
// static SUPPRESS_NEXT_LOG: AtomicBool = ...
```

### 5. Safe Mutex Handling

```rust
// crates/style/src/core/mutex_ext.rs (new file)

use std::sync::{Mutex, MutexGuard, PoisonError};

/// Extension trait for safe mutex operations
pub trait MutexExt<T> {
    /// Lock the mutex, recovering from poison if possible
    fn lock_or_recover(&self) -> Result<MutexGuard<'_, T>, StyleError>;
}

impl<T> MutexExt<T> for Mutex<T> {
    fn lock_or_recover(&self) -> Result<MutexGuard<'_, T>, StyleError> {
        self.lock().map_err(|poisoned| {
            // Log the poison event
            tracing::error!("Mutex was poisoned, attempting recovery");
            
            // In many cases, we can recover by taking the inner value
            // For now, we return an error - recovery strategy depends on use case
            StyleError::MutexPoisoned
        })
    }
}
```

### 6. Enhanced Error Types

```rust
// crates/style/src/lib.rs (updated StyleError)

#[derive(Debug, thiserror::Error)]
pub enum StyleError {
    #[error("Failed to read input file {path:?}: {source}")]
    InputReadError {
        path: PathBuf,
        source: std::io::Error,
    },
    
    #[error("Failed to write output file {path:?}: {source}")]
    OutputWriteError {
        path: PathBuf,
        source: std::io::Error,
    },
    
    #[error("Style engine is not initialized")]
    EngineNotInitialized,
    
    #[error("Parse error at {line}:{column}: {message}")]
    ParseError {
        message: String,
        line: usize,
        column: usize,
    },
    
    #[error("Binary format error: {0}")]
    BinaryError(#[from] crate::binary::dawn::BinaryDawnError),
    
    #[error("Theme error: {0}")]
    ThemeError(String),
    
    // NEW variants
    #[error("Invalid CSS property byte: 0x{0:02X}")]
    InvalidPropertyByte(u8),
    
    #[error("Configuration error: {message}")]
    ConfigError { message: String },
    
    #[error("Mutex was poisoned - another thread panicked while holding the lock")]
    MutexPoisoned,
    
    #[error("HTML parsing error: {message}")]
    HtmlParseError { message: String },
}
```

## Data Models

### Configuration Flow

```
┌─────────────────┐
│ Environment Vars│ (CLI entry point only)
└────────┬────────┘
         │ RebuildConfig::from_env()
         ▼
┌─────────────────┐
│  RebuildConfig  │ (typed struct)
└────────┬────────┘
         │ passed to all functions
         ▼
┌─────────────────┐
│ Pipeline Phases │
└─────────────────┘
```

### State Flow

```
┌─────────────────┐     ┌─────────────────┐
│   HTML Input    │────▶│ ExtractedContent│
└─────────────────┘     └────────┬────────┘
                                 │
                                 ▼
                        ┌─────────────────┐
                        │  GroupAnalysis  │
                        └────────┬────────┘
                                 │
                    ┌────────────┴────────────┐
                    ▼                         ▼
           ┌─────────────────┐       ┌─────────────────┐
           │  RewritePlan?   │       │  GeneratedCss   │
           └─────────────────┘       └────────┬────────┘
                                              │
                                              ▼
                                     ┌─────────────────┐
                                     │ RebuildResult   │
                                     └─────────────────┘
```

## Correctness Properties

*A property is a characteristic or behavior that should hold true across all valid executions of a system—essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.*

### Property 1: CssProperty Round-Trip Conversion

*For any* valid CssProperty variant, converting it to u8 and back to CssProperty SHALL produce the original variant.

**Validates: Requirements 1.4**

### Property 2: Invalid Property Bytes Return Errors

*For any* byte value that does not correspond to a valid CssProperty variant (outside 0x01-0x25), TryFrom<u8> SHALL return an InvalidPropertyError.

**Validates: Requirements 1.2**

### Property 3: HTML Parsing Preserves Content

*For any* HTML string containing class attributes with escaped quotes, UTF-8 characters, or multiline values, the HTML parser SHALL preserve all class names exactly as written.

**Validates: Requirements 7.2, 7.3, 7.4**

### Property 4: RebuildResult Indicates HTML Modification

*For any* rebuild operation where HTML is rewritten, the RebuildResult SHALL have html_modified set to true; otherwise it SHALL be false.

**Validates: Requirements 4.4**

### Property 5: Errors Include Sufficient Context

*For any* StyleError variant that involves a file path, the error's Display output SHALL contain that file path.

**Validates: Requirements 8.4**

## Error Handling

### Error Propagation Strategy

1. **Phase functions** return `Result<T, StyleError>` for all fallible operations
2. **The orchestrator** uses `?` to propagate errors up the call stack
3. **main.rs** converts `StyleError` to exit codes and user-friendly messages
4. **No panics** in library code except for truly unrecoverable situations (e.g., OOM)

### Error Context Guidelines

Every error should answer:
- **What** operation failed?
- **Where** did it fail? (file path, line number if applicable)
- **Why** did it fail? (underlying cause)

## Testing Strategy

### Unit Tests

Each pipeline phase should have focused unit tests:

1. **html_parser**: Test with various HTML inputs (empty, simple, complex, malformed)
2. **group_analyzer**: Test group detection and rename suggestions
3. **html_rewriter**: Test HTML modification scenarios
4. **css_generator**: Test CSS rule generation
5. **output_writer**: Test incremental and full write modes

### Property-Based Tests

Using `proptest` with minimum 100 iterations per property:

1. **CssProperty round-trip**: Generate all valid variants, verify round-trip
2. **Invalid bytes**: Generate bytes outside valid range, verify error
3. **HTML parsing**: Generate HTML with various class patterns, verify preservation
4. **RebuildResult**: Generate rebuild scenarios, verify html_modified flag
5. **Error context**: Generate errors with paths, verify path in output

### Integration Tests

1. **Full pipeline**: HTML input → CSS output with verification
2. **Incremental updates**: Add/remove classes, verify correct diff handling
3. **Error recovery**: Simulate failures at each phase, verify graceful handling

