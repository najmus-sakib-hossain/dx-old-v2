# Design Document

## Overview

This design document outlines the technical approach for making dx-check production-ready. The implementation will focus on completing stub implementations, adding comprehensive testing, fixing documentation, and ensuring enterprise-quality standards.

## Architecture Overview

```
┌─────────────────────────────────────────────────────────────────────────────┐
│                              CLI Layer                                       │
│  ┌─────────┐ ┌─────────┐ ┌─────────┐ ┌─────────┐ ┌─────────┐ ┌─────────┐   │
│  │  check  │ │  lint   │ │ format  │ │  watch  │ │   lsp   │ │   ci    │   │
│  └────┬────┘ └────┬────┘ └────┬────┘ └────┬────┘ └────┬────┘ └────┬────┘   │
└───────┼──────────┼──────────┼──────────┼──────────┼──────────┼─────────────┘
        │          │          │          │          │          │
        └──────────┴──────────┴──────────┴──────────┴──────────┘
                                    │
┌───────────────────────────────────┼─────────────────────────────────────────┐
│                              Engine Layer                                    │
│  ┌─────────────────────────────────────────────────────────────────────┐   │
│  │                        CheckerEngine                                 │   │
│  │  ┌──────────────┐  ┌──────────────┐  ┌──────────────┐               │   │
│  │  │ FileScanner  │  │ RuleExecutor │  │ FixApplier   │               │   │
│  │  └──────────────┘  └──────────────┘  └──────────────┘               │   │
│  └─────────────────────────────────────────────────────────────────────┘   │
└─────────────────────────────────────────────────────────────────────────────┘
                                    │
┌───────────────────────────────────┼─────────────────────────────────────────┐
│                           Support Layer                                      │
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────┐  ┌──────────────┐    │
│  │ RuleRegistry │  │  AST Cache   │  │ PluginSystem │  │ ConfigLoader │    │
│  └──────────────┘  └──────────────┘  └──────────────┘  └──────────────┘    │
└─────────────────────────────────────────────────────────────────────────────┘
                                    │
┌───────────────────────────────────┼─────────────────────────────────────────┐
│                          Language Layer                                      │
│  ┌────────┐ ┌────────┐ ┌────────┐ ┌────────┐ ┌────────┐ ┌────────┐        │
│  │ Python │ │   Go   │ │  Rust  │ │Markdown│ │  TOML  │ │  ...   │        │
│  └────────┘ └────────┘ └────────┘ └────────┘ └────────┘ └────────┘        │
└─────────────────────────────────────────────────────────────────────────────┘
```

## Component Designs

### Component 1: Format Command Implementation

**Requirements Addressed:** Requirement 1 (AC 1, 2)

**Current State:** The `run_format` function in `main.rs` is a stub that prints "Format command not yet implemented".

**Design:**

```rust
fn run_format(
    paths: Vec<PathBuf>,
    write: bool,
    config: &Config,
    output_format: OutputFormat,
) -> Result<bool, Box<dyn std::error::Error>> {
    let engine = CheckerEngine::new(config.clone());
    let mut has_changes = false;
    
    let files = engine.discover_files(&paths)?;
    
    let results: Vec<FormatResult> = files
        .par_iter()
        .map(|path| engine.format_file(path))
        .collect();
    
    for result in results {
        match result {
            FormatResult::Changed { path, original, formatted } => {
                has_changes = true;
                if write {
                    std::fs::write(&path, &formatted)?;
                } else {
                    print_diff(&original, &formatted, &path);
                }
            }
            FormatResult::Unchanged { path } => {}
            FormatResult::Error { path, error } => {
                eprintln!("Error formatting {}: {}", path.display(), error);
            }
        }
    }
    
    Ok(has_changes)
}
```

### Component 2: Lint Command Implementation

**Requirements Addressed:** Requirement 1 (AC 3, 5)

**Design:**

```rust
fn run_lint(
    paths: Vec<PathBuf>,
    fix: bool,
    config: &Config,
    output_format: OutputFormat,
) -> Result<bool, Box<dyn std::error::Error>> {
    let engine = CheckerEngine::new(config.clone());
    let files = engine.discover_files(&paths)?;
    let diagnostics = engine.lint_files(&files)?;
    
    if fix {
        let fixes = diagnostics.iter()
            .filter_map(|d| d.fix.as_ref())
            .collect::<Vec<_>>();
        engine.apply_fixes(&fixes)?;
    }
    
    let reporter = Reporter::new(output_format);
    reporter.report(&diagnostics)?;
    
    Ok(diagnostics.iter().any(|d| d.severity == Severity::Error))
}
```

### Component 3: AST Cache Persistence

**Requirements Addressed:** Requirement 2 (AC 1-6)

**Design:**

```rust
#[derive(Serialize, Deserialize)]
struct CacheIndex {
    version: u32,
    entries: HashMap<String, CacheEntry>,
}

#[derive(Serialize, Deserialize)]
struct CacheEntry {
    content_hash: [u8; 32],
    last_accessed: u64,
    size: u64,
}

impl AstCache {
    fn load_index(&self) -> std::io::Result<()> {
        let index_path = self.cache_dir.join("index.bin");
        if index_path.exists() {
            let data = std::fs::read(&index_path)?;
            let index: CacheIndex = bincode::deserialize(&data)
                .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
            
            if index.version != CACHE_VERSION {
                self.clear()?;
                return Ok(());
            }
            
            *self.index.write().unwrap() = index.entries;
        }
        Ok(())
    }
    
    fn evict_lru(&self, target_size: u64) -> std::io::Result<()> {
        let mut index = self.index.write().unwrap();
        let mut entries: Vec<_> = index.iter().collect();
        entries.sort_by_key(|(_, e)| e.last_accessed);
        
        let mut current_size: u64 = entries.iter().map(|(_, e)| e.size).sum();
        
        for (key, entry) in entries {
            if current_size <= target_size { break; }
            let cache_file = self.cache_dir.join(format!("{}.bin", key));
            if cache_file.exists() { std::fs::remove_file(&cache_file)?; }
            current_size -= entry.size;
            index.remove(key);
        }
        Ok(())
    }
}
```

### Component 4: Built-in Rules Structure

**Requirements Addressed:** Requirement 3 (AC 1-6)

**Directory Structure:**
```
src/rules/builtin/
├── mod.rs
├── correctness/
│   ├── no_unused_vars.rs
│   ├── no_undef.rs
│   └── no_unreachable.rs
├── style/
│   ├── consistent_quotes.rs
│   ├── indent.rs
│   └── max_line_length.rs
├── security/
│   ├── no_eval.rs
│   ├── no_hardcoded_secrets.rs
│   └── no_unsafe_regex.rs
└── performance/
    ├── no_console.rs
    └── prefer_const.rs
```

**Rule Interface:**

```rust
pub trait LintRule: Send + Sync {
    fn id(&self) -> &'static str;
    fn name(&self) -> &'static str;
    fn category(&self) -> RuleCategory;
    fn default_severity(&self) -> Severity;
    fn is_fixable(&self) -> bool;
    fn docs_url(&self) -> Option<&'static str>;
    fn check(&self, ctx: &RuleContext) -> Vec<Diagnostic>;
    fn configure(&mut self, options: &serde_json::Value) -> Result<(), ConfigError>;
}
```

### Component 5: LSP Server Implementation

**Requirements Addressed:** Requirement 5 (AC 1-6)

**Design:**

```rust
pub struct DxCheckLspServer {
    client: Client,
    engine: Arc<CheckerEngine>,
    document_cache: DashMap<Url, DocumentState>,
    config: Arc<RwLock<Config>>,
}

#[tower_lsp::async_trait]
impl LanguageServer for DxCheckLspServer {
    async fn initialize(&self, params: InitializeParams) -> Result<InitializeResult> {
        Ok(InitializeResult {
            capabilities: ServerCapabilities {
                text_document_sync: Some(TextDocumentSyncCapability::Kind(
                    TextDocumentSyncKind::INCREMENTAL,
                )),
                diagnostic_provider: Some(DiagnosticServerCapabilities::Options(
                    DiagnosticOptions {
                        identifier: Some("dx-check".to_string()),
                        ..Default::default()
                    },
                )),
                code_action_provider: Some(CodeActionProviderCapability::Simple(true)),
                hover_provider: Some(HoverProviderCapability::Simple(true)),
                ..Default::default()
            },
            ..Default::default()
        })
    }
}
```

### Component 6: Plugin System

**Requirements Addressed:** Requirement 6 (AC 1-6)

**Design:**

```rust
pub struct PluginManager {
    plugins: Vec<LoadedPlugin>,
    plugin_dirs: Vec<PathBuf>,
}

enum LoadedPlugin {
    Native(Box<dyn Plugin>),
    Wasm(WasmPlugin),
}

pub trait Plugin: Send + Sync {
    fn metadata(&self) -> PluginMetadata;
    fn rules(&self) -> Vec<Box<dyn LintRule>>;
    fn formatters(&self) -> Vec<Box<dyn Formatter>>;
}
```

## Data Models

### FormatResult
```rust
pub enum FormatResult {
    Changed { path: PathBuf, original: String, formatted: String },
    Unchanged { path: PathBuf },
    Error { path: PathBuf, error: String },
}
```

### CacheEntry
```rust
#[derive(Serialize, Deserialize)]
pub struct CacheEntry {
    pub content_hash: [u8; 32],
    pub last_accessed: u64,
    pub size: u64,
}
```

## Error Handling Strategy

1. **File Errors:** Wrap in `CheckError::FileAccess` with path and underlying error
2. **Parse Errors:** Collect and report, continue with other files
3. **Rule Panics:** Catch with `std::panic::catch_unwind`, log, continue
4. **Config Errors:** Fail fast with clear validation messages
5. **Plugin Errors:** Log warning, continue without the plugin

## Testing Strategy

1. **Unit Tests:** For all pure functions and data transformations
2. **Property Tests:** For parsers, formatters, and rule logic
3. **Integration Tests:** For CLI commands and end-to-end flows
4. **Benchmark Tests:** For performance regression tracking

## Security Considerations

1. **SIMD Code:** All unsafe blocks must have safety comments
2. **Plugin Sandboxing:** WASM plugins run in isolated environment
3. **File Access:** Respect .gitignore and configured ignore patterns
