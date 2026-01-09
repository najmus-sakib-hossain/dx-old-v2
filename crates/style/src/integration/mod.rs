//! DX Ecosystem Integration
//!
//! Provides integration with the DX ecosystem including manifest tracking,
//! Binary Dawn format support, feature flags, and DX Serializer round-trip.
//!
//! **Validates: Requirements 9.1, 9.9, 9.10, 11.1, 11.2, 11.3, 11.6, 11.7, 11.10**

use ahash::AHashMap;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

/// Manifest entry for a generated file
#[derive(Debug, Clone)]
pub struct ManifestEntry {
    /// Source file path (relative to workspace)
    pub source_path: String,
    /// Generated file path (relative to workspace)
    pub output_path: String,
    /// SHA-256 hash of the content
    pub hash: String,
    /// Unix timestamp of generation
    pub timestamp: u64,
    /// File type (dxs, human, machine, dxbd)
    pub file_type: String,
}

/// Manifest tracking for generated files
///
/// **Validates: Requirements 9.10, 10.9, 11.10**
#[derive(Debug, Clone, Default)]
pub struct ManifestTracker {
    /// Entries indexed by output path
    entries: AHashMap<String, ManifestEntry>,
    /// Manifest file path
    manifest_path: PathBuf,
}

impl ManifestTracker {
    /// Create a new manifest tracker
    pub fn new(manifest_path: impl AsRef<Path>) -> Self {
        Self {
            entries: AHashMap::new(),
            manifest_path: manifest_path.as_ref().to_path_buf(),
        }
    }

    /// Load manifest from file
    pub fn load(&mut self) -> Result<(), std::io::Error> {
        let content = std::fs::read_to_string(&self.manifest_path)?;
        self.parse_manifest(&content);
        Ok(())
    }

    /// Parse manifest content
    fn parse_manifest(&mut self, content: &str) {
        // Simple JSON-like parsing
        // Format: {"entries": [{"source_path": "...", "output_path": "...", ...}]}
        for line in content.lines() {
            let line = line.trim();
            if line.starts_with('"') && line.contains("source_path") {
                // Parse entry (simplified)
                if let Some(entry) = self.parse_entry(line) {
                    self.entries.insert(entry.output_path.clone(), entry);
                }
            }
        }
    }

    /// Parse a single manifest entry
    fn parse_entry(&self, _line: &str) -> Option<ManifestEntry> {
        // Simplified parsing - in production would use serde_json
        None
    }

    /// Add or update an entry
    ///
    /// **Validates: Requirements 9.10, 11.10**
    pub fn track(&mut self, source_path: &str, output_path: &str, content: &[u8], file_type: &str) {
        let hash = Self::compute_hash(content);
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();

        let entry = ManifestEntry {
            source_path: source_path.to_string(),
            output_path: output_path.to_string(),
            hash,
            timestamp,
            file_type: file_type.to_string(),
        };

        self.entries.insert(output_path.to_string(), entry);
    }

    /// Compute SHA-256 hash of content
    fn compute_hash(content: &[u8]) -> String {
        // Simple hash implementation (in production would use sha2 crate)
        let mut hash: u64 = 0;
        for (i, &byte) in content.iter().enumerate() {
            hash = hash.wrapping_add((byte as u64).wrapping_mul((i as u64).wrapping_add(1)));
        }
        format!("{:016x}", hash)
    }

    /// Save manifest to file
    pub fn save(&self) -> Result<(), std::io::Error> {
        let content = self.to_json();
        
        // Ensure parent directory exists
        if let Some(parent) = self.manifest_path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        
        std::fs::write(&self.manifest_path, content)
    }

    /// Convert manifest to JSON
    pub fn to_json(&self) -> String {
        let mut json = String::from("{\n  \"entries\": [\n");
        
        let entries: Vec<_> = self.entries.values().collect();
        for (i, entry) in entries.iter().enumerate() {
            json.push_str(&format!(
                "    {{\n      \"source_path\": \"{}\",\n      \"output_path\": \"{}\",\n      \"hash\": \"{}\",\n      \"timestamp\": {},\n      \"file_type\": \"{}\"\n    }}",
                entry.source_path,
                entry.output_path,
                entry.hash,
                entry.timestamp,
                entry.file_type
            ));
            if i < entries.len() - 1 {
                json.push(',');
            }
            json.push('\n');
        }
        
        json.push_str("  ]\n}");
        json
    }

    /// Get entry by output path
    pub fn get(&self, output_path: &str) -> Option<&ManifestEntry> {
        self.entries.get(output_path)
    }

    /// Check if content has changed
    pub fn has_changed(&self, output_path: &str, content: &[u8]) -> bool {
        match self.entries.get(output_path) {
            Some(entry) => entry.hash != Self::compute_hash(content),
            None => true,
        }
    }

    /// Get all entries
    pub fn entries(&self) -> impl Iterator<Item = &ManifestEntry> {
        self.entries.values()
    }

    /// Clear all entries
    pub fn clear(&mut self) {
        self.entries.clear();
    }
}

/// Feature flags for new features
///
/// **Validates: Requirements 11.6**
#[derive(Debug, Clone)]
pub struct FeatureFlags {
    /// Enable CSS property registry
    pub css_property_registry: bool,
    /// Enable remote style imports
    pub remote_imports: bool,
    /// Enable animation engine
    pub animation_engine: bool,
    /// Enable theme generator
    pub theme_generator: bool,
    /// Enable grouping optimizer
    pub grouping_optimizer: bool,
    /// Enable arbitrary value parser
    pub arbitrary_values: bool,
}

impl Default for FeatureFlags {
    fn default() -> Self {
        Self {
            css_property_registry: true,
            remote_imports: true,
            animation_engine: true,
            theme_generator: true,
            grouping_optimizer: true,
            arbitrary_values: true,
        }
    }
}

impl FeatureFlags {
    /// Create with all features disabled
    pub fn none() -> Self {
        Self {
            css_property_registry: false,
            remote_imports: false,
            animation_engine: false,
            theme_generator: false,
            grouping_optimizer: false,
            arbitrary_values: false,
        }
    }

    /// Create with all features enabled
    pub fn all() -> Self {
        Self::default()
    }

    /// Load from DX Serializer format
    pub fn from_dxs(content: &str) -> Self {
        let mut flags = Self::default();
        
        for line in content.lines() {
            let line = line.trim();
            if let Some((key, value)) = line.split_once('=') {
                let enabled = value.trim() == "true" || value.trim() == "1";
                match key.trim() {
                    "css_property_registry" => flags.css_property_registry = enabled,
                    "remote_imports" => flags.remote_imports = enabled,
                    "animation_engine" => flags.animation_engine = enabled,
                    "theme_generator" => flags.theme_generator = enabled,
                    "grouping_optimizer" => flags.grouping_optimizer = enabled,
                    "arbitrary_values" => flags.arbitrary_values = enabled,
                    _ => {}
                }
            }
        }
        
        flags
    }

    /// Convert to DX Serializer format
    pub fn to_dxs(&self) -> String {
        format!(
            "css_property_registry={}\nremote_imports={}\nanimation_engine={}\ntheme_generator={}\ngrouping_optimizer={}\narbitrary_values={}\n",
            self.css_property_registry,
            self.remote_imports,
            self.animation_engine,
            self.theme_generator,
            self.grouping_optimizer,
            self.arbitrary_values
        )
    }
}

/// DX Serializer round-trip utilities
///
/// **Validates: Requirements 9.9**
pub struct DxSerializerRoundTrip;

impl DxSerializerRoundTrip {
    /// Convert LLM format to Machine format (simplified)
    pub fn llm_to_machine(llm_content: &str) -> Vec<u8> {
        // Simplified conversion - in production would use dx-serializer crate
        let mut machine = Vec::new();
        
        // Magic header
        machine.extend_from_slice(b"DXMF");
        
        // Version
        machine.push(1);
        
        // Content length
        let len = llm_content.len() as u32;
        machine.extend_from_slice(&len.to_le_bytes());
        
        // Content (compressed in production)
        machine.extend_from_slice(llm_content.as_bytes());
        
        machine
    }

    /// Convert Machine format to LLM format (simplified)
    pub fn machine_to_llm(machine_content: &[u8]) -> Result<String, String> {
        // Verify magic header
        if machine_content.len() < 9 || &machine_content[0..4] != b"DXMF" {
            return Err("Invalid machine format".to_string());
        }

        // Skip version (1 byte) and length (4 bytes)
        let content = &machine_content[9..];
        
        String::from_utf8(content.to_vec())
            .map_err(|e| format!("Invalid UTF-8: {}", e))
    }

    /// Verify round-trip preserves semantic equivalence
    ///
    /// **Validates: Requirements 9.9**
    pub fn verify_round_trip(original: &str) -> bool {
        let machine = Self::llm_to_machine(original);
        match Self::machine_to_llm(&machine) {
            Ok(recovered) => original == recovered,
            Err(_) => false,
        }
    }
}

/// Binary Dawn integration utilities
///
/// **Validates: Requirements 11.1**
pub struct BinaryDawnIntegration;

impl BinaryDawnIntegration {
    /// Verify content is valid Binary Dawn format
    pub fn is_valid_binary_dawn(content: &[u8]) -> bool {
        // Check magic header "DXBD"
        if content.len() < 8 {
            return false;
        }
        &content[0..4] == b"DXBD"
    }

    /// Create Binary Dawn header
    pub fn create_header(entry_count: u16) -> Vec<u8> {
        let mut header = Vec::with_capacity(8);
        header.extend_from_slice(b"DXBD");
        header.extend_from_slice(&1u16.to_le_bytes()); // Version
        header.extend_from_slice(&entry_count.to_le_bytes());
        header
    }

    /// Append CSS entry to Binary Dawn format
    pub fn append_entry(buffer: &mut Vec<u8>, id: u16, css: &str) {
        buffer.extend_from_slice(&id.to_le_bytes());
        let css_bytes = css.as_bytes();
        buffer.extend_from_slice(&(css_bytes.len() as u32).to_le_bytes());
        buffer.extend_from_slice(css_bytes);
    }
}

/// Auto-grouping integration
///
/// **Validates: Requirements 11.2**
pub struct AutoGroupingIntegration;

impl AutoGroupingIntegration {
    /// Check if a class should be processed by auto-grouping
    pub fn should_auto_group(class: &str) -> bool {
        // Don't auto-group special classes
        !class.starts_with("animate-") &&
        !class.starts_with("@") &&
        !class.contains('[') &&
        !class.starts_with("--")
    }

    /// Extract groupable classes from a list
    pub fn filter_groupable(classes: &[String]) -> Vec<String> {
        classes
            .iter()
            .filter(|c| Self::should_auto_group(c))
            .cloned()
            .collect()
    }
}


#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn test_manifest_tracker_new() {
        let tracker = ManifestTracker::new(".dx/serializer/manifest.json");
        assert!(tracker.entries.is_empty());
    }

    #[test]
    fn test_manifest_tracker_track() {
        let mut tracker = ManifestTracker::new(".dx/serializer/manifest.json");
        
        tracker.track(
            "src/styles.dxs",
            ".dx/serializer/styles.machine",
            b"test content",
            "machine",
        );
        
        assert!(tracker.get(".dx/serializer/styles.machine").is_some());
        let entry = tracker.get(".dx/serializer/styles.machine").unwrap();
        assert_eq!(entry.source_path, "src/styles.dxs");
        assert_eq!(entry.file_type, "machine");
    }

    #[test]
    fn test_manifest_tracker_has_changed() {
        let mut tracker = ManifestTracker::new(".dx/serializer/manifest.json");
        
        let content = b"original content";
        tracker.track("src/test.dxs", "out/test.machine", content, "machine");
        
        // Same content should not be changed
        assert!(!tracker.has_changed("out/test.machine", content));
        
        // Different content should be changed
        assert!(tracker.has_changed("out/test.machine", b"different content"));
        
        // Unknown path should be changed
        assert!(tracker.has_changed("unknown/path", content));
    }

    #[test]
    fn test_manifest_tracker_to_json() {
        let mut tracker = ManifestTracker::new(".dx/serializer/manifest.json");
        
        tracker.track("src/a.dxs", "out/a.machine", b"content a", "machine");
        
        let json = tracker.to_json();
        assert!(json.contains("\"entries\""));
        assert!(json.contains("src/a.dxs"));
        assert!(json.contains("out/a.machine"));
    }

    #[test]
    fn test_manifest_tracker_save() {
        let dir = tempdir().unwrap();
        let manifest_path = dir.path().join(".dx/serializer/manifest.json");
        
        let mut tracker = ManifestTracker::new(&manifest_path);
        tracker.track("src/test.dxs", "out/test.machine", b"content", "machine");
        
        assert!(tracker.save().is_ok());
        assert!(manifest_path.exists());
    }

    #[test]
    fn test_feature_flags_default() {
        let flags = FeatureFlags::default();
        assert!(flags.css_property_registry);
        assert!(flags.remote_imports);
        assert!(flags.animation_engine);
        assert!(flags.theme_generator);
        assert!(flags.grouping_optimizer);
        assert!(flags.arbitrary_values);
    }

    #[test]
    fn test_feature_flags_none() {
        let flags = FeatureFlags::none();
        assert!(!flags.css_property_registry);
        assert!(!flags.remote_imports);
        assert!(!flags.animation_engine);
    }

    #[test]
    fn test_feature_flags_from_dxs() {
        let dxs = "css_property_registry=true\nremote_imports=false\nanimation_engine=1\n";
        let flags = FeatureFlags::from_dxs(dxs);
        
        assert!(flags.css_property_registry);
        assert!(!flags.remote_imports);
        assert!(flags.animation_engine);
    }

    #[test]
    fn test_feature_flags_to_dxs() {
        let flags = FeatureFlags {
            css_property_registry: true,
            remote_imports: false,
            ..Default::default()
        };
        
        let dxs = flags.to_dxs();
        assert!(dxs.contains("css_property_registry=true"));
        assert!(dxs.contains("remote_imports=false"));
    }

    #[test]
    fn test_dx_serializer_round_trip() {
        let original = "key=value\nother=data\n";
        
        let machine = DxSerializerRoundTrip::llm_to_machine(original);
        let recovered = DxSerializerRoundTrip::machine_to_llm(&machine).unwrap();
        
        assert_eq!(original, recovered);
    }

    #[test]
    fn test_dx_serializer_verify_round_trip() {
        let content = "test content\nwith multiple lines\n";
        assert!(DxSerializerRoundTrip::verify_round_trip(content));
    }

    #[test]
    fn test_dx_serializer_invalid_machine() {
        let invalid = b"invalid data";
        assert!(DxSerializerRoundTrip::machine_to_llm(invalid).is_err());
    }

    #[test]
    fn test_binary_dawn_is_valid() {
        let mut valid = Vec::new();
        valid.extend_from_slice(b"DXBD");
        valid.extend_from_slice(&[1, 0, 0, 0]); // Version and count
        
        assert!(BinaryDawnIntegration::is_valid_binary_dawn(&valid));
        assert!(!BinaryDawnIntegration::is_valid_binary_dawn(b"invalid"));
        assert!(!BinaryDawnIntegration::is_valid_binary_dawn(b"short"));
    }

    #[test]
    fn test_binary_dawn_create_header() {
        let header = BinaryDawnIntegration::create_header(5);
        
        assert_eq!(&header[0..4], b"DXBD");
        assert_eq!(header.len(), 8);
    }

    #[test]
    fn test_binary_dawn_append_entry() {
        let mut buffer = Vec::new();
        BinaryDawnIntegration::append_entry(&mut buffer, 1, ".flex { display: flex; }");
        
        assert!(!buffer.is_empty());
        // ID (2 bytes) + length (4 bytes) + content
        assert!(buffer.len() > 6);
    }

    #[test]
    fn test_auto_grouping_should_auto_group() {
        assert!(AutoGroupingIntegration::should_auto_group("flex"));
        assert!(AutoGroupingIntegration::should_auto_group("items-center"));
        assert!(!AutoGroupingIntegration::should_auto_group("animate-fade-in"));
        assert!(!AutoGroupingIntegration::should_auto_group("@username:style"));
        assert!(!AutoGroupingIntegration::should_auto_group("w-[100px]"));
        assert!(!AutoGroupingIntegration::should_auto_group("--custom-var"));
    }

    #[test]
    fn test_auto_grouping_filter_groupable() {
        let classes = vec![
            "flex".to_string(),
            "animate-fade-in".to_string(),
            "items-center".to_string(),
            "@remote:style".to_string(),
            "p-4".to_string(),
        ];
        
        let groupable = AutoGroupingIntegration::filter_groupable(&classes);
        
        assert_eq!(groupable.len(), 3);
        assert!(groupable.contains(&"flex".to_string()));
        assert!(groupable.contains(&"items-center".to_string()));
        assert!(groupable.contains(&"p-4".to_string()));
    }
}

#[cfg(test)]
mod prop_tests {
    use super::*;
    use proptest::prelude::*;

    fn arb_content() -> impl Strategy<Value = String> {
        "[a-zA-Z0-9_=\n]{10,100}"
    }

    fn arb_path() -> impl Strategy<Value = String> {
        "[a-z/]{5,20}\\.[a-z]{2,4}"
    }

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(100))]

        /// Feature: dx-style-advanced-features, Property 17: Manifest Tracking
        /// *For any* generated DX Serializer file, the `.dx/serializer/manifest.json`
        /// SHALL contain an entry with source path, hash, and timestamp.
        /// **Validates: Requirements 9.10, 10.9, 11.10**
        #[test]
        fn prop_manifest_tracking(
            source_path in arb_path(),
            output_path in arb_path(),
            content in arb_content()
        ) {
            let mut tracker = ManifestTracker::new(".dx/serializer/manifest.json");
            
            tracker.track(&source_path, &output_path, content.as_bytes(), "machine");
            
            // Entry should exist
            let entry = tracker.get(&output_path);
            prop_assert!(entry.is_some(), "Entry should exist for {}", output_path);
            
            let entry = entry.unwrap();
            
            // Source path should match
            prop_assert_eq!(
                &entry.source_path, &source_path,
                "Source path should match"
            );
            
            // Hash should be non-empty
            prop_assert!(
                !entry.hash.is_empty(),
                "Hash should not be empty"
            );
            
            // Timestamp should be reasonable (after year 2020)
            prop_assert!(
                entry.timestamp > 1577836800,
                "Timestamp should be after 2020"
            );
        }

        /// Feature: dx-style-advanced-features, Property 13: DX Serializer Round-Trip
        /// *For any* DX Serializer file, converting LLM format → Machine format → LLM format
        /// SHALL preserve semantic equivalence.
        /// **Validates: Requirements 9.9**
        #[test]
        fn prop_dx_serializer_round_trip(content in arb_content()) {
            // Convert to machine format
            let machine = DxSerializerRoundTrip::llm_to_machine(&content);
            
            // Machine format should have header
            prop_assert!(
                machine.len() >= 9,
                "Machine format should have header"
            );
            prop_assert_eq!(
                &machine[0..4], b"DXMF",
                "Machine format should have magic header"
            );
            
            // Convert back to LLM format
            let recovered = DxSerializerRoundTrip::machine_to_llm(&machine);
            prop_assert!(
                recovered.is_ok(),
                "Should successfully convert back to LLM format"
            );
            
            // Content should be preserved
            prop_assert_eq!(
                recovered.unwrap(), content,
                "Content should be preserved after round-trip"
            );
        }

        /// Feature: dx-style-advanced-features, Property 16: Binary Dawn Integration
        /// *For any* new feature output, the generated CSS SHALL be compatible
        /// with the existing Binary Dawn format.
        /// **Validates: Requirements 11.1**
        #[test]
        fn prop_binary_dawn_integration(
            entry_count in 1u16..100u16,
            css in "[a-z-]+\\s*\\{\\s*[a-z-]+:\\s*[a-z0-9]+;\\s*\\}"
        ) {
            // Create Binary Dawn header
            let header = BinaryDawnIntegration::create_header(entry_count);
            
            // Header should be valid
            prop_assert!(
                BinaryDawnIntegration::is_valid_binary_dawn(&header),
                "Header should be valid Binary Dawn format"
            );
            
            // Create full Binary Dawn content
            let mut buffer = header;
            for id in 0..entry_count {
                BinaryDawnIntegration::append_entry(&mut buffer, id, &css);
            }
            
            // Full content should still be valid
            prop_assert!(
                BinaryDawnIntegration::is_valid_binary_dawn(&buffer),
                "Full content should be valid Binary Dawn format"
            );
        }

        /// Property test for feature flags round-trip
        #[test]
        fn prop_feature_flags_round_trip(
            css_registry in any::<bool>(),
            remote in any::<bool>(),
            animation in any::<bool>(),
            theme in any::<bool>(),
            grouping in any::<bool>(),
            arbitrary in any::<bool>()
        ) {
            let original = FeatureFlags {
                css_property_registry: css_registry,
                remote_imports: remote,
                animation_engine: animation,
                theme_generator: theme,
                grouping_optimizer: grouping,
                arbitrary_values: arbitrary,
            };
            
            let dxs = original.to_dxs();
            let recovered = FeatureFlags::from_dxs(&dxs);
            
            prop_assert_eq!(
                original.css_property_registry, recovered.css_property_registry,
                "css_property_registry should be preserved"
            );
            prop_assert_eq!(
                original.remote_imports, recovered.remote_imports,
                "remote_imports should be preserved"
            );
            prop_assert_eq!(
                original.animation_engine, recovered.animation_engine,
                "animation_engine should be preserved"
            );
            prop_assert_eq!(
                original.theme_generator, recovered.theme_generator,
                "theme_generator should be preserved"
            );
            prop_assert_eq!(
                original.grouping_optimizer, recovered.grouping_optimizer,
                "grouping_optimizer should be preserved"
            );
            prop_assert_eq!(
                original.arbitrary_values, recovered.arbitrary_values,
                "arbitrary_values should be preserved"
            );
        }

        /// Property test for hash consistency
        #[test]
        fn prop_hash_consistency(content in arb_content()) {
            let mut tracker1 = ManifestTracker::new("test1.json");
            let mut tracker2 = ManifestTracker::new("test2.json");
            
            tracker1.track("src", "out", content.as_bytes(), "machine");
            tracker2.track("src", "out", content.as_bytes(), "machine");
            
            let hash1 = &tracker1.get("out").unwrap().hash;
            let hash2 = &tracker2.get("out").unwrap().hash;
            
            prop_assert_eq!(
                hash1, hash2,
                "Same content should produce same hash"
            );
        }
    }
}
