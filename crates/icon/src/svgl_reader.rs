//! SVGL reader with embedded data loading.
//!
//! This module provides the `SvglReader` struct for accessing
//! SVGL brand icons at runtime using embedded binary data.

use std::collections::HashMap;

use serializer::{machine_to_document, MachineFormat, DxLlmValue};

use crate::generated;
use crate::model::SvglIcon;

/// Reader for SVGL brand icons with embedded data.
///
/// The `SvglReader` loads SVGL icon data from embedded binaries
/// generated at build time and provides efficient access to icons.
///
/// # Example
///
/// ```
/// use dx_icon::svgl_reader::SvglReader;
///
/// let reader = SvglReader::new();
/// 
/// // Get a specific icon (if it exists)
/// if let Some(icon) = reader.get("github") {
///     println!("Found icon: {}", icon.id);
/// }
///
/// // Search for icons
/// let results = reader.search("google");
/// for icon in results.iter().take(5) {
///     println!("{}", icon.id);
/// }
/// ```
pub struct SvglReader {
    icons: HashMap<String, SvglIcon>,
    icon_list: Vec<String>,
}

impl SvglReader {
    /// Create a new SvglReader with embedded SVGL data.
    pub fn new() -> Self {
        let bytes = generated::load_svgl_bytes();
        
        if bytes.is_empty() {
            return Self {
                icons: HashMap::new(),
                icon_list: Vec::new(),
            };
        }

        let mut icons = HashMap::new();
        let mut icon_list = Vec::new();

        // Parse the SVGL binary data
        let machine = MachineFormat { data: bytes.to_vec() };
        if let Ok(doc) = machine_to_document(&machine) {
            // Parse icons from section 'i'
            if let Some(section) = doc.sections.get(&'i') {
                for row in &section.rows {
                    if row.len() >= 6 {
                        let id = row[0].as_str().unwrap_or("").to_string();
                        let filename = row[1].as_str().unwrap_or("").to_string();
                        
                        // SVG content may be a reference
                        let svg_content = match &row[2] {
                            DxLlmValue::Str(s) => s.clone(),
                            DxLlmValue::Ref(key) => doc.refs.get(key).cloned().unwrap_or_default(),
                            _ => String::new(),
                        };
                        
                        let viewbox = row[3].as_str().map(String::from);
                        let width = row[4].as_num().map(|n| n as u32).filter(|&n| n > 0);
                        let height = row[5].as_num().map(|n| n as u32).filter(|&n| n > 0);

                        let icon = SvglIcon {
                            id: id.clone(),
                            filename,
                            svg_content,
                            viewbox,
                            width,
                            height,
                        };

                        icon_list.push(id.clone());
                        icons.insert(id, icon);
                    }
                }
            }
        }

        Self { icons, icon_list }
    }

    /// Get an icon by ID.
    ///
    /// # Arguments
    ///
    /// * `id` - The icon ID (typically the filename without extension)
    ///
    /// # Returns
    ///
    /// Returns `Some(&SvglIcon)` if found, `None` otherwise.
    pub fn get(&self, id: &str) -> Option<&SvglIcon> {
        self.icons.get(id)
    }

    /// List all available icon IDs.
    pub fn list_icons(&self) -> Vec<&str> {
        self.icon_list.iter().map(|s| s.as_str()).collect()
    }

    /// Search for icons by name substring (case-insensitive).
    ///
    /// # Arguments
    ///
    /// * `query` - The search string to match against icon IDs
    ///
    /// # Returns
    ///
    /// A vector of matching icons.
    pub fn search(&self, query: &str) -> Vec<&SvglIcon> {
        let query_lower = query.to_lowercase();
        
        self.icons.values()
            .filter(|icon| icon.id.to_lowercase().contains(&query_lower))
            .collect()
    }

    /// Get the total number of SVGL icons.
    pub fn count(&self) -> usize {
        self.icons.len()
    }

    /// Check if an icon exists.
    pub fn has(&self, id: &str) -> bool {
        self.icons.contains_key(id)
    }

    /// Get all icons as an iterator.
    pub fn iter(&self) -> impl Iterator<Item = &SvglIcon> {
        self.icons.values()
    }
}

impl Default for SvglReader {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_svgl_reader_creation() {
        let reader = SvglReader::new();
        // SVGL icons should be loaded if available
        // The count depends on whether SVGL data was processed at build time
        let _ = reader.count(); // Just verify it doesn't panic
    }

    #[test]
    fn test_list_icons() {
        let reader = SvglReader::new();
        let icons = reader.list_icons();
        // Should return a list (may be empty if no SVGL data)
        assert!(icons.len() == reader.count());
    }

    #[test]
    fn test_get_icon() {
        let reader = SvglReader::new();
        let icons = reader.list_icons();
        
        if let Some(first_id) = icons.first() {
            let icon = reader.get(first_id);
            assert!(icon.is_some());
            assert_eq!(icon.unwrap().id, *first_id);
        }
    }

    #[test]
    fn test_get_nonexistent_icon() {
        let reader = SvglReader::new();
        let icon = reader.get("definitely-not-a-real-icon-12345");
        assert!(icon.is_none());
    }

    #[test]
    fn test_has_icon() {
        let reader = SvglReader::new();
        let icons = reader.list_icons();
        
        if let Some(first_id) = icons.first() {
            assert!(reader.has(first_id));
        }
        
        assert!(!reader.has("definitely-not-a-real-icon-12345"));
    }

    #[test]
    fn test_search() {
        let reader = SvglReader::new();
        
        // Search for something that might exist
        let results = reader.search("a");
        
        // All results should contain 'a' (case-insensitive)
        for icon in results {
            assert!(icon.id.to_lowercase().contains("a"));
        }
    }
}
