//! Property-based tests for dx-check
//!
//! Uses proptest to verify invariants across random inputs.
//! **Validates: Requirement 9.2 - Property-based tests for parsers**

use proptest::prelude::*;
use std::path::Path;

// ============================================================================
// Arbitrary Generators
// ============================================================================

/// Generate arbitrary valid JavaScript identifiers
fn arb_identifier() -> impl Strategy<Value = String> {
    "[a-zA-Z_][a-zA-Z0-9_]{0,20}".prop_map(|s| s)
}

/// Generate arbitrary JavaScript variable declarations
fn arb_var_declaration() -> impl Strategy<Value = String> {
    (
        prop_oneof!["const", "let", "var"],
        arb_identifier(),
        prop_oneof![
            Just("1".to_string()),
            Just("\"hello\"".to_string()),
            Just("true".to_string()),
            Just("null".to_string()),
            Just("[]".to_string()),
            Just("{}".to_string()),
        ],
    )
        .prop_map(|(keyword, name, value)| format!("{} {} = {};", keyword, name, value))
}

/// Generate arbitrary JavaScript function declarations
fn arb_function_declaration() -> impl Strategy<Value = String> {
    (arb_identifier(), prop::collection::vec(arb_identifier(), 0..5)).prop_map(|(name, params)| {
        format!(
            "function {}({}) {{ return null; }}",
            name,
            params.join(", ")
        )
    })
}

/// Generate arbitrary JavaScript code snippets
fn arb_js_code() -> impl Strategy<Value = String> {
    prop::collection::vec(
        prop_oneof![arb_var_declaration(), arb_function_declaration(),],
        1..10,
    )
    .prop_map(|statements| statements.join("\n"))
}

/// Generate arbitrary TOML content
fn arb_toml_content() -> impl Strategy<Value = String> {
    (
        arb_identifier(),
        prop_oneof![
            Just("\"value\"".to_string()),
            Just("123".to_string()),
            Just("true".to_string()),
            Just("false".to_string()),
        ],
    )
        .prop_map(|(key, value)| format!("[section]\n{} = {}\n", key, value))
}

/// Generate arbitrary Markdown content
fn arb_markdown_content() -> impl Strategy<Value = String> {
    (
        prop::collection::vec(
            prop_oneof![
                arb_identifier().prop_map(|s| format!("# {}", s)),
                arb_identifier().prop_map(|s| format!("## {}", s)),
                arb_identifier().prop_map(|s| format!("- {}", s)),
                arb_identifier().prop_map(|s| format!("1. {}", s)),
                arb_identifier(),
            ],
            1..10,
        ),
    )
        .prop_map(|lines| lines.join("\n\n"))
}

// ============================================================================
// Parser Property Tests
// ============================================================================

proptest! {
    #![proptest_config(ProptestConfig::with_cases(100))]

    /// Property: Parsing valid JS code should not panic
    #[test]
    fn prop_parse_js_no_panic(code in arb_js_code()) {
        use dx_check::config::CheckerConfig;
        use dx_check::engine::Checker;

        let checker = Checker::new(CheckerConfig::default());
        // Should not panic - result can be Ok or Err
        let _ = checker.check_source(Path::new("test.js"), &code);
    }

    /// Property: Empty input should be handled gracefully
    #[test]
    fn prop_empty_input_handled(ext in prop_oneof!["js", "ts", "jsx", "tsx"]) {
        use dx_check::config::CheckerConfig;
        use dx_check::engine::Checker;

        let checker = Checker::new(CheckerConfig::default());
        let path = format!("test.{}", ext);
        let result = checker.check_source(Path::new(&path), "");
        // Empty input should not panic and should return Ok
        prop_assert!(result.is_ok());
    }

    /// Property: Whitespace-only input should be handled gracefully
    #[test]
    fn prop_whitespace_only_handled(
        whitespace in "[ \t\n\r]{0,100}",
        ext in prop_oneof!["js", "ts", "jsx", "tsx"]
    ) {
        use dx_check::config::CheckerConfig;
        use dx_check::engine::Checker;

        let checker = Checker::new(CheckerConfig::default());
        let path = format!("test.{}", ext);
        let result = checker.check_source(Path::new(&path), &whitespace);
        prop_assert!(result.is_ok());
    }

    /// Property: Diagnostics should have valid spans
    #[test]
    fn prop_diagnostic_spans_valid(code in arb_js_code()) {
        use dx_check::config::CheckerConfig;
        use dx_check::engine::Checker;

        let checker = Checker::new(CheckerConfig::default());
        if let Ok(diagnostics) = checker.check_source(Path::new("test.js"), &code) {
            for diag in diagnostics {
                // Span start should be <= end
                prop_assert!(diag.span.start <= diag.span.end);
                // Span should be within source bounds
                prop_assert!((diag.span.end as usize) <= code.len() + 1);
            }
        }
    }

    /// Property: Rule IDs should be non-empty
    #[test]
    fn prop_rule_ids_non_empty(code in arb_js_code()) {
        use dx_check::config::CheckerConfig;
        use dx_check::engine::Checker;

        let checker = Checker::new(CheckerConfig::default());
        if let Ok(diagnostics) = checker.check_source(Path::new("test.js"), &code) {
            for diag in diagnostics {
                prop_assert!(!diag.rule_id.is_empty());
            }
        }
    }
}

// ============================================================================
// Configuration Property Tests
// ============================================================================

proptest! {
    #![proptest_config(ProptestConfig::with_cases(50))]

    /// Property: Config serialization round-trip
    #[test]
    fn prop_config_round_trip(
        threads in 0u32..32,
        cache_enabled in any::<bool>(),
        indent_width in 1u32..8,
    ) {
        use dx_check::config::CheckerConfig;

        let mut config = CheckerConfig::default();
        config.parallel.threads = threads;
        config.cache.enabled = cache_enabled;
        config.format.indent_width = indent_width;

        // Serialize to TOML
        let toml_str = toml::to_string(&config).expect("Serialization should succeed");

        // Deserialize back
        let restored: CheckerConfig = toml::from_str(&toml_str).expect("Deserialization should succeed");

        prop_assert_eq!(config.parallel.threads, restored.parallel.threads);
        prop_assert_eq!(config.cache.enabled, restored.cache.enabled);
        prop_assert_eq!(config.format.indent_width, restored.format.indent_width);
    }
}

// ============================================================================
// Span Property Tests
// ============================================================================

proptest! {
    #![proptest_config(ProptestConfig::with_cases(100))]

    /// Property: Span creation should maintain invariants
    #[test]
    fn prop_span_invariants(start in 0u32..1000, len in 0u32..1000) {
        use dx_check::diagnostics::Span;

        let end = start.saturating_add(len);
        let span = Span::new(start, end);

        prop_assert!(span.start <= span.end);
        prop_assert_eq!(span.len(), (end - start) as usize);
    }

    /// Property: Span contains should be consistent
    #[test]
    fn prop_span_contains(start in 0u32..100, len in 1u32..100, offset in 0u32..200) {
        use dx_check::diagnostics::Span;

        let end = start.saturating_add(len);
        let span = Span::new(start, end);

        let contains = span.contains(offset);
        let expected = offset >= start && offset < end;

        prop_assert_eq!(contains, expected);
    }
}

// ============================================================================
// Fix Application Property Tests
// ============================================================================

proptest! {
    #![proptest_config(ProptestConfig::with_cases(50))]

    /// Property: Delete fix should reduce content length
    #[test]
    fn prop_delete_fix_reduces_length(
        prefix in "[a-z]{0,20}",
        to_delete in "[a-z]{1,20}",
        suffix in "[a-z]{0,20}",
    ) {
        use dx_check::diagnostics::{Fix, Span};
        use dx_check::fix::FixEngine;

        let content = format!("{}{}{}", prefix, to_delete, suffix);
        let start = prefix.len() as u32;
        let end = start + to_delete.len() as u32;

        let fix = Fix::delete("Delete", Span::new(start, end));
        let engine = FixEngine::new();
        let result = engine.apply_fix(content.as_bytes(), &fix);

        prop_assert!(result.len() < content.len());
        prop_assert_eq!(result.len(), prefix.len() + suffix.len());
    }

    /// Property: Replace fix should change content
    #[test]
    fn prop_replace_fix_changes_content(
        prefix in "[a-z]{0,10}",
        original in "[a-z]{1,10}",
        replacement in "[A-Z]{1,10}",
        suffix in "[a-z]{0,10}",
    ) {
        use dx_check::diagnostics::{Fix, Span};
        use dx_check::fix::FixEngine;

        // Ensure original and replacement are different
        prop_assume!(original != replacement.to_lowercase());

        let content = format!("{}{}{}", prefix, original, suffix);
        let start = prefix.len() as u32;
        let end = start + original.len() as u32;

        let fix = Fix::replace("Replace", Span::new(start, end), &replacement);
        let engine = FixEngine::new();
        let result = engine.apply_fix(content.as_bytes(), &fix);
        let result_str = String::from_utf8_lossy(&result);

        prop_assert!(result_str.contains(&replacement));
        prop_assert!(!result_str.contains(&original) || prefix.contains(&original) || suffix.contains(&original));
    }
}

// ============================================================================
// Scanner Property Tests
// ============================================================================

proptest! {
    #![proptest_config(ProptestConfig::with_cases(100))]

    /// Property: Scanner should not panic on arbitrary input
    #[test]
    fn prop_scanner_no_panic(input in ".*") {
        use dx_check::scanner::PatternScanner;

        let scanner = PatternScanner::new();
        // Should not panic
        let _ = scanner.scan(input.as_bytes());
        let _ = scanner.has_any_match(input.as_bytes());
    }

    /// Property: Scanner results should be consistent
    #[test]
    fn prop_scanner_consistent(input in "[a-zA-Z0-9 \n\t]{0,1000}") {
        use dx_check::scanner::PatternScanner;

        let scanner = PatternScanner::new();
        let result1 = scanner.scan(input.as_bytes());
        let result2 = scanner.scan(input.as_bytes());

        // Same input should produce same results
        prop_assert_eq!(result1.len(), result2.len());
    }
}

// ============================================================================
// Cache Property Tests
// ============================================================================

proptest! {
    #![proptest_config(ProptestConfig::with_cases(20))]

    /// Property: Cache should return same result for same content
    #[test]
    fn prop_cache_consistency(content in "[a-zA-Z0-9]{10,100}") {
        use dx_check::cache::AstCache;
        use tempfile::tempdir;
        use std::path::PathBuf;

        let temp_dir = tempdir().expect("Failed to create temp dir");
        let cache = AstCache::new(temp_dir.path().to_path_buf(), 1024 * 1024)
            .expect("Failed to create cache");

        let path = PathBuf::from("test.js");

        // First lookup should be a miss
        let result1 = cache.get(&path, content.as_bytes());

        // Store in cache
        let hash = cache.compute_hash(content.as_bytes());
        cache.put(&path, content.as_bytes(), vec![]);

        // Second lookup should be a hit with same hash
        let result2 = cache.get(&path, content.as_bytes());

        // If first was miss and we stored, second should be hit
        if result1.is_none() {
            prop_assert!(result2.is_some());
        }
    }
}

// ============================================================================
// Rule Registry Property Tests
// ============================================================================

proptest! {
    #![proptest_config(ProptestConfig::with_cases(50))]

    /// Property: Enabling a rule should make it enabled
    #[test]
    fn prop_rule_enable_disable(rule_name in prop_oneof![
        Just("no-console"),
        Just("no-debugger"),
        Just("no-eval"),
        Just("eqeqeq"),
        Just("prefer-const"),
    ]) {
        use dx_check::rules::RuleRegistry;

        let mut registry = RuleRegistry::with_builtins();

        // Enable the rule
        registry.enable(&rule_name);
        prop_assert!(registry.is_enabled(&rule_name));

        // Disable the rule
        registry.disable(&rule_name);
        prop_assert!(!registry.is_enabled(&rule_name));
    }
}
