//! Build script for dx-style
//!
//! This script compiles style configuration from TOML files into DX Machine format
//! for fast runtime loading.

use serde::Deserialize;
use std::collections::HashMap;
use std::fs;
use std::path::Path;

#[derive(Deserialize, Debug, Clone)]
struct GeneratorConfig {
    multiplier: f32,
    unit: String,
}

#[derive(Deserialize, Debug)]
struct StaticConfig {
    #[serde(rename = "static")]
    static_styles: HashMap<String, String>,
}

#[derive(Deserialize, Debug)]
struct DynamicConfig {
    dynamic: HashMap<String, HashMap<String, String>>,
}

#[derive(Deserialize, Debug)]
struct GeneratorsConfig {
    generators: HashMap<String, GeneratorConfig>,
}

#[derive(Deserialize, Debug)]
struct ScreensConfig {
    screens: HashMap<String, String>,
}

#[derive(Deserialize, Debug)]
struct StatesConfig {
    states: HashMap<String, String>,
}

#[derive(Deserialize, Debug)]
struct ContainerQueriesConfig {
    container_queries: HashMap<String, String>,
}

#[derive(Deserialize, Debug)]
struct ColorsConfig {
    colors: HashMap<String, String>,
}

#[derive(Deserialize, Debug)]
struct AnimationGeneratorsConfig {
    animation_generators: HashMap<String, String>,
}

#[derive(Deserialize, Debug)]
struct PropertyMetaConfig {
    syntax: String,
    #[serde(default)]
    inherits: Option<bool>,
    #[serde(default, rename = "initial")]
    initial_value: Option<String>,
}

#[derive(Deserialize, Debug)]
struct PropertiesConfig {
    properties: HashMap<String, PropertyMetaConfig>,
}

fn read_theme_tokens(path: &Path) -> Vec<(String, Vec<(String, String)>)> {
    if !path.exists() {
        return Vec::new();
    }
    let content = match fs::read_to_string(path) {
        Ok(data) => data,
        Err(_) => return Vec::new(),
    };

    let mut themes: Vec<(String, Vec<(String, String)>)> = Vec::new();
    let mut current_theme: Option<usize> = None;

    for raw_line in content.lines() {
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }

        if line.starts_with('[') && line.ends_with(']') {
            let inner = line[1..line.len() - 1].trim();
            let name = if inner.starts_with('"') && inner.ends_with('"') && inner.len() >= 2 {
                inner[1..inner.len() - 1].to_string()
            } else {
                inner.to_string()
            };
            themes.push((name, Vec::new()));
            current_theme = Some(themes.len() - 1);
            continue;
        }

        let Some(theme_index) = current_theme else {
            continue;
        };

        let Some(eq_pos) = line.find('=') else {
            continue;
        };

        let key = line[..eq_pos].trim().trim_matches('"').to_string();
        let mut value_part = line[eq_pos + 1..].trim();
        if value_part.is_empty() {
            continue;
        }

        if value_part.starts_with('"') && value_part.ends_with('"') && value_part.len() >= 2 {
            value_part = &value_part[1..value_part.len() - 1];
        }

        themes[theme_index].1.push((key, value_part.to_string()));
    }

    themes
}

fn read_toml_file<T: for<'de> Deserialize<'de>>(path: &Path) -> Option<T> {
    if path.exists() {
        let content = fs::read_to_string(path).ok()?;
        toml::from_str(&content).ok()
    } else {
        None
    }
}

fn main() {
    let style_dir_str = (|| {
        if let Ok(content) = std::fs::read_to_string(".dx/config.toml") {
            if let Ok(value) = content.parse::<toml::Value>() {
                if let Some(path_val) = value.get("paths").and_then(|p| p.get("style_dir")) {
                    if let Some(s) = path_val.as_str() {
                        if !s.trim().is_empty() {
                            return s.replace('\\', "/");
                        }
                    }
                }
            }
        }
        ".dx/style".to_string()
    })();
    let style_dir = Path::new(&style_dir_str);

    println!("cargo:rerun-if-changed={}", style_dir.display());

    // Read all configuration files
    let static_styles = read_toml_file::<StaticConfig>(&style_dir.join("static.toml"))
        .map(|c| c.static_styles)
        .unwrap_or_default();
    let dynamic = read_toml_file::<DynamicConfig>(&style_dir.join("dynamic.toml"))
        .map(|c| c.dynamic)
        .unwrap_or_default();
    let generators = read_toml_file::<GeneratorsConfig>(&style_dir.join("generators.toml"))
        .map(|c| c.generators)
        .unwrap_or_default();
    let screens = read_toml_file::<ScreensConfig>(&style_dir.join("screens.toml"))
        .map(|c| c.screens)
        .unwrap_or_default();
    let states = read_toml_file::<StatesConfig>(&style_dir.join("states.toml"))
        .map(|c| c.states)
        .unwrap_or_default();
    let container_queries =
        read_toml_file::<ContainerQueriesConfig>(&style_dir.join("container_queries.toml"))
            .map(|c| c.container_queries)
            .unwrap_or_default();
    let colors = read_toml_file::<ColorsConfig>(&style_dir.join("colors.toml"))
        .map(|c| c.colors)
        .unwrap_or_default();
    let animation_generators =
        read_toml_file::<AnimationGeneratorsConfig>(&style_dir.join("animation_generators.toml"))
            .map(|c| c.animation_generators)
            .unwrap_or_default();
    let properties = read_toml_file::<PropertiesConfig>(&style_dir.join("property.toml"))
        .map(|c| c.properties)
        .unwrap_or_default();
    let themes = read_theme_tokens(&style_dir.join("themes.toml"));
    let base_css = fs::read_to_string(style_dir.join("base.css")).unwrap_or_default();
    let property_css = fs::read_to_string(style_dir.join("property.css")).unwrap_or_default();

    // Build DX Document using the LLM format
    use serializer::{document_to_machine, DxDocument, DxLlmValue};

    let mut doc = DxDocument::new();

    // Static styles: s:name -> css
    for (name, css) in &static_styles {
        doc.context
            .insert(format!("s:{}", name), DxLlmValue::Str(css.clone()));
    }

    // Dynamic styles: d:key|property|suffix -> value
    for (key, values) in &dynamic {
        let parts: Vec<&str> = key.split('|').collect();
        if parts.len() != 2 {
            println!(
                "cargo:warning=Invalid dynamic key format in dynamic.toml: '{}'. Skipping.",
                key
            );
            continue;
        }
        let key_name = parts[0];
        let property = parts[1];

        for (suffix, value) in values {
            doc.context.insert(
                format!("d:{}|{}|{}", key_name, property, suffix),
                DxLlmValue::Str(value.clone()),
            );
        }
    }

    // Generators: g:prefix|property|m -> multiplier, g:prefix|property|u -> unit
    for (key, config) in &generators {
        let parts: Vec<&str> = key.split('|').collect();
        if parts.len() != 2 {
            println!(
                "cargo:warning=Invalid generator key format in generators.toml: '{}'. Skipping.",
                key
            );
            continue;
        }
        let prefix = parts[0];
        let property = parts[1];

        doc.context.insert(
            format!("g:{}|{}|m", prefix, property),
            DxLlmValue::Num(config.multiplier as f64),
        );
        doc.context.insert(
            format!("g:{}|{}|u", prefix, property),
            DxLlmValue::Str(config.unit.clone()),
        );
    }

    // Screens: sc:name -> value
    for (name, value) in &screens {
        doc.context
            .insert(format!("sc:{}", name), DxLlmValue::Str(value.clone()));
    }

    // States: st:name -> value
    for (name, value) in &states {
        doc.context
            .insert(format!("st:{}", name), DxLlmValue::Str(value.clone()));
    }

    // Container queries: cq:name -> value
    for (name, value) in &container_queries {
        doc.context
            .insert(format!("cq:{}", name), DxLlmValue::Str(value.clone()));
    }

    // Colors: c:name -> value
    for (name, value) in &colors {
        doc.context
            .insert(format!("c:{}", name), DxLlmValue::Str(value.clone()));
    }

    // Animation generators: ag:name -> template
    for (name, template) in &animation_generators {
        doc.context
            .insert(format!("ag:{}", name), DxLlmValue::Str(template.clone()));
    }

    // Properties: p:name|syntax -> syntax, p:name|inherits -> bool, p:name|initial -> value
    for (name, meta) in &properties {
        doc.context.insert(
            format!("p:{}|syntax", name),
            DxLlmValue::Str(meta.syntax.clone()),
        );
        doc.context.insert(
            format!("p:{}|inherits", name),
            DxLlmValue::Bool(meta.inherits.unwrap_or(false)),
        );
        if let Some(ref initial) = meta.initial_value {
            doc.context.insert(
                format!("p:{}|initial", name),
                DxLlmValue::Str(initial.clone()),
            );
        }
    }

    // Themes: t:theme_name|token_name -> token_value
    for (theme_name, tokens) in &themes {
        for (token_name, token_value) in tokens {
            doc.context.insert(
                format!("t:{}|{}", theme_name, token_name),
                DxLlmValue::Str(token_value.clone()),
            );
        }
    }

    // Base CSS and property CSS
    if !base_css.is_empty() {
        doc.context
            .insert("base_css".to_string(), DxLlmValue::Str(base_css));
    }
    if !property_css.is_empty() {
        doc.context
            .insert("property_css".to_string(), DxLlmValue::Str(property_css));
    }

    // Serialize to DX Machine format
    let machine = document_to_machine(&doc);
    let buf = machine.data;

    // Write to .dxm file
    let styles_dxm_path = style_dir.join("style.dxm");
    fs::create_dir_all(styles_dxm_path.parent().unwrap()).expect("Failed to create .dx directory");

    let needs_write = match fs::read(&styles_dxm_path) {
        Ok(existing) => existing.as_slice() != buf.as_slice(),
        Err(_) => true,
    };

    if needs_write {
        match fs::write(&styles_dxm_path, &buf) {
            Ok(_) => {}
            Err(e) => {
                if let Some(code) = e.raw_os_error() {
                    if code == 1224 {
                        let tmp = styles_dxm_path.with_extension("dxm.new");
                        if fs::write(&tmp, &buf).is_ok() {
                            let _ = fs::rename(&tmp, &styles_dxm_path);
                        }
                    } else {
                        panic!("Failed to write style.dxm: {:?}", e);
                    }
                } else {
                    panic!("Failed to write style.dxm: {:?}", e);
                }
            }
        }
    }

    println!(
        "cargo:rustc-env=DX_STYLE_DXM={}",
        style_dir.join("style.dxm").to_string_lossy()
    );
}
