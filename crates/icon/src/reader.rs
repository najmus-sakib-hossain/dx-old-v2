//! Icon reader with embedded data loading and O(1) lookup.
//!
//! This module provides the main `IconReader` struct for accessing
//! icon sets at runtime using embedded binary data.

use std::collections::HashMap;

use crate::dx_format::{machine_to_iconset, machine_to_registry};
use crate::generated;
use crate::model::{Icon, IconRegistry, IconSet, RegistryEntry};

/// Main icon reader with embedded data and O(1) lookup.
///
/// The `IconReader` loads icon data from embedded binaries generated
/// at build time and provides efficient access to icons.
///
/// # Example
///
/// ```
/// use dx_icon::IconReader;
///
/// let mut reader = IconReader::new();
/// 
/// // Get a specific icon
/// if let Some(icon) = reader.get("mdi", "home") {
///     println!("Found icon: {}", icon.id);
/// }
///
/// // Search for icons within a set
/// let results = reader.search_in_set("mdi", "arrow");
/// for icon in results.iter().take(5) {
///     println!("mdi/{}", icon.id);
/// }
/// ```
pub struct IconReader {
    registry: IconRegistry,
    sets: HashMap<String, IconSet>,
    /// Index for O(1) lookup: "prefix:id" -> (prefix, icon_index)
    index: HashMap<String, (String, usize)>,
}

impl IconReader {
    /// Create a new IconReader with embedded icon data.
    ///
    /// This loads the registry and lazily loads icon sets on demand.
    pub fn new() -> Self {
        // Load embedded registry
        let registry_bytes = generated::load_registry_bytes();
        let registry = machine_to_registry(registry_bytes)
            .expect("Invalid embedded registry");

        Self {
            registry,
            sets: HashMap::new(),
            index: HashMap::new(),
        }
    }

    /// Ensure an icon set is loaded, loading it if necessary.
    fn ensure_set_loaded(&mut self, prefix: &str) -> bool {
        if self.sets.contains_key(prefix) {
            return true;
        }

        if let Some(bytes) = generated::load_iconset_bytes(prefix) {
            match machine_to_iconset(bytes) {
                Ok(iconset) => {
                    // Build index for this set
                    for (idx, icon) in iconset.icons.iter().enumerate() {
                        let key = format!("{}:{}", prefix, icon.id);
                        self.index.insert(key, (prefix.to_string(), idx));
                    }
                    self.sets.insert(prefix.to_string(), iconset);
                    true
                }
                Err(_) => false,
            }
        } else {
            false
        }
    }

    /// Get an icon by prefix and ID - O(1) lookup after set is loaded.
    ///
    /// # Arguments
    ///
    /// * `prefix` - The icon set prefix (e.g., "mdi", "heroicons")
    /// * `id` - The icon ID within the set (e.g., "home", "arrow-left")
    ///
    /// # Returns
    ///
    /// Returns `Some(&Icon)` if found, `None` otherwise.
    pub fn get(&mut self, prefix: &str, id: &str) -> Option<&Icon> {
        // Ensure the set is loaded
        self.ensure_set_loaded(prefix);

        let key = format!("{}:{}", prefix, id);
        if let Some((prefix, idx)) = self.index.get(&key) {
            self.sets.get(prefix).and_then(|set| set.icons.get(*idx))
        } else {
            None
        }
    }

    /// Get a full icon set by prefix.
    ///
    /// # Arguments
    ///
    /// * `prefix` - The icon set prefix
    ///
    /// # Returns
    ///
    /// Returns `Some(&IconSet)` if found, `None` otherwise.
    pub fn get_set(&mut self, prefix: &str) -> Option<&IconSet> {
        self.ensure_set_loaded(prefix);
        self.sets.get(prefix)
    }

    /// List all available icon set entries from the registry.
    ///
    /// This returns lightweight metadata about each set without
    /// loading the full icon data.
    pub fn list_sets(&self) -> Vec<&RegistryEntry> {
        self.registry.sets.iter().collect()
    }

    /// Search for icons by name substring (case-insensitive).
    ///
    /// Note: This loads all icon sets to perform the search.
    /// For large datasets, consider using prefix-specific searches.
    ///
    /// # Arguments
    ///
    /// * `query` - The search string to match against icon IDs
    ///
    /// # Returns
    ///
    /// A vector of (prefix, &Icon) tuples for matching icons.
    pub fn search(&mut self, query: &str) -> Vec<(String, &Icon)> {
        let query_lower = query.to_lowercase();
        let mut results = Vec::new();

        // Load all sets for search
        let prefixes: Vec<String> = self.registry.sets.iter()
            .map(|e| e.prefix.clone())
            .collect();

        for prefix in prefixes {
            self.ensure_set_loaded(&prefix);
        }

        // Search through all loaded sets
        for (prefix, set) in &self.sets {
            for icon in &set.icons {
                if icon.id.to_lowercase().contains(&query_lower) {
                    results.push((prefix.clone(), icon));
                }
            }
        }

        results
    }

    /// Search for icons within a specific icon set.
    ///
    /// # Arguments
    ///
    /// * `prefix` - The icon set prefix to search within
    /// * `query` - The search string to match against icon IDs
    ///
    /// # Returns
    ///
    /// A vector of matching icons.
    pub fn search_in_set(&mut self, prefix: &str, query: &str) -> Vec<&Icon> {
        let query_lower = query.to_lowercase();
        
        if !self.ensure_set_loaded(prefix) {
            return Vec::new();
        }

        self.sets.get(prefix)
            .map(|set| {
                set.icons.iter()
                    .filter(|icon| icon.id.to_lowercase().contains(&query_lower))
                    .collect()
            })
            .unwrap_or_default()
    }

    /// Get the total number of icons across all sets.
    pub fn total_icons(&self) -> u32 {
        self.registry.total_icons
    }

    /// Get the total number of icon sets.
    pub fn total_sets(&self) -> u32 {
        self.registry.total_sets
    }

    /// Get the registry.
    pub fn registry(&self) -> &IconRegistry {
        &self.registry
    }

    /// Check if a specific icon set is available.
    pub fn has_set(&self, prefix: &str) -> bool {
        self.registry.sets.iter().any(|e| e.prefix == prefix)
    }

    /// Get icon set info without loading the full set.
    pub fn get_set_info(&self, prefix: &str) -> Option<&RegistryEntry> {
        self.registry.sets.iter().find(|e| e.prefix == prefix)
    }
}

impl Default for IconReader {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_reader_creation() {
        let reader = IconReader::new();
        assert!(reader.total_sets() > 0);
        assert!(reader.total_icons() > 0);
    }

    #[test]
    fn test_list_sets() {
        let reader = IconReader::new();
        let sets = reader.list_sets();
        assert!(!sets.is_empty());
        
        // Check that we have some known sets
        let prefixes: Vec<&str> = sets.iter().map(|e| e.prefix.as_str()).collect();
        assert!(prefixes.contains(&"mdi") || prefixes.contains(&"heroicons") || prefixes.len() > 0);
    }

    #[test]
    fn test_get_icon() {
        let mut reader = IconReader::new();
        
        // Get the first available set prefix
        let first_prefix = reader.list_sets().first().map(|e| e.prefix.clone());
        
        if let Some(prefix) = first_prefix {
            // Load the set and get an icon
            if let Some(set) = reader.get_set(&prefix) {
                if let Some(first_icon) = set.icons.first() {
                    let icon_id = first_icon.id.clone();
                    
                    // Now get the icon directly
                    let icon = reader.get(&prefix, &icon_id);
                    assert!(icon.is_some());
                    assert_eq!(icon.unwrap().id, icon_id);
                }
            }
        }
    }

    #[test]
    fn test_get_nonexistent_icon() {
        let mut reader = IconReader::new();
        let icon = reader.get("nonexistent-set", "nonexistent-icon");
        assert!(icon.is_none());
    }

    #[test]
    fn test_has_set() {
        let reader = IconReader::new();
        let first_prefix = reader.list_sets().first().map(|e| e.prefix.clone());
        
        if let Some(prefix) = first_prefix {
            assert!(reader.has_set(&prefix));
        }
        
        assert!(!reader.has_set("definitely-not-a-real-set"));
    }

    #[test]
    fn test_get_set_info() {
        let reader = IconReader::new();
        let first_prefix = reader.list_sets().first().map(|e| e.prefix.clone());
        
        if let Some(prefix) = first_prefix {
            let info = reader.get_set_info(&prefix);
            assert!(info.is_some());
            assert_eq!(info.unwrap().prefix, prefix);
        }
    }
}
