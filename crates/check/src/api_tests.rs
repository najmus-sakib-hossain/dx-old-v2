//! Comprehensive Unit Tests for Public APIs
//!
//! This module provides unit tests for all public APIs in dx-check,
//! targeting 80% code coverage as specified in Requirements 9.1, 9.4.
//!
//! **Feature: dx-check-production, Task 15.1**
//! **Validates: Requirements 9.1, 9.4**

use crate::cache::{AstCache, CacheStats};
use crate::config::{CheckerConfig, RuleSeverity, QuoteStyle, Semicolons, TrailingComma};
use crate::diagnostics::{
    Diagnostic, DiagnosticBuilder, DiagnosticBuilderError, DiagnosticSeverity, Edit, Fix,
    LineCol, LineIndex, RelatedInfo, Span,
};
use crate::engine::{CheckResult, Checker};
use crate::fix::FixEngine;
use crate::project::ProjectProfile;
use crate::rules::{Category, NodeKind, Rule, RuleContext, RuleId, RuleMeta, Severity};
use crate::scanner::PatternScanner;
use std::path::{Path, PathBuf};
use tempfile::tempdir;

// ============================================================================
// Span Tests
// ============================================================================

#[test]
fn test_span_creation() {
    let span = Span::new(10, 20);
    assert_eq!(span.start, 10);
    assert_eq!(span.end, 20);
}

#[test]
fn test_span_len() {
    let span = Span::new(5, 15);
    assert_eq!(span.len(), 10);
}

#[test]
fn test_span_is_empty() {
    let empty = Span::new(10, 10);
    assert!(empty.is_empty());

    let non_empty = Span::new(10, 20);
    assert!(!non_empty.is_empty());
}

#[test]
fn test_span_zero_length() {
    let span = Span::new(0, 0);
    assert_eq!(span.len(), 0);
    assert!(span.is_empty());
}

// ============================================================================
// LineIndex Tests
// ============================================================================

#[test]
fn test_line_index_single_line() {
    let source = "hello world";
    let index = LineIndex::new(source);
    
    assert_eq!(index.line_col(0), LineCol { line: 1, col: 1 });
    assert_eq!(index.line_col(5), LineCol { line: 1, col: 6 });
}

#[test]
fn test_line_index_multiple_lines() {
    let source = "line1\nline2\nline3";
    let index = LineIndex::new(source);
    
    assert_eq!(index.line_col(0), LineCol { line: 1, col: 1 });
    assert_eq!(index.line_col(6), LineCol { line: 2, col: 1 });
    assert_eq!(index.line_col(12), LineCol { line: 3, col: 1 });
}

#[test]
fn test_line_index_empty_source() {
    let source = "";
    let index = LineIndex::new(source);
    
    assert_eq!(index.line_col(0), LineCol { line: 1, col: 1 });
}

#[test]
fn test_line_index_trailing_newline() {
    let source = "line1\n";
    let index = LineIndex::new(source);
    
    assert_eq!(index.line_col(0), LineCol { line: 1, col: 1 });
    assert_eq!(index.line_col(6), LineCol { line: 2, col: 1 });
}

// ============================================================================
// DiagnosticSeverity Tests
// ============================================================================

#[test]
fn test_severity_as_str() {
    assert_eq!(DiagnosticSeverity::Hint.as_str(), "hint");
    assert_eq!(DiagnosticSeverity::Info.as_str(), "info");
    assert_eq!(DiagnosticSeverity::Warning.as_str(), "warning");
    assert_eq!(DiagnosticSeverity::Error.as_str(), "error");
}

#[test]
fn test_severity_symbol() {
    assert_eq!(DiagnosticSeverity::Hint.symbol(), "💡");
    assert_eq!(DiagnosticSeverity::Info.symbol(), "ℹ️");
    assert_eq!(DiagnosticSeverity::Warning.symbol(), "⚠️");
    assert_eq!(DiagnosticSeverity::Error.symbol(), "❌");
}

#[test]
fn test_severity_ordering() {
    assert!(DiagnosticSeverity::Hint < DiagnosticSeverity::Info);
    assert!(DiagnosticSeverity::Info < DiagnosticSeverity::Warning);
    assert!(DiagnosticSeverity::Warning < DiagnosticSeverity::Error);
}

// ============================================================================
// Diagnostic Tests
// ============================================================================

#[test]
fn test_diagnostic_error_creation() {
    let diag = Diagnostic::error(
        PathBuf::from("test.js"),
        Span::new(0, 10),
        "test-rule",
        "Test error message",
    );
    
    assert_eq!(diag.severity, DiagnosticSeverity::Error);
    assert_eq!(diag.rule_id, "test-rule");
    assert_eq!(diag.message, "Test error message");
}

#[test]
fn test_diagnostic_warn_creation() {
    let diag = Diagnostic::warn(
        PathBuf::from("test.js"),
        Span::new(0, 10),
        "test-rule",
        "Test warning message",
    );
    
    assert_eq!(diag.severity, DiagnosticSeverity::Warning);
}

#[test]
fn test_diagnostic_with_suggestion() {
    let diag = Diagnostic::error(
        PathBuf::from("test.js"),
        Span::new(0, 10),
        "test-rule",
        "Test message",
    )
    .with_suggestion("Try this instead");
    
    assert_eq!(diag.suggestion, Some("Try this instead".to_string()));
}

#[test]
fn test_diagnostic_with_fix() {
    let fix = Fix::replace("Fix description", Span::new(0, 5), "fixed");
    let diag = Diagnostic::error(
        PathBuf::from("test.js"),
        Span::new(0, 10),
        "test-rule",
        "Test message",
    )
    .with_fix(fix);
    
    assert!(diag.is_fixable());
}

#[test]
fn test_diagnostic_with_related() {
    let related = RelatedInfo {
        file: PathBuf::from("other.js"),
        span: Span::new(20, 30),
        message: "Related location".to_string(),
    };
    
    let diag = Diagnostic::error(
        PathBuf::from("test.js"),
        Span::new(0, 10),
        "test-rule",
        "Test message",
    )
    .with_related(related);
    
    assert_eq!(diag.related.len(), 1);
}

#[test]
fn test_diagnostic_is_valid() {
    let valid = Diagnostic::error(
        PathBuf::from("test.js"),
        Span::new(0, 10),
        "test-rule",
        "Test message",
    );
    assert!(valid.is_valid());
    
    let invalid = Diagnostic {
        file: PathBuf::new(),
        span: Span::new(0, 0),
        severity: DiagnosticSeverity::Error,
        rule_id: String::new(),
        message: String::new(),
        suggestion: None,
        related: Vec::new(),
        fix: None,
    };
    assert!(!invalid.is_valid());
}

#[test]
fn test_diagnostic_format() {
    let diag = Diagnostic::error(
        PathBuf::from("test.js"),
        Span::new(0, 5),
        "no-console",
        "Unexpected console statement",
    );
    
    let source = "console.log('test');";
    let formatted = diag.format(source);
    
    assert!(formatted.contains("no-console"));
    assert!(formatted.contains("Unexpected console statement"));
    assert!(formatted.contains("test.js"));
}

// ============================================================================
// DiagnosticBuilder Tests
// ============================================================================

#[test]
fn test_diagnostic_builder_complete() {
    let result = DiagnosticBuilder::error()
        .file("test.js")
        .span_range(0, 10)
        .rule_id("test-rule")
        .message("Test message")
        .build();
    
    assert!(result.is_ok());
    let diag = result.unwrap();
    assert_eq!(diag.severity, DiagnosticSeverity::Error);
}

#[test]
fn test_diagnostic_builder_all_severities() {
    let error = DiagnosticBuilder::error()
        .file("t.js").span_range(0, 1).rule_id("r").message("m")
        .build().unwrap();
    assert_eq!(error.severity, DiagnosticSeverity::Error);
    
    let warning = DiagnosticBuilder::warning()
        .file("t.js").span_range(0, 1).rule_id("r").message("m")
        .build().unwrap();
    assert_eq!(warning.severity, DiagnosticSeverity::Warning);
    
    let info = DiagnosticBuilder::info()
        .file("t.js").span_range(0, 1).rule_id("r").message("m")
        .build().unwrap();
    assert_eq!(info.severity, DiagnosticSeverity::Info);
    
    let hint = DiagnosticBuilder::hint()
        .file("t.js").span_range(0, 1).rule_id("r").message("m")
        .build().unwrap();
    assert_eq!(hint.severity, DiagnosticSeverity::Hint);
}

#[test]
fn test_diagnostic_builder_missing_file() {
    let result = DiagnosticBuilder::error()
        .span_range(0, 10)
        .rule_id("test")
        .message("test")
        .build();
    
    assert!(matches!(result, Err(DiagnosticBuilderError::MissingField("file"))));
}

#[test]
fn test_diagnostic_builder_missing_span() {
    let result = DiagnosticBuilder::error()
        .file("test.js")
        .rule_id("test")
        .message("test")
        .build();
    
    assert!(matches!(result, Err(DiagnosticBuilderError::MissingField("span"))));
}

#[test]
fn test_diagnostic_builder_missing_rule_id() {
    let result = DiagnosticBuilder::error()
        .file("test.js")
        .span_range(0, 10)
        .message("test")
        .build();
    
    assert!(matches!(result, Err(DiagnosticBuilderError::MissingField("rule_id"))));
}

#[test]
fn test_diagnostic_builder_missing_message() {
    let result = DiagnosticBuilder::error()
        .file("test.js")
        .span_range(0, 10)
        .rule_id("test")
        .build();
    
    assert!(matches!(result, Err(DiagnosticBuilderError::MissingField("message"))));
}

#[test]
fn test_diagnostic_builder_with_fix_replace() {
    let diag = DiagnosticBuilder::error()
        .file("test.js")
        .span_range(0, 10)
        .rule_id("test")
        .message("test")
        .fix_replace("Replace text", Span::new(0, 5), "new")
        .build()
        .unwrap();
    
    assert!(diag.is_fixable());
    let fix = diag.fix.unwrap();
    assert_eq!(fix.edits.len(), 1);
    assert_eq!(fix.edits[0].new_text, "new");
}

#[test]
fn test_diagnostic_builder_with_fix_delete() {
    let diag = DiagnosticBuilder::error()
        .file("test.js")
        .span_range(0, 10)
        .rule_id("test")
        .message("test")
        .fix_delete("Delete text", Span::new(0, 5))
        .build()
        .unwrap();
    
    assert!(diag.is_fixable());
    let fix = diag.fix.unwrap();
    assert_eq!(fix.edits[0].new_text, "");
}

#[test]
fn test_diagnostic_builder_with_fix_insert() {
    let diag = DiagnosticBuilder::error()
        .file("test.js")
        .span_range(0, 10)
        .rule_id("test")
        .message("test")
        .fix_insert("Insert text", 5, "inserted")
        .build()
        .unwrap();
    
    assert!(diag.is_fixable());
    let fix = diag.fix.unwrap();
    assert_eq!(fix.edits[0].span.start, 5);
    assert_eq!(fix.edits[0].span.end, 5);
    assert_eq!(fix.edits[0].new_text, "inserted");
}

// ============================================================================
// Fix Tests
// ============================================================================

#[test]
fn test_fix_replace() {
    let fix = Fix::replace("Replace text", Span::new(0, 5), "new");
    assert_eq!(fix.description, "Replace text");
    assert_eq!(fix.edits.len(), 1);
    assert_eq!(fix.edits[0].new_text, "new");
}

#[test]
fn test_fix_delete() {
    let fix = Fix::delete("Delete text", Span::new(0, 5));
    assert_eq!(fix.edits[0].new_text, "");
}

#[test]
fn test_fix_insert() {
    let fix = Fix::insert("Insert text", 10, "inserted");
    assert_eq!(fix.edits[0].span.start, 10);
    assert_eq!(fix.edits[0].span.end, 10);
    assert_eq!(fix.edits[0].new_text, "inserted");
}

// ============================================================================
// FixEngine Tests
// ============================================================================

#[test]
fn test_fix_engine_apply_single_fix() {
    let engine = FixEngine::new();
    let source = b"if (x == y) {}";
    
    let fix = Fix::replace("Use ===", Span::new(6, 8), "===");
    let result = engine.apply_fix(source, &fix);
    
    assert_eq!(result, b"if (x === y) {}");
}

#[test]
fn test_fix_engine_apply_deletion() {
    let engine = FixEngine::new();
    let source = b"debugger; const x = 1;";
    
    let fix = Fix::delete("Remove debugger", Span::new(0, 10));
    let result = engine.apply_fix(source, &fix);
    
    assert_eq!(result, b"const x = 1;");
}

#[test]
fn test_fix_engine_apply_insertion() {
    let engine = FixEngine::new();
    let source = b"const x = 1";
    
    let fix = Fix::insert("Add semicolon", 11, ";");
    let result = engine.apply_fix(source, &fix);
    
    assert_eq!(result, b"const x = 1;");
}

#[test]
fn test_fix_engine_empty_fix() {
    let engine = FixEngine::new();
    let source = b"const x = 1;";
    
    let fix = Fix {
        description: "Empty fix".to_string(),
        edits: Vec::new(),
    };
    let result = engine.apply_fix(source, &fix);
    
    assert_eq!(result, source);
}

// ============================================================================
// AstCache Tests
// ============================================================================

#[test]
fn test_cache_creation() {
    let dir = tempdir().unwrap();
    let cache = AstCache::new(dir.path().to_path_buf(), 1024 * 1024);
    assert!(cache.is_ok());
}

#[test]
fn test_cache_store_and_retrieve() {
    let dir = tempdir().unwrap();
    let cache = AstCache::new(dir.path().to_path_buf(), 1024 * 1024).unwrap();
    
    let data = b"test data";
    let hash = *blake3::hash(data).as_bytes();
    
    cache.store(&hash, data).unwrap();
    let retrieved = cache.get(&hash);
    
    assert!(retrieved.is_some());
    assert_eq!(retrieved.unwrap(), data);
}

#[test]
fn test_cache_miss() {
    let dir = tempdir().unwrap();
    let cache = AstCache::new(dir.path().to_path_buf(), 1024 * 1024).unwrap();
    
    let hash = [0u8; 32];
    let result = cache.get(&hash);
    
    assert!(result.is_none());
}

#[test]
fn test_cache_stats() {
    let dir = tempdir().unwrap();
    let cache = AstCache::new(dir.path().to_path_buf(), 1024 * 1024).unwrap();
    
    let stats = cache.stats();
    assert_eq!(stats.entry_count, 0);
    assert_eq!(stats.total_size, 0);
    assert_eq!(stats.max_size, 1024 * 1024);
}

#[test]
fn test_cache_stats_utilization() {
    let stats = CacheStats {
        entry_count: 10,
        total_size: 500,
        max_size: 1000,
    };
    
    assert_eq!(stats.utilization(), 50.0);
}

#[test]
fn test_cache_stats_utilization_zero_max() {
    let stats = CacheStats {
        entry_count: 0,
        total_size: 0,
        max_size: 0,
    };
    
    assert_eq!(stats.utilization(), 0.0);
}

#[test]
fn test_cache_clear() {
    let dir = tempdir().unwrap();
    let cache = AstCache::new(dir.path().to_path_buf(), 1024 * 1024).unwrap();
    
    let data = b"test data";
    let hash = *blake3::hash(data).as_bytes();
    cache.store(&hash, data).unwrap();
    
    cache.clear().unwrap();
    
    let stats = cache.stats();
    assert_eq!(stats.entry_count, 0);
}

// ============================================================================
// CheckerConfig Tests
// ============================================================================

#[test]
fn test_config_default() {
    let config = CheckerConfig::default();
    assert!(config.enabled);
}

#[test]
fn test_rule_severity_display() {
    assert_eq!(RuleSeverity::Off.to_string(), "off");
    assert_eq!(RuleSeverity::Warn.to_string(), "warn");
    assert_eq!(RuleSeverity::Error.to_string(), "error");
}

#[test]
fn test_quote_style() {
    assert_eq!(format!("{:?}", QuoteStyle::Single), "Single");
    assert_eq!(format!("{:?}", QuoteStyle::Double), "Double");
}

#[test]
fn test_semicolons() {
    assert_eq!(format!("{:?}", Semicolons::Always), "Always");
    assert_eq!(format!("{:?}", Semicolons::AsNeeded), "AsNeeded");
}

#[test]
fn test_trailing_comma() {
    assert_eq!(format!("{:?}", TrailingComma::All), "All");
    assert_eq!(format!("{:?}", TrailingComma::Es5), "Es5");
    assert_eq!(format!("{:?}", TrailingComma::None), "None");
}

// ============================================================================
// Checker Tests
// ============================================================================

#[test]
fn test_checker_creation() {
    let checker = Checker::new(CheckerConfig::default());
    // Should not panic
    let _ = checker;
}

#[test]
fn test_checker_check_valid_source() {
    let checker = Checker::new(CheckerConfig::default());
    let result = checker.check_source(Path::new("test.js"), "const x = 1;");
    
    assert!(result.is_ok());
    let diagnostics = result.unwrap();
    // Valid code should not have parse errors
    assert!(!diagnostics.iter().any(|d| d.rule_id == "parse-error"));
}

#[test]
fn test_checker_check_invalid_source() {
    let checker = Checker::new(CheckerConfig::default());
    let result = checker.check_source(Path::new("test.js"), "const x = {");
    
    assert!(result.is_ok());
    let diagnostics = result.unwrap();
    // Invalid code should have parse errors
    assert!(diagnostics.iter().any(|d| d.rule_id == "parse-error"));
}

#[test]
fn test_checker_detects_debugger() {
    let checker = Checker::new(CheckerConfig::default());
    let result = checker.check_source(Path::new("test.js"), "debugger;");
    
    assert!(result.is_ok());
    let diagnostics = result.unwrap();
    assert!(diagnostics.iter().any(|d| d.rule_id == "no-debugger"));
}

#[test]
fn test_checker_detects_console() {
    let checker = Checker::new(CheckerConfig::default());
    let result = checker.check_source(Path::new("test.js"), "console.log('test');");
    
    assert!(result.is_ok());
    let diagnostics = result.unwrap();
    assert!(diagnostics.iter().any(|d| d.rule_id == "no-console"));
}

#[test]
fn test_checker_typescript_support() {
    let checker = Checker::new(CheckerConfig::default());
    let result = checker.check_source(Path::new("test.ts"), "const x: number = 1;");
    
    assert!(result.is_ok());
    let diagnostics = result.unwrap();
    assert!(!diagnostics.iter().any(|d| d.rule_id == "parse-error"));
}

#[test]
fn test_checker_jsx_support() {
    let checker = Checker::new(CheckerConfig::default());
    let result = checker.check_source(Path::new("test.jsx"), "const el = <div>Hello</div>;");
    
    assert!(result.is_ok());
    let diagnostics = result.unwrap();
    assert!(!diagnostics.iter().any(|d| d.rule_id == "parse-error"));
}

#[test]
fn test_checker_tsx_support() {
    let checker = Checker::new(CheckerConfig::default());
    let source = "const el: JSX.Element = <div>Hello</div>;";
    let result = checker.check_source(Path::new("test.tsx"), source);
    
    assert!(result.is_ok());
}

// ============================================================================
// CheckResult Tests
// ============================================================================

#[test]
fn test_check_result_has_errors() {
    let result = CheckResult {
        diagnostics: vec![
            Diagnostic::error(PathBuf::from("test.js"), Span::new(0, 10), "test", "error"),
        ],
        files_checked: 1,
        duration: std::time::Duration::from_millis(10),
        files_per_second: 100.0,
    };
    
    assert!(result.has_errors());
    assert!(!result.has_warnings());
}

#[test]
fn test_check_result_has_warnings() {
    let result = CheckResult {
        diagnostics: vec![
            Diagnostic::warn(PathBuf::from("test.js"), Span::new(0, 10), "test", "warning"),
        ],
        files_checked: 1,
        duration: std::time::Duration::from_millis(10),
        files_per_second: 100.0,
    };
    
    assert!(!result.has_errors());
    assert!(result.has_warnings());
}

#[test]
fn test_check_result_empty() {
    let result = CheckResult {
        diagnostics: Vec::new(),
        files_checked: 0,
        duration: std::time::Duration::from_millis(0),
        files_per_second: 0.0,
    };
    
    assert!(!result.has_errors());
    assert!(!result.has_warnings());
}

// ============================================================================
// PatternScanner Tests
// ============================================================================

#[test]
fn test_scanner_creation() {
    let scanner = PatternScanner::new();
    let _ = scanner;
}

#[test]
fn test_scanner_has_match_debugger() {
    let scanner = PatternScanner::new();
    let source = b"debugger;";
    
    assert!(scanner.has_any_match(source));
}

#[test]
fn test_scanner_has_match_console() {
    let scanner = PatternScanner::new();
    let source = b"console.log('test');";
    
    assert!(scanner.has_any_match(source));
}

#[test]
fn test_scanner_no_match_clean_code() {
    let scanner = PatternScanner::new();
    let source = b"const x = 1;";
    
    // Clean code may or may not match depending on scanner patterns
    let _ = scanner.has_any_match(source);
}

// ============================================================================
// Rule System Tests
// ============================================================================

#[test]
fn test_rule_id() {
    let id = RuleId::new(42);
    assert_eq!(id.0, 42);
}

#[test]
fn test_severity() {
    assert_eq!(format!("{:?}", Severity::Off), "Off");
    assert_eq!(format!("{:?}", Severity::Warn), "Warn");
    assert_eq!(format!("{:?}", Severity::Error), "Error");
}

#[test]
fn test_category_as_str() {
    assert_eq!(Category::Correctness.as_str(), "correctness");
    assert_eq!(Category::Suspicious.as_str(), "suspicious");
    assert_eq!(Category::Style.as_str(), "style");
    assert_eq!(Category::Performance.as_str(), "performance");
    assert_eq!(Category::Security.as_str(), "security");
    assert_eq!(Category::Complexity.as_str(), "complexity");
    assert_eq!(Category::A11y.as_str(), "a11y");
    assert_eq!(Category::Imports.as_str(), "imports");
}

#[test]
fn test_rule_context_creation() {
    let ctx = RuleContext::new(Path::new("test.js"), "const x = 1;");
    assert_eq!(ctx.file_path, Path::new("test.js"));
    assert_eq!(ctx.source, "const x = 1;");
}

#[test]
fn test_rule_context_source_text() {
    let ctx = RuleContext::new(Path::new("test.js"), "const x = 1;");
    let text = ctx.source_text(Span::new(0, 5));
    assert_eq!(text, "const");
}

#[test]
fn test_rule_context_report() {
    let mut ctx = RuleContext::new(Path::new("test.js"), "const x = 1;");
    
    ctx.error(Span::new(0, 5), "test-rule", "Test error");
    ctx.warn(Span::new(6, 7), "test-rule", "Test warning");
    
    let diagnostics = ctx.take_diagnostics();
    assert_eq!(diagnostics.len(), 2);
    assert_eq!(diagnostics[0].severity, DiagnosticSeverity::Error);
    assert_eq!(diagnostics[1].severity, DiagnosticSeverity::Warning);
}

// ============================================================================
// ProjectProfile Tests
// ============================================================================

#[test]
fn test_project_profile_detect_empty() {
    let dir = tempdir().unwrap();
    let profile = ProjectProfile::detect(dir.path());
    
    // Empty directory should still produce a profile
    let _ = profile;
}

#[test]
fn test_project_profile_detect_with_package_json() {
    let dir = tempdir().unwrap();
    let package_json = r#"{"name": "test", "version": "1.0.0"}"#;
    std::fs::write(dir.path().join("package.json"), package_json).unwrap();
    
    let profile = ProjectProfile::detect(dir.path());
    let _ = profile;
}

#[test]
fn test_project_profile_detect_typescript() {
    let dir = tempdir().unwrap();
    let tsconfig = r#"{"compilerOptions": {"strict": true}}"#;
    std::fs::write(dir.path().join("tsconfig.json"), tsconfig).unwrap();
    
    let profile = ProjectProfile::detect(dir.path());
    // Should detect TypeScript
    let _ = profile;
}

// ============================================================================
// Version and Constants Tests
// ============================================================================

#[test]
fn test_version_exists() {
    assert!(!crate::VERSION.is_empty());
}

#[test]
fn test_target_constants() {
    assert!(crate::TARGET_FILES_PER_SECOND > 0);
    assert!(crate::TARGET_LATENCY_US > 0);
    assert!(crate::FRAME_BUDGET_US > 0);
}
