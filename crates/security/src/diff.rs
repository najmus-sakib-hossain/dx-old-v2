//! XOR Differential Scanner
//!
//! Incremental scanning using Blake3 hashing and XOR change detection.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

/// Cached scan result
#[derive(Debug, Clone)]
pub struct ScanResult {
    /// File hash
    pub hash: [u8; 32],
    /// Cached findings count
    pub findings_count: usize,
}

/// Differential scanner with Blake3 hashing
pub struct DifferentialScanner {
    cache: HashMap<PathBuf, ScanResult>,
}

impl DifferentialScanner {
    /// Create a new differential scanner
    pub fn new() -> Self {
        Self {
            cache: HashMap::new(),
        }
    }

    /// Compute Blake3 hash of data
    pub fn hash(data: &[u8]) -> [u8; 32] {
        *blake3::hash(data).as_bytes()
    }

    /// Check if file has changed since last scan using XOR comparison
    pub fn has_changed(&self, path: &Path, data: &[u8]) -> bool {
        let new_hash = Self::hash(data);

        match self.cache.get(path) {
            Some(cached) => {
                // XOR comparison for O(1) change detection
                let mut diff = 0u8;
                for i in 0..32 {
                    diff |= cached.hash[i] ^ new_hash[i];
                }
                diff != 0
            }
            None => true, // Not in cache, consider changed
        }
    }

    /// Update cache with new hash
    pub fn update_cache(&mut self, path: &Path, hash: [u8; 32], findings_count: usize) {
        self.cache.insert(
            path.to_path_buf(),
            ScanResult {
                hash,
                findings_count,
            },
        );
    }

    /// Get cached result if unchanged
    pub fn get_cached(&self, path: &Path) -> Option<&ScanResult> {
        self.cache.get(path)
    }

    /// Clear the cache
    pub fn clear_cache(&mut self) {
        self.cache.clear();
    }

    /// Get cache size
    pub fn cache_size(&self) -> usize {
        self.cache.len()
    }
}

impl Default for DifferentialScanner {
    fn default() -> Self {
        Self::new()
    }
}
