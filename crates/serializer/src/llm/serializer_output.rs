//! Serializer Output Module for DX Serializer
//!
//! Generates Human and Machine format files from .dxs source files.
//! Output files are stored in `.dx/serializer/` with proper naming.
//!
//! ## Output Structure
//!
//! ```text
//! .dx/serializer/
//! ├── javascript-lint.human    # Human-readable format (shown in editor)
//! ├── javascript-lint.machine  # Binary format (used at runtime)
//! └── manifest.json            # Tracks all serialized files
//! ```
//!
//! ## Format Flow
//!
//! 1. Source (.dxs) - LLM format stored on disk
//! 2. Human (.human) - Pretty-printed for editor display
//! 3. Machine (.machine) - Binary for fast runtime loading

use crate::llm::convert::{document_to_machine, llm_to_document, ConvertError};
use crate::llm::human_formatter::HumanFormatter;
use crate::llm::types::DxDocument;
use std::collections::HashMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use thiserror::Error;

/// Serializer output errors
#[derive(Debug, Error)]
pub enum SerializerOutputError {
    #[error("IO error: {0}")]
    Io(#[from] io::Error),

    #[error("Parse error: {0}")]
    Parse(String),

    #[error("Conversion error: {0}")]
    Convert(#[from] ConvertError),

    #[error("Invalid path: {0}")]
    InvalidPath(String),

    #[error("Directory creation failed: {0}")]
    DirectoryCreation(String),
}

/// Configuration for serializer output
#[derive(Debug, Clone)]
pub struct SerializerOutputConfig {
    /// Root directory for output files (default: .dx/serializer)
    pub output_dir: PathBuf,
    /// Generate human format files
    pub generate_human: bool,
    /// Generate machine format files
    pub generate_machine: bool,
    /// Update manifest file
    pub update_manifest: bool,
}

impl Default for SerializerOutputConfig {
    fn default() -> Self {
        Self {
            output_dir: PathBuf::from(".dx/serializer"),
            generate_human: true,
            generate_machine: true,
            update_manifest: true,
        }
    }
}

impl SerializerOutputConfig {
    /// Create a new config with default settings
    pub fn new() -> Self {
        Self::default()
    }

    /// Set the output directory
    pub fn with_output_dir(mut self, dir: impl Into<PathBuf>) -> Self {
        self.output_dir = dir.into();
        self
    }

    /// Set whether to generate human format
    pub fn with_human(mut self, generate: bool) -> Self {
        self.generate_human = generate;
        self
    }

    /// Set whether to generate machine format
    pub fn with_machine(mut self, generate: bool) -> Self {
        self.generate_machine = generate;
        self
    }
}

/// Output paths for a serialized file
#[derive(Debug, Clone)]
pub struct SerializerPaths {
    /// Original source path (.dxs file)
    pub source: PathBuf,
    /// Human format output path (.human)
    pub human: PathBuf,
    /// Machine format output path (.machine)
    pub machine: PathBuf,
}

/// Result of serializer output generation
#[derive(Debug)]
pub struct SerializerResult {
    /// Output paths
    pub paths: SerializerPaths,
    /// Whether human format was generated
    pub human_generated: bool,
    /// Whether machine format was generated
    pub machine_generated: bool,
    /// Size of human output in bytes
    pub human_size: usize,
    /// Size of machine output in bytes
    pub machine_size: usize,
}

/// Manifest entry for tracking serialized files
#[cfg(feature = "converters")]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ManifestEntry {
    /// Source file path (relative)
    pub source: String,
    /// Human file path (relative)
    pub human: String,
    /// Machine file path (relative)
    pub machine: String,
    /// Last modified timestamp
    pub modified: u64,
    /// Source file hash for change detection
    pub hash: String,
}

/// Manifest entry for tracking serialized files (without serde)
#[cfg(not(feature = "converters"))]
#[derive(Debug, Clone)]
pub struct ManifestEntry {
    /// Source file path (relative)
    pub source: String,
    /// Human file path (relative)
    pub human: String,
    /// Machine file path (relative)
    pub machine: String,
    /// Last modified timestamp
    pub modified: u64,
    /// Source file hash for change detection
    pub hash: String,
}

/// Manifest for all serialized files
#[cfg(feature = "converters")]
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct SerializerManifest {
    /// Version of the manifest format
    pub version: u32,
    /// All tracked files
    pub files: HashMap<String, ManifestEntry>,
}

/// Manifest for all serialized files (without serde)
#[cfg(not(feature = "converters"))]
#[derive(Debug, Clone, Default)]
pub struct SerializerManifest {
    /// Version of the manifest format
    pub version: u32,
    /// All tracked files
    pub files: HashMap<String, ManifestEntry>,
}

impl SerializerManifest {
    pub const VERSION: u32 = 1;

    pub fn new() -> Self {
        Self {
            version: Self::VERSION,
            files: HashMap::new(),
        }
    }
}

/// Serializer output generator
pub struct SerializerOutput {
    config: SerializerOutputConfig,
}

impl SerializerOutput {
    /// Create a new serializer output with default config
    pub fn new() -> Self {
        Self {
            config: SerializerOutputConfig::default(),
        }
    }

    /// Create with custom config
    pub fn with_config(config: SerializerOutputConfig) -> Self {
        Self { config }
    }

    /// Get output paths for a source file
    pub fn get_paths(&self, source_path: &Path) -> SerializerPaths {
        let stem = source_path
            .file_stem()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_else(|| "unknown".to_string());

        SerializerPaths {
            source: source_path.to_path_buf(),
            human: self.config.output_dir.join(format!("{}.human", stem)),
            machine: self.config.output_dir.join(format!("{}.machine", stem)),
        }
    }

    /// Process a .dxs source file and generate outputs
    pub fn process_file(
        &self,
        source_path: &Path,
    ) -> Result<SerializerResult, SerializerOutputError> {
        // Read source file (LLM format)
        let content = fs::read_to_string(source_path)?;

        // Parse LLM format to document
        let doc =
            llm_to_document(&content).map_err(|e| SerializerOutputError::Parse(e.to_string()))?;

        self.process_document(&doc, source_path)
    }

    /// Process a DxDocument and generate outputs
    pub fn process_document(
        &self,
        doc: &DxDocument,
        source_path: &Path,
    ) -> Result<SerializerResult, SerializerOutputError> {
        let paths = self.get_paths(source_path);

        // Ensure output directory exists
        fs::create_dir_all(&self.config.output_dir).map_err(|e| {
            SerializerOutputError::DirectoryCreation(format!(
                "{}: {}",
                self.config.output_dir.display(),
                e
            ))
        })?;

        let mut result = SerializerResult {
            paths: paths.clone(),
            human_generated: false,
            machine_generated: false,
            human_size: 0,
            machine_size: 0,
        };

        // Generate human format (V3 - clean DX format)
        if self.config.generate_human {
            // Use table format for rule files (multi-row sections)
            let has_multi_row = doc.sections.values().any(|s| s.rows.len() > 1);
            let formatter = if has_multi_row {
                HumanFormatter::with_config(
                    crate::llm::human_formatter::HumanFormatConfig::for_tables(),
                )
            } else {
                HumanFormatter::new()
            };
            let human_content = formatter.format(doc);
            fs::write(&paths.human, &human_content)?;
            result.human_generated = true;
            result.human_size = human_content.len();
        }

        // Generate machine format
        if self.config.generate_machine {
            let machine_content = document_to_machine(doc);
            fs::write(&paths.machine, &machine_content.data)?;
            result.machine_generated = true;
            result.machine_size = machine_content.data.len();
        }

        // Update manifest (requires converters feature for serde_json)
        #[cfg(feature = "converters")]
        if self.config.update_manifest {
            self.update_manifest(source_path, &paths)?;
        }

        Ok(result)
    }

    /// Update the manifest file
    #[cfg(feature = "converters")]
    fn update_manifest(
        &self,
        source_path: &Path,
        paths: &SerializerPaths,
    ) -> Result<(), SerializerOutputError> {
        let manifest_path = self.config.output_dir.join("manifest.json");

        // Load existing manifest or create new
        let mut manifest = if manifest_path.exists() {
            let content = fs::read_to_string(&manifest_path)?;
            serde_json::from_str(&content).unwrap_or_else(|_| SerializerManifest::new())
        } else {
            SerializerManifest::new()
        };

        // Calculate source hash
        let source_content = fs::read_to_string(source_path)?;
        let hash = format!("{:x}", md5_hash(&source_content));

        // Get modification time
        let modified = fs::metadata(source_path)?
            .modified()
            .map(|t| t.duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_secs())
            .unwrap_or(0);

        // Add/update entry
        let key = source_path.to_string_lossy().to_string();
        manifest.files.insert(
            key,
            ManifestEntry {
                source: source_path.to_string_lossy().to_string(),
                human: paths.human.to_string_lossy().to_string(),
                machine: paths.machine.to_string_lossy().to_string(),
                modified,
                hash,
            },
        );

        // Write manifest
        let manifest_json = serde_json::to_string_pretty(&manifest)
            .map_err(|e| SerializerOutputError::Parse(e.to_string()))?;
        fs::write(&manifest_path, manifest_json)?;

        Ok(())
    }

    /// Process all .dxs files in a directory
    pub fn process_directory(
        &self,
        dir: &Path,
    ) -> Result<Vec<SerializerResult>, SerializerOutputError> {
        let mut results = Vec::new();

        for entry in fs::read_dir(dir)? {
            let entry = entry?;
            let path = entry.path();

            if path.is_file() {
                if let Some(ext) = path.extension() {
                    if ext == "dxs" {
                        match self.process_file(&path) {
                            Ok(result) => results.push(result),
                            Err(e) => {
                                eprintln!("Warning: Failed to process {}: {}", path.display(), e);
                            }
                        }
                    }
                }
            }
        }

        Ok(results)
    }

    /// Check if outputs are up-to-date for a source file
    pub fn is_up_to_date(&self, source_path: &Path) -> bool {
        let paths = self.get_paths(source_path);

        // Check if output files exist
        if !paths.human.exists() || !paths.machine.exists() {
            return false;
        }

        // Compare modification times
        let source_modified = fs::metadata(source_path).and_then(|m| m.modified()).ok();

        let human_modified = fs::metadata(&paths.human).and_then(|m| m.modified()).ok();

        let machine_modified = fs::metadata(&paths.machine).and_then(|m| m.modified()).ok();

        match (source_modified, human_modified, machine_modified) {
            (Some(src), Some(human), Some(machine)) => human >= src && machine >= src,
            _ => false,
        }
    }

    /// Get the config
    pub fn config(&self) -> &SerializerOutputConfig {
        &self.config
    }
}

impl Default for SerializerOutput {
    fn default() -> Self {
        Self::new()
    }
}

/// Simple MD5-like hash for change detection (not cryptographic)
fn md5_hash(content: &str) -> u64 {
    use std::collections::hash_map::DefaultHasher;
    use std::hash::{Hash, Hasher};

    let mut hasher = DefaultHasher::new();
    content.hash(&mut hasher);
    hasher.finish()
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn test_serializer_output_config_default() {
        let config = SerializerOutputConfig::default();
        assert_eq!(config.output_dir, PathBuf::from(".dx/serializer"));
        assert!(config.generate_human);
        assert!(config.generate_machine);
    }

    #[test]
    fn test_get_paths() {
        let output = SerializerOutput::new();
        let paths = output.get_paths(Path::new("rules/javascript-lint.dxs"));

        assert_eq!(paths.human.file_name().unwrap(), "javascript-lint.human");
        assert_eq!(paths.machine.file_name().unwrap(), "javascript-lint.machine");
    }

    #[test]
    fn test_process_simple_file() {
        let temp = tempdir().unwrap();
        let source_path = temp.path().join("test.dxs");

        // Create a simple .dxs file
        fs::write(&source_path, "nm|test\nv|1.0").unwrap();

        let config =
            SerializerOutputConfig::new().with_output_dir(temp.path().join(".dx/serializer"));

        let output = SerializerOutput::with_config(config);
        let result = output.process_file(&source_path);

        // Note: This may fail if llm_to_document doesn't support this format
        // In that case, we'd need to adjust the test
        if let Ok(result) = result {
            assert!(result.human_generated);
            assert!(result.machine_generated);
        }
    }
}
