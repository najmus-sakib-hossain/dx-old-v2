//! Ecosystem Integration Module for dx-www
//!
//! This module provides unified access to all dx ecosystem tools:
//! - dx-serializer: Configuration and state serialization
//! - dx-markdown: Content page compilation
//! - dx-generator: Code scaffolding
//! - dx-icon: Icon management
//! - dx-font: Font optimization
//! - dx-media: Media processing
//!
//! ## Usage
//! ```rust,ignore
//! use dx_compiler::ecosystem;
//!
//! // Initialize ecosystem with project root
//! let config = ecosystem::init(&project_root)?;
//!
//! // Process icons in source code
//! let icons = ecosystem::process_icons(&source, &config.icon_config)?;
//! ```

use anyhow::{Context, Result};
use std::collections::HashSet;
use std::path::{Path, PathBuf};

// Use the schema_parser from the crate root
use crate::schema_parser;
use crate::schema_parser::QueryDefinition;
use crate::www_config::{self, DxWwwConfig};

// Re-export dx-icon for external use
pub use dx_icon;

// ============================================================================
// Ecosystem Configuration
// ============================================================================

/// Ecosystem configuration loaded from dx.config
#[derive(Debug, Clone)]
pub struct EcosystemConfig {
    /// Project root directory
    pub project_root: PathBuf,
    /// Loaded www configuration
    pub www_config: DxWwwConfig,
    /// Icon configuration (if enabled)
    pub icon_config: Option<IconConfig>,
    /// Font configuration (if enabled)
    pub font_config: Option<FontConfig>,
    /// Media configuration (if enabled)
    pub media_config: Option<MediaConfig>,
}

/// Icon processing configuration
#[derive(Debug, Clone)]
pub struct IconConfig {
    /// Icon sets to include
    pub sets: Vec<String>,
    /// Custom icon directory
    pub custom_dir: Option<PathBuf>,
    /// Enable tree-shaking
    pub tree_shake: bool,
}

impl Default for IconConfig {
    fn default() -> Self {
        Self {
            sets: vec!["lucide".to_string()],
            custom_dir: None,
            tree_shake: true,
        }
    }
}

/// Font processing configuration
#[derive(Debug, Clone)]
pub struct FontConfig {
    /// Font families to include
    pub families: Vec<FontFamily>,
    /// Enable subsetting
    pub subset: bool,
    /// Preload fonts
    pub preload: bool,
}

/// Font family definition
#[derive(Debug, Clone)]
pub struct FontFamily {
    /// Font family name
    pub name: String,
    /// Font weights to include
    pub weights: Vec<u16>,
    /// Is this a variable font
    pub variable: bool,
}

impl Default for FontConfig {
    fn default() -> Self {
        Self {
            families: Vec::new(),
            subset: true,
            preload: true,
        }
    }
}

/// Media processing configuration
#[derive(Debug, Clone)]
pub struct MediaConfig {
    /// Image output formats
    pub image_formats: Vec<String>,
    /// Image quality (1-100)
    pub quality: u8,
    /// Generate blur placeholders
    pub blur_placeholder: bool,
    /// Responsive breakpoints
    pub breakpoints: Vec<u32>,
}

impl Default for MediaConfig {
    fn default() -> Self {
        Self {
            image_formats: vec!["webp".to_string(), "avif".to_string()],
            quality: 85,
            blur_placeholder: true,
            breakpoints: vec![640, 768, 1024, 1280, 1536],
        }
    }
}

// ============================================================================
// Initialization
// ============================================================================

/// Initialize ecosystem integrations from project root
pub fn init(project_root: &Path) -> Result<EcosystemConfig> {
    // Load configuration
    let www_config = www_config::load_config_from_root(project_root)
        .unwrap_or_else(|_| DxWwwConfig::default());

    // Build icon config from www_config
    let icon_config = www_config.assets.icons.as_ref().map(|icons| IconConfig {
        sets: icons.sets.clone(),
        custom_dir: icons.custom_dir.clone(),
        tree_shake: true,
    });

    // Build font config from www_config
    let font_config = www_config.assets.fonts.as_ref().map(|fonts| FontConfig {
        families: fonts
            .families
            .iter()
            .map(|f| FontFamily {
                name: f.name.clone(),
                weights: f.weights.clone(),
                variable: f.variable,
            })
            .collect(),
        subset: fonts.subset,
        preload: true,
    });

    // Build media config from www_config
    let media_config = www_config.assets.media.as_ref().and_then(|media| {
        media.images.as_ref().map(|images| MediaConfig {
            image_formats: images.formats.clone(),
            quality: images.quality,
            blur_placeholder: images.blur_placeholder,
            breakpoints: vec![640, 768, 1024, 1280, 1536],
        })
    });

    Ok(EcosystemConfig {
        project_root: project_root.to_path_buf(),
        www_config,
        icon_config,
        font_config,
        media_config,
    })
}

/// Initialize with default configuration (for testing)
pub fn init_default() -> EcosystemConfig {
    EcosystemConfig {
        project_root: PathBuf::from("."),
        www_config: DxWwwConfig::default(),
        icon_config: Some(IconConfig::default()),
        font_config: Some(FontConfig::default()),
        media_config: Some(MediaConfig::default()),
    }
}

// ============================================================================
// Icon Processing
// ============================================================================

/// Processed icons result
#[derive(Debug, Clone)]
pub struct ProcessedIcons {
    /// Icons used in the source
    pub used: Vec<String>,
    /// Resolved icon data
    pub resolved: Vec<ResolvedIcon>,
    /// Generated sprite sheet (if tree-shaking enabled)
    pub sprite: Option<String>,
}

/// Resolved icon data
#[derive(Debug, Clone)]
pub struct ResolvedIcon {
    /// Icon name
    pub name: String,
    /// Icon set (prefix)
    pub set: String,
    /// SVG content
    pub svg: String,
    /// Icon width
    pub width: u32,
    /// Icon height
    pub height: u32,
}

/// Process icons in source code using dx-icon
pub fn process_icons(source: &str, config: &IconConfig) -> Result<ProcessedIcons> {
    let mut icons_used = Vec::new();
    let mut seen = HashSet::new();

    // Scan for <Icon name="..." /> patterns
    // Supports: <Icon name="home" />, <Icon name="mdi:home" />, <Icon set="mdi" name="home" />
    let icon_regex = regex::Regex::new(r#"<Icon\s+(?:set="([^"]+)"\s+)?name="([^"]+)""#)?;

    for cap in icon_regex.captures_iter(source) {
        let set = cap.get(1).map(|m| m.as_str().to_string());
        let name = cap.get(2).map(|m| m.as_str().to_string()).unwrap_or_default();
        
        // Parse "set:name" format if no explicit set
        let (final_set, final_name) = if let Some(s) = set {
            (s, name)
        } else if name.contains(':') {
            let parts: Vec<&str> = name.splitn(2, ':').collect();
            (parts[0].to_string(), parts[1].to_string())
        } else {
            // Use first configured set as default
            let default_set = config.sets.first().cloned().unwrap_or_else(|| "lucide".to_string());
            (default_set, name)
        };

        let key = format!("{}:{}", final_set, final_name);
        if !seen.contains(&key) {
            seen.insert(key.clone());
            icons_used.push(key);
        }
    }

    // Resolve icons through dx-icon
    let resolved = resolve_icons_from_library(&icons_used, config)?;

    // Generate sprite sheet if tree-shaking is enabled
    let sprite = if config.tree_shake && !resolved.is_empty() {
        Some(generate_icon_sprite(&resolved))
    } else {
        None
    };

    // Extract just the names for the used list
    let used_names: Vec<String> = icons_used.iter().map(|k| {
        k.split(':').last().unwrap_or(k).to_string()
    }).collect();

    Ok(ProcessedIcons {
        used: used_names,
        resolved,
        sprite,
    })
}

/// Resolve icons from the dx-icon library
fn resolve_icons_from_library(icon_keys: &[String], config: &IconConfig) -> Result<Vec<ResolvedIcon>> {
    let mut reader = dx_icon::icons();
    let mut resolved = Vec::new();

    for key in icon_keys {
        let parts: Vec<&str> = key.splitn(2, ':').collect();
        if parts.len() != 2 {
            continue;
        }
        
        let (set, name) = (parts[0], parts[1]);
        
        // Check if this set is allowed by config
        if !config.sets.contains(&set.to_string()) && !config.sets.is_empty() {
            continue;
        }

        // Try to get the icon from dx-icon
        if let Some(icon) = reader.get(set, name) {
            let width = icon.width.unwrap_or(24);
            let height = icon.height.unwrap_or(24);
            
            resolved.push(ResolvedIcon {
                name: name.to_string(),
                set: set.to_string(),
                svg: icon.to_svg(24),
                width,
                height,
            });
        } else {
            // Fallback: generate placeholder SVG
            resolved.push(ResolvedIcon {
                name: name.to_string(),
                set: set.to_string(),
                svg: format!(r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width="24" height="24"><!-- {} --></svg>"#, name),
                width: 24,
                height: 24,
            });
        }
    }

    Ok(resolved)
}

/// Tree-shake icons: filter to only include icons actually used in source
pub fn tree_shake_icons(all_icons: &[ResolvedIcon], source: &str) -> Vec<ResolvedIcon> {
    let mut used_icons = Vec::new();
    
    for icon in all_icons {
        // Check if this icon is referenced in the source
        let patterns = [
            format!(r#"name="{}""#, icon.name),
            format!(r#"name="{}:{}""#, icon.set, icon.name),
            format!(r#"icon-{}"#, icon.name),
        ];
        
        if patterns.iter().any(|p| source.contains(p)) {
            used_icons.push(icon.clone());
        }
    }
    
    used_icons
}

/// Generate optimized icon sprite sheet
pub fn generate_icon_sprite(icons: &[ResolvedIcon]) -> String {
    let mut sprite = String::from(r#"<svg xmlns="http://www.w3.org/2000/svg" style="display:none">"#);

    for icon in icons {
        // Extract the inner content from the SVG
        let inner = extract_svg_inner(&icon.svg);
        sprite.push_str(&format!(
            r#"<symbol id="icon-{}-{}" viewBox="0 0 {} {}">{}</symbol>"#,
            icon.set,
            icon.name,
            icon.width,
            icon.height,
            inner
        ));
    }

    sprite.push_str("</svg>");
    sprite
}

/// Extract inner content from SVG element
fn extract_svg_inner(svg: &str) -> String {
    // Find the content between <svg ...> and </svg>
    if let Some(start) = svg.find('>') {
        if let Some(end) = svg.rfind("</svg>") {
            return svg[start + 1..end].to_string();
        }
    }
    svg.to_string()
}

/// Generate CSS for icon usage via sprite
pub fn generate_icon_css(icons: &[ResolvedIcon]) -> String {
    let mut css = String::from(r#"
.dx-icon {
  display: inline-block;
  width: 1em;
  height: 1em;
  vertical-align: -0.125em;
  fill: currentColor;
}
"#);

    for icon in icons {
        css.push_str(&format!(
            r#"
.dx-icon-{}-{} {{
  width: {}px;
  height: {}px;
}}
"#,
            icon.set, icon.name, icon.width, icon.height
        ));
    }

    css
}

// ============================================================================
// Font Processing
// ============================================================================

/// Processed fonts result
#[derive(Debug, Clone)]
pub struct ProcessedFonts {
    /// Processed font data
    pub fonts: Vec<ProcessedFont>,
    /// CSS for font-face declarations
    pub css: String,
}

/// Processed font data
#[derive(Debug, Clone)]
pub struct ProcessedFont {
    /// Font family name
    pub family: String,
    /// Font data (binary)
    pub data: Vec<u8>,
    /// Whether subsetting is needed
    pub needs_subset: bool,
    /// Characters used (for subsetting)
    pub used_chars: Vec<char>,
}

/// Process fonts in configuration
pub fn process_fonts(config: &FontConfig) -> Result<ProcessedFonts> {
    let mut fonts = Vec::new();
    let mut css = String::new();

    for family in &config.families {
        // Placeholder - would integrate with dx-font
        let font = ProcessedFont {
            family: family.name.clone(),
            data: Vec::new(), // Would contain actual font data
            needs_subset: config.subset,
            used_chars: Vec::new(),
        };

        // Generate CSS
        for weight in &family.weights {
            css.push_str(&format!(
                r#"@font-face {{
  font-family: '{}';
  font-weight: {};
  font-display: swap;
  src: url('/fonts/{}-{}.woff2') format('woff2');
}}
"#,
                family.name,
                weight,
                family.name.to_lowercase().replace(' ', "-"),
                weight
            ));
        }

        fonts.push(font);
    }

    Ok(ProcessedFonts { fonts, css })
}

/// Subset font based on used characters
pub fn subset_font(font: &ProcessedFont, chars: &[char]) -> Result<Vec<u8>> {
    // Placeholder - would integrate with dx-font subsetting
    // For now, return original data
    Ok(font.data.clone())
}

// ============================================================================
// Media Processing
// ============================================================================

/// Processed media result
#[derive(Debug, Clone)]
pub struct ProcessedMedia {
    /// Original file path
    pub original: PathBuf,
    /// Generated variants
    pub variants: Vec<ImageVariant>,
    /// Blur placeholder (base64)
    pub blur_placeholder: Option<String>,
}

/// Image variant
#[derive(Debug, Clone)]
pub struct ImageVariant {
    /// Variant path
    pub path: PathBuf,
    /// Width
    pub width: u32,
    /// Format
    pub format: String,
}

/// Process media asset
pub fn process_media(path: &Path, config: &MediaConfig) -> Result<ProcessedMedia> {
    let mut variants = Vec::new();

    // Generate responsive variants
    for &width in &config.breakpoints {
        for format in &config.image_formats {
            let variant_name = format!(
                "{}-{}w.{}",
                path.file_stem().unwrap_or_default().to_string_lossy(),
                width,
                format
            );

            variants.push(ImageVariant {
                path: path.parent().unwrap_or(Path::new(".")).join(variant_name),
                width,
                format: format.clone(),
            });
        }
    }

    // Generate blur placeholder (placeholder implementation)
    let blur_placeholder = if config.blur_placeholder {
        Some("data:image/svg+xml;base64,PHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciPjwvc3ZnPg==".to_string())
    } else {
        None
    };

    Ok(ProcessedMedia {
        original: path.to_path_buf(),
        variants,
        blur_placeholder,
    })
}

/// Generate srcset attribute for responsive images
pub fn generate_srcset(variants: &[ImageVariant]) -> String {
    variants
        .iter()
        .map(|v| format!("{} {}w", v.path.display(), v.width))
        .collect::<Vec<_>>()
        .join(", ")
}


// ============================================================================
// DXM Content Processing
// ============================================================================

/// Compiled DXM content
#[derive(Debug, Clone)]
pub struct CompiledContent {
    /// Frontmatter metadata
    pub frontmatter: ContentFrontmatter,
    /// Compiled binary content
    pub binary: Vec<u8>,
    /// HTML output
    pub html: String,
}

/// Content frontmatter
#[derive(Debug, Clone, Default)]
pub struct ContentFrontmatter {
    /// Page title
    pub title: Option<String>,
    /// Page description
    pub description: Option<String>,
    /// Layout to use
    pub layout: Option<String>,
}

/// Compile DXM content to component
pub fn compile_dxm_content(path: &Path) -> Result<CompiledContent> {
    let content = std::fs::read_to_string(path)
        .with_context(|| format!("Failed to read DXM file: {}", path.display()))?;

    // Parse frontmatter
    let (frontmatter, body) = parse_frontmatter(&content);

    // Convert to HTML (placeholder - would use dx-markdown)
    let html = markdown_to_html(&body);

    // Generate binary (placeholder)
    let binary = body.as_bytes().to_vec();

    Ok(CompiledContent {
        frontmatter,
        binary,
        html,
    })
}

/// Parse frontmatter from content
fn parse_frontmatter(content: &str) -> (ContentFrontmatter, String) {
    let mut frontmatter = ContentFrontmatter::default();
    let mut body = content.to_string();

    // Check for YAML frontmatter (--- ... ---)
    if content.starts_with("---") {
        if let Some(end) = content[3..].find("---") {
            let fm_content = &content[3..end + 3];
            body = content[end + 6..].trim().to_string();

            // Parse simple key: value pairs
            for line in fm_content.lines() {
                let line = line.trim();
                if let Some(colon_pos) = line.find(':') {
                    let key = line[..colon_pos].trim();
                    let value = line[colon_pos + 1..].trim().trim_matches('"');

                    match key {
                        "title" => frontmatter.title = Some(value.to_string()),
                        "description" => frontmatter.description = Some(value.to_string()),
                        "layout" => frontmatter.layout = Some(value.to_string()),
                        _ => {}
                    }
                }
            }
        }
    }

    (frontmatter, body)
}

/// Convert markdown to HTML (simple implementation)
fn markdown_to_html(markdown: &str) -> String {
    let mut html = String::new();
    let mut in_code_block = false;
    let mut code_lang = String::new();

    for line in markdown.lines() {
        if line.starts_with("```") {
            if in_code_block {
                html.push_str("</code></pre>\n");
                in_code_block = false;
            } else {
                code_lang = line[3..].trim().to_string();
                html.push_str(&format!(
                    "<pre><code class=\"language-{}\">",
                    if code_lang.is_empty() {
                        "text"
                    } else {
                        &code_lang
                    }
                ));
                in_code_block = true;
            }
            continue;
        }

        if in_code_block {
            html.push_str(&html_escape(line));
            html.push('\n');
            continue;
        }

        // Headers
        if line.starts_with("# ") {
            html.push_str(&format!("<h1>{}</h1>\n", &line[2..]));
        } else if line.starts_with("## ") {
            html.push_str(&format!("<h2>{}</h2>\n", &line[3..]));
        } else if line.starts_with("### ") {
            html.push_str(&format!("<h3>{}</h3>\n", &line[4..]));
        } else if line.starts_with("#### ") {
            html.push_str(&format!("<h4>{}</h4>\n", &line[5..]));
        } else if line.starts_with("- ") || line.starts_with("* ") {
            html.push_str(&format!("<li>{}</li>\n", &line[2..]));
        } else if line.is_empty() {
            html.push_str("<br>\n");
        } else {
            html.push_str(&format!("<p>{}</p>\n", line));
        }
    }

    html
}

/// Escape HTML special characters
fn html_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

// ============================================================================
// Legacy Ecosystem Features (from original implementation)
// ============================================================================

/// Process ecosystem features from source code
pub fn process_ecosystem_features(source: &str) -> Result<Vec<EcosystemFeature>> {
    let mut features = Vec::new();

    // Parse form schemas
    let form_schemas = schema_parser::parse_form_schema(source);
    for schema in form_schemas {
        features.push(EcosystemFeature::FormSchema(schema));
    }

    // Parse queries
    let queries = schema_parser::parse_query_definitions(source);
    for query in queries {
        features.push(EcosystemFeature::QueryDefinition(query));
    }

    // Parse DB schemas
    let db_schemas = schema_parser::parse_db_schema(source);
    for schema in db_schemas {
        features.push(EcosystemFeature::DatabaseSchema(schema));
    }

    // Parse state definitions
    let state_defs = schema_parser::parse_state_definitions(source);
    for def in state_defs {
        features.push(EcosystemFeature::StateDefinition(def));
    }

    Ok(features)
}

/// Ecosystem feature types
#[derive(Debug)]
pub enum EcosystemFeature {
    FormSchema(schema_parser::FormSchema),
    QueryDefinition(schema_parser::QueryDefinition),
    DatabaseSchema(schema_parser::TableSchema),
    StateDefinition(schema_parser::StateDefinition),
}

/// Generate Rust code for ecosystem features
pub fn generate_code(features: &[EcosystemFeature]) -> String {
    let mut code = String::new();

    code.push_str("// Generated ecosystem code\n\n");

    for feature in features {
        match feature {
            EcosystemFeature::FormSchema(schema) => {
                code.push_str(&generate_form_validator(schema));
            }
            EcosystemFeature::QueryDefinition(query) => {
                code.push_str(&generate_query_function(query));
            }
            EcosystemFeature::DatabaseSchema(schema) => {
                code.push_str(&generate_db_struct(schema));
            }
            EcosystemFeature::StateDefinition(def) => {
                code.push_str(&generate_state_struct(def));
            }
        }
    }

    code
}

/// Generate form validator code
fn generate_form_validator(schema: &schema_parser::FormSchema) -> String {
    let mut code = format!("// Form validator for {}\n", schema.name);
    code.push_str(&format!("pub struct {} {{\n", schema.name));

    for field in &schema.fields {
        code.push_str(&format!("    pub {}: {},\n", field.name, field.field_type));
    }

    code.push_str("}\n\n");
    code
}

/// Generate query function
fn generate_query_function(query: &QueryDefinition) -> String {
    format!(
        "// Query function for {}\npub async fn {}({}) -> Result<Response> {{\n    // TODO: Implement {} {}\n}}\n\n",
        query.name,
        query.name,
        query.params.join(", "),
        query.method,
        query.endpoint
    )
}

/// Generate database struct
fn generate_db_struct(schema: &schema_parser::TableSchema) -> String {
    let mut code = format!(
        "// Database struct for {}\n#[repr(C)]\npub struct {} {{\n",
        schema.name, schema.name
    );

    for col in &schema.columns {
        let col_type = if col.nullable {
            format!("Option<{}>", col.column_type)
        } else {
            col.column_type.clone()
        };
        code.push_str(&format!("    pub {}: {},\n", col.name, col_type));
    }

    code.push_str("}\n\n");
    code
}

/// Generate state struct
fn generate_state_struct(def: &schema_parser::StateDefinition) -> String {
    let mut code =
        format!("// State struct for {}\n#[repr(C)]\npub struct {} {{\n", def.name, def.name);

    for (field, field_type) in &def.fields {
        code.push_str(&format!("    pub {}: {},\n", field, field_type));
    }

    code.push_str("}\n\n");
    code
}

// ============================================================================
// Tests
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_init_default() {
        let config = init_default();
        assert!(config.icon_config.is_some());
        assert!(config.font_config.is_some());
        assert!(config.media_config.is_some());
    }

    #[test]
    fn test_process_icons() {
        let source = r#"
            <Icon name="home" />
            <Icon name="settings" />
            <Icon name="home" />
        "#;

        let config = IconConfig::default();
        let result = process_icons(source, &config).unwrap();

        assert_eq!(result.used.len(), 2); // Deduplicated
        assert!(result.used.contains(&"home".to_string()));
        assert!(result.used.contains(&"settings".to_string()));
    }

    #[test]
    fn test_generate_icon_sprite() {
        let icons = vec![
            ResolvedIcon {
                name: "home".to_string(),
                set: "lucide".to_string(),
                svg: "<svg><path d=\"M1 1\"/></svg>".to_string(),
            },
        ];

        let sprite = generate_icon_sprite(&icons);
        assert!(sprite.contains("icon-home"));
        assert!(sprite.contains("<symbol"));
    }

    #[test]
    fn test_parse_frontmatter() {
        let content = r#"---
title: Test Page
description: A test page
layout: default
---

# Hello World
"#;

        let (fm, body) = parse_frontmatter(content);
        assert_eq!(fm.title, Some("Test Page".to_string()));
        assert_eq!(fm.description, Some("A test page".to_string()));
        assert_eq!(fm.layout, Some("default".to_string()));
        assert!(body.contains("# Hello World"));
    }

    #[test]
    fn test_markdown_to_html() {
        let md = "# Title\n\nParagraph text\n\n- Item 1\n- Item 2";
        let html = markdown_to_html(md);

        assert!(html.contains("<h1>Title</h1>"));
        assert!(html.contains("<p>Paragraph text</p>"));
        assert!(html.contains("<li>Item 1</li>"));
    }

    #[test]
    fn test_generate_srcset() {
        let variants = vec![
            ImageVariant {
                path: PathBuf::from("image-640w.webp"),
                width: 640,
                format: "webp".to_string(),
            },
            ImageVariant {
                path: PathBuf::from("image-1024w.webp"),
                width: 1024,
                format: "webp".to_string(),
            },
        ];

        let srcset = generate_srcset(&variants);
        assert!(srcset.contains("640w"));
        assert!(srcset.contains("1024w"));
    }

    #[test]
    fn test_compile_dxm_content_from_string() {
        let content = r#"---
title: Getting Started
description: Learn how to use DX-WWW
layout: docs
---

# Getting Started

Welcome to DX-WWW!

## Installation

Run the following command:

```bash
dx www new my-app
```

- Step 1: Create project
- Step 2: Install dependencies
"#;

        let (frontmatter, body) = parse_frontmatter(content);
        let html = markdown_to_html(&body);

        // Verify frontmatter extraction
        assert_eq!(frontmatter.title, Some("Getting Started".to_string()));
        assert_eq!(frontmatter.description, Some("Learn how to use DX-WWW".to_string()));
        assert_eq!(frontmatter.layout, Some("docs".to_string()));

        // Verify HTML conversion
        assert!(html.contains("<h1>Getting Started</h1>"));
        assert!(html.contains("<h2>Installation</h2>"));
        assert!(html.contains("<li>Step 1: Create project</li>"));
        assert!(html.contains("language-bash"));
    }

    #[test]
    fn test_frontmatter_without_yaml() {
        let content = "# Simple Page\n\nJust content, no frontmatter.";
        let (frontmatter, body) = parse_frontmatter(content);

        assert!(frontmatter.title.is_none());
        assert!(frontmatter.description.is_none());
        assert!(frontmatter.layout.is_none());
        assert!(body.contains("# Simple Page"));
    }

    #[test]
    fn test_markdown_code_blocks() {
        let md = "```rust\nfn main() {\n    println!(\"<Hello>\");\n}\n```";
        let html = markdown_to_html(md);

        assert!(html.contains("language-rust"));
        assert!(html.contains("fn main()"));
        assert!(html.contains("&lt;Hello&gt;")); // HTML escaped
    }
}

// ============================================================================
// Property-Based Tests
// ============================================================================

#[cfg(test)]
mod property_tests {
    use super::*;
    use proptest::prelude::*;

    // Arbitrary generators for DXM content
    fn arbitrary_title() -> impl Strategy<Value = String> {
        prop_oneof![
            Just("Getting Started".to_string()),
            Just("API Reference".to_string()),
            Just("Installation Guide".to_string()),
            "[A-Z][a-z]{2,15}( [A-Z][a-z]{2,10}){0,3}".prop_map(|s| s.to_string()),
        ]
    }

    fn arbitrary_description() -> impl Strategy<Value = String> {
        prop_oneof![
            Just("A comprehensive guide".to_string()),
            Just("Learn the basics".to_string()),
            Just("Reference documentation".to_string()),
            "[A-Z][a-z]{2,20}( [a-z]{2,10}){0,5}".prop_map(|s| s.to_string()),
        ]
    }

    fn arbitrary_layout() -> impl Strategy<Value = String> {
        prop_oneof![
            Just("default".to_string()),
            Just("docs".to_string()),
            Just("blog".to_string()),
            Just("landing".to_string()),
        ]
    }

    fn arbitrary_markdown_body() -> impl Strategy<Value = String> {
        prop_oneof![
            Just("# Hello World\n\nThis is a paragraph.".to_string()),
            Just("## Section\n\n- Item 1\n- Item 2".to_string()),
            Just("# Title\n\n```rust\nfn main() {}\n```".to_string()),
            Just("### Heading\n\nSome text here.\n\n#### Subheading\n\nMore text.".to_string()),
        ]
    }

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(100))]

        /// Property 6: DXM Content Compilation Round-Trip
        /// *For any* valid DXM document with frontmatter, parsing and extracting
        /// frontmatter SHALL preserve all metadata fields (title, description, layout).
        ///
        /// **Validates: Requirements 3.1, 3.2**
        #[test]
        fn prop_dxm_frontmatter_extraction(
            title in arbitrary_title(),
            description in arbitrary_description(),
            layout in arbitrary_layout(),
            body in arbitrary_markdown_body(),
        ) {
            // Construct DXM content with frontmatter
            let content = format!(
                "---\ntitle: {}\ndescription: {}\nlayout: {}\n---\n\n{}",
                title, description, layout, body
            );

            // Parse frontmatter
            let (frontmatter, extracted_body) = parse_frontmatter(&content);

            // Verify frontmatter fields are preserved
            prop_assert_eq!(frontmatter.title, Some(title));
            prop_assert_eq!(frontmatter.description, Some(description));
            prop_assert_eq!(frontmatter.layout, Some(layout));

            // Verify body content is preserved (trimmed)
            prop_assert!(extracted_body.trim().contains(body.lines().next().unwrap_or("")));
        }

        /// Property 6b: DXM HTML Conversion Preserves Structure
        /// *For any* markdown content, converting to HTML SHALL preserve
        /// the document structure (headings, lists, code blocks).
        ///
        /// **Validates: Requirements 3.1, 3.2**
        #[test]
        fn prop_dxm_html_structure_preservation(
            body in arbitrary_markdown_body(),
        ) {
            let html = markdown_to_html(&body);

            // If body contains h1, html should contain <h1>
            if body.contains("# ") && !body.contains("## ") {
                prop_assert!(html.contains("<h1>") || html.contains("<h2>") || html.contains("<h3>"));
            }

            // If body contains list items, html should contain <li>
            if body.contains("- ") {
                prop_assert!(html.contains("<li>"));
            }

            // If body contains code blocks, html should contain <pre><code>
            if body.contains("```") {
                prop_assert!(html.contains("<pre><code"));
            }

            // HTML should not be empty for non-empty input
            if !body.trim().is_empty() {
                prop_assert!(!html.trim().is_empty());
            }
        }

        /// Property 7: Frontmatter Extraction Completeness
        /// *For any* DXM file with frontmatter, THE DX_WWW SHALL extract all
        /// frontmatter fields (title, description, layout) and make them available.
        ///
        /// **Validates: Requirements 3.3**
        #[test]
        fn prop_frontmatter_extraction_completeness(
            has_title in any::<bool>(),
            has_description in any::<bool>(),
            has_layout in any::<bool>(),
            title in arbitrary_title(),
            description in arbitrary_description(),
            layout in arbitrary_layout(),
        ) {
            // Build frontmatter with optional fields
            let mut fm_lines = Vec::new();
            if has_title {
                fm_lines.push(format!("title: {}", title));
            }
            if has_description {
                fm_lines.push(format!("description: {}", description));
            }
            if has_layout {
                fm_lines.push(format!("layout: {}", layout));
            }

            let content = if fm_lines.is_empty() {
                "# No Frontmatter\n\nJust content.".to_string()
            } else {
                format!("---\n{}\n---\n\n# Content", fm_lines.join("\n"))
            };

            let (frontmatter, _body) = parse_frontmatter(&content);

            // Verify each field is extracted if present
            if has_title {
                prop_assert_eq!(frontmatter.title, Some(title));
            } else {
                prop_assert!(frontmatter.title.is_none());
            }

            if has_description {
                prop_assert_eq!(frontmatter.description, Some(description));
            } else {
                prop_assert!(frontmatter.description.is_none());
            }

            if has_layout {
                prop_assert_eq!(frontmatter.layout, Some(layout));
            } else {
                prop_assert!(frontmatter.layout.is_none());
            }
        }

        /// Property: Icon Processing Deduplication
        /// *For any* source with duplicate icon references, process_icons
        /// SHALL return a deduplicated list.
        #[test]
        fn prop_icon_deduplication(
            icon_name in "[a-z]{3,10}",
            repeat_count in 1usize..5usize,
        ) {
            let source = (0..repeat_count)
                .map(|_| format!(r#"<Icon name="{}" />"#, icon_name))
                .collect::<Vec<_>>()
                .join("\n");

            let config = IconConfig::default();
            let result = process_icons(&source, &config).unwrap();

            // Should only have one entry regardless of repeat count
            prop_assert_eq!(result.used.len(), 1);
            prop_assert_eq!(&result.used[0], &icon_name);
        }

        /// Property: Media Variant Generation
        /// *For any* media configuration, process_media SHALL generate
        /// variants for all breakpoints and formats.
        #[test]
        fn prop_media_variant_generation(
            breakpoint_count in 1usize..6usize,
            format_count in 1usize..3usize,
        ) {
            let breakpoints: Vec<u32> = (0..breakpoint_count)
                .map(|i| 640 + (i as u32 * 384))
                .collect();
            let formats: Vec<String> = ["webp", "avif", "png"]
                .iter()
                .take(format_count)
                .map(|s| s.to_string())
                .collect();

            let config = MediaConfig {
                image_formats: formats.clone(),
                quality: 85,
                blur_placeholder: true,
                breakpoints: breakpoints.clone(),
            };

            let result = process_media(Path::new("test.jpg"), &config).unwrap();

            // Should generate variants for each breakpoint × format combination
            prop_assert_eq!(result.variants.len(), breakpoint_count * format_count);

            // Each breakpoint should have all formats
            for bp in &breakpoints {
                for fmt in &formats {
                    prop_assert!(result.variants.iter().any(|v| v.width == *bp && v.format == *fmt));
                }
            }
        }
    }
}
