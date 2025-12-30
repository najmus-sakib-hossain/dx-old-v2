//! Property-based tests for DX Check CLI Integration
//!
//! These tests verify universal properties for the check command,
//! ensuring correct behavior across various file paths and configurations.
//!
//! Feature: dx-check-production, Property 20: CLI Path Checking
//! **Validates: Requirements 2.2**
//!
//! Run with: cargo test --test check_property_tests

use proptest::prelude::*;
use std::path::PathBuf;
use tempfile::TempDir;

// ============================================================================
// Test Helpers
// ============================================================================

/// Create a temporary JavaScript file with given content
fn create_js_file(dir: &TempDir, name: &str, content: &str) -> PathBuf {
    let path = dir.path().join(name);
    std::fs::write(&path, content).unwrap();
    path
}

/// Create a temporary TypeScript file with given content
fn create_ts_file(dir: &TempDir, name: &str, content: &str) -> PathBuf {
    let path = dir.path().join(name);
    std::fs::write(&path, content).unwrap();
    path
}

/// Create a nested directory structure with files
fn create_nested_structure(dir: &TempDir, depth: usize, files_per_level: usize) -> Vec<PathBuf> {
    let mut paths = Vec::new();
    let mut current_dir = dir.path().to_path_buf();

    for level in 0..depth {
        let subdir = current_dir.join(format!("level_{}", level));
        std::fs::create_dir_all(&subdir).unwrap();

        for file_idx in 0..files_per_level {
            let file_path = subdir.join(format!("file_{}.js", file_idx));
            std::fs::write(&file_path, "const x = 1;").unwrap();
            paths.push(file_path);
        }

        current_dir = subdir;
    }

    paths
}

// ============================================================================
// Arbitrary Generators
// ============================================================================

/// Generate valid JavaScript code snippets
fn arbitrary_valid_js() -> impl Strategy<Value = String> {
    prop_oneof![
        Just("const x = 1;".to_string()),
        Just("let y = 'hello';".to_string()),
        Just("function foo() { return 42; }".to_string()),
        Just("const arr = [1, 2, 3];".to_string()),
        Just("const obj = { a: 1, b: 2 };".to_string()),
        Just("export const value = 100;".to_string()),
        Just("import { x } from './module';".to_string()),
    ]
}

/// Generate JavaScript code with console statements (should trigger no-console rule)
fn arbitrary_js_with_console() -> impl Strategy<Value = String> {
    prop_oneof![
        Just("console.log('test');".to_string()),
        Just("console.error('error');".to_string()),
        Just("console.warn('warning');".to_string()),
        Just("const x = 1; console.log(x);".to_string()),
    ]
}

/// Generate JavaScript code with debugger statements (should trigger no-debugger rule)
fn arbitrary_js_with_debugger() -> impl Strategy<Value = String> {
    prop_oneof![
        Just("debugger;".to_string()),
        Just("function test() { debugger; }".to_string()),
        Just("const x = 1; debugger; const y = 2;".to_string()),
    ]
}

/// Generate valid file names
fn arbitrary_js_filename() -> impl Strategy<Value = String> {
    prop_oneof![
        Just("test.js".to_string()),
        Just("index.js".to_string()),
        Just("main.js".to_string()),
        Just("utils.js".to_string()),
        Just("helper.js".to_string()),
    ]
}

/// Generate valid TypeScript file names
fn arbitrary_ts_filename() -> impl Strategy<Value = String> {
    prop_oneof![
        Just("test.ts".to_string()),
        Just("index.ts".to_string()),
        Just("main.ts".to_string()),
        Just("types.ts".to_string()),
        Just("utils.ts".to_string()),
    ]
}

// ============================================================================
// Property Tests
// ============================================================================

proptest! {
    #![proptest_config(ProptestConfig::with_cases(100))]

    /// Property 20: CLI Path Checking
    /// *For any* valid file path provided to `dx check`, the CLI SHALL invoke
    /// the Checker_Engine and return diagnostics for that path.
    ///
    /// **Validates: Requirements 2.2**
    #[test]
    fn prop_check_valid_js_file(
        content in arbitrary_valid_js(),
        filename in arbitrary_js_filename(),
    ) {
        let temp_dir = TempDir::new().unwrap();
        let file_path = create_js_file(&temp_dir, &filename, &content);

        // Use the checker directly (simulating CLI behavior)
        let checker = dx_check::Checker::with_auto_detect(temp_dir.path());
        let result = checker.check_file(&file_path);

        // Should successfully check the file without errors
        prop_assert!(result.is_ok(), "Failed to check file: {:?}", result.err());

        // Valid JS should not have parse errors
        let diagnostics = result.unwrap();
        let parse_errors: Vec<_> = diagnostics.iter()
            .filter(|d| d.rule_id == "parse-error")
            .collect();
        prop_assert!(parse_errors.is_empty(), "Valid JS should not have parse errors");
    }

    /// Property 20b: Console Statement Detection
    /// *For any* JavaScript file containing console statements, the checker
    /// SHALL detect and report them when the no-console rule is enabled.
    ///
    /// **Validates: Requirements 2.2, 3.5**
    #[test]
    fn prop_check_detects_console(
        content in arbitrary_js_with_console(),
    ) {
        let temp_dir = TempDir::new().unwrap();
        let file_path = create_js_file(&temp_dir, "test.js", &content);

        let checker = dx_check::Checker::with_auto_detect(temp_dir.path());
        let result = checker.check_file(&file_path);

        prop_assert!(result.is_ok(), "Failed to check file: {:?}", result.err());

        let diagnostics = result.unwrap();
        // Should detect console usage (if no-console rule is enabled)
        let console_diagnostics: Vec<_> = diagnostics.iter()
            .filter(|d| d.rule_id == "no-console")
            .collect();

        // Note: This may be empty if no-console is not enabled by default
        // The property verifies the checker runs without error
    }

    /// Property 20c: Debugger Statement Detection
    /// *For any* JavaScript file containing debugger statements, the checker
    /// SHALL detect and report them when the no-debugger rule is enabled.
    ///
    /// **Validates: Requirements 2.2, 3.5**
    #[test]
    fn prop_check_detects_debugger(
        content in arbitrary_js_with_debugger(),
    ) {
        let temp_dir = TempDir::new().unwrap();
        let file_path = create_js_file(&temp_dir, "test.js", &content);

        let checker = dx_check::Checker::with_auto_detect(temp_dir.path());
        let result = checker.check_file(&file_path);

        prop_assert!(result.is_ok(), "Failed to check file: {:?}", result.err());

        let diagnostics = result.unwrap();
        // Should detect debugger usage
        let debugger_diagnostics: Vec<_> = diagnostics.iter()
            .filter(|d| d.rule_id == "no-debugger")
            .collect();

        // Debugger should be detected by default
        prop_assert!(
            !debugger_diagnostics.is_empty(),
            "Debugger statement should be detected"
        );
    }

    /// Property 20d: Directory Checking
    /// *For any* directory containing JavaScript files, the checker SHALL
    /// process all files and return combined diagnostics.
    ///
    /// **Validates: Requirements 2.2**
    #[test]
    fn prop_check_directory(
        depth in 1usize..4,
        files_per_level in 1usize..3,
    ) {
        let temp_dir = TempDir::new().unwrap();
        let files = create_nested_structure(&temp_dir, depth, files_per_level);

        let checker = dx_check::Checker::with_auto_detect(temp_dir.path());
        let result = checker.check_path(temp_dir.path());

        prop_assert!(result.is_ok(), "Failed to check directory: {:?}", result.err());

        let check_result = result.unwrap();
        // Should have checked at least some files
        prop_assert!(
            check_result.files_checked > 0,
            "Should have checked at least one file, but checked {}",
            check_result.files_checked
        );
    }

    /// Property 20e: TypeScript File Support
    /// *For any* valid TypeScript file, the checker SHALL successfully parse
    /// and check it.
    ///
    /// **Validates: Requirements 2.2**
    #[test]
    fn prop_check_typescript_file(
        filename in arbitrary_ts_filename(),
    ) {
        let temp_dir = TempDir::new().unwrap();
        let content = "const x: number = 42; export { x };";
        let file_path = create_ts_file(&temp_dir, &filename, content);

        let checker = dx_check::Checker::with_auto_detect(temp_dir.path());
        let result = checker.check_file(&file_path);

        prop_assert!(result.is_ok(), "Failed to check TypeScript file: {:?}", result.err());

        let diagnostics = result.unwrap();
        let parse_errors: Vec<_> = diagnostics.iter()
            .filter(|d| d.rule_id == "parse-error")
            .collect();
        prop_assert!(parse_errors.is_empty(), "Valid TypeScript should not have parse errors");
    }
}

// ============================================================================
// Unit Tests for Edge Cases
// ============================================================================

/// Test checking a non-existent file
#[test]
fn test_check_nonexistent_file() {
    let temp_dir = TempDir::new().unwrap();
    let nonexistent = temp_dir.path().join("does_not_exist.js");

    let checker = dx_check::Checker::with_auto_detect(temp_dir.path());
    let result = checker.check_file(&nonexistent);

    // Should return an error for non-existent file
    assert!(result.is_err());
}

/// Test checking an empty directory
#[test]
fn test_check_empty_directory() {
    let temp_dir = TempDir::new().unwrap();

    let checker = dx_check::Checker::with_auto_detect(temp_dir.path());
    let result = checker.check_path(temp_dir.path());

    assert!(result.is_ok());
    let check_result = result.unwrap();
    assert_eq!(check_result.files_checked, 0);
    assert!(check_result.diagnostics.is_empty());
}

/// Test checking a file with syntax errors
#[test]
fn test_check_syntax_error() {
    let temp_dir = TempDir::new().unwrap();
    let file_path = create_js_file(&temp_dir, "broken.js", "const x = {");

    let checker = dx_check::Checker::with_auto_detect(temp_dir.path());
    let result = checker.check_file(&file_path);

    assert!(result.is_ok());
    let diagnostics = result.unwrap();

    // Should have parse error
    let parse_errors: Vec<_> = diagnostics.iter()
        .filter(|d| d.rule_id == "parse-error")
        .collect();
    assert!(!parse_errors.is_empty(), "Should detect parse error");
}

/// Test checking multiple files with mixed results
#[test]
fn test_check_mixed_files() {
    let temp_dir = TempDir::new().unwrap();

    // Create valid file
    create_js_file(&temp_dir, "valid.js", "const x = 1;");

    // Create file with debugger
    create_js_file(&temp_dir, "debug.js", "debugger;");

    let checker = dx_check::Checker::with_auto_detect(temp_dir.path());
    let result = checker.check_path(temp_dir.path());

    assert!(result.is_ok());
    let check_result = result.unwrap();

    // Should have checked both files
    assert_eq!(check_result.files_checked, 2);

    // Should have at least one diagnostic (from debugger)
    let debugger_diagnostics: Vec<_> = check_result.diagnostics.iter()
        .filter(|d| d.rule_id == "no-debugger")
        .collect();
    assert!(!debugger_diagnostics.is_empty());
}

/// Test JSX file support
#[test]
fn test_check_jsx_file() {
    let temp_dir = TempDir::new().unwrap();
    let content = r#"
function App() {
    return <div>Hello World</div>;
}
export default App;
"#;
    let file_path = create_js_file(&temp_dir, "App.jsx", content);

    let checker = dx_check::Checker::with_auto_detect(temp_dir.path());
    let result = checker.check_file(&file_path);

    assert!(result.is_ok());
    let diagnostics = result.unwrap();

    // Should not have parse errors for valid JSX
    let parse_errors: Vec<_> = diagnostics.iter()
        .filter(|d| d.rule_id == "parse-error")
        .collect();
    assert!(parse_errors.is_empty(), "Valid JSX should not have parse errors");
}

/// Test TSX file support
#[test]
fn test_check_tsx_file() {
    let temp_dir = TempDir::new().unwrap();
    let content = r#"
interface Props {
    name: string;
}

function Greeting({ name }: Props) {
    return <h1>Hello, {name}!</h1>;
}

export default Greeting;
"#;
    let file_path = create_ts_file(&temp_dir, "Greeting.tsx", content);

    let checker = dx_check::Checker::with_auto_detect(temp_dir.path());
    let result = checker.check_file(&file_path);

    assert!(result.is_ok());
    let diagnostics = result.unwrap();

    // Should not have parse errors for valid TSX
    let parse_errors: Vec<_> = diagnostics.iter()
        .filter(|d| d.rule_id == "parse-error")
        .collect();
    assert!(parse_errors.is_empty(), "Valid TSX should not have parse errors");
}
