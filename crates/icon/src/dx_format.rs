//! DX Serializer integration for icon data.
//!
//! This module demonstrates the standard pattern for integrating DX Serializer
//! into DX crates, providing conversion functions between domain types and
//! DX LLM/Machine formats.
//!
//! ## Key Abbreviations
//! - `px` = prefix
//! - `nm` = name
//! - `t` = total
//! - `v` = version
//! - `h` = height
//! - `cat` = category
//! - `pal` = palette
//! - `b` = body (SVG path)
//! - `w` = width

use serializer::{
    document_to_llm, document_to_machine, llm_to_document, machine_to_document,
    DxDocument, DxLlmValue, DxSection,
};

use crate::error::{IconError, Result};
use crate::model::{Author, Icon, IconRegistry, IconSet, IconSetInfo, License, RegistryEntry};

// ============================================================================
// IconSet Conversion
// ============================================================================

/// Convert an IconSet to a DxDocument.
///
/// Uses abbreviated keys for token efficiency:
/// - Context: px, nm, t, v, h, cat, pal, auth, lic
/// - Icons section: id, b, w, h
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

    // Author as nested values
    if let Some(author) = &iconset.info.author {
        doc.context.insert("auth".to_string(), DxLlmValue::Str(author.name.clone()));
        if let Some(url) = &author.url {
            doc.context.insert("auth_url".to_string(), DxLlmValue::Str(url.clone()));
        }
    }

    // License as nested values
    if let Some(license) = &iconset.info.license {
        doc.context.insert("lic".to_string(), DxLlmValue::Str(license.title.clone()));
        doc.context.insert("lic_spdx".to_string(), DxLlmValue::Str(license.spdx.clone()));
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

    for icon in &iconset.icons {
        let _ = icons_section.add_row(vec![
            DxLlmValue::Str(icon.id.clone()),
            DxLlmValue::Str(icon.body.clone()),
            DxLlmValue::Num(icon.width.unwrap_or(0) as f64),
            DxLlmValue::Num(icon.height.unwrap_or(0) as f64),
        ]);
    }

    doc.sections.insert('i', icons_section);
    doc
}


/// Resolve a DxLlmValue, dereferencing if it's a Ref type.
fn resolve_value<'a>(value: &'a DxLlmValue, refs: &'a std::collections::HashMap<String, String>) -> Option<&'a str> {
    match value {
        DxLlmValue::Str(s) => Some(s.as_str()),
        DxLlmValue::Ref(key) => refs.get(key).map(|s| s.as_str()),
        _ => None,
    }
}

/// Convert a DxDocument back to an IconSet.
pub fn document_to_iconset(doc: &DxDocument) -> Result<IconSet> {
    // Parse prefix
    let prefix = doc
        .context
        .get("px")
        .and_then(|v| v.as_str())
        .ok_or(IconError::MissingField("prefix"))?
        .to_string();

    // Parse name
    let name = doc
        .context
        .get("nm")
        .and_then(|v| v.as_str())
        .ok_or(IconError::MissingField("name"))?
        .to_string();

    // Parse total
    let total = doc
        .context
        .get("t")
        .and_then(|v| v.as_num())
        .map(|n| n as u32)
        .unwrap_or(0);

    // Parse height
    let height = doc
        .context
        .get("h")
        .and_then(|v| v.as_num())
        .map(|n| n as u32)
        .unwrap_or(16);

    // Parse optional fields
    let version = doc.context.get("v").and_then(|v| v.as_str()).map(String::from);
    let category = doc.context.get("cat").and_then(|v| v.as_str()).map(String::from);
    let palette = doc.context.get("pal").and_then(|v| v.as_bool()).unwrap_or(false);

    // Parse author
    let author = doc.context.get("auth").and_then(|v| v.as_str()).map(|name| Author {
        name: name.to_string(),
        url: doc.context.get("auth_url").and_then(|v| v.as_str()).map(String::from),
    });

    // Parse license
    let license = doc.context.get("lic").and_then(|v| v.as_str()).map(|title| License {
        title: title.to_string(),
        spdx: doc
            .context
            .get("lic_spdx")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string(),
        url: doc.context.get("lic_url").and_then(|v| v.as_str()).map(String::from),
    });

    // Parse icons from section 'i'
    let mut icons = Vec::new();
    if let Some(section) = doc.sections.get(&'i') {
        for row in &section.rows {
            if row.len() >= 4 {
                let id = row[0].as_str().unwrap_or("").to_string();
                // Resolve body - it may be a reference (^A) to a value in refs
                let body = resolve_value(&row[1], &doc.refs)
                    .unwrap_or("")
                    .to_string();
                let w = row[2].as_num().map(|n| n as u32).filter(|&n| n > 0);
                let h = row[3].as_num().map(|n| n as u32).filter(|&n| n > 0);

                icons.push(Icon {
                    id,
                    body,
                    width: w,
                    height: h,
                });
            }
        }
    }

    let info = IconSetInfo {
        name,
        total,
        version,
        author,
        license,
        height,
        category,
        palette,
    };

    Ok(IconSet { prefix, info, icons })
}

/// Serialize an IconSet to DX LLM format (text).
pub fn iconset_to_llm(iconset: &IconSet) -> String {
    let doc = iconset_to_document(iconset);
    document_to_llm(&doc)
}

/// Serialize an IconSet to DX Machine format (binary).
pub fn iconset_to_machine(iconset: &IconSet) -> Vec<u8> {
    let doc = iconset_to_document(iconset);
    document_to_machine(&doc).data
}

/// Parse an IconSet from DX LLM format.
pub fn llm_to_iconset(input: &str) -> Result<IconSet> {
    let doc = llm_to_document(input).map_err(|e| IconError::DxError(e.to_string()))?;
    document_to_iconset(&doc)
}

/// Parse an IconSet from DX Machine format.
pub fn machine_to_iconset(input: &[u8]) -> Result<IconSet> {
    let machine = serializer::MachineFormat { data: input.to_vec() };
    let doc = machine_to_document(&machine).map_err(|e| IconError::DxError(e.to_string()))?;
    document_to_iconset(&doc)
}

// ============================================================================
// Registry Conversion
// ============================================================================

/// Convert an IconRegistry to a DxDocument.
pub fn registry_to_document(registry: &IconRegistry) -> DxDocument {
    let mut doc = DxDocument::new();

    // Context
    doc.context.insert("ts".to_string(), DxLlmValue::Num(registry.total_sets as f64));
    doc.context.insert("ti".to_string(), DxLlmValue::Num(registry.total_icons as f64));

    // Sets as data section 's'
    let mut sets_section = DxSection::new(vec![
        "px".to_string(),
        "nm".to_string(),
        "t".to_string(),
        "v".to_string(),
        "cat".to_string(),
    ]);

    for entry in &registry.sets {
        let _ = sets_section.add_row(vec![
            DxLlmValue::Str(entry.prefix.clone()),
            DxLlmValue::Str(entry.name.clone()),
            DxLlmValue::Num(entry.total as f64),
            entry.version.as_ref().map(|v| DxLlmValue::Str(v.clone())).unwrap_or(DxLlmValue::Null),
            entry.category.as_ref().map(|c| DxLlmValue::Str(c.clone())).unwrap_or(DxLlmValue::Null),
        ]);
    }

    doc.sections.insert('s', sets_section);
    doc
}

/// Convert a DxDocument back to an IconRegistry.
pub fn document_to_registry(doc: &DxDocument) -> Result<IconRegistry> {
    let total_sets = doc
        .context
        .get("ts")
        .and_then(|v| v.as_num())
        .map(|n| n as u32)
        .unwrap_or(0);

    let total_icons = doc
        .context
        .get("ti")
        .and_then(|v| v.as_num())
        .map(|n| n as u32)
        .unwrap_or(0);

    let mut sets = Vec::new();
    if let Some(section) = doc.sections.get(&'s') {
        for row in &section.rows {
            if row.len() >= 5 {
                let prefix = row[0].as_str().unwrap_or("").to_string();
                let name = row[1].as_str().unwrap_or("").to_string();
                let total = row[2].as_num().map(|n| n as u32).unwrap_or(0);
                let version = row[3].as_str().map(String::from);
                let category = row[4].as_str().map(String::from);

                sets.push(RegistryEntry {
                    prefix,
                    name,
                    total,
                    version,
                    category,
                });
            }
        }
    }

    Ok(IconRegistry {
        sets,
        total_icons,
        total_sets,
    })
}

/// Serialize an IconRegistry to DX LLM format.
pub fn registry_to_llm(registry: &IconRegistry) -> String {
    let doc = registry_to_document(registry);
    document_to_llm(&doc)
}

/// Serialize an IconRegistry to DX Machine format.
pub fn registry_to_machine(registry: &IconRegistry) -> Vec<u8> {
    let doc = registry_to_document(registry);
    document_to_machine(&doc).data
}

/// Parse an IconRegistry from DX LLM format.
pub fn llm_to_registry(input: &str) -> Result<IconRegistry> {
    let doc = llm_to_document(input).map_err(|e| IconError::DxError(e.to_string()))?;
    document_to_registry(&doc)
}

/// Parse an IconRegistry from DX Machine format.
pub fn machine_to_registry(input: &[u8]) -> Result<IconRegistry> {
    let machine = serializer::MachineFormat { data: input.to_vec() };
    let doc = machine_to_document(&machine).map_err(|e| IconError::DxError(e.to_string()))?;
    document_to_registry(&doc)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_iconset() -> IconSet {
        IconSet {
            prefix: "test".to_string(),
            info: IconSetInfo {
                name: "Test Icons".to_string(),
                total: 2,
                version: Some("1.0.0".to_string()),
                author: Some(Author {
                    name: "Test Author".to_string(),
                    url: Some("https://example.com".to_string()),
                }),
                license: Some(License {
                    title: "MIT License".to_string(),
                    spdx: "MIT".to_string(),
                    url: Some("https://opensource.org/licenses/MIT".to_string()),
                }),
                height: 24,
                category: Some("UI".to_string()),
                palette: false,
            },
            icons: vec![
                Icon {
                    id: "home".to_string(),
                    body: "<path d=\"M10 20v-6h4v6h5v-8h3L12 3 2 12h3v8z\"/>".to_string(),
                    width: None,
                    height: None,
                },
                Icon {
                    id: "settings".to_string(),
                    body: "<circle cx=\"12\" cy=\"12\" r=\"3\"/>".to_string(),
                    width: Some(24),
                    height: Some(24),
                },
            ],
        }
    }

    #[test]
    fn test_iconset_to_document() {
        let iconset = sample_iconset();
        let doc = iconset_to_document(&iconset);

        assert_eq!(doc.context.get("px").and_then(|v| v.as_str()), Some("test"));
        assert_eq!(doc.context.get("nm").and_then(|v| v.as_str()), Some("Test Icons"));
        assert_eq!(doc.context.get("t").and_then(|v| v.as_num()), Some(2.0));
        assert_eq!(doc.context.get("h").and_then(|v| v.as_num()), Some(24.0));
        assert!(doc.sections.contains_key(&'i'));
        assert_eq!(doc.sections.get(&'i').unwrap().row_count(), 2);
    }

    #[test]
    fn test_iconset_roundtrip_via_document() {
        let original = sample_iconset();
        let doc = iconset_to_document(&original);
        let parsed = document_to_iconset(&doc).unwrap();

        assert_eq!(original.prefix, parsed.prefix);
        assert_eq!(original.info.name, parsed.info.name);
        assert_eq!(original.info.total, parsed.info.total);
        assert_eq!(original.icons.len(), parsed.icons.len());
        assert_eq!(original.icons[0].id, parsed.icons[0].id);
        assert_eq!(original.icons[0].body, parsed.icons[0].body);
    }

    #[test]
    fn test_iconset_llm_roundtrip() {
        let original = sample_iconset();
        let llm = iconset_to_llm(&original);
        let parsed = llm_to_iconset(&llm).unwrap();

        assert_eq!(original.prefix, parsed.prefix);
        assert_eq!(original.info.name, parsed.info.name);
        assert_eq!(original.icons.len(), parsed.icons.len());
    }

    #[test]
    fn test_iconset_machine_roundtrip() {
        let original = sample_iconset();
        let machine = iconset_to_machine(&original);
        let parsed = machine_to_iconset(&machine).unwrap();

        assert_eq!(original.prefix, parsed.prefix);
        assert_eq!(original.info.name, parsed.info.name);
        assert_eq!(original.icons.len(), parsed.icons.len());
    }

    #[test]
    fn test_registry_roundtrip() {
        let original = IconRegistry {
            sets: vec![
                RegistryEntry {
                    prefix: "ant-design".to_string(),
                    name: "Ant Design Icons".to_string(),
                    total: 830,
                    version: Some("4.4.2".to_string()),
                    category: Some("UI".to_string()),
                },
                RegistryEntry {
                    prefix: "heroicons".to_string(),
                    name: "Heroicons".to_string(),
                    total: 292,
                    version: Some("2.0.0".to_string()),
                    category: None,
                },
            ],
            total_icons: 1122,
            total_sets: 2,
        };

        let llm = registry_to_llm(&original);
        let parsed = llm_to_registry(&llm).unwrap();

        assert_eq!(original.total_sets, parsed.total_sets);
        assert_eq!(original.total_icons, parsed.total_icons);
        assert_eq!(original.sets.len(), parsed.sets.len());
        assert_eq!(original.sets[0].prefix, parsed.sets[0].prefix);
    }

    #[test]
    fn test_llm_output_uses_abbreviated_keys() {
        let iconset = sample_iconset();
        let llm = iconset_to_llm(&iconset);

        // Check that abbreviated keys are used
        assert!(llm.contains("px"), "Should contain 'px' for prefix");
        assert!(llm.contains("nm"), "Should contain 'nm' for name");
        assert!(!llm.contains("prefix|"), "Should not contain full 'prefix' key");
    }
}
