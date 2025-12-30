# DX Check Integration Spec - Design

## Architecture Overview

```
┌─────────────────────────────────────────────────────────────────────────┐
│                           DX ECOSYSTEM                                   │
├─────────────────────────────────────────────────────────────────────────┤
│                                                                         │
│  ┌─────────────┐    ┌─────────────┐    ┌─────────────┐                 │
│  │   dx-cli    │    │ dx-check    │    │dx-serializer│                 │
│  │             │───▶│   (lib)     │◀───│             │                 │
│  │ dx check .  │    │             │    │ .dxm rules  │                 │
│  └─────────────┘    └──────┬──────┘    └─────────────┘                 │
│                            │                                            │
│                            ▼                                            │
│                    ┌──────────────┐                                     │
│                    │  dx-check    │                                     │
│                    │   (bin)      │                                     │
│                    │  LSP Server  │                                     │
│                    └──────┬───────┘                                     │
│                           │                                             │
│                           ▼                                             │
│  ┌─────────────────────────────────────────────────────────────────┐   │
│  │                    VS Code Extension                             │   │
│  │  ┌─────────────┐  ┌─────────────┐  ┌─────────────┐              │   │
│  │  │ LSP Client  │  │ Diagnostics │  │  Commands   │              │   │
│  │  │             │──│  Provider   │──│  dx.check.* │              │   │
│  │  └─────────────┘  └─────────────┘  └─────────────┘              │   │
│  └─────────────────────────────────────────────────────────────────┘   │
│                                                                         │
└─────────────────────────────────────────────────────────────────────────┘
```

---

## Component Design

### 1. Workspace Integration

**Current State:**
```toml
# crates/check/Cargo.toml (WRONG)
[workspace]
# Standalone workspace - excluded from parent dx workspace

[package]
name = "dx-check"
edition = "2024"  # INVALID
```

**Target State:**
```toml
# crates/check/Cargo.toml (CORRECT)
[package]
name = "dx-check"
version.workspace = true
edition.workspace = true
authors.workspace = true
license.workspace = true
repository.workspace = true

[dependencies]
dx-serializer = { path = "../serializer", features = ["converters", "compression"] }
# ... other deps with workspace = true where applicable
```

```toml
# Root Cargo.toml additions
[workspace]
members = [
    # ... existing members
    "crates/check",
]
```

---

### 2. CLI Integration Design

**dx-cli Command Structure:**
```
dx
├── check              # NEW: Linting commands
│   ├── [paths]        # Check files/directories
│   ├── --fix          # Auto-fix issues
│   ├── --format       # Output format (pretty, json, github)
│   ├── rule           # Rule management
│   │   ├── list       # List rules
│   │   ├── show       # Show rule details
│   │   └── compile    # Compile rules
│   └── cache          # Cache management
├── forge              # Existing
├── tools              # Existing
└── ...
```

**Implementation:**
```rust
// crates/cli/src/commands/check.rs
use clap::Subcommand;
use dx_check::{Checker, CheckerConfig, CheckResult};

#[derive(Subcommand)]
pub enum CheckCommands {
    /// Check files for issues (default)
    Check {
        #[arg(default_value = ".")]
        paths: Vec<PathBuf>,
        
        #[arg(short, long)]
        fix: bool,
        
        #[arg(short, long, default_value = "pretty")]
        format: OutputFormat,
    },
    
    /// Manage rules
    #[command(subcommand)]
    Rule(RuleCommands),
    
    /// Manage cache
    #[command(subcommand)]
    Cache(CacheCommands),
}

impl CheckCommands {
    pub async fn execute(self) -> Result<()> {
        match self {
            Self::Check { paths, fix, format } => {
                let config = CheckerConfig::auto_detect(&paths[0]);
                let checker = Checker::new(config);
                let result = checker.check_paths(&paths)?;
                output::print_result(&result, format);
                Ok(())
            }
            // ...
        }
    }
}
```

---

### 3. Extension Integration Design

**Binary Distribution Strategy:**

Option A: Bundled Binary (Recommended)
- Include pre-built dx-check binaries in extension package
- Platform-specific: win32-x64, darwin-x64, darwin-arm64, linux-x64
- ~5-10MB per platform

Option B: Download on First Use
- Smaller extension package
- Download from GitHub releases
- Requires network access

**LSP Client Enhancement:**
```typescript
// extension/src/check/client.ts

export async function initializeDxCheck(context: vscode.ExtensionContext): Promise<void> {
    const config = getConfig();
    if (!config.enable) return;

    // 1. Find or download executable
    const executable = await ensureDxCheckExecutable(context);
    if (!executable) {
        showInstallPrompt();
        return;
    }

    // 2. Create LSP client with proper error handling
    const serverOptions: ServerOptions = {
        run: { command: executable, args: ['lsp'], transport: TransportKind.stdio },
        debug: { command: executable, args: ['lsp', '--verbose'], transport: TransportKind.stdio },
    };

    const clientOptions: LanguageClientOptions = {
        documentSelector: [
            { scheme: 'file', language: 'typescript' },
            { scheme: 'file', language: 'javascript' },
            { scheme: 'file', language: 'typescriptreact' },
            { scheme: 'file', language: 'javascriptreact' },
            { scheme: 'file', language: 'python' },
            { scheme: 'file', language: 'rust' },
            { scheme: 'file', language: 'go' },
        ],
        synchronize: {
            configurationSection: 'dx.check',
            fileEvents: vscode.workspace.createFileSystemWatcher('**/dx.toml'),
        },
        initializationOptions: getInitializationOptions(config),
        middleware: createMiddleware(),
    };

    client = new LanguageClient('dx-check', 'DX Check', serverOptions, clientOptions);
    
    // 3. Handle client errors gracefully
    client.onDidChangeState((event) => {
        if (event.newState === State.Stopped) {
            updateStatusBar('stopped');
        }
    });

    await client.start();
    updateStatusBar('running');
}
```

**Status Bar Integration:**
```typescript
// extension/src/check/statusBar.ts

export class DxCheckStatusBar {
    private statusBarItem: vscode.StatusBarItem;
    private diagnosticCount = { errors: 0, warnings: 0 };

    constructor() {
        this.statusBarItem = vscode.window.createStatusBarItem(
            vscode.StatusBarAlignment.Right,
            99  // Just before main DX status bar
        );
        this.statusBarItem.command = 'dx.check.showRules';
    }

    update(state: 'running' | 'stopped' | 'error', diagnostics?: DiagnosticCount) {
        switch (state) {
            case 'running':
                if (diagnostics && (diagnostics.errors > 0 || diagnostics.warnings > 0)) {
                    this.statusBarItem.text = `$(error) ${diagnostics.errors} $(warning) ${diagnostics.warnings}`;
                    this.statusBarItem.backgroundColor = diagnostics.errors > 0 
                        ? new vscode.ThemeColor('statusBarItem.errorBackground')
                        : new vscode.ThemeColor('statusBarItem.warningBackground');
                } else {
                    this.statusBarItem.text = '$(check) DX Check';
                    this.statusBarItem.backgroundColor = undefined;
                }
                break;
            case 'stopped':
                this.statusBarItem.text = '$(circle-slash) DX Check';
                break;
            case 'error':
                this.statusBarItem.text = '$(error) DX Check';
                this.statusBarItem.backgroundColor = new vscode.ThemeColor('statusBarItem.errorBackground');
                break;
        }
        this.statusBarItem.show();
    }
}
```

---

### 4. Serializer Integration Design

**Rule Binary Format (.dxm):**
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
│ Rule Index (variable)                   │
│ - Rule ID: u16                          │
│ - Name offset: u32                      │
│ - Data offset: u32                      │
│ - Data length: u32                      │
├─────────────────────────────────────────┤
│ Rule Data (variable)                    │
│ - Name (null-terminated)                │
│ - Category: u8                          │
│ - Severity: u8                          │
│ - Fixable: bool                         │
│ - Description (null-terminated)         │
│ - Pattern data (rule-specific)          │
└─────────────────────────────────────────┘
```

**Integration Code:**
```rust
// crates/check/src/rules/loader.rs
use serializer::{DxDocument, machine_to_document};

pub struct BinaryRuleLoader {
    rules_path: PathBuf,
}

impl BinaryRuleLoader {
    pub fn load(&self) -> Result<Vec<RuleDefinition>, LoadError> {
        let data = std::fs::read(&self.rules_path)?;
        
        // Use dx-serializer for zero-copy access
        let doc = machine_to_document(&data)?;
        
        let mut rules = Vec::new();
        for section in doc.sections {
            if section.name == "rules" {
                for (key, value) in section.entries {
                    rules.push(RuleDefinition::from_dx_value(key, value)?);
                }
            }
        }
        
        Ok(rules)
    }
}
```

---

### 5. Configuration Unification

**Unified dx.toml:**
```toml
# dx.toml - Unified DX configuration

[project]
name = "my-project"
version = "1.0.0"

# dx-check configuration
[check]
enabled = true

[check.rules]
recommended = true
"no-console" = "warn"
"no-debugger" = "error"

[check.format]
indent_width = 2
line_width = 100

# dx-style configuration  
[style]
output = "dist/styles.css"

# dx-forge configuration
[forge]
port = 9876

# dx-serializer configuration
[serializer]
format = "llm"
```

**Config Loading:**
```rust
// crates/check/src/config.rs

impl CheckerConfig {
    pub fn from_dx_toml(root: &Path) -> Result<Self, ConfigError> {
        let config_path = root.join("dx.toml");
        
        if !config_path.exists() {
            return Ok(Self::default());
        }
        
        let content = std::fs::read_to_string(&config_path)?;
        let dx_config: DxConfig = toml::from_str(&content)?;
        
        Ok(Self {
            rules: dx_config.check.rules.into(),
            format: dx_config.check.format.into(),
            // ...
        })
    }
}
```

---

## Migration Plan

### Phase 1: Foundation (Week 1)
1. Fix Cargo.toml edition and workspace issues
2. Add dx-check to root workspace
3. Verify build succeeds
4. Update CI to build dx-check

### Phase 2: CLI Integration (Week 2)
1. Add CheckCommands to dx-cli
2. Implement basic `dx check` command
3. Share output formatting
4. Add to dx-cli help

### Phase 3: Extension Enhancement (Week 3)
1. Improve LSP client error handling
2. Add status bar integration
3. Bundle binary or implement download
4. Test on all platforms

### Phase 4: Serializer Integration (Week 4)
1. Define binary rule format
2. Implement rule loader using dx-serializer
3. Add rule compilation to build process
4. Test rule loading performance

### Phase 5: Polish (Week 5)
1. Documentation updates
2. Performance benchmarks
3. Integration tests
4. Release preparation

---

## Risk Assessment

| Risk | Probability | Impact | Mitigation |
|------|-------------|--------|------------|
| Build breaks | Medium | High | Incremental changes, CI gates |
| LSP instability | Medium | Medium | Graceful degradation, fallback |
| Performance regression | Low | Medium | Benchmark suite, profiling |
| Binary size bloat | Low | Low | LTO, strip symbols |
| Platform compatibility | Medium | High | CI matrix testing |
