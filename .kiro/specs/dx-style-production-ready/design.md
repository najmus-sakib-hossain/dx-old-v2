# Design Document: DX-Style Production Ready

## Overview

This design transforms the `dx-style` crate from a partially-implemented prototype into a production-ready CSS engine. The key changes are:

1. **Replace FlatBuffers with dx-serializer** - Unified serialization across DX ecosystem
2. **Implement auto-grouping** - Automatic detection and grouping of similar class patterns
3. **Binary Dawn CSS** - Zero-copy binary format for ultra-fast style loading

The design leverages existing infrastructure (incremental parser, group registry, binary module) while replacing the serialization layer and adding intelligent pattern detection.

## Architecture

```mermaid
graph TB
    subgraph Input
        HTML[HTML Files]
        Config[config.toml]
    end
    
    subgraph Parser
        IP[Incremental Parser]
        SD[Similarity Detector]
    end
    
    subgraph Grouping
        AG[Auto Grouper]
        CG[Classname Generator]
        GR[Group Registry]
    end
    
    subgraph Serialization
        DXS[DX Serializer]
        BD[Binary Dawn Format]
    end
    
    subgraph Output
        CSS[CSS Output]
        RHTML[Rewritten HTML]
        BIN[Binary Style File]
    end
    
    HTML --> IP
    Config --> AG
    IP --> SD
    SD --> AG
    AG --> CG
    CG --> GR
    GR --> DXS
    DXS --> BD
    BD --> BIN
    GR --> CSS
    AG --> RHTML
```

## Components and Interfaces

### 1. DX Serializer Integration

Replace FlatBuffers with dx-serializer for all binary operations.

```rust
// src/serializer/mod.rs
use serializer::{DxDocument, DxZeroBuilder, machine_to_document, document_to_machine};

pub struct StyleConfig {
    pub static_styles: HashMap<String, String>,
    pub dynamic_styles: HashMap<String, DynamicEntry>,
    pub generators: Vec<GeneratorMeta>,
    pub screens: HashMap<String, String>,
    pub states: HashMap<String, String>,
    pub colors: HashMap<String, String>,
    pub groups: GroupDump,
}

impl StyleConfig {
    /// Serialize to DX Machine format
    pub fn to_binary(&self) -> Vec<u8> {
        let doc = self.to_dx_document();
        document_to_machine(&doc).expect("serialization failed")
    }
    
    /// Deserialize from DX Machine format
    pub fn from_binary(data: &[u8]) -> Result<Self, Error> {
        let doc = machine_to_document(data)?;
        Self::from_dx_document(&doc)
    }
    
    fn to_dx_document(&self) -> DxDocument {
        let mut doc = DxDocument::new();
        // Convert HashMap entries to DX format
        for (name, css) in &self.static_styles {
            doc.context.insert(
                format!("s:{}", name),
                DxLlmValue::Str(css.clone())
            );
        }
        // ... similar for other fields
        doc
    }
}
```

### 2. Similarity Detector

Detects frequently co-occurring class combinations using sliding window analysis.

```rust
// src/similarity/mod.rs
use ahash::{AHashMap, AHashSet};

pub struct SimilarityDetector {
    /// Pattern -> occurrence count
    patterns: AHashMap<PatternKey, usize>,
    /// Minimum occurrences to consider for grouping
    min_occurrences: usize,
    /// Similarity threshold (Jaccard index)
    similarity_threshold: f64,
}

#[derive(Hash, Eq, PartialEq, Clone)]
pub struct PatternKey {
    /// Sorted, deduplicated class names
    classes: Vec<String>,
}

impl PatternKey {
    pub fn new(classes: &[&str]) -> Self {
        let mut sorted: Vec<String> = classes.iter()
            .map(|s| s.to_string())
            .collect();
        sorted.sort();
        sorted.dedup();
        Self { classes: sorted }
    }
    
    /// Calculate Jaccard similarity with another pattern
    pub fn jaccard_similarity(&self, other: &PatternKey) -> f64 {
        let set_a: AHashSet<_> = self.classes.iter().collect();
        let set_b: AHashSet<_> = other.classes.iter().collect();
        
        let intersection = set_a.intersection(&set_b).count();
        let union = set_a.union(&set_b).count();
        
        if union == 0 { 0.0 } else { intersection as f64 / union as f64 }
    }
}

impl SimilarityDetector {
    pub fn new(min_occurrences: usize, similarity_threshold: f64) -> Self {
        Self {
            patterns: AHashMap::new(),
            min_occurrences,
            similarity_threshold,
        }
    }
    
    /// Scan HTML and record class patterns
    pub fn scan(&mut self, html: &[u8]) {
        let extracted = extract_classes_fast(html, 256);
        
        // For each class attribute, extract 2-5 class windows
        for attr in iter_class_attributes_raw(html) {
            let classes: Vec<&str> = attr.split_whitespace().collect();
            if classes.len() < 2 { continue; }
            
            // Record all 2-5 class combinations
            for window_size in 2..=5.min(classes.len()) {
                for window in classes.windows(window_size) {
                    let key = PatternKey::new(window);
                    *self.patterns.entry(key).or_insert(0) += 1;
                }
            }
        }
    }
    
    /// Get patterns that exceed the occurrence threshold
    pub fn get_groupable_patterns(&self) -> Vec<(PatternKey, usize)> {
        self.patterns.iter()
            .filter(|(_, count)| **count >= self.min_occurrences)
            .map(|(k, c)| (k.clone(), *c))
            .collect()
    }
    
    /// Cluster similar patterns together
    pub fn cluster_patterns(&self) -> Vec<PatternCluster> {
        let groupable = self.get_groupable_patterns();
        let mut clusters: Vec<PatternCluster> = Vec::new();
        
        for (pattern, count) in groupable {
            let mut merged = false;
            for cluster in &mut clusters {
                if cluster.representative.jaccard_similarity(&pattern) >= self.similarity_threshold {
                    cluster.members.push((pattern.clone(), count));
                    merged = true;
                    break;
                }
            }
            if !merged {
                clusters.push(PatternCluster {
                    representative: pattern.clone(),
                    members: vec![(pattern, count)],
                });
            }
        }
        
        clusters
    }
}

pub struct PatternCluster {
    pub representative: PatternKey,
    pub members: Vec<(PatternKey, usize)>,
}
```

### 3. Classname Generator

Generates short, deterministic, unique classnames for groups.

```rust
// src/grouping/generator.rs
use ahash::AHashSet;
use seahash::hash;

pub struct ClassnameGenerator {
    /// Existing classnames to avoid conflicts
    existing: AHashSet<String>,
    /// Counter for collision resolution
    counter: u32,
}

impl ClassnameGenerator {
    pub fn new(existing: AHashSet<String>) -> Self {
        Self { existing, counter: 0 }
    }
    
    /// Generate a classname for a set of classes
    /// Format: dxg-XXXXX where XXXXX is a 5-char base36 hash
    pub fn generate(&mut self, classes: &[String]) -> String {
        // Sort for determinism
        let mut sorted = classes.to_vec();
        sorted.sort();
        
        // Hash the sorted class list
        let input = sorted.join(" ");
        let hash_value = hash(input.as_bytes());
        
        // Convert to base36 (0-9, a-z) and take 5 chars
        let base36 = to_base36(hash_value);
        let short = &base36[..5.min(base36.len())];
        
        let mut candidate = format!("dxg-{}", short);
        
        // Handle collisions
        while self.existing.contains(&candidate) {
            self.counter += 1;
            let new_hash = hash_value.wrapping_add(self.counter as u64);
            let new_base36 = to_base36(new_hash);
            candidate = format!("dxg-{}", &new_base36[..5.min(new_base36.len())]);
        }
        
        self.existing.insert(candidate.clone());
        candidate
    }
}

fn to_base36(mut n: u64) -> String {
    const CHARS: &[u8] = b"0123456789abcdefghijklmnopqrstuvwxyz";
    let mut result = Vec::new();
    
    if n == 0 { return "0".to_string(); }
    
    while n > 0 {
        result.push(CHARS[(n % 36) as usize]);
        n /= 36;
    }
    
    result.reverse();
    String::from_utf8(result).unwrap()
}
```

### 4. Auto Grouper

Orchestrates pattern detection, classname generation, and HTML rewriting.

```rust
// src/grouping/auto.rs
pub struct AutoGrouper {
    detector: SimilarityDetector,
    generator: ClassnameGenerator,
    registry: GroupRegistry,
    config: AutoGroupConfig,
}

pub struct AutoGroupConfig {
    pub enabled: bool,
    pub min_occurrences: usize,
    pub similarity_threshold: f64,
    pub excluded_patterns: Vec<String>,
    pub auto_rewrite: bool,
}

impl Default for AutoGroupConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            min_occurrences: 3,
            similarity_threshold: 0.6,
            excluded_patterns: Vec::new(),
            auto_rewrite: true,
        }
    }
}

impl AutoGrouper {
    pub fn new(config: AutoGroupConfig, existing_classes: AHashSet<String>) -> Self {
        Self {
            detector: SimilarityDetector::new(
                config.min_occurrences,
                config.similarity_threshold
            ),
            generator: ClassnameGenerator::new(existing_classes),
            registry: GroupRegistry::new(),
            config,
        }
    }
    
    /// Process HTML and return rewrite plan
    pub fn process(&mut self, html: &[u8]) -> Option<AutoGroupRewrite> {
        if !self.config.enabled {
            return None;
        }
        
        // Scan for patterns
        self.detector.scan(html);
        
        // Get clusters
        let clusters = self.detector.cluster_patterns();
        if clusters.is_empty() {
            return None;
        }
        
        // Generate groups for each cluster
        let mut groups = Vec::new();
        for cluster in clusters {
            let classes: Vec<String> = cluster.representative.classes.clone();
            
            // Check exclusions
            if self.is_excluded(&classes) {
                continue;
            }
            
            // Generate classname
            let alias = self.generator.generate(&classes);
            
            // Register group
            self.registry.definitions.insert(alias.clone(), GroupDefinition {
                utilities: classes.clone(),
                allow_extend: false,
                raw_tokens: Vec::new(),
                dev_tokens: Vec::new(),
            });
            
            groups.push(AutoGroupInfo {
                alias,
                classes,
            });
        }
        
        if groups.is_empty() {
            return None;
        }
        
        // Rewrite HTML if enabled
        let rewritten_html = if self.config.auto_rewrite {
            self.rewrite_html(html, &groups)
        } else {
            html.to_vec()
        };
        
        Some(AutoGroupRewrite {
            html: rewritten_html,
            groups,
        })
    }
    
    fn is_excluded(&self, classes: &[String]) -> bool {
        for pattern in &self.config.excluded_patterns {
            for class in classes {
                if class.contains(pattern) {
                    return true;
                }
            }
        }
        false
    }
    
    fn rewrite_html(&self, html: &[u8], groups: &[AutoGroupInfo]) -> Vec<u8> {
        let mut html_string = String::from_utf8_lossy(html).to_string();
        
        for group in groups {
            // Find class attributes containing all group classes
            let pattern_set: AHashSet<_> = group.classes.iter().collect();
            
            // Replace matching class attributes
            // (Implementation uses regex or manual parsing)
            html_string = self.replace_class_attrs(&html_string, &pattern_set, &group.alias);
        }
        
        html_string.into_bytes()
    }
    
    fn replace_class_attrs(&self, html: &str, pattern: &AHashSet<&String>, alias: &str) -> String {
        // Parse class attributes and replace matching patterns
        // Preserves non-grouped classes
        // ... implementation
        html.to_string() // placeholder
    }
}
```

### 5. Binary Dawn Format

Zero-copy binary CSS format using dx-serializer.

```rust
// src/binary/dawn.rs
use serializer::zero::DxZeroBuilder;

/// Binary Dawn file header
#[repr(C)]
pub struct BinaryDawnHeader {
    /// Magic bytes: "DXBD" (0x44 0x58 0x42 0x44)
    pub magic: [u8; 4],
    /// Format version
    pub version: u8,
    /// Flags (reserved)
    pub flags: u8,
    /// Number of style entries
    pub entry_count: u16,
    /// Checksum of data section
    pub checksum: u32,
}

impl BinaryDawnHeader {
    pub const MAGIC: [u8; 4] = [0x44, 0x58, 0x42, 0x44]; // "DXBD"
    pub const VERSION: u8 = 1;
    
    pub fn new(entry_count: u16, checksum: u32) -> Self {
        Self {
            magic: Self::MAGIC,
            version: Self::VERSION,
            flags: 0,
            entry_count,
            checksum,
        }
    }
    
    pub fn validate(&self) -> bool {
        self.magic == Self::MAGIC && self.version == Self::VERSION
    }
}

/// Binary Dawn style entry
pub struct BinaryDawnEntry {
    /// Style ID (u16, varint encoded if < 128)
    pub id: u16,
    /// CSS text offset in string table
    pub css_offset: u32,
    /// CSS text length
    pub css_len: u16,
}

pub struct BinaryDawnWriter {
    entries: Vec<(u16, String)>,
}

impl BinaryDawnWriter {
    pub fn new() -> Self {
        Self { entries: Vec::new() }
    }
    
    pub fn add_style(&mut self, id: u16, css: &str) {
        self.entries.push((id, css.to_string()));
    }
    
    pub fn build(&self) -> Vec<u8> {
        let mut buffer = Vec::new();
        
        // Build string table
        let mut string_table = Vec::new();
        let mut offsets: Vec<(u32, u16)> = Vec::new();
        
        for (_, css) in &self.entries {
            let offset = string_table.len() as u32;
            let len = css.len() as u16;
            string_table.extend_from_slice(css.as_bytes());
            offsets.push((offset, len));
        }
        
        // Calculate checksum
        let checksum = seahash::hash(&string_table) as u32;
        
        // Write header
        let header = BinaryDawnHeader::new(self.entries.len() as u16, checksum);
        buffer.extend_from_slice(&header.magic);
        buffer.push(header.version);
        buffer.push(header.flags);
        buffer.extend_from_slice(&header.entry_count.to_le_bytes());
        buffer.extend_from_slice(&header.checksum.to_le_bytes());
        
        // Write entries with varint IDs
        for (i, (id, _)) in self.entries.iter().enumerate() {
            // Varint encode ID if < 128
            if *id < 128 {
                buffer.push(*id as u8);
            } else {
                buffer.push(0x80 | (*id as u8 & 0x7F));
                buffer.push((*id >> 7) as u8);
            }
            
            // Write offset and length
            let (offset, len) = offsets[i];
            buffer.extend_from_slice(&offset.to_le_bytes());
            buffer.extend_from_slice(&len.to_le_bytes());
        }
        
        // Write string table
        buffer.extend_from_slice(&string_table);
        
        buffer
    }
}

pub struct BinaryDawnReader<'a> {
    data: &'a [u8],
    header: BinaryDawnHeader,
    entries_start: usize,
    string_table_start: usize,
}

impl<'a> BinaryDawnReader<'a> {
    pub fn new(data: &'a [u8]) -> Result<Self, &'static str> {
        if data.len() < 12 {
            return Err("Data too short for header");
        }
        
        let header = BinaryDawnHeader {
            magic: [data[0], data[1], data[2], data[3]],
            version: data[4],
            flags: data[5],
            entry_count: u16::from_le_bytes([data[6], data[7]]),
            checksum: u32::from_le_bytes([data[8], data[9], data[10], data[11]]),
        };
        
        if !header.validate() {
            return Err("Invalid header");
        }
        
        // Calculate section offsets
        let entries_start = 12;
        // Each entry: varint ID (1-2 bytes) + offset (4) + len (2) = 7-8 bytes avg
        // Approximate string table start
        let string_table_start = entries_start + (header.entry_count as usize * 8);
        
        Ok(Self {
            data,
            header,
            entries_start,
            string_table_start,
        })
    }
    
    /// Zero-copy lookup of CSS by ID
    pub fn get_css(&self, id: u16) -> Option<&'a str> {
        // Binary search or direct index lookup
        // Returns slice into original data (zero-copy)
        // ... implementation
        None // placeholder
    }
}
```

## Data Models

### Configuration Schema

```toml
# .dx/style/config.toml

[auto_grouping]
enabled = true
min_occurrences = 3
similarity_threshold = 0.6
auto_rewrite = true
excluded_patterns = ["hover:", "focus:", "dark:"]

[binary_dawn]
enabled = true
varint_threshold = 128

[output]
css_path = ".dx/style/output.css"
binary_path = ".dx/style/style.dxbd"
```

### Group Registry Schema (DX LLM Format)

```
# .dx/style/groups.dx
v|1
ts|2024-12-28T10:00:00Z

#g(alias|classes|source)
dxg-a1b2c|flex items-center p-4|src/app.html:15
dxg-x9y8z|bg-white rounded shadow|src/card.html:8
```

## Correctness Properties

*A property is a characteristic or behavior that should hold true across all valid executions of a system—essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.*

### Property 1: Configuration Round-Trip

*For any* valid StyleConfig, serializing to DX Machine format then deserializing SHALL produce an equivalent configuration.

**Validates: Requirements 1.5**

### Property 2: Binary Dawn Round-Trip

*For any* valid Binary Dawn file, loading then saving SHALL produce an identical byte sequence.

**Validates: Requirements 5.6**

### Property 3: Pattern Detection Threshold

*For any* HTML input with class combinations appearing N times where N >= min_occurrences, the Similarity_Detector SHALL include those combinations in the groupable patterns output.

**Validates: Requirements 2.1, 2.5**

### Property 4: Jaccard Similarity Calculation

*For any* two PatternKeys A and B, the calculated Jaccard similarity SHALL equal |A∩B| / |A∪B|.

**Validates: Requirements 2.2**

### Property 5: Similarity Threshold Grouping

*For any* pattern with similarity score >= threshold, the Auto_Grouper SHALL flag it for grouping; patterns below threshold SHALL NOT be flagged.

**Validates: Requirements 2.3**

### Property 6: Classname Length Constraint

*For any* auto-generated classname, the suffix (after "dxg-") SHALL be 5 characters or fewer.

**Validates: Requirements 3.1**

### Property 7: Classname Uniqueness

*For any* set of existing classnames and any number of generated classnames, there SHALL be no duplicates between existing and generated names.

**Validates: Requirements 3.2**

### Property 8: Classname Determinism

*For any* set of input classes, calling the Classname_Generator multiple times with the same input SHALL produce the same output classname.

**Validates: Requirements 3.3**

### Property 9: Classname Validity

*For any* auto-generated classname, it SHALL start with "dxg-" and contain only alphanumeric characters and hyphens.

**Validates: Requirements 3.4, 3.5**

### Property 10: HTML Rewrite Preservation

*For any* HTML rewrite operation, all classes NOT in the grouped pattern SHALL remain in the output class attribute.

**Validates: Requirements 4.2**

### Property 11: Rewrite CSS Generation

*For any* HTML rewrite that introduces a group classname, the CSS output SHALL contain a rule for that classname.

**Validates: Requirements 4.5**

### Property 12: Varint Encoding Size

*For any* style ID < 128, the varint encoding SHALL use exactly 1 byte; for IDs >= 128, it SHALL use 2 bytes.

**Validates: Requirements 5.4**

### Property 13: Group Registry Stability

*For any* group whose underlying classes change, the Group_Registry SHALL preserve the original classname while updating the CSS.

**Validates: Requirements 6.3**

### Property 14: DX Serializer Size Efficiency

*For any* style configuration, the DX Machine format output SHALL be at least 20% smaller than the equivalent FlatBuffers output.

**Validates: Requirements 1.4**

## Error Handling

| Error Condition | Handling Strategy |
|-----------------|-------------------|
| Invalid DX Machine format | Return `Err` with descriptive message, fall back to empty config |
| Corrupted Binary Dawn file | Validate checksum, return `Err` if mismatch |
| Classname collision after 1000 attempts | Log warning, use UUID-based fallback |
| Invalid config.toml | Log warning, use default configuration |
| HTML parse error | Skip malformed sections, continue processing |
| File I/O error | Propagate error with context |

## Testing Strategy

### Unit Tests

- Test Jaccard similarity calculation with known inputs
- Test base36 encoding/decoding
- Test varint encoding/decoding
- Test header validation
- Test configuration parsing

### Property-Based Tests

Using `proptest` crate with minimum 100 iterations per property:

```rust
use proptest::prelude::*;

proptest! {
    #![proptest_config(ProptestConfig::with_cases(100))]
    
    // Feature: dx-style-production-ready, Property 1: Configuration Round-Trip
    #[test]
    fn prop_config_roundtrip(config in arb_style_config()) {
        let binary = config.to_binary();
        let restored = StyleConfig::from_binary(&binary).unwrap();
        prop_assert_eq!(config, restored);
    }
    
    // Feature: dx-style-production-ready, Property 4: Jaccard Similarity
    #[test]
    fn prop_jaccard_similarity(
        a in prop::collection::vec("[a-z]{1,10}", 1..10),
        b in prop::collection::vec("[a-z]{1,10}", 1..10)
    ) {
        let key_a = PatternKey::new(&a.iter().map(|s| s.as_str()).collect::<Vec<_>>());
        let key_b = PatternKey::new(&b.iter().map(|s| s.as_str()).collect::<Vec<_>>());
        
        let set_a: HashSet<_> = a.iter().collect();
        let set_b: HashSet<_> = b.iter().collect();
        let expected = set_a.intersection(&set_b).count() as f64 
                     / set_a.union(&set_b).count() as f64;
        
        let actual = key_a.jaccard_similarity(&key_b);
        prop_assert!((actual - expected).abs() < 0.0001);
    }
    
    // Feature: dx-style-production-ready, Property 8: Classname Determinism
    #[test]
    fn prop_classname_determinism(classes in prop::collection::vec("[a-z-]{1,20}", 2..10)) {
        let existing = AHashSet::new();
        let mut gen1 = ClassnameGenerator::new(existing.clone());
        let mut gen2 = ClassnameGenerator::new(existing);
        
        let name1 = gen1.generate(&classes);
        let name2 = gen2.generate(&classes);
        
        prop_assert_eq!(name1, name2);
    }
}
```

### Integration Tests

- End-to-end test: HTML input → auto-grouping → CSS output
- Benchmark: Compare DX Serializer vs FlatBuffers size
- Benchmark: Binary Dawn load time vs current implementation
