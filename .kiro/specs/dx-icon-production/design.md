# Design Document: DX Icon Production

## Overview

This design document describes the architecture for migrating the `dx-icon` crate from FlatBuffers to DX Serializer, creating a production-ready icon system that is:
- **Fast for machines**: 0.70ns field access using DX Machine format
- **Beautiful for humans**: Readable DX Human format with box characters
- **Token-efficient for LLMs**: 26.8% more efficient than TOON using DX LLM format

The system processes 200+ icon sets containing ~100,000+ icons from the Iconify collection and SVGL brand logos, converting them at build time to optimized DX formats for runtime consumption.

## Architecture

```
┌─────────────────────────────────────────────────────────────────────────┐
│                           BUILD TIME                                     │
├─────────────────────────────────────────────────────────────────────────┤
│                                                                          │
│  ┌──────────────┐    ┌──────────────┐    ┌──────────────────────────┐  │
│  │ JSON Files   │───▶│  Converter   │───▶│  .dxs (LLM Format)       │  │
│  │ (icon-sets)  │    │              │    │  .dxs.bin (Machine)      │  │
│  └──────────────┘    │              │    └──────────────────────────┘  │
│                      │              │                                   │
│  ┌──────────────┐    │              │    ┌──────────────────────────┐  │
│  │ SVG Files    │───▶│              │───▶│  registry.dxs            │  │
│  │ (svgl)       │    │              │    │  registry.dxs.bin        │  │
│  └──────────────┘    └──────────────┘    └──────────────────────────┘  │
│                                                                          │
└─────────────────────────────────────────────────────────────────────────┘

┌─────────────────────────────────────────────────────────────────────────┐
│                           RUNTIME                                        │
├─────────────────────────────────────────────────────────────────────────┤
│                                                                          │
│  ┌──────────────────────────────────────────────────────────────────┐  │
│  │                      IconReader                                   │  │
│  │  ┌─────────────┐  ┌─────────────┐  ┌─────────────────────────┐  │  │
│  │  │  Registry   │  │  IconSets   │  │  Index (HashMap)        │  │  │
│  │  │  (embedded) │  │  (embedded) │  │  prefix:id → offset     │  │  │
│  │  └─────────────┘  └─────────────┘  └─────────────────────────┘  │  │
│  │                                                                   │  │
│  │  get(prefix, id) ──▶ O(1) lookup ──▶ Icon                        │  │
│  │  search(query)   ──▶ scan index  ──▶ Vec<Icon>                   │  │
│  │  list_sets()     ──▶ registry    ──▶ Vec<IconSetInfo>            │  │
│  └──────────────────────────────────────────────────────────────────┘  │
│                                                                          │
└─────────────────────────────────────────────────────────────────────────┘
```

## Components and Interfaces

### 1. Data Model (`src/model.rs`)

```rust
use serde::{Deserialize, Serialize};

/// Individual icon entry
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Icon {
    pub id: String,
    pub body: String,      // SVG path data
    pub width: Option<u32>,
    pub height: Option<u32>,
}

/// Icon set metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IconSetInfo {
    pub name: String,
    pub total: u32,
    pub version: Option<String>,
    pub author: Option<Author>,
    pub license: Option<License>,
    pub height: u32,
    pub category: Option<String>,
    pub palette: bool,
}

/// Complete icon set with all icons
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IconSet {
    pub prefix: String,
    pub info: IconSetInfo,
    pub icons: Vec<Icon>,
}

/// Author information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Author {
    pub name: String,
    pub url: Option<String>,
}

/// License information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct License {
    pub title: String,
    pub spdx: String,
    pub url: Option<String>,
}

/// SVGL icon (full SVG content)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SvglIcon {
    pub id: String,
    pub filename: String,
    pub svg_content: String,
    pub viewbox: Option<String>,
    pub width: Option<u32>,
    pub height: Option<u32>,
}

/// Registry entry for an icon set
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RegistryEntry {
    pub prefix: String,
    pub name: String,
    pub total: u32,
    pub version: Option<String>,
    pub category: Option<String>,
}

/// Complete registry of all icon sets
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IconRegistry {
    pub sets: Vec<RegistryEntry>,
    pub total_icons: u32,
    pub total_sets: u32,
}
```

### 2. DX Serializer Integration (`src/dx_format.rs`)

This module demonstrates the standard pattern for integrating DX Serializer into DX crates:

```rust
use serializer::{
    DxDocument, DxLlmValue, DxSection,
    document_to_llm, document_to_machine,
    llm_to_document, machine_to_document,
};

/// Convert an IconSet to DxDocument
pub fn iconset_to_document(iconset: &IconSet) -> DxDocument {
    let mut doc = DxDocument::new();
    
    // Context (metadata)
    doc.context.insert("px".to_string(), DxLlmValue::Str(iconset.prefix.clone()));
    doc.context.insert("nm".to_string(), DxLlmValue::Str(iconset.info.name.clone()));
    doc.context.insert("t".to_string(), DxLlmValue::Num(iconset.info.total as f64));
    doc.context.insert("h".to_string(), DxLlmValue::Num(iconset.info.height as f64));
    
    if let Some(v) = &iconset.info.version {
        doc.context.insert("v".to_string(), DxLlmValue::Str(v.clone()));
    }
    if let Some(c) = &iconset.info.category {
        doc.context.insert("cat".to_string(), DxLlmValue::Str(c.clone()));
    }
    doc.context.insert("pal".to_string(), DxLlmValue::Bool(iconset.info.palette));
    
    // Icons as data section
    let mut icons_section = DxSection::new("icons".to_string());
    icons_section.schema = vec!["id".to_string(), "b".to_string(), "w".to_string(), "h".to_string()];
    
    for icon in &iconset.icons {
        icons_section.rows.push(vec![
            DxLlmValue::Str(icon.id.clone()),
            DxLlmValue::Str(icon.body.clone()),
            DxLlmValue::Num(icon.width.unwrap_or(0) as f64),
            DxLlmValue::Num(icon.height.unwrap_or(0) as f64),
        ]);
    }
    
    doc.sections.push(icons_section);
    doc
}

/// Convert DxDocument back to IconSet
pub fn document_to_iconset(doc: &DxDocument) -> Result<IconSet, IconError> {
    // Parse context
    let prefix = doc.context.get("px")
        .and_then(|v| v.as_str())
        .ok_or(IconError::MissingField("prefix"))?
        .to_string();
    
    // ... parse other fields
    
    Ok(IconSet { prefix, info, icons })
}

/// Serialize IconSet to DX LLM format (text)
pub fn iconset_to_llm(iconset: &IconSet) -> String {
    let doc = iconset_to_document(iconset);
    document_to_llm(&doc)
}

/// Serialize IconSet to DX Machine format (binary)
pub fn iconset_to_machine(iconset: &IconSet) -> Vec<u8> {
    let doc = iconset_to_document(iconset);
    document_to_machine(&doc)
}

/// Parse IconSet from DX LLM format
pub fn llm_to_iconset(input: &str) -> Result<IconSet, IconError> {
    let doc = llm_to_document(input)?;
    document_to_iconset(&doc)
}

/// Parse IconSet from DX Machine format
pub fn machine_to_iconset(input: &[u8]) -> Result<IconSet, IconError> {
    let doc = machine_to_document(input)?;
    document_to_iconset(&doc)
}
```

### 3. Icon Reader (`src/reader.rs`)

```rust
use std::collections::HashMap;

/// Main icon reader with embedded data
pub struct IconReader {
    registry: IconRegistry,
    sets: HashMap<String, IconSet>,
    index: HashMap<String, usize>,  // "prefix:id" -> icon index
}

impl IconReader {
    /// Create reader with embedded icon data
    pub fn new() -> Self {
        // Load embedded registry
        let registry_bytes = include_bytes!(concat!(env!("OUT_DIR"), "/icons/registry.dxs.bin"));
        let registry = machine_to_registry(registry_bytes).expect("Invalid embedded registry");
        
        // Load embedded icon sets
        let mut sets = HashMap::new();
        let mut index = HashMap::new();
        
        // Each icon set is embedded separately
        // Generated at build time as: include_bytes!("ant-design.dxs.bin")
        load_embedded_sets(&mut sets, &mut index);
        
        Self { registry, sets, index }
    }
    
    /// Get icon by prefix and ID - O(1) lookup
    pub fn get(&self, prefix: &str, id: &str) -> Option<&Icon> {
        let key = format!("{}:{}", prefix, id);
        self.index.get(&key).and_then(|&idx| {
            self.sets.get(prefix).and_then(|set| set.icons.get(idx))
        })
    }
    
    /// Get full icon set by prefix
    pub fn get_set(&self, prefix: &str) -> Option<&IconSet> {
        self.sets.get(prefix)
    }
    
    /// List all available icon set prefixes
    pub fn list_sets(&self) -> Vec<&RegistryEntry> {
        self.registry.sets.iter().collect()
    }
    
    /// Search icons by name substring
    pub fn search(&self, query: &str) -> Vec<(&str, &Icon)> {
        let query_lower = query.to_lowercase();
        let mut results = Vec::new();
        
        for (prefix, set) in &self.sets {
            for icon in &set.icons {
                if icon.id.to_lowercase().contains(&query_lower) {
                    results.push((prefix.as_str(), icon));
                }
            }
        }
        
        results
    }
    
    /// Get total icon count
    pub fn total_icons(&self) -> u32 {
        self.registry.total_icons
    }
    
    /// Get total set count
    pub fn total_sets(&self) -> u32 {
        self.registry.total_sets
    }
}
```

### 4. Build Script (`build.rs`)

```rust
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

fn main() {
    println!("cargo:rerun-if-changed=inspirations/icon-sets/json");
    println!("cargo:rerun-if-changed=inspirations/svgl/static/library");
    
    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    let icons_dir = out_dir.join("icons");
    fs::create_dir_all(&icons_dir).expect("Failed to create icons directory");
    
    let mut registry = IconRegistry {
        sets: Vec::new(),
        total_icons: 0,
        total_sets: 0,
    };
    
    // Process JSON icon sets
    let json_dir = Path::new("inspirations/icon-sets/json");
    if json_dir.exists() {
        for entry in WalkDir::new(json_dir)
            .into_iter()
            .filter_map(|e| e.ok())
            .filter(|e| e.path().extension().map_or(false, |ext| ext == "json"))
        {
            match process_json_iconset(entry.path()) {
                Ok((iconset, llm_data, machine_data)) => {
                    let prefix = &iconset.prefix;
                    
                    // Write DX LLM format
                    let llm_path = icons_dir.join(format!("{}.dxs", prefix));
                    fs::write(&llm_path, &llm_data).expect("Failed to write LLM format");
                    
                    // Write DX Machine format
                    let machine_path = icons_dir.join(format!("{}.dxs.bin", prefix));
                    fs::write(&machine_path, &machine_data).expect("Failed to write Machine format");
                    
                    // Add to registry
                    registry.sets.push(RegistryEntry {
                        prefix: prefix.clone(),
                        name: iconset.info.name.clone(),
                        total: iconset.info.total,
                        version: iconset.info.version.clone(),
                        category: iconset.info.category.clone(),
                    });
                    registry.total_icons += iconset.icons.len() as u32;
                    registry.total_sets += 1;
                    
                    // Print stats
                    let json_size = fs::metadata(entry.path()).map(|m| m.len()).unwrap_or(0);
                    let dx_size = machine_data.len();
                    let ratio = (1.0 - (dx_size as f64 / json_size as f64)) * 100.0;
                    println!("cargo:warning={}: {} icons, {:.1}% smaller", prefix, iconset.icons.len(), ratio);
                }
                Err(e) => {
                    println!("cargo:warning=Failed to process {}: {}", entry.path().display(), e);
                }
            }
        }
    }
    
    // Write registry
    let registry_llm = registry_to_llm(&registry);
    let registry_machine = registry_to_machine(&registry);
    fs::write(icons_dir.join("registry.dxs"), registry_llm).expect("Failed to write registry LLM");
    fs::write(icons_dir.join("registry.dxs.bin"), registry_machine).expect("Failed to write registry Machine");
    
    // Generate embedded loader code
    generate_loader_code(&icons_dir, &registry);
    
    println!("cargo:warning=Total: {} sets, {} icons", registry.total_sets, registry.total_icons);
}
```

### 5. Error Handling (`src/error.rs`)

```rust
use thiserror::Error;

#[derive(Error, Debug)]
pub enum IconError {
    #[error("Icon set not found: {0}")]
    SetNotFound(String),
    
    #[error("Icon not found: {prefix}:{id}")]
    IconNotFound { prefix: String, id: String },
    
    #[error("Missing required field: {0}")]
    MissingField(&'static str),
    
    #[error("Failed to parse icon set from {path}: {reason}")]
    ParseError { path: String, reason: String },
    
    #[error("Failed to convert to DX format: {0}")]
    ConversionError(String),
    
    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),
    
    #[error("JSON parse error: {0}")]
    JsonError(#[from] serde_json::Error),
    
    #[error("DX serializer error: {0}")]
    DxError(#[from] serializer::DxError),
}

pub type Result<T> = std::result::Result<T, IconError>;
```

### 6. Framework Component Generation (`src/components.rs`)

The existing converter utilities will be preserved and enhanced:

```rust
impl Icon {
    /// Generate complete SVG markup
    pub fn to_svg(&self, default_size: u32) -> String {
        let w = self.width.unwrap_or(default_size);
        let h = self.height.unwrap_or(default_size);
        format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {} {}" width="{}" height="{}" fill="currentColor">{}</svg>"#,
            w, h, w, h, self.body
        )
    }
    
    /// Generate React component
    pub fn to_react(&self, name: &str, typescript: bool) -> String {
        // ... existing implementation
    }
    
    /// Generate Vue SFC
    pub fn to_vue(&self, typescript: bool) -> String {
        // ... existing implementation
    }
    
    // ... other framework methods
}
```

## Data Models

### DX LLM Format for Icon Sets

```
px|ant-design
nm|Ant Design Icons
t|830
v|4.4.2
h|16
cat|UI 16px / 32px
pal|-
#i(id|b|w|h)
account-book-filled|<path fill="currentColor" d="M880 184H712v-64..."/>|0|0
account-book-outlined|<path fill="currentColor" d="M880 184H712v-64..."/>|0|0
aim-outlined|<path fill="currentColor" d="M952 474H829.8C812.5..."/>|0|0
```

Key abbreviations:
- `px` = prefix
- `nm` = name
- `t` = total
- `v` = version
- `h` = height
- `cat` = category
- `pal` = palette
- `b` = body (SVG path)
- `w` = width
- `#i` = icons section

### DX LLM Format for Registry

```
ts|215
ti|98547
#s(px|nm|t|v|cat)
ant-design|Ant Design Icons|830|4.4.2|UI 16px / 32px
heroicons|Heroicons|292|2.0.0|UI
lucide|Lucide|1200|0.300.0|UI
```

Key abbreviations:
- `ts` = total sets
- `ti` = total icons
- `#s` = sets section

