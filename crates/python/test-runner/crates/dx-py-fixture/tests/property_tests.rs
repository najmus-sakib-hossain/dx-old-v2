//! Property-based tests for fixture resolution order
//!
//! **Property 9: Fixture Resolution Order**
//! **Validates: Requirements 3.2.1-3.2.4, 3.2.7**
//!
//! For any test with fixture dependencies, fixtures SHALL be set up in
//! dependency order and torn down in reverse order.

use dx_py_fixture::{FixtureCache, FixtureDefinition, FixtureManager, FixtureScope};
use proptest::prelude::*;
use tempfile::tempdir;

/// Generate arbitrary fixture names
fn arb_fixture_name() -> impl Strategy<Value = String> {
    prop::string::string_regex("fixture_[a-z][a-z0-9_]{0,10}")
        .unwrap()
        .prop_filter("non-empty", |s| s.len() > 8)
}

/// Generate arbitrary fixture scopes
fn arb_fixture_scope() -> impl Strategy<Value = FixtureScope> {
    prop_oneof![
        Just(FixtureScope::Function),
        Just(FixtureScope::Class),
        Just(FixtureScope::Module),
        Just(FixtureScope::Session),
    ]
}

/// Generate a fixture definition
fn arb_fixture_definition() -> impl Strategy<Value = FixtureDefinition> {
    (
        arb_fixture_name(),
        arb_fixture_scope(),
        any::<bool>(),
        any::<bool>(),
        1u32..1000u32,
    )
        .prop_map(|(name, scope, autouse, is_generator, line)| {
            FixtureDefinition::new(&name, "tests/conftest.py", line)
                .with_scope(scope)
                .with_autouse(autouse)
                .with_generator(is_generator)
        })
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(100))]

    /// Feature: dx-py-production-ready, Property 9: Fixture Resolution Order
    /// Validates: Requirements 3.2.1, 3.2.4
    ///
    /// Property: Fixture scope priority is consistent
    #[test]
    fn fixture_scope_priority_ordering(scope1 in arb_fixture_scope(), scope2 in arb_fixture_scope()) {
        // Scope priority should be a total order
        let p1 = scope1.priority();
        let p2 = scope2.priority();

        // If scopes are equal, priorities should be equal
        if scope1 == scope2 {
            prop_assert_eq!(p1, p2);
        }

        // Function < Class < Module < Session
        match (scope1, scope2) {
            (FixtureScope::Function, FixtureScope::Class) => prop_assert!(p1 < p2),
            (FixtureScope::Function, FixtureScope::Module) => prop_assert!(p1 < p2),
            (FixtureScope::Function, FixtureScope::Session) => prop_assert!(p1 < p2),
            (FixtureScope::Class, FixtureScope::Module) => prop_assert!(p1 < p2),
            (FixtureScope::Class, FixtureScope::Session) => prop_assert!(p1 < p2),
            (FixtureScope::Module, FixtureScope::Session) => prop_assert!(p1 < p2),
            _ => {}
        }
    }

    /// Feature: dx-py-production-ready, Property 9: Fixture Resolution Order
    /// Validates: Requirements 3.2.1, 3.2.2
    ///
    /// Property: Fixture IDs are deterministic based on name
    #[test]
    fn fixture_id_determinism(name in arb_fixture_name(), line in 1u32..1000u32) {
        let fixture1 = FixtureDefinition::new(&name, "tests/conftest.py", line);
        let fixture2 = FixtureDefinition::new(&name, "tests/conftest.py", line);

        // Same name should produce same ID
        prop_assert_eq!(fixture1.id, fixture2.id);
    }

    /// Feature: dx-py-production-ready, Property 9: Fixture Resolution Order
    /// Validates: Requirements 3.2.3, 3.2.4
    ///
    /// Property: Resolved fixtures maintain dependency order
    #[test]
    fn fixture_dependency_order(
        base_name in arb_fixture_name(),
        dep_name in arb_fixture_name(),
    ) {
        prop_assume!(base_name != dep_name);

        let temp_dir = tempdir().unwrap();
        let mut manager = FixtureManager::new(temp_dir.path()).unwrap();

        // Create a fixture that depends on another
        let dep_fixture = FixtureDefinition::new(&dep_name, "tests/conftest.py", 10);
        let base_fixture = FixtureDefinition::new(&base_name, "tests/conftest.py", 20)
            .with_dependencies(vec![dep_name.clone()]);

        manager.register(dep_fixture);
        manager.register(base_fixture);

        let resolved = manager.resolve_fixtures(std::slice::from_ref(&base_name)).unwrap();

        // Both fixtures should be resolved
        prop_assert_eq!(resolved.len(), 2);

        // Dependency should come before dependent
        let dep_idx = resolved.iter().position(|f| f.definition.name == dep_name).unwrap();
        let base_idx = resolved.iter().position(|f| f.definition.name == base_name).unwrap();

        prop_assert!(dep_idx < base_idx, "Dependency {} should come before {}", dep_name, base_name);
    }

    /// Feature: dx-py-production-ready, Property 9: Fixture Resolution Order
    /// Validates: Requirements 3.2.3, 3.2.7
    ///
    /// Property: Teardown order is reverse of setup order
    #[test]
    fn fixture_teardown_reverse_order(fixtures in prop::collection::vec(arb_fixture_definition(), 1..5)) {
        let temp_dir = tempdir().unwrap();
        let mut manager = FixtureManager::new(temp_dir.path()).unwrap();

        // Register all fixtures
        let mut names = Vec::new();
        for fixture in &fixtures {
            // Ensure unique names
            let unique_name = format!("{}_{}", fixture.name, names.len());
            let mut f = fixture.clone();
            f.name = unique_name.clone();
            manager.register(f);
            names.push(unique_name);
        }

        let resolved = manager.resolve_fixtures(&names).unwrap();
        let teardown = manager.get_teardown_order(&resolved);

        // Teardown should only include generator fixtures
        let generator_count = resolved.iter().filter(|f| f.definition.is_generator).count();
        prop_assert_eq!(teardown.len(), generator_count);

        // Teardown order should be reverse of setup order for generators
        let setup_generators: Vec<_> = resolved.iter()
            .filter(|f| f.definition.is_generator)
            .map(|f| &f.definition.name)
            .collect();

        let teardown_names: Vec<_> = teardown.iter()
            .map(|f| &f.definition.name)
            .collect();

        let reversed_setup: Vec<_> = setup_generators.iter().rev().cloned().collect();
        prop_assert_eq!(teardown_names, reversed_setup, "Teardown should be reverse of setup");
    }

    /// Feature: dx-py-production-ready, Property 9: Fixture Resolution Order
    /// Validates: Requirements 3.2.2
    ///
    /// Property: Fixture cache hash is deterministic
    #[test]
    fn fixture_cache_hash_determinism(source in "def [a-z_]+\\(\\): (return [0-9]+|pass)") {
        let hash1 = FixtureCache::hash_source(&source);
        let hash2 = FixtureCache::hash_source(&source);

        prop_assert_eq!(hash1, hash2, "Same source should produce same hash");
    }

    /// Feature: dx-py-production-ready, Property 9: Fixture Resolution Order
    /// Validates: Requirements 3.2.2
    ///
    /// Property: Different sources produce different hashes (with high probability)
    #[test]
    fn fixture_cache_hash_uniqueness(
        source1 in "def fixture_[a-z]+\\(\\): return [0-9]+",
        source2 in "def fixture_[a-z]+\\(\\): return [0-9]+",
    ) {
        prop_assume!(source1 != source2);

        let hash1 = FixtureCache::hash_source(&source1);
        let hash2 = FixtureCache::hash_source(&source2);

        // Different sources should (almost always) produce different hashes
        // Note: This could theoretically fail due to hash collision, but it's extremely unlikely
        prop_assert_ne!(hash1, hash2, "Different sources should produce different hashes");
    }

    /// Feature: dx-py-production-ready, Property 9: Fixture Resolution Order
    /// Validates: Requirements 3.2.1
    ///
    /// Property: Fixture manager correctly tracks active fixtures
    #[test]
    fn fixture_activation_tracking(
        name in arb_fixture_name(),
        scope in arb_fixture_scope(),
    ) {
        let temp_dir = tempdir().unwrap();
        let mut manager = FixtureManager::new(temp_dir.path()).unwrap();

        let fixture = FixtureDefinition::new(&name, "tests/conftest.py", 10)
            .with_scope(scope);
        manager.register(fixture);

        // Initially not active
        prop_assert!(!manager.is_active(&name));

        // Activate
        manager.activate_fixture(&name, scope);
        prop_assert!(manager.is_active(&name));

        // Deactivate scope
        manager.deactivate_scope(scope);
        prop_assert!(!manager.is_active(&name));
    }
}

/// Feature: dx-py-production-ready, Property 9: Fixture Resolution Order
/// Validates: Requirements 3.2.4
///
/// Property: Chain of dependencies is resolved correctly
#[test]
fn fixture_chain_dependency_resolution() {
    let temp_dir = tempdir().unwrap();
    let mut manager = FixtureManager::new(temp_dir.path()).unwrap();

    // Create a chain: a -> b -> c -> d
    let d = FixtureDefinition::new("fixture_d", "tests/conftest.py", 10);
    let c = FixtureDefinition::new("fixture_c", "tests/conftest.py", 20)
        .with_dependencies(vec!["fixture_d".to_string()]);
    let b = FixtureDefinition::new("fixture_b", "tests/conftest.py", 30)
        .with_dependencies(vec!["fixture_c".to_string()]);
    let a = FixtureDefinition::new("fixture_a", "tests/conftest.py", 40)
        .with_dependencies(vec!["fixture_b".to_string()]);

    manager.register(d);
    manager.register(c);
    manager.register(b);
    manager.register(a);

    let resolved = manager.resolve_fixtures(&["fixture_a".to_string()]).unwrap();

    assert_eq!(resolved.len(), 4);

    // Verify order: d, c, b, a
    let names: Vec<_> = resolved.iter().map(|f| f.definition.name.as_str()).collect();
    let d_idx = names.iter().position(|&n| n == "fixture_d").unwrap();
    let c_idx = names.iter().position(|&n| n == "fixture_c").unwrap();
    let b_idx = names.iter().position(|&n| n == "fixture_b").unwrap();
    let a_idx = names.iter().position(|&n| n == "fixture_a").unwrap();

    assert!(d_idx < c_idx, "d should come before c");
    assert!(c_idx < b_idx, "c should come before b");
    assert!(b_idx < a_idx, "b should come before a");
}

/// Feature: dx-py-production-ready, Property 9: Fixture Resolution Order
/// Validates: Requirements 3.2.4
///
/// Property: Diamond dependency is resolved correctly
#[test]
fn fixture_diamond_dependency_resolution() {
    let temp_dir = tempdir().unwrap();
    let mut manager = FixtureManager::new(temp_dir.path()).unwrap();

    // Create a diamond: a -> b, c; b -> d; c -> d
    let d = FixtureDefinition::new("fixture_d", "tests/conftest.py", 10);
    let b = FixtureDefinition::new("fixture_b", "tests/conftest.py", 20)
        .with_dependencies(vec!["fixture_d".to_string()]);
    let c = FixtureDefinition::new("fixture_c", "tests/conftest.py", 30)
        .with_dependencies(vec!["fixture_d".to_string()]);
    let a = FixtureDefinition::new("fixture_a", "tests/conftest.py", 40)
        .with_dependencies(vec!["fixture_b".to_string(), "fixture_c".to_string()]);

    manager.register(d);
    manager.register(b);
    manager.register(c);
    manager.register(a);

    let resolved = manager.resolve_fixtures(&["fixture_a".to_string()]).unwrap();

    assert_eq!(resolved.len(), 4);

    // Verify d comes before b and c, and b and c come before a
    let names: Vec<_> = resolved.iter().map(|f| f.definition.name.as_str()).collect();
    let d_idx = names.iter().position(|&n| n == "fixture_d").unwrap();
    let b_idx = names.iter().position(|&n| n == "fixture_b").unwrap();
    let c_idx = names.iter().position(|&n| n == "fixture_c").unwrap();
    let a_idx = names.iter().position(|&n| n == "fixture_a").unwrap();

    assert!(d_idx < b_idx, "d should come before b");
    assert!(d_idx < c_idx, "d should come before c");
    assert!(b_idx < a_idx, "b should come before a");
    assert!(c_idx < a_idx, "c should come before a");
}
