//! Core data structures for the DX Icon library.
//!
//! This module defines the data model for icons, icon sets, and the registry.

use serde::{Deserialize, Serialize};

/// Individual icon entry containing SVG path data.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Icon {
    /// Unique identifier for the icon within its set
    pub id: String,
    /// SVG path data (inner content of the SVG element)
    pub body: String,
    /// Optional width override (uses set default if None)
    pub width: Option<u32>,
    /// Optional height override (uses set default if None)
    pub height: Option<u32>,
}

/// Icon set metadata information.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct IconSetInfo {
    /// Human-readable name of the icon set
    pub name: String,
    /// Total number of icons in the set
    pub total: u32,
    /// Version string (e.g., "4.4.2")
    pub version: Option<String>,
    /// Author information
    pub author: Option<Author>,
    /// License information
    pub license: Option<License>,
    /// Default height for icons in this set
    pub height: u32,
    /// Category (e.g., "UI 16px / 32px")
    pub category: Option<String>,
    /// Whether icons use multiple colors (palette)
    pub palette: bool,
}

/// Complete icon set with all icons.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct IconSet {
    /// Unique prefix identifier (e.g., "ant-design", "heroicons")
    pub prefix: String,
    /// Metadata about the icon set
    pub info: IconSetInfo,
    /// All icons in the set
    pub icons: Vec<Icon>,
}


/// Author information for an icon set.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Author {
    /// Author's name
    pub name: String,
    /// Optional URL to author's website or profile
    pub url: Option<String>,
}

/// License information for an icon set.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct License {
    /// Human-readable license title
    pub title: String,
    /// SPDX license identifier
    pub spdx: String,
    /// Optional URL to full license text
    pub url: Option<String>,
}

/// SVGL icon representing a full SVG file (brand logos, etc.).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SvglIcon {
    /// Unique identifier
    pub id: String,
    /// Original filename
    pub filename: String,
    /// Complete SVG content
    pub svg_content: String,
    /// ViewBox attribute value
    pub viewbox: Option<String>,
    /// Width from SVG
    pub width: Option<u32>,
    /// Height from SVG
    pub height: Option<u32>,
}

/// Registry entry for an icon set (lightweight metadata).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RegistryEntry {
    /// Unique prefix identifier
    pub prefix: String,
    /// Human-readable name
    pub name: String,
    /// Total number of icons
    pub total: u32,
    /// Version string
    pub version: Option<String>,
    /// Category
    pub category: Option<String>,
}

/// Complete registry of all available icon sets.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct IconRegistry {
    /// All registered icon sets
    pub sets: Vec<RegistryEntry>,
    /// Total icon count across all sets
    pub total_icons: u32,
    /// Total number of icon sets
    pub total_sets: u32,
}

impl IconRegistry {
    /// Create a new empty registry.
    pub fn new() -> Self {
        Self {
            sets: Vec::new(),
            total_icons: 0,
            total_sets: 0,
        }
    }
}

impl Default for IconRegistry {
    fn default() -> Self {
        Self::new()
    }
}

impl Icon {
    /// Create a new icon with the given id and body.
    pub fn new(id: impl Into<String>, body: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            body: body.into(),
            width: None,
            height: None,
        }
    }

    /// Create a new icon with explicit dimensions.
    pub fn with_dimensions(
        id: impl Into<String>,
        body: impl Into<String>,
        width: u32,
        height: u32,
    ) -> Self {
        Self {
            id: id.into(),
            body: body.into(),
            width: Some(width),
            height: Some(height),
        }
    }
}

impl IconSet {
    /// Create a new icon set with the given prefix and info.
    pub fn new(prefix: impl Into<String>, info: IconSetInfo) -> Self {
        Self {
            prefix: prefix.into(),
            info,
            icons: Vec::new(),
        }
    }

    /// Add an icon to the set.
    pub fn add_icon(&mut self, icon: Icon) {
        self.icons.push(icon);
        self.info.total = self.icons.len() as u32;
    }
}

impl IconSetInfo {
    /// Create a new icon set info with minimal required fields.
    pub fn new(name: impl Into<String>, height: u32) -> Self {
        Self {
            name: name.into(),
            total: 0,
            version: None,
            author: None,
            license: None,
            height,
            category: None,
            palette: false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_icon_creation() {
        let icon = Icon::new("home", "<path d=\"M10 20v-6h4v6h5v-8h3L12 3 2 12h3v8z\"/>");
        assert_eq!(icon.id, "home");
        assert!(icon.body.contains("path"));
        assert!(icon.width.is_none());
    }

    #[test]
    fn test_icon_with_dimensions() {
        let icon = Icon::with_dimensions("home", "<path/>", 24, 24);
        assert_eq!(icon.width, Some(24));
        assert_eq!(icon.height, Some(24));
    }

    #[test]
    fn test_iconset_add_icon() {
        let info = IconSetInfo::new("Test Icons", 24);
        let mut set = IconSet::new("test", info);
        
        set.add_icon(Icon::new("icon1", "<path/>"));
        set.add_icon(Icon::new("icon2", "<circle/>"));
        
        assert_eq!(set.icons.len(), 2);
        assert_eq!(set.info.total, 2);
    }

    #[test]
    fn test_registry_default() {
        let registry = IconRegistry::default();
        assert!(registry.sets.is_empty());
        assert_eq!(registry.total_icons, 0);
        assert_eq!(registry.total_sets, 0);
    }
}
