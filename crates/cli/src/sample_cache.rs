//! Sample Data Caching
//!
//! Provides caching for sample data generation to avoid repeated API calls
//! and processing. Samples are cached to the .dx/cache directory with
//! configurable TTL.

use anyhow::{Context, Result};
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use crate::dx_dir::DxDir;

/// Default cache TTL: 1 hour
const DEFAULT_CACHE_TTL_SECS: u64 = 3600;

/// Cache entry with metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CacheEntry<T> {
    /// The cached data
    pub data: T,
    /// When the cache was created
    pub created_at: u64,
    /// TTL in seconds
    pub ttl_secs: u64,
}

impl<T> CacheEntry<T> {
    /// Create a new cache entry with default TTL
    pub fn new(data: T) -> Self {
        Self {
            data,
            created_at: SystemTime::now()
                .duration_since(SystemTime::UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs(),
            ttl_secs: DEFAULT_CACHE_TTL_SECS,
        }
    }

    /// Create a new cache entry with custom TTL
    #[allow(dead_code)]
    pub fn with_ttl(data: T, ttl: Duration) -> Self {
        Self {
            data,
            created_at: SystemTime::now()
                .duration_since(SystemTime::UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs(),
            ttl_secs: ttl.as_secs(),
        }
    }

    /// Check if the cache entry is still valid
    pub fn is_valid(&self) -> bool {
        let now = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();
        now < self.created_at + self.ttl_secs
    }
}

/// Sample cache manager
pub struct SampleCache {
    cache_dir: PathBuf,
}

impl SampleCache {
    /// Create a new sample cache manager
    pub fn new() -> Result<Self> {
        let project_root = std::env::current_dir()?;
        let dx_dir = DxDir::new(&project_root);

        // Ensure cache directory exists
        let cache_dir = dx_dir.cache();
        std::fs::create_dir_all(&cache_dir)?;

        Ok(Self { cache_dir })
    }

    /// Create a sample cache with a specific cache directory
    #[allow(dead_code)]
    pub fn with_dir(cache_dir: impl AsRef<Path>) -> Result<Self> {
        let cache_dir = cache_dir.as_ref().to_path_buf();
        std::fs::create_dir_all(&cache_dir)?;
        Ok(Self { cache_dir })
    }

    /// Get the cache file path for a given key
    fn cache_path(&self, key: &str) -> PathBuf {
        self.cache_dir.join(format!("{}.json", key))
    }

    /// Get cached data if valid
    pub fn get<T: DeserializeOwned>(&self, key: &str) -> Option<T> {
        let path = self.cache_path(key);
        if !path.exists() {
            return None;
        }

        let content = std::fs::read_to_string(&path).ok()?;
        let entry: CacheEntry<T> = serde_json::from_str(&content).ok()?;

        if entry.is_valid() {
            Some(entry.data)
        } else {
            // Cache expired, remove it
            let _ = std::fs::remove_file(&path);
            None
        }
    }

    /// Set cached data with default TTL
    pub fn set<T: Serialize>(&self, key: &str, data: &T) -> Result<()> {
        let entry = CacheEntry::new(data);
        let content = serde_json::to_string_pretty(&entry)?;
        let path = self.cache_path(key);
        std::fs::write(&path, content)
            .with_context(|| format!("Failed to write cache file: {}", path.display()))?;
        Ok(())
    }

    /// Set cached data with custom TTL
    #[allow(dead_code)]
    pub fn set_with_ttl<T: Serialize>(&self, key: &str, data: &T, ttl: Duration) -> Result<()> {
        let entry = CacheEntry::with_ttl(data, ttl);
        let content = serde_json::to_string_pretty(&entry)?;
        let path = self.cache_path(key);
        std::fs::write(&path, content)
            .with_context(|| format!("Failed to write cache file: {}", path.display()))?;
        Ok(())
    }

    /// Clear a specific cache entry
    #[allow(dead_code)]
    pub fn clear(&self, key: &str) -> Result<()> {
        let path = self.cache_path(key);
        if path.exists() {
            std::fs::remove_file(&path)?;
        }
        Ok(())
    }

    /// Clear all sample caches
    #[allow(dead_code)]
    pub fn clear_all(&self) -> Result<()> {
        for entry in std::fs::read_dir(&self.cache_dir)? {
            let entry = entry?;
            let path = entry.path();
            if path.extension().map(|e| e == "json").unwrap_or(false) {
                let _ = std::fs::remove_file(&path);
            }
        }
        Ok(())
    }
}

/// Cache keys for different sample types
pub mod cache_keys {
    /// Icon samples cache key
    pub const ICON_SAMPLES: &str = "icon_samples";
    /// Font samples cache key
    pub const FONT_SAMPLES: &str = "font_samples";
    /// Media samples cache key
    pub const MEDIA_SAMPLES: &str = "media_samples";
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn test_cache_entry_validity() {
        let entry = CacheEntry::new("test data");
        assert!(entry.is_valid());
    }

    #[test]
    fn test_cache_entry_expired() {
        let entry = CacheEntry {
            data: "test data",
            created_at: 0, // Very old timestamp
            ttl_secs: 1,
        };
        assert!(!entry.is_valid());
    }

    #[test]
    fn test_sample_cache_set_get() {
        let temp_dir = TempDir::new().unwrap();
        let cache = SampleCache::with_dir(temp_dir.path()).unwrap();

        let data = vec!["item1", "item2", "item3"];
        cache.set("test_key", &data).unwrap();

        let retrieved: Vec<String> = cache.get("test_key").unwrap();
        assert_eq!(retrieved, data);
    }

    #[test]
    fn test_sample_cache_missing_key() {
        let temp_dir = TempDir::new().unwrap();
        let cache = SampleCache::with_dir(temp_dir.path()).unwrap();

        let result: Option<Vec<String>> = cache.get("nonexistent");
        assert!(result.is_none());
    }

    #[test]
    fn test_sample_cache_clear() {
        let temp_dir = TempDir::new().unwrap();
        let cache = SampleCache::with_dir(temp_dir.path()).unwrap();

        cache.set("test_key", &"data").unwrap();
        cache.clear("test_key").unwrap();

        let result: Option<String> = cache.get("test_key");
        assert!(result.is_none());
    }
}
