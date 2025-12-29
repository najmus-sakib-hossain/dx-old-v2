//! Build script for dx-icon crate.
//!
//! This script processes icon sets and SVG files at build time,
//! converting them to DX Serializer formats for efficient runtime access.

use serde::Deserialize;
use std::collections::HashMap;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

use serializer::{DxDocument, DxLlmValue, DxSection, document_to_llm, document_to_machine};

// ============================================================================
// Data Structures for JSON Parsing
// ============================================================================

#[derive(Debug, Deserialize)]
struct JsonAuthor {
    name: String,
    url: Option<String>,
}

#[derive(Debug, Deserialize)]
struct JsonLicense {
    title: String,
    spdx: String,
    url: Option<String>,
}

#[derive(Debug, Deserialize)]
struct JsonIconSetInfo {
    name: String,
    total: u32,
    version: Option<String>,
    author: Option<JsonAuthor>,
    license: Option<JsonLicense>,
    height: Option<u32>,
    category: Option<String>,
    palette: Option<bool>,
}

#[derive(Debug, Deserialize)]
struct JsonIconData {
    body: String,
    #[serde(default)]
    width: Option<f64>,
    #[serde(default)]
    height: Option<f64>,
}

#[derive(Debug, Deserialize)]
struct JsonIconSet {
    prefix: String,
    info: JsonIconSetInfo,
    icons: HashMap<String, JsonIconData>,
}

// ============================================================================
// Registry Entry
// ============================================================================

#[derive(Debug, Clone)]
struct RegistryEntry {
    prefix: String,
    name: String,
    total: u32,
    version: Option<String>,
    category: Option<String>,
}

// ============================================================================
// Conversion Functions
// ============================================================================

/// Convert a JSON icon set to a DxDocument
fn iconset_to_document(
    prefix: &str,
    info: &JsonIconSetInfo,
    icons: &HashMap<String, JsonIconData>,
) -> DxDocument {
    let mut doc = DxDocument::new();

    // Context (metadata) with abbreviated keys
    doc.context.insert("px".to_string(), DxLlmValue::Str(prefix.to_string()));
    doc.context.insert("nm".to_string(), DxLlmValue::Str(info.name.clone()));
    doc.context.insert("t".to_string(), DxLlmValue::Num(info.total as f64));
    doc.context
        .insert("h".to_string(), DxLlmValue::Num(info.height.unwrap_or(24) as f64));

    if let Some(v) = &info.version {
        doc.context.insert("v".to_string(), DxLlmValue::Str(v.clone()));
    }
    if let Some(c) = &info.category {
        doc.context.insert("cat".to_string(), DxLlmValue::Str(c.clone()));
    }
    doc.context
        .insert("pal".to_string(), DxLlmValue::Bool(info.palette.unwrap_or(false)));

    // Author
    if let Some(author) = &info.author {
        doc.context.insert("auth".to_string(), DxLlmValue::Str(author.name.clone()));
        if let Some(url) = &author.url {
            doc.context.insert("auth_url".to_string(), DxLlmValue::Str(url.clone()));
        }
    }

    // License
    if let Some(license) = &info.license {
        doc.context.insert("lic".to_string(), DxLlmValue::Str(license.title.clone()));
        doc.context
            .insert("lic_spdx".to_string(), DxLlmValue::Str(license.spdx.clone()));
        if let Some(url) = &license.url {
            doc.context.insert("lic_url".to_string(), DxLlmValue::Str(url.clone()));
        }
    }

    // Icons as data section 'i'
    let mut icons_section = DxSection::new(vec![
        "id".to_string(),
        "b".to_string(),
        "w".to_string(),
        "h".to_string(),
    ]);

    // Sort icons by ID for consistent output
    let mut sorted_icons: Vec<_> = icons.iter().collect();
    sorted_icons.sort_by(|a, b| a.0.cmp(b.0));

    for (id, icon) in sorted_icons {
        let _ = icons_section.add_row(vec![
            DxLlmValue::Str(id.clone()),
            DxLlmValue::Str(icon.body.clone()),
            DxLlmValue::Num(icon.width.unwrap_or(0.0)),
            DxLlmValue::Num(icon.height.unwrap_or(0.0)),
        ]);
    }

    doc.sections.insert('i', icons_section);
    doc
}

/// Convert registry to DxDocument
fn registry_to_document(entries: &[RegistryEntry], total_icons: u32) -> DxDocument {
    let mut doc = DxDocument::new();

    // Context
    doc.context.insert("ts".to_string(), DxLlmValue::Num(entries.len() as f64));
    doc.context.insert("ti".to_string(), DxLlmValue::Num(total_icons as f64));

    // Sets as data section 's'
    let mut sets_section = DxSection::new(vec![
        "px".to_string(),
        "nm".to_string(),
        "t".to_string(),
        "v".to_string(),
        "cat".to_string(),
    ]);

    for entry in entries {
        let _ = sets_section.add_row(vec![
            DxLlmValue::Str(entry.prefix.clone()),
            DxLlmValue::Str(entry.name.clone()),
            DxLlmValue::Num(entry.total as f64),
            entry
                .version
                .as_ref()
                .map(|v| DxLlmValue::Str(v.clone()))
                .unwrap_or(DxLlmValue::Null),
            entry
                .category
                .as_ref()
                .map(|c| DxLlmValue::Str(c.clone()))
                .unwrap_or(DxLlmValue::Null),
        ]);
    }

    doc.sections.insert('s', sets_section);
    doc
}

/// Process a single JSON icon set file
fn process_json_iconset(
    path: &Path,
) -> Result<(String, JsonIconSetInfo, usize, String, Vec<u8>), String> {
    let content = fs::read_to_string(path)
        .map_err(|e| format!("Failed to read {}: {}", path.display(), e))?;

    let iconset: JsonIconSet = serde_json::from_str(&content)
        .map_err(|e| format!("Failed to parse {}: {}", path.display(), e))?;

    let doc = iconset_to_document(&iconset.prefix, &iconset.info, &iconset.icons);
    let llm_data = document_to_llm(&doc);
    let machine_data = document_to_machine(&doc).data;

    Ok((iconset.prefix, iconset.info, iconset.icons.len(), llm_data, machine_data))
}

/// Process SVG files from svgl directory
fn process_svgl_icons(svgl_dir: &Path) -> Result<(Vec<SvglIconEntry>, String, Vec<u8>), String> {
    let mut icons = Vec::new();

    for entry in WalkDir::new(svgl_dir)
        .into_iter()
        .filter_map(|e| e.ok())
        .filter(|e| e.path().extension().and_then(|s| s.to_str()) == Some("svg"))
    {
        let path = entry.path();
        let filename = path.file_stem().and_then(|s| s.to_str()).unwrap_or("unknown").to_string();

        match fs::read_to_string(path) {
            Ok(svg_content) => {
                // Extract viewBox and dimensions from SVG
                let (viewbox, width, height) = parse_svg_attributes(&svg_content);
                icons.push(SvglIconEntry {
                    id: filename.clone(),
                    filename,
                    svg_content,
                    viewbox,
                    width,
                    height,
                });
            }
            Err(e) => {
                eprintln!("cargo:warning=Failed to read SVG {}: {}", path.display(), e);
            }
        }
    }

    // Sort by ID for consistent output
    icons.sort_by(|a, b| a.id.cmp(&b.id));

    // Convert to DxDocument
    let doc = svgl_to_document(&icons);
    let llm_data = document_to_llm(&doc);
    let machine_data = document_to_machine(&doc).data;

    Ok((icons, llm_data, machine_data))
}

#[derive(Debug)]
struct SvglIconEntry {
    id: String,
    filename: String,
    svg_content: String,
    viewbox: Option<String>,
    width: Option<u32>,
    height: Option<u32>,
}

/// Parse SVG attributes from content
fn parse_svg_attributes(content: &str) -> (Option<String>, Option<u32>, Option<u32>) {
    use quick_xml::Reader;
    use quick_xml::events::Event;

    let mut reader = Reader::from_str(content);
    reader.config_mut().trim_text(true);

    let mut viewbox = None;
    let mut width = None;
    let mut height = None;

    let mut buf = Vec::new();
    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(ref e)) | Ok(Event::Empty(ref e)) if e.name().as_ref() == b"svg" => {
                for attr in e.attributes() {
                    if let Ok(attr) = attr {
                        match attr.key.as_ref() {
                            b"viewBox" => {
                                viewbox =
                                    Some(String::from_utf8_lossy(attr.value.as_ref()).to_string());
                            }
                            b"width" => {
                                let w_str = String::from_utf8_lossy(attr.value.as_ref());
                                width = w_str.trim_end_matches("px").parse::<u32>().ok();
                            }
                            b"height" => {
                                let h_str = String::from_utf8_lossy(attr.value.as_ref());
                                height = h_str.trim_end_matches("px").parse::<u32>().ok();
                            }
                            _ => {}
                        }
                    }
                }
                break;
            }
            Ok(Event::Eof) => break,
            Err(_) => break,
            _ => {}
        }
        buf.clear();
    }

    (viewbox, width, height)
}

/// Convert SVGL icons to DxDocument
fn svgl_to_document(icons: &[SvglIconEntry]) -> DxDocument {
    let mut doc = DxDocument::new();

    // Context
    doc.context.insert("t".to_string(), DxLlmValue::Num(icons.len() as f64));
    doc.context.insert("src".to_string(), DxLlmValue::Str("svgl".to_string()));

    // Icons as data section 'i'
    let mut icons_section = DxSection::new(vec![
        "id".to_string(),
        "fn".to_string(),
        "svg".to_string(),
        "vb".to_string(),
        "w".to_string(),
        "h".to_string(),
    ]);

    for icon in icons {
        let _ = icons_section.add_row(vec![
            DxLlmValue::Str(icon.id.clone()),
            DxLlmValue::Str(icon.filename.clone()),
            DxLlmValue::Str(icon.svg_content.clone()),
            icon.viewbox
                .as_ref()
                .map(|v| DxLlmValue::Str(v.clone()))
                .unwrap_or(DxLlmValue::Null),
            DxLlmValue::Num(icon.width.unwrap_or(0) as f64),
            DxLlmValue::Num(icon.height.unwrap_or(0) as f64),
        ]);
    }

    doc.sections.insert('i', icons_section);
    doc
}

// ============================================================================
// Main Build Function
// ============================================================================

fn main() {
    println!("cargo:rerun-if-changed=inspirations/icon-sets/json");
    println!("cargo:rerun-if-changed=inspirations/svgl/static/library");
    println!("cargo:rerun-if-changed=build.rs");

    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    let icons_dir = out_dir.join("icons");
    fs::create_dir_all(&icons_dir).expect("Failed to create icons directory");

    let mut registry_entries: Vec<RegistryEntry> = Vec::new();
    let mut total_icons: u32 = 0;
    let mut processed_sets: Vec<String> = Vec::new();
    let mut total_json_size: u64 = 0;
    let mut total_dx_size: u64 = 0;

    // Process JSON icon sets
    let json_dir = Path::new("inspirations/icon-sets/json");
    if json_dir.exists() {
        for entry in WalkDir::new(json_dir)
            .into_iter()
            .filter_map(|e| e.ok())
            .filter(|e| e.path().extension().and_then(|s| s.to_str()) == Some("json"))
        {
            let path = entry.path();
            let json_size = fs::metadata(path).map(|m| m.len()).unwrap_or(0);

            match process_json_iconset(path) {
                Ok((prefix, info, icon_count, llm_data, machine_data)) => {
                    // Write DX LLM format
                    let llm_path = icons_dir.join(format!("{}.dxs", prefix));
                    if let Err(e) = fs::write(&llm_path, &llm_data) {
                        eprintln!("cargo:warning=Failed to write {}: {}", llm_path.display(), e);
                        continue;
                    }

                    // Write DX Machine format
                    let machine_path = icons_dir.join(format!("{}.dxs.bin", prefix));
                    if let Err(e) = fs::write(&machine_path, &machine_data) {
                        eprintln!(
                            "cargo:warning=Failed to write {}: {}",
                            machine_path.display(),
                            e
                        );
                        continue;
                    }

                    // Track statistics
                    let dx_size = machine_data.len() as u64;
                    total_json_size += json_size;
                    total_dx_size += dx_size;

                    // Add to registry
                    registry_entries.push(RegistryEntry {
                        prefix: prefix.clone(),
                        name: info.name.clone(),
                        total: icon_count as u32,
                        version: info.version.clone(),
                        category: info.category.clone(),
                    });

                    total_icons += icon_count as u32;
                    processed_sets.push(prefix.clone());

                    // Print stats for this set
                    let ratio = if json_size > 0 {
                        (1.0 - (dx_size as f64 / json_size as f64)) * 100.0
                    } else {
                        0.0
                    };
                    println!(
                        "cargo:warning=dx-icon: {} - {} icons, {:.1}% smaller ({} -> {} bytes)",
                        prefix, icon_count, ratio, json_size, dx_size
                    );
                }
                Err(e) => {
                    eprintln!("cargo:warning=dx-icon: Failed to process {}: {}", path.display(), e);
                }
            }
        }
    }

    // Process SVGL icons
    let svgl_dir = Path::new("inspirations/svgl/static/library");
    let mut svgl_count = 0;
    if svgl_dir.exists() {
        match process_svgl_icons(svgl_dir) {
            Ok((icons, llm_data, machine_data)) => {
                svgl_count = icons.len();

                // Write SVGL DX files
                let llm_path = icons_dir.join("svgl.dxs");
                let machine_path = icons_dir.join("svgl.dxs.bin");

                if let Err(e) = fs::write(&llm_path, &llm_data) {
                    eprintln!("cargo:warning=Failed to write svgl.dxs: {}", e);
                }
                if let Err(e) = fs::write(&machine_path, &machine_data) {
                    eprintln!("cargo:warning=Failed to write svgl.dxs.bin: {}", e);
                }

                println!("cargo:warning=dx-icon: svgl - {} SVG icons processed", svgl_count);
            }
            Err(e) => {
                eprintln!("cargo:warning=dx-icon: Failed to process SVGL icons: {}", e);
            }
        }
    }

    // Sort registry entries by prefix
    registry_entries.sort_by(|a, b| a.prefix.cmp(&b.prefix));

    // Write registry
    let registry_doc = registry_to_document(&registry_entries, total_icons);
    let registry_llm = document_to_llm(&registry_doc);
    let registry_machine = document_to_machine(&registry_doc).data;

    fs::write(icons_dir.join("registry.dxs"), &registry_llm).expect("Failed to write registry.dxs");
    fs::write(icons_dir.join("registry.dxs.bin"), &registry_machine)
        .expect("Failed to write registry.dxs.bin");

    // Generate embedded loader code
    generate_loader_code(&icons_dir, &processed_sets, svgl_count > 0);

    // Print summary
    let overall_ratio = if total_json_size > 0 {
        (1.0 - (total_dx_size as f64 / total_json_size as f64)) * 100.0
    } else {
        0.0
    };
    println!(
        "cargo:warning=dx-icon: Total: {} sets, {} icons, {:.1}% size reduction",
        registry_entries.len(),
        total_icons,
        overall_ratio
    );
    if svgl_count > 0 {
        println!("cargo:warning=dx-icon: SVGL: {} brand icons", svgl_count);
    }
}

/// Generate the embedded loader code
fn generate_loader_code(icons_dir: &Path, prefixes: &[String], has_svgl: bool) {
    let generated_dir = icons_dir.join("generated");
    fs::create_dir_all(&generated_dir).expect("Failed to create generated directory");

    let mut loader_code = String::new();

    // Header - use regular comments since this is included
    loader_code.push_str("// Auto-generated icon loader code.\n");
    loader_code.push_str("// DO NOT EDIT - Generated by build.rs\n\n");

    // Registry loader
    loader_code.push_str("/// Load the embedded registry binary\n");
    loader_code.push_str("#[allow(dead_code)]\n");
    loader_code.push_str("pub fn load_registry_bytes() -> &'static [u8] {\n");
    loader_code
        .push_str("    include_bytes!(concat!(env!(\"OUT_DIR\"), \"/icons/registry.dxs.bin\"))\n");
    loader_code.push_str("}\n\n");

    // Icon set loader function
    loader_code.push_str("/// Load an icon set by prefix\n");
    loader_code.push_str("#[allow(dead_code)]\n");
    loader_code.push_str("pub fn load_iconset_bytes(prefix: &str) -> Option<&'static [u8]> {\n");
    loader_code.push_str("    match prefix {\n");

    for prefix in prefixes {
        loader_code.push_str(&format!(
            "        \"{}\" => Some(include_bytes!(concat!(env!(\"OUT_DIR\"), \"/icons/{}.dxs.bin\"))),\n",
            prefix, prefix
        ));
    }

    loader_code.push_str("        _ => None,\n");
    loader_code.push_str("    }\n");
    loader_code.push_str("}\n\n");

    // SVGL loader
    if has_svgl {
        loader_code.push_str("/// Load the embedded SVGL binary\n");
        loader_code.push_str("#[allow(dead_code)]\n");
        loader_code.push_str("pub fn load_svgl_bytes() -> &'static [u8] {\n");
        loader_code
            .push_str("    include_bytes!(concat!(env!(\"OUT_DIR\"), \"/icons/svgl.dxs.bin\"))\n");
        loader_code.push_str("}\n\n");
    } else {
        loader_code.push_str("/// Load the embedded SVGL binary (empty if not available)\n");
        loader_code.push_str("#[allow(dead_code)]\n");
        loader_code.push_str("pub fn load_svgl_bytes() -> &'static [u8] {\n");
        loader_code.push_str("    &[]\n");
        loader_code.push_str("}\n\n");
    }

    // List all available prefixes
    loader_code.push_str("/// Get all available icon set prefixes\n");
    loader_code.push_str("#[allow(dead_code)]\n");
    loader_code.push_str("pub fn available_prefixes() -> &'static [&'static str] {\n");
    loader_code.push_str("    &[\n");
    for prefix in prefixes {
        loader_code.push_str(&format!("        \"{}\",\n", prefix));
    }
    loader_code.push_str("    ]\n");
    loader_code.push_str("}\n");

    // Write the loader code
    let loader_path = generated_dir.join("loader.rs");
    fs::write(&loader_path, &loader_code).expect("Failed to write loader.rs");
}
