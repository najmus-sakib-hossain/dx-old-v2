//! Property-based tests for dx-py-validator
//!
//! **Feature: dx-py-game-changer, Property 9: Compatibility Matrix Completeness**
//! **Validates: Requirements 7.1, 7.2, 7.3, 7.4, 7.5**

use proptest::prelude::*;
use dx_py_validator::*;
use std::collections::HashMap;
use std::time::Duration;

// Generators for test data

fn arb_framework_name() -> impl Strategy<Value = String> {
    prop_oneof![
        Just("Django".to_string()),
        Just("Flask".to_string()),
        Just("FastAPI".to_string()),
        Just("NumPy".to_string()),
        Just("Pandas".to_string()),
        "[a-zA-Z][a-zA-Z0-9_]{2,15}".prop_map(|s| s),
    ]
}

fn arb_version() -> impl Strategy<Value = String> {
    (1u32..10, 0u32..20, 0u32..10).prop_map(|(major, minor, patch)| {
        format!("{}.{}.{}", major, minor, patch)
    })
}

fn arb_framework_info() -> impl Strategy<Value = FrameworkInfo> {
    (arb_framework_name(), arb_version(), 0.5f64..1.0).prop_map(|(name, version, min_rate)| {
        FrameworkInfo::new(name, version).with_min_pass_rate(min_rate)
    })
}

fn arb_test_counts() -> impl Strategy<Value = (usize, usize, usize, usize)> {
    // (passed, failed, skipped, errors)
    (0usize..1000, 0usize..100, 0usize..50, 0usize..20)
}

fn arb_failure_category() -> impl Strategy<Value = FailureCategory> {
    prop_oneof![
        Just(FailureCategory::CExtensionLoad),
        Just(FailureCategory::MissingApi),
        Just(FailureCategory::AsyncBehavior),
        Just(FailureCategory::ImportError),
        Just(FailureCategory::RuntimeError),
        Just(FailureCategory::TypeMismatch),
        Just(FailureCategory::MemoryError),
        Just(FailureCategory::AssertionError),
        Just(FailureCategory::Timeout),
        Just(FailureCategory::Unknown),
    ]
}

fn arb_test_failure() -> impl Strategy<Value = TestFailure> {
    ("[a-z_]+::[a-z_]+", "[A-Za-z ]+").prop_map(|(name, msg)| {
        TestFailure::new(name, msg)
    })
}

fn arb_failure_categories() -> impl Strategy<Value = HashMap<FailureCategory, Vec<TestFailure>>> {
    prop::collection::vec((arb_failure_category(), prop::collection::vec(arb_test_failure(), 0..5)), 0..5)
        .prop_map(|pairs| {
            let mut map = HashMap::new();
            for (cat, failures) in pairs {
                map.entry(cat).or_insert_with(Vec::new).extend(failures);
            }
            map
        })
}

fn arb_framework_test_result() -> impl Strategy<Value = FrameworkTestResult> {
    (
        arb_framework_info(),
        arb_test_counts(),
        arb_failure_categories(),
        1u64..3600,
    ).prop_map(|(framework, (passed, failed, skipped, errors), failure_categories, duration_secs)| {
        FrameworkTestResult {
            framework,
            total_tests: passed + failed + skipped + errors,
            passed,
            failed,
            skipped,
            errors,
            failure_categories,
            duration: Duration::from_secs(duration_secs),
            timestamp: chrono::Utc::now(),
            raw_output: None,
        }
    })
}

fn arb_dx_py_version() -> impl Strategy<Value = String> {
    (0u32..2, 1u32..20, 0u32..50).prop_map(|(major, minor, patch)| {
        format!("{}.{}.{}", major, minor, patch)
    })
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(100))]

    // =========================================================================
    // Property 9: Compatibility Matrix Completeness
    // *For any* set of framework test results, the generated Compatibility_Matrix
    // should contain: (a) accurate pass/fail counts, (b) correct failure
    // categorization, (c) valid markdown output with version information,
    // (d) correct regression detection when compared to previous results.
    // **Validates: Requirements 7.1, 7.2, 7.3, 7.4, 7.5**
    // =========================================================================

    /// Property 9a: Matrix contains accurate pass/fail counts
    #[test]
    fn prop_matrix_accurate_counts(
        results in prop::collection::vec(arb_framework_test_result(), 1..10),
        version in arb_dx_py_version()
    ) {
        let mut matrix = CompatibilityMatrix::new(&version);
        matrix.add_results(results.clone());
        
        // Verify total counts match
        let expected_total: usize = results.iter().map(|r| r.total_tests).sum();
        let expected_passed: usize = results.iter().map(|r| r.passed).sum();
        
        let json = matrix.generate_json();
        let frameworks = json["frameworks"].as_array().unwrap();
        
        let actual_total: usize = frameworks.iter()
            .map(|f| f["total"].as_u64().unwrap() as usize)
            .sum();
        let actual_passed: usize = frameworks.iter()
            .map(|f| f["passed"].as_u64().unwrap() as usize)
            .sum();
        
        prop_assert_eq!(actual_total, expected_total, "Total test count mismatch");
        prop_assert_eq!(actual_passed, expected_passed, "Passed test count mismatch");
    }

    /// Property 9b: Matrix correctly categorizes failures
    #[test]
    fn prop_matrix_correct_failure_categorization(
        results in prop::collection::vec(arb_framework_test_result(), 1..5),
        version in arb_dx_py_version()
    ) {
        let mut matrix = CompatibilityMatrix::new(&version);
        matrix.add_results(results.clone());
        
        // Count expected failures by category
        let mut expected_counts: HashMap<FailureCategory, usize> = HashMap::new();
        for result in &results {
            for (cat, failures) in &result.failure_categories {
                *expected_counts.entry(*cat).or_insert(0) += failures.len();
            }
        }
        
        // Get actual failure summary
        let actual_counts = matrix.failure_summary();
        
        // Verify counts match
        for (cat, expected) in &expected_counts {
            let actual = actual_counts.get(cat).copied().unwrap_or(0);
            prop_assert_eq!(actual, *expected, 
                "Failure count mismatch for category {:?}", cat);
        }
    }

    /// Property 9c: Markdown output contains version information
    #[test]
    fn prop_matrix_markdown_contains_version(
        results in prop::collection::vec(arb_framework_test_result(), 1..5),
        version in arb_dx_py_version()
    ) {
        let mut matrix = CompatibilityMatrix::new(&version);
        matrix.add_results(results);
        
        let markdown = matrix.generate_markdown();
        
        // Must contain version
        prop_assert!(markdown.contains(&version), 
            "Markdown should contain DX-Py version");
        
        // Must contain header
        prop_assert!(markdown.contains("# DX-Py Compatibility Matrix"),
            "Markdown should contain header");
        
        // Must contain table structure
        prop_assert!(markdown.contains("| Framework |"),
            "Markdown should contain framework table");
    }

    /// Property 9d: Regression detection is correct
    #[test]
    fn prop_regression_detection_correct(
        prev_results in prop::collection::vec(arb_framework_test_result(), 1..5),
        curr_results in prop::collection::vec(arb_framework_test_result(), 1..5),
        prev_version in arb_dx_py_version(),
        curr_version in arb_dx_py_version()
    ) {
        let previous = CompatibilitySnapshot::new(&prev_version, prev_results.clone());
        let current = CompatibilitySnapshot::new(&curr_version, curr_results.clone());
        
        let detector = RegressionDetector::new();
        let report = detector.compare(&previous, &current);
        
        // Verify version information
        prop_assert_eq!(report.previous_version, prev_version);
        prop_assert_eq!(report.current_version, curr_version);
        
        // Verify regression count matches actual regressions
        let actual_regressions = report.changes.iter()
            .filter(|c| c.change_type == regression::ChangeType::Regression)
            .count();
        prop_assert_eq!(report.regression_count, actual_regressions);
        
        // Verify improvement count matches actual improvements
        let actual_improvements = report.changes.iter()
            .filter(|c| c.change_type == regression::ChangeType::Improvement)
            .count();
        prop_assert_eq!(report.improvement_count, actual_improvements);
    }

    /// Property 9e: Overall score is within valid range
    #[test]
    fn prop_overall_score_valid_range(
        results in prop::collection::vec(arb_framework_test_result(), 0..10),
        version in arb_dx_py_version()
    ) {
        let mut matrix = CompatibilityMatrix::new(&version);
        matrix.add_results(results);
        
        let score = matrix.overall_score();
        
        prop_assert!(score >= 0.0, "Score should be >= 0");
        prop_assert!(score <= 100.0, "Score should be <= 100");
    }

    /// Property 9f: Pass rate calculation is correct
    #[test]
    fn prop_pass_rate_calculation(
        passed in 0usize..1000,
        failed in 0usize..100,
        skipped in 0usize..50,
        errors in 0usize..20
    ) {
        let total = passed + failed + skipped + errors;
        let result = FrameworkTestResult {
            framework: FrameworkInfo::new("Test", "1.0"),
            total_tests: total,
            passed,
            failed,
            skipped,
            errors,
            failure_categories: HashMap::new(),
            duration: Duration::from_secs(1),
            timestamp: chrono::Utc::now(),
            raw_output: None,
        };
        
        let rate = result.pass_rate();
        
        if total == 0 {
            prop_assert_eq!(rate, 0.0, "Empty result should have 0% pass rate");
        } else {
            let expected = passed as f64 / total as f64;
            prop_assert!((rate - expected).abs() < 0.0001, 
                "Pass rate calculation incorrect: expected {}, got {}", expected, rate);
        }
    }

    /// Property 9g: JSON output is valid and complete
    #[test]
    fn prop_json_output_complete(
        results in prop::collection::vec(arb_framework_test_result(), 1..5),
        version in arb_dx_py_version()
    ) {
        let mut matrix = CompatibilityMatrix::new(&version);
        matrix.add_results(results.clone());
        
        let json = matrix.generate_json();
        
        // Must have required fields
        prop_assert!(json.get("dx_py_version").is_some(), "JSON must have dx_py_version");
        prop_assert!(json.get("overall_score").is_some(), "JSON must have overall_score");
        prop_assert!(json.get("frameworks").is_some(), "JSON must have frameworks");
        prop_assert!(json.get("generated_at").is_some(), "JSON must have generated_at");
        
        // Framework count must match
        let frameworks = json["frameworks"].as_array().unwrap();
        prop_assert_eq!(frameworks.len(), results.len(), 
            "JSON framework count should match input");
    }

    /// Property 9h: Snapshot preserves all data
    #[test]
    fn prop_snapshot_preserves_data(
        results in prop::collection::vec(arb_framework_test_result(), 1..5),
        version in arb_dx_py_version()
    ) {
        let mut matrix = CompatibilityMatrix::new(&version);
        matrix.add_results(results.clone());
        
        let snapshot = matrix.create_snapshot();
        
        prop_assert_eq!(snapshot.dx_py_version, version);
        prop_assert_eq!(snapshot.results.len(), results.len());
        
        // Verify pass rates are preserved
        for (original, snapshotted) in results.iter().zip(snapshot.results.iter()) {
            prop_assert!((original.pass_rate() - snapshotted.pass_rate()).abs() < 0.0001,
                "Snapshot should preserve pass rates");
        }
    }
}

// Additional unit tests for edge cases

#[test]
fn test_empty_matrix() {
    let matrix = CompatibilityMatrix::new("0.1.0");
    
    assert_eq!(matrix.overall_score(), 0.0);
    assert_eq!(matrix.overall_pass_rate(), 0.0);
    
    let md = matrix.generate_markdown();
    assert!(md.contains("DX-Py Compatibility Matrix"));
}

#[test]
fn test_failure_categorizer_all_categories() {
    let _categorizer = FailureCategorizer::new();
    
    // Test each category has a description
    let categories = [
        FailureCategory::CExtensionLoad,
        FailureCategory::MissingApi,
        FailureCategory::AsyncBehavior,
        FailureCategory::ImportError,
        FailureCategory::RuntimeError,
        FailureCategory::TypeMismatch,
        FailureCategory::MemoryError,
        FailureCategory::AssertionError,
        FailureCategory::Timeout,
        FailureCategory::Unknown,
    ];
    
    for cat in categories {
        assert!(!cat.description().is_empty(), 
            "Category {:?} should have a description", cat);
    }
}

#[test]
fn test_regression_report_markdown() {
    let prev = CompatibilitySnapshot::new("0.1.0", vec![
        FrameworkTestResult {
            framework: FrameworkInfo::new("Django", "4.2"),
            total_tests: 100,
            passed: 80,
            failed: 20,
            skipped: 0,
            errors: 0,
            failure_categories: HashMap::new(),
            duration: Duration::from_secs(10),
            timestamp: chrono::Utc::now(),
            raw_output: None,
        },
    ]);
    
    let curr = CompatibilitySnapshot::new("0.2.0", vec![
        FrameworkTestResult {
            framework: FrameworkInfo::new("Django", "4.2"),
            total_tests: 100,
            passed: 95,
            failed: 5,
            skipped: 0,
            errors: 0,
            failure_categories: HashMap::new(),
            duration: Duration::from_secs(10),
            timestamp: chrono::Utc::now(),
            raw_output: None,
        },
    ]);
    
    let detector = RegressionDetector::new();
    let report = detector.compare(&prev, &curr);
    let md = report.generate_markdown();
    
    assert!(md.contains("Regression Report"));
    assert!(md.contains("0.1.0"));
    assert!(md.contains("0.2.0"));
    assert!(md.contains("Django"));
}
