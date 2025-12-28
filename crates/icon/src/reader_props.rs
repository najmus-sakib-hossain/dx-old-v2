//! Property-based tests for the IconReader.
//!
//! These tests validate the correctness properties for icon lookup,
//! list sets, and search functionality.

use proptest::prelude::*;
use crate::reader::IconReader;

// ============================================================================
// Property 6: Icon Lookup Correctness
// ============================================================================

proptest! {
    /// **Property 6: Icon Lookup Correctness**
    /// *For any* icon that exists in a loaded icon set, `reader.get(prefix, id)` 
    /// SHALL return that exact icon. *For any* prefix/id pair that does not exist, 
    /// `reader.get(prefix, id)` SHALL return None.
    /// **Validates: Requirements 4.4**
    #[test]
    fn prop_icon_lookup_returns_correct_icon(
        set_idx in 0usize..10,
        icon_idx in 0usize..100
    ) {
        let mut reader = IconReader::new();
        let sets = reader.list_sets();
        
        if sets.is_empty() {
            return Ok(());
        }
        
        // Pick a set from the available sets
        let set_idx = set_idx % sets.len();
        let prefix = sets[set_idx].prefix.clone();
        
        // Load the set and get an icon
        if let Some(set) = reader.get_set(&prefix) {
            if !set.icons.is_empty() {
                let icon_idx = icon_idx % set.icons.len();
                let expected_icon = &set.icons[icon_idx];
                let icon_id = expected_icon.id.clone();
                let expected_body = expected_icon.body.clone();
                
                // Now lookup the icon
                let found = reader.get(&prefix, &icon_id);
                
                prop_assert!(found.is_some(), "Icon '{}:{}' should be found", prefix, icon_id);
                let found_icon = found.unwrap();
                prop_assert_eq!(&found_icon.id, &icon_id, "Icon ID should match");
                prop_assert_eq!(&found_icon.body, &expected_body, "Icon body should match");
            }
        }
    }

    /// **Property 6: Icon Lookup Correctness (Non-existent icons)**
    /// *For any* prefix/id pair that does not exist, `reader.get(prefix, id)` 
    /// SHALL return None.
    /// **Validates: Requirements 4.4**
    #[test]
    fn prop_nonexistent_icon_returns_none(
        fake_prefix in "[a-z]{10,20}-nonexistent",
        fake_id in "[a-z]{10,20}-fake-icon"
    ) {
        let mut reader = IconReader::new();
        
        // These generated prefixes should not exist
        let result = reader.get(&fake_prefix, &fake_id);
        prop_assert!(result.is_none(), "Non-existent icon '{}:{}' should return None", fake_prefix, fake_id);
    }

    /// **Property 6: Icon Lookup Correctness (Non-existent icon in valid set)**
    /// *For any* valid prefix with a non-existent icon ID, `reader.get(prefix, id)` 
    /// SHALL return None.
    /// **Validates: Requirements 4.4**
    #[test]
    fn prop_nonexistent_icon_in_valid_set_returns_none(
        set_idx in 0usize..10,
        fake_id in "[a-z]{15,25}-definitely-not-real"
    ) {
        let mut reader = IconReader::new();
        let sets = reader.list_sets();
        
        if sets.is_empty() {
            return Ok(());
        }
        
        // Pick a valid set
        let set_idx = set_idx % sets.len();
        let prefix = sets[set_idx].prefix.clone();
        
        // Try to get a non-existent icon from a valid set
        let result = reader.get(&prefix, &fake_id);
        prop_assert!(result.is_none(), "Non-existent icon '{}:{}' should return None", prefix, fake_id);
    }
}

// ============================================================================
// Property 7: List Sets Completeness
// ============================================================================

proptest! {
    /// **Property 7: List Sets Completeness**
    /// *For any* initialized IconReader, `reader.list_sets()` SHALL return exactly 
    /// the set of prefixes present in the registry.
    /// **Validates: Requirements 4.5**
    #[test]
    fn prop_list_sets_matches_registry(dummy in Just(())) {
        let _ = dummy;
        let reader = IconReader::new();
        
        let listed_sets = reader.list_sets();
        let registry = reader.registry();
        
        // The listed sets should match the registry exactly
        prop_assert_eq!(
            listed_sets.len(), 
            registry.sets.len(), 
            "list_sets() count should match registry count"
        );
        
        // Every listed set should be in the registry
        for entry in &listed_sets {
            let found = registry.sets.iter().any(|r| r.prefix == entry.prefix);
            prop_assert!(found, "Listed set '{}' should be in registry", entry.prefix);
        }
        
        // Every registry entry should be in the listed sets
        for reg_entry in &registry.sets {
            let found = listed_sets.iter().any(|e| e.prefix == reg_entry.prefix);
            prop_assert!(found, "Registry entry '{}' should be in list_sets()", reg_entry.prefix);
        }
    }

    /// **Property 7: List Sets Completeness (Consistency)**
    /// Multiple calls to `list_sets()` SHALL return the same results.
    /// **Validates: Requirements 4.5**
    #[test]
    fn prop_list_sets_consistent(dummy in Just(())) {
        let _ = dummy;
        let reader = IconReader::new();
        
        let first_call: Vec<String> = reader.list_sets().iter().map(|e| e.prefix.clone()).collect();
        let second_call: Vec<String> = reader.list_sets().iter().map(|e| e.prefix.clone()).collect();
        
        prop_assert_eq!(first_call, second_call, "list_sets() should be consistent across calls");
    }
}

// ============================================================================
// Property 8: Search Result Validity
// ============================================================================

proptest! {
    #![proptest_config(proptest::prelude::ProptestConfig::with_cases(20))]
    
    /// **Property 8: Search Result Validity**
    /// *For any* search query, all icons returned by `reader.search_in_set(prefix, query)` SHALL 
    /// have an ID that contains the query string (case-insensitive).
    /// **Validates: Requirements 4.6**
    #[test]
    fn prop_search_results_contain_query(
        set_idx in 0usize..10,
        query in "[a-z]{2,4}"
    ) {
        let mut reader = IconReader::new();
        let sets = reader.list_sets();
        
        if sets.is_empty() {
            return Ok(());
        }
        
        // Pick a set to search within (faster than global search)
        let set_idx = set_idx % sets.len();
        let prefix = sets[set_idx].prefix.clone();
        
        let results = reader.search_in_set(&prefix, &query);
        let query_lower = query.to_lowercase();
        
        // Every result should contain the query (case-insensitive)
        for icon in &results {
            let id_lower = icon.id.to_lowercase();
            prop_assert!(
                id_lower.contains(&query_lower),
                "Search result '{}:{}' should contain query '{}' (case-insensitive)",
                prefix, icon.id, query
            );
        }
    }

    /// **Property 8: Search Result Validity (Empty query)**
    /// An empty search query should return all icons in the set.
    /// **Validates: Requirements 4.6**
    #[test]
    fn prop_empty_search_returns_all(set_idx in 0usize..10) {
        let mut reader = IconReader::new();
        let sets = reader.list_sets();
        
        if sets.is_empty() {
            return Ok(());
        }
        
        let set_idx = set_idx % sets.len();
        let prefix = sets[set_idx].prefix.clone();
        let expected_count = sets[set_idx].total;
        
        // Empty string matches everything
        let results = reader.search_in_set(&prefix, "");
        
        // Should return all icons in the set
        prop_assert_eq!(
            results.len() as u32, 
            expected_count,
            "Empty search should return all {} icons in set '{}'", 
            expected_count, prefix
        );
    }

    /// **Property 8: Search Result Validity (Case insensitivity)**
    /// Search should be case-insensitive: searching for "ABC" and "abc" should 
    /// return the same results.
    /// **Validates: Requirements 4.6**
    #[test]
    fn prop_search_case_insensitive(
        set_idx in 0usize..10,
        query in "[a-zA-Z]{2,3}"
    ) {
        let mut reader = IconReader::new();
        let sets = reader.list_sets();
        
        if sets.is_empty() {
            return Ok(());
        }
        
        let set_idx = set_idx % sets.len();
        let prefix = sets[set_idx].prefix.clone();
        
        let lower_query = query.to_lowercase();
        let upper_query = query.to_uppercase();
        
        // Get lower results and collect IDs
        let lower_results = reader.search_in_set(&prefix, &lower_query);
        let lower_count = lower_results.len();
        let lower_ids: std::collections::HashSet<_> = lower_results.iter()
            .map(|i| i.id.clone())
            .collect();
        
        // Get upper results and collect IDs
        let upper_results = reader.search_in_set(&prefix, &upper_query);
        let upper_count = upper_results.len();
        let upper_ids: std::collections::HashSet<_> = upper_results.iter()
            .map(|i| i.id.clone())
            .collect();
        
        // Both searches should return the same number of results
        prop_assert_eq!(
            lower_count, 
            upper_count,
            "Case-insensitive search in '{}': '{}' and '{}' should return same count",
            prefix, lower_query, upper_query
        );
        
        prop_assert_eq!(lower_ids, upper_ids, "Case-insensitive search should return same icons");
    }
}
