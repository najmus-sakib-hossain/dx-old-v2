# Design Document: dx-style Advanced Features

## Overview

This design document describes the architecture and implementation approach for adding advanced features to dx-style, transforming it from a basic utility CSS generator into a comprehensive styling solution. The key additions are:

1. **Native CSS Property Support** - Use any CSS property as a class without brackets
2. **Remote Style Imports** - `@username:stylename` syntax for sharing styles
3. **Intelligent Grouping Optimization** - Project-wide analysis for optimal groupings
4. **Programmatic Animations** - Framer-motion-like animations via class syntax
5. **Dynamic Theme Generation** - Generate shadcn-ui themes from color/image
6. **TOML to DX Serializer Migration** - Convert existing configs to DX ecosystem format

All new features will use DX Serializer format (`.dxs` source files, `.human`/`.machine` in `.dx/serializer/`) and dx-markdown for documentation, eliminating the `toml` crate dependency.

## Architecture

```mermaid
graph TB
    subgraph Input
        HTML[HTML/JSX/TSX/Vue Files]
        Config[.dxs Config Files]
        Remote[@username:style Imports]
    end
    
    subgraph Core Engine
        Parser[Class Parser]
        Registry[CSS Property Registry]
        ArbitraryParser[Arbitrary Value Parser]
        AnimEngine[Animation Engine]
        ThemeGen[Theme Generator]
    end

    subgraph Optimization
        GroupOpt[Grouping Optimizer]
        SizeCalc[Size Calculator]
    end
    
    subgraph Output
        CSS[Generated CSS]
        BinaryDawn[Binary Dawn Format]
        Manifest[manifest.json]
    end
    
    HTML --> Parser
    Config --> Registry
    Remote --> RemoteImporter[Remote Importer]
    RemoteImporter --> Registry
    
    Parser --> Registry
    Parser --> ArbitraryParser
    Parser --> AnimEngine
    
    Registry --> CSS
    ArbitraryParser --> CSS
    AnimEngine --> CSS
    ThemeGen --> CSS
    
    CSS --> GroupOpt
    GroupOpt --> SizeCalc
    SizeCalc --> BinaryDawn
    
    Config --> Manifest
    BinaryDawn --> Manifest
```

## Components and Interfaces

### 1. CSS Property Registry

The CSS Property Registry is a comprehensive database of all CSS properties loaded from DX Serializer format.

```rust
/// CSS Property Registry - loaded from .dx/style/css-properties.dxs
pub struct CssPropertyRegistry {
    /// Map of property name to property definition
    properties: AHashMap<String, CssPropertyDef>,
    /// Map of shorthand property to expanded properties
    shorthands: AHashMap<String, Vec<String>>,
    /// Categories for organization (layout, typography, color, etc.)
    categories: AHashMap<String, Vec<String>>,
}

pub struct CssPropertyDef {
    /// Property name (e.g., "display", "flex-direction")
    name: String,
    /// Valid values (e.g., ["flex", "block", "grid", "none"])
    values: Vec<String>,
    /// Whether property accepts numeric values with units
    accepts_numeric: bool,
    /// Valid units if accepts_numeric (e.g., ["px", "rem", "em", "%"])
    valid_units: Vec<String>,
    /// Browser support info
    browser_support: BrowserSupport,
    /// Category (layout, typography, color, animation, etc.)
    category: String,
}

impl CssPropertyRegistry {
    /// Load registry from DX Serializer Machine format
    pub fn load() -> Result<Self, RegistryError> {
        let machine_path = ".dx/serializer/css-properties.machine";
        let bytes = std::fs::read(machine_path)?;
        Self::from_machine_format(&bytes)
    }
    
    /// Check if a class name matches a CSS property-value pattern
    pub fn matches_property(&self, class: &str) -> Option<CssMatch> {
        // Try "property-value" pattern (e.g., "display-flex")
        if let Some((prop, val)) = class.split_once('-') {
            if let Some(def) = self.properties.get(prop) {
                if def.values.contains(&val.to_string()) {
                    return Some(CssMatch::PropertyValue(prop.into(), val.into()));
                }
                // Check numeric with unit (e.g., "width-100px")
                if def.accepts_numeric {
                    if let Some(css) = self.parse_numeric_value(val, &def.valid_units) {
                        return Some(CssMatch::PropertyNumeric(prop.into(), css));
                    }
                }
            }
        }
        None
    }
    
    /// Generate CSS for a matched property
    pub fn generate_css(&self, match_: &CssMatch) -> String {
        match match_ {
            CssMatch::PropertyValue(prop, val) => format!("{}: {}", prop, val),
            CssMatch::PropertyNumeric(prop, val) => format!("{}: {}", prop, val),
        }
    }
}
```

### 2. Remote Importer

The Remote Importer fetches and caches styles from remote sources.

```rust
/// Remote style importer with caching
pub struct RemoteImporter {
    /// Cache directory (.dx/style/cache/)
    cache_dir: PathBuf,
    /// HTTP client for fetching
    client: reqwest::Client,
    /// Rate limiter
    rate_limiter: RateLimiter,
}

/// Remote style reference parsed from class name
pub enum RemoteRef {
    /// @username:stylename[@version]
    DxRegistry { username: String, stylename: String, version: Option<String> },
    /// @github:owner/repo:path[@ref]
    GitHub { owner: String, repo: String, path: String, git_ref: Option<String> },
}

impl RemoteImporter {
    /// Parse a remote reference from class name
    pub fn parse_ref(class: &str) -> Option<RemoteRef> {
        if !class.starts_with('@') {
            return None;
        }
        let rest = &class[1..];
        
        if let Some(gh) = rest.strip_prefix("github:") {
            // Parse @github:owner/repo:path[@ref]
            Self::parse_github_ref(gh)
        } else {
            // Parse @username:stylename[@version]
            Self::parse_dx_registry_ref(rest)
        }
    }
    
    /// Fetch a remote style, using cache if available
    pub async fn fetch(&self, ref_: &RemoteRef) -> Result<StyleDefinition, ImportError> {
        let cache_key = self.cache_key(ref_);
        let cache_path = self.cache_dir.join(&cache_key).with_extension("dxs");
        
        // Try cache first
        if cache_path.exists() {
            if let Ok(cached) = self.load_cached(&cache_path) {
                return Ok(cached);
            }
        }
        
        // Fetch from remote
        let url = self.build_url(ref_)?;
        self.rate_limiter.wait().await;
        
        let response = self.client.get(&url).send().await?;
        let content = response.text().await?;
        
        // Validate and parse
        let style = StyleDefinition::parse(&content)?;
        
        // Cache for future use
        self.save_to_cache(&cache_path, &content)?;
        
        Ok(style)
    }
}
```

### 3. Grouping Optimizer

The Grouping Optimizer analyzes entire projects to find optimal class groupings.

```rust
/// Project-wide grouping optimizer
pub struct GroupingOptimizer {
    /// Configuration
    config: GroupingConfig,
    /// File scanner
    scanner: FileScanner,
    /// Size calculator
    size_calc: SizeCalculator,
}

pub struct GroupingCandidate {
    /// Classes in this group
    classes: Vec<String>,
    /// Number of occurrences in project
    occurrences: usize,
    /// Byte savings if grouped (negative means grouping increases size)
    savings: i64,
    /// Files where this pattern appears
    files: Vec<PathBuf>,
}

impl GroupingOptimizer {
    /// Scan project and find grouping candidates
    pub fn analyze(&self, project_root: &Path) -> GroupingReport {
        // Scan all HTML/JSX/TSX/Vue files
        let files = self.scanner.scan(project_root, &["html", "jsx", "tsx", "vue"]);
        
        // Extract class patterns from all files
        let patterns = self.extract_patterns(&files);
        
        // Calculate savings for each candidate
        let candidates: Vec<GroupingCandidate> = patterns
            .into_iter()
            .map(|p| self.calculate_savings(p))
            .filter(|c| c.savings > 0) // Only keep beneficial groupings
            .collect();
        
        GroupingReport { candidates, files_scanned: files.len() }
    }
    
    /// Calculate byte savings for a grouping candidate
    fn calculate_savings(&self, pattern: ClassPattern) -> GroupingCandidate {
        let classes = &pattern.classes;
        let occurrences = pattern.occurrences;
        
        // Current size: sum of all class names * occurrences
        let current_size: usize = classes.iter()
            .map(|c| c.len() + 1) // +1 for space separator
            .sum::<usize>() * occurrences;
        
        // Grouped size: group name * occurrences + CSS rule overhead
        let group_name_len = 8; // "dxg-xxxx"
        let css_rule_overhead = self.estimate_css_rule_size(classes);
        let grouped_size = (group_name_len * occurrences) + css_rule_overhead;
        
        GroupingCandidate {
            classes: classes.clone(),
            occurrences,
            savings: current_size as i64 - grouped_size as i64,
            files: pattern.files,
        }
    }
    
    /// Apply groupings that have positive savings
    pub fn apply(&self, report: &GroupingReport, analyze_only: bool) -> ApplyResult {
        if analyze_only {
            return ApplyResult::AnalyzeOnly(report.clone());
        }
        
        let mut applied = Vec::new();
        for candidate in &report.candidates {
            if candidate.savings > 0 {
                self.apply_grouping(candidate)?;
                applied.push(candidate.clone());
            }
        }
        
        ApplyResult::Applied(applied)
    }
}
```

### 4. Animation Engine

The Animation Engine provides programmatic animation generation.

```rust
/// Programmatic animation engine
pub struct AnimationEngine {
    /// Built-in animation presets (loaded from .dxs)
    presets: AHashMap<String, AnimationPreset>,
    /// Custom keyframes from config
    custom_keyframes: AHashMap<String, Vec<Keyframe>>,
}

pub struct AnimationPreset {
    name: String,
    keyframes: Vec<Keyframe>,
    default_duration: String,
    default_easing: String,
}

pub struct Keyframe {
    percent: u8,
    properties: Vec<(String, String)>,
}

/// Parsed animation class
pub struct AnimationClass {
    /// Base animation name (fade-in, slide-up, etc.)
    name: String,
    /// Duration (e.g., "500ms", "1s")
    duration: Option<String>,
    /// Delay (e.g., "200ms")
    delay: Option<String>,
    /// Easing function (ease-out, ease-in-out, etc.)
    easing: Option<String>,
    /// Iteration count (1, 2, infinite)
    iteration: Option<String>,
    /// Direction (normal, reverse, alternate)
    direction: Option<String>,
    /// Composed animations (for animate-fade-in+slide-up)
    composed: Vec<String>,
}

impl AnimationEngine {
    /// Parse an animation class name
    pub fn parse(&self, class: &str) -> Option<AnimationClass> {
        if !class.starts_with("animate-") {
            return None;
        }
        
        let rest = &class[8..]; // Skip "animate-"
        let mut anim = AnimationClass::default();
        
        // Handle composition (animate-fade-in+slide-up)
        if rest.contains('+') {
            anim.composed = rest.split('+').map(String::from).collect();
            return Some(anim);
        }
        
        // Parse parts: name-duration-delay-easing-iteration-direction
        let parts: Vec<&str> = rest.split('-').collect();
        self.parse_animation_parts(&mut anim, &parts);
        
        Some(anim)
    }
    
    /// Generate CSS for an animation class
    pub fn generate_css(&self, anim: &AnimationClass) -> String {
        let mut output = String::new();
        
        // Generate @keyframes
        let keyframes = self.get_keyframes(&anim.name, &anim.composed);
        output.push_str(&self.format_keyframes(&anim.name, &keyframes));
        
        // Generate animation property
        let duration = anim.duration.as_deref().unwrap_or("300ms");
        let easing = anim.easing.as_deref().unwrap_or("ease-out");
        let delay = anim.delay.as_deref().unwrap_or("0ms");
        let iteration = anim.iteration.as_deref().unwrap_or("1");
        let direction = anim.direction.as_deref().unwrap_or("normal");
        
        output.push_str(&format!(
            "animation: {} {} {} {} {} {}",
            anim.name, duration, easing, delay, iteration, direction
        ));
        
        output
    }
}
```

### 5. Theme Generator

The Theme Generator creates complete themes from colors or images.

```rust
/// Theme generator using Material Color Utilities
pub struct ThemeGenerator {
    /// Theme builder from core::color
    builder: ThemeBuilder,
}

/// Generated theme with light and dark variants
pub struct GeneratedTheme {
    /// Source color used to generate theme
    source: Argb,
    /// Light mode tokens
    light: ThemeTokens,
    /// Dark mode tokens
    dark: ThemeTokens,
}

/// Semantic color tokens (shadcn-ui compatible)
pub struct ThemeTokens {
    background: String,
    foreground: String,
    card: String,
    card_foreground: String,
    popover: String,
    popover_foreground: String,
    primary: String,
    primary_foreground: String,
    secondary: String,
    secondary_foreground: String,
    muted: String,
    muted_foreground: String,
    accent: String,
    accent_foreground: String,
    destructive: String,
    destructive_foreground: String,
    border: String,
    input: String,
    ring: String,
    // Chart colors
    chart_1: String,
    chart_2: String,
    chart_3: String,
    chart_4: String,
    chart_5: String,
}

impl ThemeGenerator {
    /// Generate theme from a source color
    pub fn from_color(&self, color: Argb) -> GeneratedTheme {
        let theme = ThemeBuilder::with_source(color).build();
        
        GeneratedTheme {
            source: color,
            light: self.extract_tokens(&theme.schemes.light),
            dark: self.extract_tokens(&theme.schemes.dark),
        }
    }
    
    /// Generate theme from an image
    pub fn from_image(&self, image_bytes: &[u8]) -> Result<GeneratedTheme, ThemeError> {
        let mut img = ImageReader::read(image_bytes.to_vec())?;
        img.resize(128, 128, FilterType::Lanczos3);
        let source = ImageReader::extract_color(&img);
        Ok(self.from_color(source))
    }
    
    /// Output theme as CSS custom properties
    pub fn to_css(&self, theme: &GeneratedTheme) -> String {
        let mut css = String::new();
        
        // Light mode (default)
        css.push_str(":root {\n");
        self.write_tokens(&mut css, &theme.light);
        css.push_str("}\n\n");
        
        // Dark mode
        css.push_str(".dark {\n");
        self.write_tokens(&mut css, &theme.dark);
        css.push_str("}\n");
        
        css
    }
    
    /// Output theme as DX Serializer format
    pub fn to_dxs(&self, theme: &GeneratedTheme) -> String {
        // Generate .dxs format for theme
        let mut dxs = String::new();
        dxs.push_str(&format!("source={:08x}\n", theme.source.to_u32()));
        dxs.push_str("light[\n");
        self.write_tokens_dxs(&mut dxs, &theme.light);
        dxs.push_str("]\n");
        dxs.push_str("dark[\n");
        self.write_tokens_dxs(&mut dxs, &theme.dark);
        dxs.push_str("]\n");
        dxs
    }
    
    /// Verify WCAG AA contrast ratios
    pub fn verify_contrast(&self, theme: &GeneratedTheme) -> Vec<ContrastIssue> {
        let mut issues = Vec::new();
        
        // Check foreground/background pairs
        let pairs = [
            ("background", "foreground"),
            ("card", "card_foreground"),
            ("primary", "primary_foreground"),
            // ... more pairs
        ];
        
        for (bg, fg) in pairs {
            let ratio = self.calculate_contrast_ratio(
                &theme.light.get(bg),
                &theme.light.get(fg),
            );
            if ratio < 4.5 {
                issues.push(ContrastIssue { bg: bg.into(), fg: fg.into(), ratio, mode: "light" });
            }
        }
        
        issues
    }
}
```

### 6. Arbitrary Value Parser

The Arbitrary Value Parser handles bracket syntax for custom values.

```rust
/// Parser for arbitrary CSS values in brackets
pub struct ArbitraryValueParser;

impl ArbitraryValueParser {
    /// Parse a class with arbitrary value (e.g., "w-[calc(100%-20px)]")
    pub fn parse(class: &str) -> Option<ArbitraryValue> {
        let bracket_start = class.find('[')?;
        let bracket_end = class.rfind(']')?;
        
        if bracket_end <= bracket_start {
            return None;
        }
        
        let prefix = &class[..bracket_start];
        let value = &class[bracket_start + 1..bracket_end];
        
        // Determine property from prefix
        let property = Self::prefix_to_property(prefix)?;
        
        // Unescape underscores to spaces (Tailwind convention)
        let css_value = value.replace('_', " ");
        
        Some(ArbitraryValue { property, value: css_value, original: class.to_string() })
    }
    
    /// Map prefix to CSS property
    fn prefix_to_property(prefix: &str) -> Option<String> {
        match prefix {
            "w" => Some("width".into()),
            "h" => Some("height".into()),
            "p" => Some("padding".into()),
            "m" => Some("margin".into()),
            "bg" => Some("background".into()),
            "text" => Some("color".into()),
            "border" => Some("border".into()),
            "top" | "right" | "bottom" | "left" => Some(prefix.into()),
            _ => None,
        }
    }
    
    /// Generate CSS for arbitrary value
    pub fn generate_css(arb: &ArbitraryValue) -> String {
        format!("{}: {}", arb.property, arb.value)
    }
    
    /// Escape class name for CSS selector
    pub fn escape_selector(class: &str) -> String {
        let mut escaped = String::with_capacity(class.len() * 2);
        for ch in class.chars() {
            match ch {
                '[' => escaped.push_str("\\["),
                ']' => escaped.push_str("\\]"),
                '(' => escaped.push_str("\\("),
                ')' => escaped.push_str("\\)"),
                '%' => escaped.push_str("\\%"),
                '/' => escaped.push_str("\\/"),
                ':' => escaped.push_str("\\:"),
                _ => escaped.push(ch),
            }
        }
        escaped
    }
}
```

### 7. TOML Migration Tool

The migration tool converts existing TOML configs to DX Serializer format.

```rust
/// TOML to DX Serializer migration tool
pub struct TomlMigrator {
    /// Source directory (.dx/style/)
    source_dir: PathBuf,
    /// Serializer output directory (.dx/serializer/)
    serializer_dir: PathBuf,
}

impl TomlMigrator {
    /// Detect TOML files that need migration
    pub fn detect_toml_files(&self) -> Vec<PathBuf> {
        let mut files = Vec::new();
        for entry in std::fs::read_dir(&self.source_dir).ok().into_iter().flatten() {
            if let Ok(entry) = entry {
                let path = entry.path();
                if path.extension().map_or(false, |e| e == "toml") {
                    files.push(path);
                }
            }
        }
        files
    }
    
    /// Migrate a single TOML file to DX Serializer format
    pub fn migrate_file(&self, toml_path: &Path) -> Result<MigrationResult, MigrationError> {
        // Read and parse TOML
        let toml_content = std::fs::read_to_string(toml_path)?;
        let toml_value: toml::Value = toml::from_str(&toml_content)?;
        
        // Convert to DX format
        let dxs_content = converters::toml_to_dx(&toml_content)?;
        
        // Write .dxs file
        let dxs_path = toml_path.with_extension("dxs");
        std::fs::write(&dxs_path, &dxs_content)?;
        
        // Generate .human and .machine files
        let stem = toml_path.file_stem().unwrap().to_string_lossy();
        let human_path = self.serializer_dir.join(format!("{}.human", stem));
        let machine_path = self.serializer_dir.join(format!("{}.machine", stem));
        
        let human_content = llm_to_human(&dxs_content)?;
        let machine_content = llm_to_machine(&dxs_content)?;
        
        std::fs::write(&human_path, &human_content)?;
        std::fs::write(&machine_path, &machine_content)?;
        
        // Backup original TOML
        let backup_path = toml_path.with_extension("toml.bak");
        std::fs::rename(toml_path, &backup_path)?;
        
        // Update manifest
        self.update_manifest(&dxs_path, &human_path, &machine_path)?;
        
        Ok(MigrationResult {
            source: toml_path.to_path_buf(),
            dxs: dxs_path,
            human: human_path,
            machine: machine_path,
            backup: backup_path,
        })
    }
}
```

## Data Models

### CSS Property Database Schema (DX Serializer Format)

```
// .dx/style/css-properties.dxs
properties(name category accepts_numeric)[
display layout -
flex-direction layout -
justify-content layout -
align-items layout -
width sizing +
height sizing +
padding spacing +
margin spacing +
color typography -
font-size typography +
background-color color -
border-radius sizing +
]

values(property values)[
display "block flex grid inline inline-block none"
flex-direction "row row-reverse column column-reverse"
justify-content "flex-start flex-end center space-between space-around space-evenly"
]

units(property units)[
width "px rem em % vw vh"
height "px rem em % vw vh"
padding "px rem em"
margin "px rem em"
font-size "px rem em"
]
```

### Animation Presets Schema (DX Serializer Format)

```
// .dx/style/animations.dxs
presets(name duration easing)[
fade-in 300ms ease-out
fade-out 300ms ease-in
slide-up 400ms ease-out
slide-down 400ms ease-out
slide-left 400ms ease-out
slide-right 400ms ease-out
scale-in 300ms ease-out
scale-out 300ms ease-in
bounce 600ms ease-in-out
pulse 1000ms ease-in-out
spin 1000ms linear
]

keyframes(name frames)[
fade-in "0%:opacity=0 100%:opacity=1"
fade-out "0%:opacity=1 100%:opacity=0"
slide-up "0%:transform=translateY(20px)+opacity=0 100%:transform=translateY(0)+opacity=1"
bounce "0%:transform=scale(1) 50%:transform=scale(1.1) 100%:transform=scale(1)"
]
```

### Remote Style Definition Schema

```
// Fetched from @username:stylename
name=card-hover
version=1.0.0
author=essencefromexistence
classes=bg-white rounded-lg shadow-md hover:shadow-lg transition-shadow
css[
.card-hover {
  background-color: white;
  border-radius: 0.5rem;
  box-shadow: 0 4px 6px -1px rgba(0,0,0,0.1);
  transition: box-shadow 0.2s ease;
}
.card-hover:hover {
  box-shadow: 0 10px 15px -3px rgba(0,0,0,0.1);
}
]
```

### Theme Output Schema (DX Serializer Format)

```
// .dx/style/theme.dxs
source=ff6750a4
light[
background="oklch(0.99 0.00 0)"
foreground="oklch(0.15 0.02 280)"
card="oklch(0.98 0.00 0)"
card-foreground="oklch(0.15 0.02 280)"
primary="oklch(0.55 0.15 280)"
primary-foreground="oklch(0.99 0.00 0)"
secondary="oklch(0.92 0.03 280)"
secondary-foreground="oklch(0.25 0.02 280)"
muted="oklch(0.95 0.01 280)"
muted-foreground="oklch(0.45 0.02 280)"
accent="oklch(0.65 0.12 320)"
accent-foreground="oklch(0.15 0.02 320)"
destructive="oklch(0.55 0.20 25)"
destructive-foreground="oklch(0.99 0.00 0)"
border="oklch(0.85 0.02 280)"
input="oklch(0.90 0.01 280)"
ring="oklch(0.55 0.15 280)"
]
dark[
background="oklch(0.15 0.02 280)"
foreground="oklch(0.95 0.01 280)"
// ... dark mode tokens
]
```

## Correctness Properties

*A property is a characteristic or behavior that should hold true across all valid executions of a system—essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.*

### Property 1: CSS Property-Value Generation Correctness

*For any* valid CSS property-value class name (e.g., "display-flex", "width-100px"), the generated CSS SHALL contain the correct property and value according to the CSS specification.

**Validates: Requirements 1.2, 1.3, 1.4, 1.5, 1.9**

### Property 2: Unknown Property Warning with Generation

*For any* unknown CSS property-value combination, the Style_Engine SHALL emit a warning AND still generate the CSS output (fail-open behavior).

**Validates: Requirements 1.6**

### Property 3: Remote Import Caching

*For any* successfully fetched remote style, the Remote_Importer SHALL create a cache file in `.dx/style/cache/` that can be used for subsequent requests.

**Validates: Requirements 2.3, 8.2**

### Property 4: Remote Import Version Pinning

*For any* versioned remote import (e.g., `@username:style@1.0.0`), the Remote_Importer SHALL fetch and cache the exact specified version.

**Validates: Requirements 2.6**

### Property 5: Grouping Size Invariant

*For any* applied grouping, the total output size (HTML + CSS) SHALL be smaller than or equal to the ungrouped output size.

**Validates: Requirements 3.3, 3.8**

### Property 6: Grouping Analyze-Only Mode

*For any* project analysis with `--analyze` flag, the Grouping_Optimizer SHALL NOT modify any files in the project.

**Validates: Requirements 3.6**

### Property 7: Animation Generation Correctness

*For any* animation class (e.g., "animate-fade-in-500ms-ease-out"), the generated CSS SHALL contain valid @keyframes and animation property with the specified parameters.

**Validates: Requirements 4.1, 4.2, 4.3, 4.4, 4.5, 4.6**

### Property 8: Animation Composition Merging

*For any* composed animation class (e.g., "animate-fade-in+slide-up"), the Animation_Engine SHALL merge all component animations into a single animation property.

**Validates: Requirements 4.8**

### Property 9: Theme Generation Completeness

*For any* source color, the Theme_Generator SHALL generate both light and dark variants with all semantic tokens (primary, secondary, accent, destructive, etc.) and CSS custom properties.

**Validates: Requirements 5.1, 5.4, 5.5, 5.6**

### Property 10: Theme Contrast Compliance

*For any* generated theme, all foreground/background pairs SHALL meet WCAG AA contrast ratio (≥4.5:1 for normal text).

**Validates: Requirements 5.7**

### Property 11: Arbitrary Value Parsing Correctness

*For any* arbitrary value class (e.g., "w-[calc(100%-20px)]"), the parser SHALL correctly extract the property and value, and the generated CSS SHALL be valid.

**Validates: Requirements 7.1, 7.2, 7.3, 7.4**

### Property 12: Arbitrary Value Selector Escaping

*For any* arbitrary value class with special characters, the generated CSS selector SHALL properly escape all special characters.

**Validates: Requirements 7.5**

### Property 13: DX Serializer Round-Trip

*For any* DX Serializer file, converting LLM format → Machine format → LLM format SHALL preserve semantic equivalence.

**Validates: Requirements 9.9**

### Property 14: TOML Migration Value Preservation

*For any* TOML configuration file, migration to DX Serializer format SHALL preserve all configuration values.

**Validates: Requirements 10.3**

### Property 15: TOML Migration Behavioral Equivalence

*For any* migrated configuration, the Style_Engine behavior SHALL be identical before and after migration.

**Validates: Requirements 10.8**

### Property 16: Binary Dawn Integration

*For any* new feature output, the generated CSS SHALL be compatible with the existing Binary Dawn format.

**Validates: Requirements 11.1**

### Property 17: Manifest Tracking

*For any* generated DX Serializer file, the `.dx/serializer/manifest.json` SHALL contain an entry with source path, hash, and timestamp.

**Validates: Requirements 9.10, 10.9, 11.10**

## Error Handling

| Error Type | Handling Strategy | User Feedback |
|------------|-------------------|---------------|
| Unknown CSS property | Warn and generate CSS anyway | Console warning with suggestion |
| Remote fetch failure | Use cache if available, else skip | Error message with cache status |
| Invalid remote style format | Skip and warn | Error with format requirements |
| Grouping increases size | Don't apply grouping | Info in analysis report |
| Invalid animation syntax | Skip and warn | Console warning with syntax help |
| Theme generation failure | Use default theme | Error with fallback notice |
| Invalid arbitrary value | Skip and warn | Console warning |
| TOML parse error | Abort migration for file | Error with line number |
| DX Serializer error | Abort operation | Error with details |

## Testing Strategy

### Unit Tests

- CSS Property Registry loading and lookup
- Remote reference parsing
- Animation class parsing
- Arbitrary value parsing
- Theme token generation
- TOML to DX conversion

### Property-Based Tests

All 17 correctness properties will be implemented as property-based tests using `proptest` with minimum 100 iterations each.

### Integration Tests

- Full pipeline: HTML → CSS with all features
- Remote import with mock server
- Grouping optimization on sample projects
- Theme generation from various colors
- TOML migration end-to-end

### Performance Tests

- CSS Property Registry lookup < 1µs
- Animation generation < 100µs
- Theme generation < 50ms
- Grouping analysis < 5s for 1000 files
