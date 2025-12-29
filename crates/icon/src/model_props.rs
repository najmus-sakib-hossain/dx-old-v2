//! Property-based tests for the data model.
//!
//! **Feature: dx-icon-production, Property 1: DX Format Round-Trip Consistency**
//! **Validates: Requirements 2.1, 2.2, 5.4**

use crate::model::{Author, Icon, IconRegistry, IconSet, IconSetInfo, License, RegistryEntry};
use proptest::prelude::*;

/// Strategy for generating valid icon IDs (alphanumeric with hyphens)
fn icon_id_strategy() -> impl Strategy<Value = String> {
    "[a-z][a-z0-9-]{0,30}[a-z0-9]?".prop_filter("ID must not be empty", |s| !s.is_empty())
}

/// Strategy for generating SVG body content
fn svg_body_strategy() -> impl Strategy<Value = String> {
    prop_oneof![
        Just("<path d=\"M10 20v-6h4v6h5v-8h3L12 3 2 12h3v8z\"/>".to_string()),
        Just("<circle cx=\"12\" cy=\"12\" r=\"10\"/>".to_string()),
        Just("<rect x=\"0\" y=\"0\" width=\"24\" height=\"24\"/>".to_string()),
        "[a-zA-Z0-9 =\"<>/.-]{1,100}",
    ]
}

/// Strategy for generating Author
fn author_strategy() -> impl Strategy<Value = Author> {
    ("[A-Za-z ]{1,30}", prop::option::of("https://[a-z]{3,10}\\.[a-z]{2,4}"))
        .prop_map(|(name, url)| Author { name, url })
}

/// Strategy for generating License
fn license_strategy() -> impl Strategy<Value = License> {
    (
        prop_oneof![
            Just("MIT License".to_string()),
            Just("Apache 2.0".to_string()),
            Just("CC BY 4.0".to_string()),
        ],
        prop_oneof![
            Just("MIT".to_string()),
            Just("Apache-2.0".to_string()),
            Just("CC-BY-4.0".to_string()),
        ],
        prop::option::of("https://[a-z]{3,10}\\.[a-z]{2,4}/license"),
    )
        .prop_map(|(title, spdx, url)| License { title, spdx, url })
}

/// Strategy for generating Icon
fn icon_strategy() -> impl Strategy<Value = Icon> {
    (
        icon_id_strategy(),
        svg_body_strategy(),
        prop::option::of(1u32..=128),
        prop::option::of(1u32..=128),
    )
        .prop_map(|(id, body, width, height)| Icon {
            id,
            body,
            width,
            height,
        })
}

/// Strategy for generating IconSetInfo
fn icon_set_info_strategy() -> impl Strategy<Value = IconSetInfo> {
    (
        "[A-Za-z ]{1,30}",
        0u32..1000,
        prop::option::of("[0-9]{1,2}\\.[0-9]{1,2}\\.[0-9]{1,2}"),
        prop::option::of(author_strategy()),
        prop::option::of(license_strategy()),
        8u32..=64,
        prop::option::of("[A-Za-z0-9 /]{1,20}"),
        any::<bool>(),
    )
        .prop_map(|(name, total, version, author, license, height, category, palette)| {
            IconSetInfo {
                name,
                total,
                version,
                author,
                license,
                height,
                category,
                palette,
            }
        })
}

/// Strategy for generating IconSet
fn icon_set_strategy() -> impl Strategy<Value = IconSet> {
    (
        "[a-z][a-z0-9-]{1,20}",
        icon_set_info_strategy(),
        prop::collection::vec(icon_strategy(), 0..10),
    )
        .prop_map(|(prefix, mut info, icons)| {
            info.total = icons.len() as u32;
            IconSet {
                prefix,
                info,
                icons,
            }
        })
}

/// Strategy for generating RegistryEntry
fn registry_entry_strategy() -> impl Strategy<Value = RegistryEntry> {
    (
        "[a-z][a-z0-9-]{1,20}",
        "[A-Za-z ]{1,30}",
        0u32..10000,
        prop::option::of("[0-9]{1,2}\\.[0-9]{1,2}\\.[0-9]{1,2}"),
        prop::option::of("[A-Za-z0-9 /]{1,20}"),
    )
        .prop_map(|(prefix, name, total, version, category)| RegistryEntry {
            prefix,
            name,
            total,
            version,
            category,
        })
}

/// Strategy for generating IconRegistry
fn icon_registry_strategy() -> impl Strategy<Value = IconRegistry> {
    prop::collection::vec(registry_entry_strategy(), 0..5).prop_map(|sets| {
        let total_icons: u32 = sets.iter().map(|s| s.total).sum();
        let total_sets = sets.len() as u32;
        IconRegistry {
            sets,
            total_icons,
            total_sets,
        }
    })
}

proptest! {
    /// **Property 1: DX Format Round-Trip Consistency**
    /// *For any* valid IconSet, serializing to JSON and back SHALL produce an equivalent IconSet.
    /// This tests the serde implementation which is the foundation for DX format conversion.
    /// **Validates: Requirements 2.1, 2.2, 5.4**
    #[test]
    fn prop_icon_json_roundtrip(icon in icon_strategy()) {
        let json = serde_json::to_string(&icon).expect("Serialize failed");
        let parsed: Icon = serde_json::from_str(&json).expect("Deserialize failed");
        prop_assert_eq!(icon, parsed);
    }

    /// **Property 1: DX Format Round-Trip Consistency (IconSet)**
    /// *For any* valid IconSet, serializing to JSON and back SHALL produce an equivalent IconSet.
    /// **Validates: Requirements 2.1, 2.2, 5.4**
    #[test]
    fn prop_iconset_json_roundtrip(iconset in icon_set_strategy()) {
        let json = serde_json::to_string(&iconset).expect("Serialize failed");
        let parsed: IconSet = serde_json::from_str(&json).expect("Deserialize failed");
        prop_assert_eq!(iconset, parsed);
    }

    /// **Property 1: DX Format Round-Trip Consistency (Registry)**
    /// *For any* valid IconRegistry, serializing to JSON and back SHALL produce an equivalent registry.
    /// **Validates: Requirements 2.1, 2.2, 5.4**
    #[test]
    fn prop_registry_json_roundtrip(registry in icon_registry_strategy()) {
        let json = serde_json::to_string(&registry).expect("Serialize failed");
        let parsed: IconRegistry = serde_json::from_str(&json).expect("Deserialize failed");
        prop_assert_eq!(registry, parsed);
    }
}
