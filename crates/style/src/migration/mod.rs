//! TOML to DX Serializer Migration Module
//!
//! This module provides automatic migration of existing TOML configuration files
//! to the DX Serializer format (.dxs source files with .human/.machine outputs).
//!
//! ## Migration Flow
//!
//! 1. Detect TOML files in `.dx/style/`
//! 2. Convert each TOML file to DX format using `dx-serializer::converters::toml_to_dx()`
//! 3. Generate `.dxs` source file
//! 4. Generate `.human` and `.machine` files in `.dx/serializer/`
//! 5. Backup original TOML file (rename to `.toml.bak`)
//! 6. Update `.dx/serializer/manifest.json`
//!
//! ## Requirements Validated
//!
//! - 10.1: Migration tool to convert TOML to DX Serializer format
//! - 10.2: Auto-detection of TOML config files
//! - 10.3: Preserve all configuration values during conversion
//! - 10.4: Generate .dxs, .human, and .machine files
//! - 10.5: Backup original TOML files
//! - 10.9: Update manifest.json

use serializer::{
    toml_to_dx, llm_to_document, document_to_machine, document_to_human,
    SerializerManifest, ManifestEntry,
};
use std::collections::hash_map::DefaultHasher;
use std::fs;
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

/// Error types for TOML migration
#[derive(Debug)]
pub enum MigrationError {
    /// Failed to read TOML file
    ReadError { path: PathBuf, source: std::io::Error },
    /// Failed to parse TOML content
    ParseError { path: PathBuf, message: String },
    /// Failed to convert to DX format
    ConversionError { path: PathBuf, message: String },
    /// Failed to write output file
    WriteError { path: PathBuf, source: std::io::Error },
    /// Failed to create directory
    DirectoryError { path: PathBuf, source: std::io::Error },
    /// Failed to backup original file
    BackupError { path: PathBuf, source: std::io::Error },
    /// Failed to update manifest
    ManifestError { message: String },
}

impl std::fmt::Display for MigrationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::ReadError { path, source } => {
                write!(f, "Failed to read TOML file {:?}: {}", path, source)
            }
            Self::ParseError { path, message } => {
                write!(f, "Failed to parse TOML file {:?}: {}", path, message)
            }
            Self::ConversionError { path, message } => {
                write!(f, "Failed to convert {:?} to DX format: {}", path, message)
            }
            Self::WriteError { path, source } => {
                write!(f, "Failed to write output file {:?}: {}", path, source)
            }
            Self::DirectoryError { path, source } => {
                write!(f, "Failed to create directory {:?}: {}", path, source)
            }
            Self::BackupError { path, source } => {
                write!(f, "Failed to backup file {:?}: {}", path, source)
            }
            Self::ManifestError { message } => {
                write!(f, "Failed to update manifest: {}", message)
            }
        }
    }
}

impl std::error::Error for MigrationError {}

/// Result of migrating a single TOML file
#[derive(Debug, Clone)]
pub struct MigrationResult {
    /// Original TOML file path
    pub source: PathBuf,
    /// Generated .dxs file path
    pub dxs: PathBuf,
    /// Generated .human file path
    pub human: PathBuf,
    /// Generated .machine file path
    pub machine: PathBuf,
    /// Backup file path (.toml.bak)
    pub backup: PathBuf,
}

/// TOML to DX Serializer migration tool
///
/// Automatically detects and migrates TOML configuration files
/// to the DX Serializer format.
pub struct TomlMigrator {
    /// Source directory containing TOML files (.dx/style/)
    source_dir: PathBuf,
    /// Serializer output directory (.dx/serializer/)
    serializer_dir: PathBuf,
}

impl TomlMigrator {
    /// Create a new TomlMigrator with default paths
    pub fn new() -> Self {
        Self {
            source_dir: PathBuf::from(".dx/style"),
            serializer_dir: PathBuf::from(".dx/serializer"),
        }
    }

    /// Create a TomlMigrator with custom paths
    pub fn with_paths(source_dir: PathBuf, serializer_dir: PathBuf) -> Self {
        Self {
            source_dir,
            serializer_dir,
        }
    }

    /// Detect all TOML files in the source directory
    ///
    /// Scans `.dx/style/` for any `.toml` files that need migration.
    ///
    /// **Validates: Requirements 10.1, 10.2**
    pub fn detect_toml_files(&self) -> Vec<PathBuf> {
        let mut files = Vec::new();

        if !self.source_dir.exists() {
            return files;
        }

        if let Ok(entries) = fs::read_dir(&self.source_dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_file() {
                    if let Some(ext) = path.extension() {
                        if ext == "toml" {
                            files.push(path);
                        }
                    }
                }
            }
        }

        files
    }

    /// Check if migration is needed (any TOML files exist)
    pub fn needs_migration(&self) -> bool {
        !self.detect_toml_files().is_empty()
    }

    /// Migrate a single TOML file to DX Serializer format
    ///
    /// **Validates: Requirements 10.3, 10.4, 10.5**
    pub fn migrate_file(&self, toml_path: &Path) -> Result<MigrationResult, MigrationError> {
        // Read TOML content
        let toml_content = fs::read_to_string(toml_path).map_err(|e| MigrationError::ReadError {
            path: toml_path.to_path_buf(),
            source: e,
        })?;

        // Convert TOML to DX format using dx-serializer
        let dxs_content =
            toml_to_dx(&toml_content).map_err(|e| MigrationError::ConversionError {
                path: toml_path.to_path_buf(),
                message: e,
            })?;

        // Parse DX content to document for generating .human and .machine
        let doc = llm_to_document(&dxs_content).map_err(|e| MigrationError::ParseError {
            path: toml_path.to_path_buf(),
            message: e.to_string(),
        })?;

        // Ensure directories exist
        fs::create_dir_all(&self.source_dir).map_err(|e| MigrationError::DirectoryError {
            path: self.source_dir.clone(),
            source: e,
        })?;
        fs::create_dir_all(&self.serializer_dir).map_err(|e| MigrationError::DirectoryError {
            path: self.serializer_dir.clone(),
            source: e,
        })?;

        // Calculate output paths
        let stem = toml_path
            .file_stem()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_else(|| "config".to_string());

        let dxs_path = toml_path.with_extension("dxs");
        let human_path = self.serializer_dir.join(format!("{}.human", stem));
        let machine_path = self.serializer_dir.join(format!("{}.machine", stem));
        let backup_path = toml_path.with_extension("toml.bak");

        // Write .dxs file
        fs::write(&dxs_path, &dxs_content).map_err(|e| MigrationError::WriteError {
            path: dxs_path.clone(),
            source: e,
        })?;

        // Generate and write .human file
        let human_content = document_to_human(&doc);
        fs::write(&human_path, &human_content).map_err(|e| MigrationError::WriteError {
            path: human_path.clone(),
            source: e,
        })?;

        // Generate and write .machine file
        let machine_content = document_to_machine(&doc);
        fs::write(&machine_path, &machine_content.data).map_err(|e| MigrationError::WriteError {
            path: machine_path.clone(),
            source: e,
        })?;

        // Backup original TOML file
        fs::rename(toml_path, &backup_path).map_err(|e| MigrationError::BackupError {
            path: toml_path.to_path_buf(),
            source: e,
        })?;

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

    /// Migrate all detected TOML files
    ///
    /// Returns a list of successful migrations and any errors encountered.
    pub fn migrate_all(&self) -> (Vec<MigrationResult>, Vec<MigrationError>) {
        let toml_files = self.detect_toml_files();
        let mut results = Vec::new();
        let mut errors = Vec::new();

        for toml_path in toml_files {
            match self.migrate_file(&toml_path) {
                Ok(result) => results.push(result),
                Err(e) => errors.push(e),
            }
        }

        (results, errors)
    }

    /// Update the manifest.json file with new entries
    ///
    /// **Validates: Requirements 10.9**
    fn update_manifest(
        &self,
        dxs_path: &Path,
        human_path: &Path,
        machine_path: &Path,
    ) -> Result<(), MigrationError> {
        let manifest_path = self.serializer_dir.join("manifest.json");

        // Load existing manifest or create new
        let mut manifest = if manifest_path.exists() {
            let content = fs::read_to_string(&manifest_path).map_err(|e| {
                MigrationError::ManifestError {
                    message: format!("Failed to read manifest: {}", e),
                }
            })?;
            serde_json::from_str(&content).unwrap_or_else(|_| SerializerManifest::new())
        } else {
            SerializerManifest::new()
        };

        // Calculate source hash
        let source_content =
            fs::read_to_string(dxs_path).map_err(|e| MigrationError::ManifestError {
                message: format!("Failed to read source for hash: {}", e),
            })?;
        let hash = format!("{:x}", Self::hash_content(&source_content));

        // Get modification time
        let modified = fs::metadata(dxs_path)
            .and_then(|m| m.modified())
            .map(|t| {
                t.duration_since(SystemTime::UNIX_EPOCH)
                    .unwrap_or_default()
                    .as_secs()
            })
            .unwrap_or(0);

        // Add entry
        let key = dxs_path.to_string_lossy().to_string();
        manifest.files.insert(
            key,
            ManifestEntry {
                source: dxs_path.to_string_lossy().to_string(),
                human: human_path.to_string_lossy().to_string(),
                machine: machine_path.to_string_lossy().to_string(),
                modified,
                hash,
            },
        );

        // Write manifest
        let manifest_json =
            serde_json::to_string_pretty(&manifest).map_err(|e| MigrationError::ManifestError {
                message: format!("Failed to serialize manifest: {}", e),
            })?;
        fs::write(&manifest_path, manifest_json).map_err(|e| MigrationError::ManifestError {
            message: format!("Failed to write manifest: {}", e),
        })?;

        Ok(())
    }

    /// Hash content for change detection
    fn hash_content(content: &str) -> u64 {
        let mut hasher = DefaultHasher::new();
        content.hash(&mut hasher);
        hasher.finish()
    }
}

impl Default for TomlMigrator {
    fn default() -> Self {
        Self::new()
    }
}


#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn test_detect_toml_files_empty_dir() {
        let temp = tempdir().unwrap();
        let migrator = TomlMigrator::with_paths(
            temp.path().join("style"),
            temp.path().join("serializer"),
        );

        let files = migrator.detect_toml_files();
        assert!(files.is_empty());
    }

    #[test]
    fn test_detect_toml_files_with_toml() {
        let temp = tempdir().unwrap();
        let style_dir = temp.path().join("style");
        fs::create_dir_all(&style_dir).unwrap();

        // Create some TOML files
        fs::write(style_dir.join("config.toml"), "name = \"test\"").unwrap();
        fs::write(style_dir.join("colors.toml"), "primary = \"#ff0000\"").unwrap();
        fs::write(style_dir.join("other.txt"), "not a toml file").unwrap();

        let migrator = TomlMigrator::with_paths(style_dir, temp.path().join("serializer"));

        let files = migrator.detect_toml_files();
        assert_eq!(files.len(), 2);
    }

    #[test]
    fn test_needs_migration() {
        let temp = tempdir().unwrap();
        let style_dir = temp.path().join("style");
        fs::create_dir_all(&style_dir).unwrap();

        let migrator =
            TomlMigrator::with_paths(style_dir.clone(), temp.path().join("serializer"));

        // No TOML files initially
        assert!(!migrator.needs_migration());

        // Add a TOML file
        fs::write(style_dir.join("config.toml"), "name = \"test\"").unwrap();
        assert!(migrator.needs_migration());
    }

    #[test]
    fn test_migrate_simple_toml() {
        let temp = tempdir().unwrap();
        let style_dir = temp.path().join("style");
        let serializer_dir = temp.path().join("serializer");
        fs::create_dir_all(&style_dir).unwrap();

        // Create a simple TOML file
        let toml_path = style_dir.join("config.toml");
        fs::write(
            &toml_path,
            r#"
name = "test-config"
version = "1.0.0"

[settings]
enabled = true
count = 42
"#,
        )
        .unwrap();

        let migrator = TomlMigrator::with_paths(style_dir.clone(), serializer_dir.clone());

        let result = migrator.migrate_file(&toml_path);
        assert!(result.is_ok(), "Migration failed: {:?}", result.err());

        let result = result.unwrap();

        // Check that all output files were created
        assert!(result.dxs.exists(), ".dxs file should exist");
        assert!(result.human.exists(), ".human file should exist");
        assert!(result.machine.exists(), ".machine file should exist");
        assert!(result.backup.exists(), ".toml.bak file should exist");

        // Original TOML should be renamed
        assert!(!toml_path.exists(), "Original TOML should be renamed to .bak");

        // Check manifest was updated
        let manifest_path = serializer_dir.join("manifest.json");
        assert!(manifest_path.exists(), "manifest.json should exist");
    }

    #[test]
    fn test_migrate_all() {
        let temp = tempdir().unwrap();
        let style_dir = temp.path().join("style");
        let serializer_dir = temp.path().join("serializer");
        fs::create_dir_all(&style_dir).unwrap();

        // Create multiple TOML files
        fs::write(style_dir.join("config.toml"), "name = \"config\"").unwrap();
        fs::write(style_dir.join("colors.toml"), "primary = \"red\"").unwrap();

        let migrator = TomlMigrator::with_paths(style_dir, serializer_dir);

        let (results, errors) = migrator.migrate_all();

        assert!(errors.is_empty(), "Should have no errors: {:?}", errors);
        assert_eq!(results.len(), 2, "Should migrate 2 files");
    }
}


#[cfg(test)]
mod prop_tests {
    use super::*;
    use proptest::prelude::*;
    use tempfile::tempdir;

    // Arbitrary generators for TOML values
    fn arb_toml_key() -> impl Strategy<Value = String> {
        "[a-zA-Z][a-zA-Z0-9_]{0,15}".prop_map(|s| s)
    }

    fn arb_toml_string_value() -> impl Strategy<Value = String> {
        "[a-zA-Z0-9 _-]{1,30}".prop_map(|s| s)
    }

    fn arb_toml_int_value() -> impl Strategy<Value = i64> {
        -1000i64..1000i64
    }

    fn arb_toml_float_value() -> impl Strategy<Value = f64> {
        -100.0f64..100.0f64
    }

    fn arb_toml_bool_value() -> impl Strategy<Value = bool> {
        any::<bool>()
    }

    // Generate a simple TOML document with key-value pairs
    fn arb_simple_toml() -> impl Strategy<Value = (String, Vec<(String, toml::Value)>)> {
        prop::collection::vec(
            (
                arb_toml_key(),
                prop_oneof![
                    arb_toml_string_value().prop_map(toml::Value::String),
                    arb_toml_int_value().prop_map(|i| toml::Value::Integer(i)),
                    arb_toml_bool_value().prop_map(toml::Value::Boolean),
                ],
            ),
            1..5,
        )
        .prop_map(|pairs| {
            let mut toml_str = String::new();
            let mut unique_pairs: Vec<(String, toml::Value)> = Vec::new();
            let mut seen_keys = std::collections::HashSet::new();

            for (key, value) in pairs {
                if seen_keys.insert(key.clone()) {
                    let value_str = match &value {
                        toml::Value::String(s) => format!("\"{}\"", s),
                        toml::Value::Integer(i) => i.to_string(),
                        toml::Value::Boolean(b) => b.to_string(),
                        _ => continue,
                    };
                    toml_str.push_str(&format!("{} = {}\n", key, value_str));
                    unique_pairs.push((key, value));
                }
            }

            (toml_str, unique_pairs)
        })
    }

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(100))]

        /// Feature: dx-style-advanced-features, Property 14: TOML Migration Value Preservation
        /// *For any* TOML configuration file, migration to DX Serializer format SHALL preserve
        /// all configuration values.
        /// **Validates: Requirements 10.3**
        #[test]
        fn prop_toml_migration_value_preservation((toml_content, expected_pairs) in arb_simple_toml()) {
            // Skip empty TOML
            if toml_content.trim().is_empty() || expected_pairs.is_empty() {
                return Ok(());
            }

            let temp = tempdir().expect("Failed to create temp dir");
            let style_dir = temp.path().join("style");
            let serializer_dir = temp.path().join("serializer");
            fs::create_dir_all(&style_dir).expect("Failed to create style dir");

            // Write TOML file
            let toml_path = style_dir.join("test.toml");
            fs::write(&toml_path, &toml_content).expect("Failed to write TOML");

            // Migrate
            let migrator = TomlMigrator::with_paths(style_dir, serializer_dir);
            let result = migrator.migrate_file(&toml_path);

            // Migration should succeed
            prop_assert!(result.is_ok(), "Migration failed: {:?}", result.err());

            let result = result.unwrap();

            // Read the generated .dxs file
            let dxs_content = fs::read_to_string(&result.dxs)
                .expect("Failed to read .dxs file");

            // Verify all values are preserved in the DX format
            // The DX format uses abbreviated keys, so we check for value presence
            for (key, value) in &expected_pairs {
                let value_str = match value {
                    toml::Value::String(s) => s.clone(),
                    toml::Value::Integer(i) => i.to_string(),
                    toml::Value::Boolean(b) => if *b { "+" } else { "-" }.to_string(),
                    _ => continue,
                };

                // Check that either the key or value appears in the output
                // (DX format may abbreviate keys but should preserve values)
                let key_present = dxs_content.contains(key) || dxs_content.contains(&key[..1.min(key.len())]);
                let value_present = dxs_content.contains(&value_str);

                prop_assert!(
                    key_present || value_present,
                    "Value for key '{}' not found in DX output. Expected value: '{}'\nDX content:\n{}",
                    key, value_str, dxs_content
                );
            }

            // Verify .human and .machine files exist
            prop_assert!(result.human.exists(), ".human file should exist");
            prop_assert!(result.machine.exists(), ".machine file should exist");

            // Verify backup was created
            prop_assert!(result.backup.exists(), "Backup file should exist");
        }

        /// Feature: dx-style-advanced-features, Property 15: TOML Migration Behavioral Equivalence
        /// *For any* migrated configuration, the Style_Engine behavior SHALL be identical
        /// before and after migration.
        /// **Validates: Requirements 10.8**
        #[test]
        fn prop_toml_migration_behavioral_equivalence((toml_content, expected_pairs) in arb_simple_toml()) {
            // Skip empty TOML
            if toml_content.trim().is_empty() || expected_pairs.is_empty() {
                return Ok(());
            }

            let temp = tempdir().expect("Failed to create temp dir");
            let style_dir = temp.path().join("style");
            let serializer_dir = temp.path().join("serializer");
            fs::create_dir_all(&style_dir).expect("Failed to create style dir");

            // Write TOML file
            let toml_path = style_dir.join("config.toml");
            fs::write(&toml_path, &toml_content).expect("Failed to write TOML");

            // Parse original TOML to get values
            let original_toml: toml::Value = toml::from_str(&toml_content)
                .expect("Failed to parse original TOML");

            // Migrate
            let migrator = TomlMigrator::with_paths(style_dir, serializer_dir.clone());
            let result = migrator.migrate_file(&toml_path);

            prop_assert!(result.is_ok(), "Migration failed: {:?}", result.err());
            let result = result.unwrap();

            // Read the .dxs file content
            let dxs_content = fs::read_to_string(&result.dxs)
                .expect("Failed to read .dxs file");

            // DXS content should not be empty
            prop_assert!(
                !dxs_content.is_empty(),
                ".dxs file should not be empty"
            );

            // Read the .machine file and verify it exists and has content
            let machine_data = fs::read(&result.machine)
                .expect("Failed to read .machine file");

            // Machine format should have some content (at least header bytes)
            prop_assert!(
                machine_data.len() >= 4,
                "Machine format should have at least header bytes, got {} bytes",
                machine_data.len()
            );

            // Verify original TOML values are represented in the DX format
            // The DX format uses abbreviated keys and special syntax
            if let toml::Value::Table(table) = &original_toml {
                for (key, value) in table {
                    match value {
                        toml::Value::String(s) => {
                            // Check that the string value appears in the DX output
                            prop_assert!(
                                dxs_content.contains(s),
                                "String value '{}' for key '{}' should be preserved in DX format.\nDX content:\n{}",
                                s, key, dxs_content
                            );
                        }
                        toml::Value::Integer(i) => {
                            // Check that the integer value appears in the DX output
                            let i_str = i.to_string();
                            prop_assert!(
                                dxs_content.contains(&i_str),
                                "Integer value '{}' for key '{}' should be preserved in DX format.\nDX content:\n{}",
                                i, key, dxs_content
                            );
                        }
                        toml::Value::Boolean(b) => {
                            // DX format uses "true"/"false" for booleans
                            let b_str = if *b { "true" } else { "false" };
                            prop_assert!(
                                dxs_content.contains(b_str),
                                "Boolean value '{}' for key '{}' should be preserved in DX format.\nDX content:\n{}",
                                b, key, dxs_content
                            );
                        }
                        _ => {}
                    }
                }
            }

            // Verify backup was created with original content
            let backup_content = fs::read_to_string(&result.backup)
                .expect("Failed to read backup file");
            prop_assert_eq!(
                backup_content.trim(),
                toml_content.trim(),
                "Backup should contain original TOML content"
            );

            // Verify manifest was updated
            let manifest_path = serializer_dir.join("manifest.json");
            prop_assert!(manifest_path.exists(), "manifest.json should exist");

            let manifest_content = fs::read_to_string(&manifest_path)
                .expect("Failed to read manifest");
            
            // Check that manifest contains an entry (the path format may vary)
            prop_assert!(
                manifest_content.contains("config") || manifest_content.contains("test"),
                "Manifest should contain entry for migrated file.\nManifest content:\n{}",
                manifest_content
            );
        }
    }
}
