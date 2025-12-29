# Design Document: DX-WWW Production Ready

## Overview

This design document outlines the architecture and implementation approach for making dx-www production-ready by integrating all existing dx tools and adding comprehensive CLI commands. The design follows the DX ecosystem's binary-first philosophy while ensuring seamless integration between components.

## Architecture

### High-Level Architecture

```
┌─────────────────────────────────────────────────────────────────────┐
│                           DX CLI (dx-cli)                           │
├─────────────────────────────────────────────────────────────────────┤
│  dx www new │ dx www component │ dx www route │ dx www api │ ...   │
└──────────────────────────────┬──────────────────────────────────────┘
                               │
                               ▼
┌─────────────────────────────────────────────────────────────────────┐
│                      DX-WWW Command Module                          │
│                    (crates/cli/src/commands/www.rs)                 │
├─────────────────────────────────────────────────────────────────────┤
│  WwwCommands enum with subcommands for all www operations           │
└──────────────────────────────┬──────────────────────────────────────┘
                               │
        ┌──────────────────────┼──────────────────────┐
        ▼                      ▼                      ▼
┌───────────────┐    ┌─────────────────┐    ┌─────────────────┐
│ DX-Generator  │    │  DX-Serializer  │    │   DX-WWW Core   │
│  (templates)  │    │   (config)      │    │   (compiler)    │
└───────────────┘    └─────────────────┘    └─────────────────┘
        │                      │                      │
        ▼                      ▼                      ▼
┌─────────────────────────────────────────────────────────────────────┐
│                     Ecosystem Integrations                          │
├──────────┬──────────┬──────────┬──────────┬──────────┬─────────────┤
│ DX-Icon  │ DX-Font  │ DX-Media │ DX-Mark  │ DX-Form  │ DX-Query    │
└──────────┴──────────┴──────────┴──────────┴──────────┴─────────────┘
```

### CLI Command Structure

```
dx www
├── new <name>              # Create new project
│   ├── --template <t>      # minimal, default, full, api-only
│   └── --features <f>      # Comma-separated feature list
├── component <name>        # Generate component
│   ├── --path <p>          # Output path
│   └── --with-test         # Include test file
├── route <path>            # Generate page route
│   ├── --layout <l>        # Layout to use
│   └── --dynamic           # Dynamic route [slug]
├── api <name>              # Generate API route
│   ├── --method <m>        # GET, POST, PUT, DELETE
│   └── --with-schema       # Include validation schema
├── content <name>          # Generate DXM content file
├── build                   # Build for production
│   ├── --target <t>        # wasm, node, edge
│   └── --analyze           # Bundle analysis
├── dev                     # Start dev server
│   └── --port <p>          # Port number
├── serve                   # Start production server
├── info                    # Show project info
├── feature                 # Feature management
│   ├── enable <name>
│   └── disable <name>
├── template                # Template management
│   ├── list
│   └── add <path>
├── icon add <name>         # Add icon
├── font add <name>         # Add font
└── media optimize          # Optimize media
```

## Components and Interfaces

### 1. WwwCommands Module (crates/cli/src/commands/www.rs)

```rust
use clap::Subcommand;
use std::path::PathBuf;

#[derive(Subcommand)]
pub enum WwwCommands {
    /// Create a new dx-www project
    New {
        /// Project name
        name: String,
        /// Template to use
        #[arg(short, long, default_value = "default")]
        template: String,
        /// Features to enable
        #[arg(short, long)]
        features: Option<String>,
    },
    
    /// Generate a new component
    Component {
        /// Component name
        name: String,
        /// Output path
        #[arg(short, long)]
        path: Option<PathBuf>,
        /// Include test file
        #[arg(long)]
        with_test: bool,
    },
    
    /// Generate a new page route
    Route {
        /// Route path (e.g., /dashboard, /users/[id])
        path: String,
        /// Layout to use
        #[arg(short, long)]
        layout: Option<String>,
        /// Dynamic route
        #[arg(long)]
        dynamic: bool,
    },
    
    /// Generate a new API route
    Api {
        /// API name
        name: String,
        /// HTTP method
        #[arg(short, long, default_value = "GET")]
        method: String,
        /// Include validation schema
        #[arg(long)]
        with_schema: bool,
    },
    
    /// Generate a DXM content file
    Content {
        /// Content name
        name: String,
    },
    
    /// Build for production
    Build {
        /// Build target
        #[arg(short, long, default_value = "wasm")]
        target: String,
        /// Enable bundle analysis
        #[arg(long)]
        analyze: bool,
    },
    
    /// Start development server
    Dev {
        /// Port number
        #[arg(short, long, default_value = "3000")]
        port: u16,
    },
    
    /// Start production server
    Serve {
        /// Port number
        #[arg(short, long, default_value = "8080")]
        port: u16,
    },
    
    /// Show project information
    Info,
    
    /// Feature management
    #[command(subcommand)]
    Feature(FeatureCommands),
    
    /// Template management
    #[command(subcommand)]
    Template(TemplateCommands),
    
    /// Icon management
    #[command(subcommand)]
    Icon(IconCommands),
    
    /// Font management
    #[command(subcommand)]
    Font(FontCommands),
    
    /// Media management
    #[command(subcommand)]
    Media(MediaCommands),
}

#[derive(Subcommand)]
pub enum FeatureCommands {
    Enable { name: String },
    Disable { name: String },
    List,
}

#[derive(Subcommand)]
pub enum TemplateCommands {
    List,
    Add { path: PathBuf },
}

#[derive(Subcommand)]
pub enum IconCommands {
    Add { name: String },
    List,
}

#[derive(Subcommand)]
pub enum FontCommands {
    Add { name: String },
    List,
}

#[derive(Subcommand)]
pub enum MediaCommands {
    Optimize,
    Info,
}
```

### 2. Project Configuration Schema (dx-www-config)

```rust
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;

/// Root configuration for a dx-www project
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DxWwwConfig {
    /// Application metadata
    pub app: AppConfig,
    
    /// Build configuration
    pub build: BuildConfig,
    
    /// Server configuration
    pub server: ServerConfig,
    
    /// Enabled features
    pub features: FeaturesConfig,
    
    /// Asset integrations
    pub assets: AssetsConfig,
    
    /// Environment overrides
    #[serde(default)]
    pub env: HashMap<String, EnvOverride>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    pub name: String,
    pub version: String,
    #[serde(default)]
    pub description: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BuildConfig {
    /// Entry point directory
    #[serde(default = "default_entry")]
    pub entry: PathBuf,
    
    /// Output directory
    #[serde(default = "default_output")]
    pub output: PathBuf,
    
    /// Build target (wasm, node, edge)
    #[serde(default = "default_target")]
    pub target: String,
    
    /// Enable source maps
    #[serde(default)]
    pub sourcemap: bool,
    
    /// Minification level (0-3)
    #[serde(default = "default_minify")]
    pub minify: u8,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServerConfig {
    /// Development port
    #[serde(default = "default_dev_port")]
    pub dev_port: u16,
    
    /// Production port
    #[serde(default = "default_prod_port")]
    pub prod_port: u16,
    
    /// Enable HTTPS
    #[serde(default)]
    pub https: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct FeaturesConfig {
    #[serde(default)]
    pub forms: bool,
    #[serde(default)]
    pub query: bool,
    #[serde(default)]
    pub auth: bool,
    #[serde(default)]
    pub sync: bool,
    #[serde(default)]
    pub offline: bool,
    #[serde(default)]
    pub a11y: bool,
    #[serde(default)]
    pub i18n: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AssetsConfig {
    /// Icon configuration
    pub icons: Option<IconsConfig>,
    /// Font configuration
    pub fonts: Option<FontsConfig>,
    /// Media configuration
    pub media: Option<MediaConfig>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IconsConfig {
    /// Icon sets to include
    pub sets: Vec<String>,
    /// Custom icon directory
    pub custom_dir: Option<PathBuf>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FontsConfig {
    /// Fonts to include
    pub families: Vec<FontFamily>,
    /// Enable subsetting
    #[serde(default = "default_true")]
    pub subset: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FontFamily {
    pub name: String,
    pub weights: Vec<u16>,
    #[serde(default)]
    pub variable: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MediaConfig {
    /// Image optimization settings
    pub images: Option<ImageOptConfig>,
    /// Video optimization settings
    pub videos: Option<VideoOptConfig>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImageOptConfig {
    /// Output formats
    #[serde(default = "default_image_formats")]
    pub formats: Vec<String>,
    /// Quality (1-100)
    #[serde(default = "default_quality")]
    pub quality: u8,
    /// Generate blur placeholders
    #[serde(default = "default_true")]
    pub blur_placeholder: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VideoOptConfig {
    /// Output formats
    #[serde(default = "default_video_formats")]
    pub formats: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EnvOverride {
    #[serde(flatten)]
    pub overrides: HashMap<String, serde_json::Value>,
}

// Default value functions
fn default_entry() -> PathBuf { PathBuf::from("pages") }
fn default_output() -> PathBuf { PathBuf::from("dist") }
fn default_target() -> String { "wasm".to_string() }
fn default_minify() -> u8 { 2 }
fn default_dev_port() -> u16 { 3000 }
fn default_prod_port() -> u16 { 8080 }
fn default_true() -> bool { true }
fn default_quality() -> u8 { 85 }
fn default_image_formats() -> Vec<String> { vec!["webp".to_string(), "avif".to_string()] }
fn default_video_formats() -> Vec<String> { vec!["mp4".to_string(), "webm".to_string()] }
```

### 3. Ecosystem Integration Module (crates/www/core/src/ecosystem.rs)

```rust
//! Ecosystem integration module for dx-www
//! 
//! This module provides unified access to all dx ecosystem tools:
//! - dx-serializer: Configuration and state serialization
//! - dx-markdown: Content page compilation
//! - dx-generator: Code scaffolding
//! - dx-icon: Icon management
//! - dx-font: Font optimization
//! - dx-media: Media processing

use anyhow::Result;
use std::path::Path;

// Re-export ecosystem crates
pub use dx_serializer as serializer;
pub use dx_markdown as markdown;
pub use dx_generator as generator;
pub use dx_icon as icon;
pub use dx_font as font;
pub use dx_media as media;

/// Ecosystem configuration loaded from dx.config
pub struct EcosystemConfig {
    pub serializer_config: serializer::SerializerConfig,
    pub icon_config: Option<icon::IconConfig>,
    pub font_config: Option<font::FontConfig>,
    pub media_config: Option<media::MediaConfig>,
}

/// Initialize ecosystem integrations
pub fn init(project_root: &Path) -> Result<EcosystemConfig> {
    // Load configuration using dx-serializer
    let config_path = find_config_file(project_root)?;
    let config = load_config(&config_path)?;
    
    Ok(config)
}

/// Find the configuration file in the project
fn find_config_file(root: &Path) -> Result<std::path::PathBuf> {
    let candidates = ["dx.config", "dx.config.dx", "dx.config.json", "dx.config.toml"];
    
    for candidate in candidates {
        let path = root.join(candidate);
        if path.exists() {
            return Ok(path);
        }
    }
    
    anyhow::bail!("No dx.config file found in project root")
}

/// Load configuration from file
fn load_config(path: &Path) -> Result<EcosystemConfig> {
    let content = std::fs::read_to_string(path)?;
    let extension = path.extension().and_then(|e| e.to_str()).unwrap_or("dx");
    
    let parsed = match extension {
        "json" => serializer::json_to_dx(&content)?,
        "toml" => serializer::toml_to_dx(&content)?,
        "yaml" | "yml" => serializer::yaml_to_dx(&content)?,
        _ => serializer::parse(content.as_bytes())?,
    };
    
    // Convert to EcosystemConfig
    build_ecosystem_config(parsed)
}

fn build_ecosystem_config(value: serializer::DxValue) -> Result<EcosystemConfig> {
    // Implementation to convert DxValue to EcosystemConfig
    todo!("Implement config conversion")
}

/// Process icons in source code
pub fn process_icons(source: &str, config: &icon::IconConfig) -> Result<ProcessedIcons> {
    let mut icons_used = Vec::new();
    
    // Scan for <Icon name="..." /> patterns
    let icon_regex = regex::Regex::new(r#"<Icon\s+name="([^"]+)""#)?;
    
    for cap in icon_regex.captures_iter(source) {
        if let Some(name) = cap.get(1) {
            icons_used.push(name.as_str().to_string());
        }
    }
    
    // Resolve icons through dx-icon
    let resolved = icon::resolve_icons(&icons_used, config)?;
    
    Ok(ProcessedIcons {
        used: icons_used,
        resolved,
    })
}

pub struct ProcessedIcons {
    pub used: Vec<String>,
    pub resolved: Vec<icon::ResolvedIcon>,
}

/// Process fonts in configuration
pub fn process_fonts(config: &font::FontConfig) -> Result<ProcessedFonts> {
    let mut fonts = Vec::new();
    
    for family in &config.families {
        let font_data = font::download_font(&family.name, &family.weights)?;
        
        if config.subset {
            // Subsetting will be done during build based on used characters
            fonts.push(ProcessedFont {
                family: family.name.clone(),
                data: font_data,
                needs_subset: true,
            });
        } else {
            fonts.push(ProcessedFont {
                family: family.name.clone(),
                data: font_data,
                needs_subset: false,
            });
        }
    }
    
    Ok(ProcessedFonts { fonts })
}

pub struct ProcessedFonts {
    pub fonts: Vec<ProcessedFont>,
}

pub struct ProcessedFont {
    pub family: String,
    pub data: Vec<u8>,
    pub needs_subset: bool,
}

/// Process media assets
pub fn process_media(path: &Path, config: &media::MediaConfig) -> Result<ProcessedMedia> {
    let processed = media::process_image(path, config)?;
    
    Ok(ProcessedMedia {
        original: path.to_path_buf(),
        variants: processed.variants,
        blur_placeholder: processed.blur_hash,
    })
}

pub struct ProcessedMedia {
    pub original: std::path::PathBuf,
    pub variants: Vec<media::ImageVariant>,
    pub blur_placeholder: Option<String>,
}

/// Compile DXM content to component
pub fn compile_dxm_content(path: &Path) -> Result<CompiledContent> {
    let content = std::fs::read_to_string(path)?;
    let doc = markdown::DxmParser::parse(&content)?;
    
    // Extract frontmatter
    let frontmatter = extract_frontmatter(&doc);
    
    // Convert to binary format
    let binary = markdown::doc_to_machine(&doc)?;
    
    Ok(CompiledContent {
        frontmatter,
        binary,
    })
}

pub struct CompiledContent {
    pub frontmatter: ContentFrontmatter,
    pub binary: Vec<u8>,
}

pub struct ContentFrontmatter {
    pub title: Option<String>,
    pub description: Option<String>,
    pub layout: Option<String>,
}

fn extract_frontmatter(doc: &markdown::DxmDocument) -> ContentFrontmatter {
    // Implementation to extract frontmatter from document
    ContentFrontmatter {
        title: None,
        description: None,
        layout: None,
    }
}
```

### 4. Generator Templates

Pre-compiled binary templates stored in `.dx/templates/www/`:

```
.dx/templates/www/
├── component.dxt          # Component template
├── component-test.dxt     # Component test template
├── page.dxt               # Page route template
├── page-dynamic.dxt       # Dynamic page route template
├── api-route.dxt          # API route template
├── api-route-schema.dxt   # API route with schema template
├── layout.dxt             # Layout template
├── middleware.dxt         # Middleware template
├── hook.dxt               # Custom hook template
└── content.dxt            # DXM content template
```

### 5. VS Code Extension Commands

```typescript
// extension/src/commands/www.ts

import * as vscode from 'vscode';
import { execDxCommand } from '../utils/cli';

export function registerWwwCommands(context: vscode.ExtensionContext) {
    // New Project Command
    context.subscriptions.push(
        vscode.commands.registerCommand('dx.www.newProject', async () => {
            const name = await vscode.window.showInputBox({
                prompt: 'Enter project name',
                placeHolder: 'my-app'
            });
            
            if (!name) return;
            
            const template = await vscode.window.showQuickPick(
                ['minimal', 'default', 'full', 'api-only'],
                { placeHolder: 'Select template' }
            );
            
            await execDxCommand(`www new ${name} --template ${template || 'default'}`);
        })
    );
    
    // New Component Command
    context.subscriptions.push(
        vscode.commands.registerCommand('dx.www.newComponent', async (uri?: vscode.Uri) => {
            const name = await vscode.window.showInputBox({
                prompt: 'Enter component name',
                placeHolder: 'Button'
            });
            
            if (!name) return;
            
            const path = uri?.fsPath || '';
            await execDxCommand(`www component ${name} --path "${path}"`);
        })
    );
    
    // New Route Command
    context.subscriptions.push(
        vscode.commands.registerCommand('dx.www.newRoute', async () => {
            const path = await vscode.window.showInputBox({
                prompt: 'Enter route path',
                placeHolder: '/dashboard'
            });
            
            if (!path) return;
            
            await execDxCommand(`www route ${path}`);
        })
    );
    
    // New API Route Command
    context.subscriptions.push(
        vscode.commands.registerCommand('dx.www.newApi', async () => {
            const name = await vscode.window.showInputBox({
                prompt: 'Enter API name',
                placeHolder: 'users'
            });
            
            if (!name) return;
            
            const method = await vscode.window.showQuickPick(
                ['GET', 'POST', 'PUT', 'DELETE'],
                { placeHolder: 'Select HTTP method' }
            );
            
            await execDxCommand(`www api ${name} --method ${method || 'GET'}`);
        })
    );
}

// Context menu contributions in package.json
```

## Data Models

### Project Structure

```
my-dx-app/
├── dx.config                 # Project configuration (DX format)
├── pages/                    # Page routes
│   ├── index.tsx             # Home page
│   ├── about.tsx             # About page
│   └── users/
│       ├── index.tsx         # /users
│       └── [id].tsx          # /users/:id (dynamic)
├── api/                      # API routes
│   └── users.ts              # /api/users
├── components/               # Reusable components
│   ├── Button.tsx
│   └── Card.tsx
├── content/                  # DXM content files
│   └── docs/
│       └── getting-started.dxm
├── layouts/                  # Layout components
│   └── default.tsx
├── public/                   # Static assets
│   ├── icons/
│   └── images/
├── styles/                   # Global styles
│   └── global.css
└── dist/                     # Build output
    ├── app.dxb               # Compiled binary
    ├── app.wasm              # WASM module
    └── assets/               # Optimized assets
```

## Correctness Properties

*A property is a characteristic or behavior that should hold true across all valid executions of a system—essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.*



### Property 1: CLI Scaffolding Produces Valid Output

*For any* valid project name and template combination, running `dx www new` SHALL produce a directory structure containing all required files (dx.config, pages/index.tsx, package.json equivalent) with valid content.

**Validates: Requirements 1.1, 1.2**

### Property 2: Component Generation Consistency

*For any* valid component name, running `dx www component` SHALL produce a file that:
- Contains a valid TSX component definition
- Exports a default function with the component name
- Follows the DX_Generator template structure

**Validates: Requirements 1.3, 4.1**

### Property 3: Route Path to File Mapping

*For any* valid route path, running `dx www route` SHALL create a file at the correct filesystem location where:
- `/dashboard` → `pages/dashboard.tsx`
- `/users/[id]` → `pages/users/[id].tsx`
- The mapping is bijective (reversible)

**Validates: Requirements 1.4**

### Property 4: Configuration Round-Trip

*For any* valid DxWwwConfig object, serializing to DX format and parsing back SHALL produce an equivalent configuration object. This applies to all supported formats (.dx, .json, .toml).

**Validates: Requirements 2.1, 2.4, 9.5**

### Property 5: Configuration Schema Validation

*For any* configuration input, THE DX_WWW SHALL either:
- Accept it as valid and produce a DxWwwConfig, OR
- Reject it with a specific error message containing the invalid field name

**Validates: Requirements 2.5, 9.2**

### Property 6: DXM Content Compilation Round-Trip

*For any* valid DXM document, compiling to binary format and rendering back SHALL preserve the document structure and content.

**Validates: Requirements 3.1, 3.2**

### Property 7: Frontmatter Extraction Completeness

*For any* DXM file with frontmatter, THE DX_WWW SHALL extract all frontmatter fields (title, description, layout) and make them available in the compiled output.

**Validates: Requirements 3.3**

### Property 8: Template Compilation Validity

*For any* valid template source file, compiling with DX_Generator SHALL produce a .dxt binary that can be loaded and used for generation.

**Validates: Requirements 4.4**

### Property 9: Icon Tree-Shaking Correctness

*For any* project with icon imports, the production build SHALL include exactly the icons that are referenced in the source code (no more, no less).

**Validates: Requirements 5.3**

### Property 10: Font Subsetting Correctness

*For any* font configuration and source code, the subset font SHALL contain all characters used in the application and no unused characters.

**Validates: Requirements 6.2**

### Property 11: Image Variant Generation

*For any* image import, THE DX_WWW SHALL generate responsive variants where each variant:
- Has correct dimensions for its breakpoint
- Is in an optimized format (WebP or AVIF)
- Has a valid blur placeholder

**Validates: Requirements 7.2, 7.3, 7.4**

### Property 12: Feature Flag Tree-Shaking

*For any* disabled feature, the production build SHALL NOT contain any code from that feature's module.

**Validates: Requirements 10.2**

### Property 13: Feature Dependency Validation

*For any* feature configuration, THE DX_WWW SHALL warn if a feature is enabled but its dependencies are disabled.

**Validates: Requirements 10.5**

### Property 14: Environment Override Application

*For any* environment-specific configuration, the overrides SHALL be correctly merged with the base configuration, with environment values taking precedence.

**Validates: Requirements 9.3**

## Error Handling

### Configuration Errors

| Error Type | Message Format | Recovery |
|------------|----------------|----------|
| Missing config file | "No dx.config found in {path}. Run `dx www new` to create a project." | Suggest project creation |
| Invalid config syntax | "Parse error at line {line}: {message}" | Show line with error |
| Missing required field | "Configuration missing required field: {field}" | List required fields |
| Invalid feature name | "Unknown feature: {name}. Valid features: {list}" | List valid features |
| Template not found | "Template '{name}' not found. Run `dx www template list` to see available templates." | List templates |

### Build Errors

| Error Type | Message Format | Recovery |
|------------|----------------|----------|
| TSX parse error | "Parse error in {file}:{line}:{col}: {message}" | Show code context |
| Missing import | "Cannot resolve import '{path}' in {file}" | Suggest similar paths |
| Icon not found | "Icon '{name}' not found in registry" | Suggest similar icons |
| Font download failed | "Failed to download font '{name}': {error}" | Suggest offline mode |

### Runtime Errors

| Error Type | Message Format | Recovery |
|------------|----------------|----------|
| State serialization | "Failed to serialize state: {error}" | Log and continue |
| Binary decode | "Invalid binary format at offset {offset}" | Return error response |

## Testing Strategy

### Unit Tests

Unit tests will cover:
- Configuration parsing and validation
- Template compilation and rendering
- Icon resolution
- Font subsetting logic
- Media processing pipelines

### Property-Based Tests

Property-based tests using `proptest` will validate:
- Configuration round-trip (Property 4)
- DXM compilation round-trip (Property 6)
- Route path mapping (Property 3)
- Feature flag tree-shaking (Property 12)

**Configuration:**
- Minimum 100 iterations per property test
- Use `proptest` crate for Rust implementation
- Tag format: **Feature: dx-www-production-ready, Property {number}: {property_text}**

### Integration Tests

Integration tests will cover:
- Full project scaffolding workflow
- Build pipeline end-to-end
- Dev server startup and hot reload
- Extension command execution

### Test File Structure

```
crates/cli/tests/
├── www_commands_test.rs      # CLI command tests
├── www_scaffolding_test.rs   # Project scaffolding tests
└── www_props.rs              # Property-based tests

crates/www/core/tests/
├── ecosystem_test.rs         # Ecosystem integration tests
├── config_test.rs            # Configuration tests
└── config_props.rs           # Config property tests
```
