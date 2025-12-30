//! Memory Mapper
//!
//! Zero-copy file mapping for efficient scanning.

use crate::error::{Result, SecurityError};
use memmap2::Mmap;
use std::path::{Path, PathBuf};

/// Memory-mapped file
pub struct MappedFile {
    /// Path to the mapped file
    pub path: PathBuf,
    /// Memory-mapped data
    pub data: Mmap,
    /// File size in bytes
    pub size: usize,
}

/// Memory-mapped directory
pub struct MappedDirectory {
    /// Files in the directory
    pub files: Vec<MappedFile>,
}

/// Mapping statistics
#[derive(Debug, Clone, Default)]
pub struct MapStats {
    pub files_mapped: usize,
    pub total_bytes: usize,
    pub failed_maps: usize,
}

/// Memory mapper for zero-copy file access
pub struct MemoryMapper {
    stats: MapStats,
}

impl MemoryMapper {
    /// Create a new memory mapper
    pub fn new() -> Self {
        Self {
            stats: MapStats::default(),
        }
    }

    /// Map a file into memory
    pub fn map_file(&mut self, path: &Path) -> Result<MappedFile> {
        let file = std::fs::File::open(path).map_err(|e| SecurityError::MapError {
            path: path.to_path_buf(),
            source: e,
        })?;

        let mmap = unsafe {
            Mmap::map(&file).map_err(|e| SecurityError::MapError {
                path: path.to_path_buf(),
                source: e,
            })?
        };

        let size = mmap.len();
        self.stats.files_mapped += 1;
        self.stats.total_bytes += size;

        Ok(MappedFile {
            path: path.to_path_buf(),
            data: mmap,
            size,
        })
    }

    /// Map entire directory recursively
    pub fn map_directory(&mut self, path: &Path) -> Result<MappedDirectory> {
        let mut files = Vec::new();

        fn walk_dir(
            mapper: &mut MemoryMapper,
            dir: &Path,
            files: &mut Vec<MappedFile>,
        ) -> Result<()> {
            for entry in std::fs::read_dir(dir)? {
                let entry = entry?;
                let path = entry.path();

                if path.is_dir() {
                    walk_dir(mapper, &path, files)?;
                } else if path.is_file() {
                    match mapper.map_file(&path) {
                        Ok(mapped) => files.push(mapped),
                        Err(_) => mapper.stats.failed_maps += 1,
                    }
                }
            }
            Ok(())
        }

        walk_dir(self, path, &mut files)?;
        Ok(MappedDirectory { files })
    }

    /// Get mapping statistics
    pub fn stats(&self) -> &MapStats {
        &self.stats
    }
}

impl Default for MemoryMapper {
    fn default() -> Self {
        Self::new()
    }
}
