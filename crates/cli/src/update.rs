//! Update Checker Module
//!
//! Provides functionality to check for newer versions of the CLI.
//! Includes caching to avoid excessive network requests.

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::time::{Duration, SystemTime};

/// Duration for which the update check cache is valid (24 hours)
const CACHE_DURATION: Duration = Duration::from_secs(24 * 60 * 60);

/// GitHub API URL for latest release
const UPDATE_CHECK_URL: &str = "https://api.github.com/repos/dx-org/dx/releases/latest";

/// Cached update check result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateCache {
    /// When the check was performed
    pub checked_at: SystemTime,
    /// The latest version found
    pub latest_version: String,
    /// URL to the release page (optional)
    pub release_url: Option<String>,
}

/// Result of an update check
#[derive(Debug, Clone)]
pub enum UpdateResult {
    /// Current version is up to date
    UpToDate,
    /// A newer version is available
    UpdateAvailable {
        current: String,
        latest: String,
        release_url: Option<String>,
    },
    /// Check failed (network error, etc.)
    CheckFailed(String),
}

/// Update checker with caching support
pub struct UpdateChecker {
    cache_path: PathBuf,
}

impl UpdateChecker {
    /// Create a new UpdateChecker
    pub fn new() -> Self {
        let cache_dir = dirs::cache_dir().unwrap_or_else(std::env::temp_dir);
        Self {
            cache_path: cache_dir.join("dx").join("update-cache.json"),
        }
    }

    /// Create an UpdateChecker with a custom cache path (for testing)
    #[cfg(test)]
    pub fn with_cache_path(cache_path: PathBuf) -> Self {
        Self { cache_path }
    }

    /// Check for updates, using cache if available and valid
    pub async fn check(&self) -> UpdateResult {
        // Check cache first
        if let Ok(Some(cached)) = self.read_cache() {
            if let Ok(elapsed) = cached.checked_at.elapsed() {
                if elapsed < CACHE_DURATION {
                    return self.compare_versions(&cached.latest_version, cached.release_url);
                }
            }
        }

        // Cache expired or missing, fetch from network
        match self.fetch_latest_version().await {
            Ok((version, url)) => {
                // Update cache
                let _ = self.write_cache(&version, url.clone());
                self.compare_versions(&version, url)
            }
            Err(e) => UpdateResult::CheckFailed(e.to_string()),
        }
    }

    /// Compare current version with latest version
    fn compare_versions(&self, latest: &str, release_url: Option<String>) -> UpdateResult {
        let current = env!("CARGO_PKG_VERSION");
        
        // Simple string comparison - works for semver
        if latest != current && self.is_newer_version(latest, current) {
            UpdateResult::UpdateAvailable {
                current: current.to_string(),
                latest: latest.to_string(),
                release_url,
            }
        } else {
            UpdateResult::UpToDate
        }
    }

    /// Check if `latest` is newer than `current` using semver comparison
    fn is_newer_version(&self, latest: &str, current: &str) -> bool {
        let parse_version = |v: &str| -> Option<(u32, u32, u32)> {
            let parts: Vec<&str> = v.trim_start_matches('v').split('.').collect();
            if parts.len() >= 3 {
                Some((
                    parts[0].parse().ok()?,
                    parts[1].parse().ok()?,
                    parts[2].split('-').next()?.parse().ok()?,
                ))
            } else {
                None
            }
        };

        match (parse_version(latest), parse_version(current)) {
            (Some((l_major, l_minor, l_patch)), Some((c_major, c_minor, c_patch))) => {
                (l_major, l_minor, l_patch) > (c_major, c_minor, c_patch)
            }
            _ => latest != current, // Fallback to string comparison
        }
    }

    /// Read cached update check result
    fn read_cache(&self) -> Result<Option<UpdateCache>> {
        if !self.cache_path.exists() {
            return Ok(None);
        }

        let content = std::fs::read_to_string(&self.cache_path)
            .with_context(|| format!("Failed to read cache file: {}", self.cache_path.display()))?;

        let cache: UpdateCache = serde_json::from_str(&content)
            .with_context(|| "Failed to parse cache file")?;

        Ok(Some(cache))
    }

    /// Write update check result to cache
    fn write_cache(&self, version: &str, release_url: Option<String>) -> Result<()> {
        // Ensure cache directory exists
        if let Some(parent) = self.cache_path.parent() {
            std::fs::create_dir_all(parent)
                .with_context(|| format!("Failed to create cache directory: {}", parent.display()))?;
        }

        let cache = UpdateCache {
            checked_at: SystemTime::now(),
            latest_version: version.to_string(),
            release_url,
        };

        let content = serde_json::to_string_pretty(&cache)
            .with_context(|| "Failed to serialize cache")?;

        std::fs::write(&self.cache_path, content)
            .with_context(|| format!("Failed to write cache file: {}", self.cache_path.display()))?;

        Ok(())
    }

    /// Fetch the latest version from GitHub API
    async fn fetch_latest_version(&self) -> Result<(String, Option<String>)> {
        // Use a simple HTTP client approach
        // Note: In a real implementation, you'd use reqwest or similar
        // For now, we'll use a blocking approach with std::process::Command
        
        #[cfg(unix)]
        let output = std::process::Command::new("curl")
            .args(["-s", "-H", "Accept: application/vnd.github.v3+json", UPDATE_CHECK_URL])
            .output()
            .with_context(|| "Failed to execute curl")?;

        #[cfg(windows)]
        let output = std::process::Command::new("powershell")
            .args([
                "-Command",
                &format!(
                    "Invoke-RestMethod -Uri '{}' -Headers @{{'Accept'='application/vnd.github.v3+json'}} | ConvertTo-Json",
                    UPDATE_CHECK_URL
                ),
            ])
            .output()
            .with_context(|| "Failed to execute PowerShell")?;

        if !output.status.success() {
            anyhow::bail!("HTTP request failed");
        }

        let response = String::from_utf8_lossy(&output.stdout);
        
        // Parse JSON response
        let json: serde_json::Value = serde_json::from_str(&response)
            .with_context(|| "Failed to parse GitHub API response")?;

        let tag_name = json["tag_name"]
            .as_str()
            .ok_or_else(|| anyhow::anyhow!("Missing tag_name in response"))?;

        let html_url = json["html_url"].as_str().map(|s| s.to_string());

        // Remove 'v' prefix if present
        let version = tag_name.trim_start_matches('v').to_string();

        Ok((version, html_url))
    }

    /// Get the cache path (for testing)
    #[cfg(test)]
    pub fn cache_path(&self) -> &PathBuf {
        &self.cache_path
    }
}

impl Default for UpdateChecker {
    fn default() -> Self {
        Self::new()
    }
}

/// Display the update check result to the user
pub fn display_update_result(result: &UpdateResult) {
    use console::style;

    match result {
        UpdateResult::UpToDate => {
            println!("{} You're running the latest version!", style("✓").green());
        }
        UpdateResult::UpdateAvailable {
            current,
            latest,
            release_url,
        } => {
            println!();
            println!(
                "{} A new version of DX CLI is available!",
                style("⬆").cyan().bold()
            );
            println!();
            println!("  Current version: {}", style(current).dim());
            println!("  Latest version:  {}", style(latest).green().bold());
            println!();
            if let Some(url) = release_url {
                println!("  Release notes: {}", style(url).cyan().underlined());
            }
            println!();
            println!("  To update, run: {}", style("cargo install dx-cli").cyan());
            println!();
        }
        UpdateResult::CheckFailed(error) => {
            println!(
                "{} Could not check for updates: {}",
                style("⚠").yellow(),
                style(error).dim()
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn test_version_comparison_newer() {
        let checker = UpdateChecker::new();
        assert!(checker.is_newer_version("1.1.0", "1.0.0"));
        assert!(checker.is_newer_version("2.0.0", "1.9.9"));
        assert!(checker.is_newer_version("1.0.1", "1.0.0"));
    }

    #[test]
    fn test_version_comparison_same() {
        let checker = UpdateChecker::new();
        assert!(!checker.is_newer_version("1.0.0", "1.0.0"));
    }

    #[test]
    fn test_version_comparison_older() {
        let checker = UpdateChecker::new();
        assert!(!checker.is_newer_version("1.0.0", "1.1.0"));
        assert!(!checker.is_newer_version("0.9.0", "1.0.0"));
    }

    #[test]
    fn test_version_with_v_prefix() {
        let checker = UpdateChecker::new();
        assert!(checker.is_newer_version("v1.1.0", "1.0.0"));
        assert!(checker.is_newer_version("v2.0.0", "v1.0.0"));
    }

    #[test]
    fn test_cache_write_and_read() {
        let temp_dir = TempDir::new().unwrap();
        let cache_path = temp_dir.path().join("update-cache.json");
        let checker = UpdateChecker::with_cache_path(cache_path);

        // Write cache
        checker.write_cache("1.2.3", Some("https://example.com".to_string())).unwrap();

        // Read cache
        let cached = checker.read_cache().unwrap().unwrap();
        assert_eq!(cached.latest_version, "1.2.3");
        assert_eq!(cached.release_url, Some("https://example.com".to_string()));
    }

    #[test]
    fn test_cache_missing() {
        let temp_dir = TempDir::new().unwrap();
        let cache_path = temp_dir.path().join("nonexistent").join("cache.json");
        let checker = UpdateChecker::with_cache_path(cache_path);

        let result = checker.read_cache().unwrap();
        assert!(result.is_none());
    }
}
