//! Property-based tests for CLI documentation
//!
//! These tests verify that documentation requirements are met:
//! - Property 8: Help Text Examples - subcommands have usage examples
//! - Property 9: Public API Documentation - public APIs have rustdoc
//!
//! Feature: cli-production-ready
//!
//! Run with: cargo test --test documentation_property_tests

use assert_cmd::Command;
use predicates::prelude::*;
use proptest::prelude::*;

/// Get a Command for the dx-cli binary
fn dx_cmd() -> Command {
    Command::cargo_bin("dx-cli").unwrap()
}

/// List of major subcommands that should have help text with examples
/// These are the commands specified in task 10.4 as requiring examples:
/// Forge, Check, Icon, Font, Media, Gen
const MAJOR_SUBCOMMANDS_WITH_EXAMPLES: &[&str] = &[
    "forge",
    "check",
    "icon",
    "font",
    "media",
    "gen",
];

/// All subcommands in the CLI
const ALL_SUBCOMMANDS: &[&str] = &[
    "forge",
    "tools",
    "branch",
    "config",
    "cache",
    "check",
    "dxm",
    "dxs",
    "icon",
    "font",
    "media",
    "gen",
    "driven",
    "dcp",
    "www",
    "security",
    "convert",
    "tokens",
];

/// Property 8: Help Text Examples
/// *For any* subcommand, running `--help` SHALL display at least one usage example.
///
/// Feature: cli-production-ready, Property 8: Help Text Examples
/// **Validates: Requirements 4.5**
#[test]
fn prop_help_text_examples_major_commands() {
    // Test that major subcommands have EXAMPLES section in help
    for subcommand in MAJOR_SUBCOMMANDS_WITH_EXAMPLES {
        let mut cmd = dx_cmd();
        let output = cmd
            .args([subcommand, "--help"])
            .output()
            .expect("Failed to execute command");

        let stdout = String::from_utf8_lossy(&output.stdout);

        assert!(
            stdout.contains("EXAMPLES:") || stdout.contains("Examples:") || stdout.contains("EXAMPLE:"),
            "Subcommand '{}' --help should contain usage examples.\nActual output:\n{}",
            subcommand,
            stdout
        );

        // Verify at least one example command is shown (starts with "dx")
        assert!(
            stdout.contains("dx "),
            "Subcommand '{}' --help should contain at least one 'dx' command example.\nActual output:\n{}",
            subcommand,
            stdout
        );
    }
}

/// Property 8 (continued): All subcommands should have basic help text
/// *For any* subcommand, running `--help` SHALL succeed and display usage information.
///
/// Feature: cli-production-ready, Property 8: Help Text Examples
/// **Validates: Requirements 4.5**
#[test]
fn prop_all_subcommands_have_help() {
    for subcommand in ALL_SUBCOMMANDS {
        let mut cmd = dx_cmd();
        cmd.args([subcommand, "--help"])
            .assert()
            .success()
            .stdout(predicate::str::contains("Usage:"));
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(100))]

    /// Property 8: Help Text Examples (property-based)
    /// *For any* randomly selected major subcommand, the help text SHALL contain examples.
    ///
    /// Feature: cli-production-ready, Property 8: Help Text Examples
    /// **Validates: Requirements 4.5**
    #[test]
    fn prop_random_major_subcommand_has_examples(
        idx in 0..MAJOR_SUBCOMMANDS_WITH_EXAMPLES.len()
    ) {
        let subcommand = MAJOR_SUBCOMMANDS_WITH_EXAMPLES[idx];

        let mut cmd = dx_cmd();
        let output = cmd
            .args([subcommand, "--help"])
            .output()
            .expect("Failed to execute command");

        let stdout = String::from_utf8_lossy(&output.stdout);

        prop_assert!(
            stdout.contains("EXAMPLES:") || stdout.contains("Examples:"),
            "Subcommand '{}' should have EXAMPLES section in help",
            subcommand
        );
    }
}



/// Property 9: Public API Documentation
/// *For any* public function, struct, or enum in the CLI crate, rustdoc documentation SHALL be present.
///
/// This test verifies that key public modules have documentation by checking
/// that the source files contain doc comments (//! or ///).
///
/// Feature: cli-production-ready, Property 9: Public API Documentation
/// **Validates: Requirements 4.3**
#[test]
fn prop_public_api_documentation_constants() {
    // Read the constants.rs file and verify it has documentation
    let constants_content = include_str!("../src/constants.rs");

    // Module-level documentation
    assert!(
        constants_content.contains("//!"),
        "constants.rs should have module-level documentation (//!)"
    );

    // Check that public constants have doc comments
    let public_const_count = constants_content.matches("pub const").count();
    let doc_comment_count = constants_content.matches("/// ").count();

    assert!(
        doc_comment_count >= public_const_count,
        "Each public constant in constants.rs should have a doc comment. \
         Found {} public constants but only {} doc comments",
        public_const_count,
        doc_comment_count
    );
}

/// Property 9: Public API Documentation - logging module
///
/// Feature: cli-production-ready, Property 9: Public API Documentation
/// **Validates: Requirements 4.3**
#[test]
fn prop_public_api_documentation_logging() {
    let logging_content = include_str!("../src/logging.rs");

    // Module-level documentation
    assert!(
        logging_content.contains("//!"),
        "logging.rs should have module-level documentation (//!)"
    );

    // Check that the init function has documentation
    assert!(
        logging_content.contains("/// Initialize the logging system"),
        "logging::init() should have a doc comment explaining its purpose"
    );

    // Check for example in documentation
    assert!(
        logging_content.contains("# Example") || logging_content.contains("# Examples"),
        "logging.rs should contain usage examples in documentation"
    );

    // Check for argument documentation
    assert!(
        logging_content.contains("# Arguments"),
        "logging::init() should document its arguments"
    );

    // Check for returns documentation
    assert!(
        logging_content.contains("# Returns"),
        "logging::init() should document its return value"
    );
}

/// Property 9: Public API Documentation - signal module
///
/// Feature: cli-production-ready, Property 9: Public API Documentation
/// **Validates: Requirements 4.3**
#[test]
fn prop_public_api_documentation_signal() {
    let signal_content = include_str!("../src/signal.rs");

    // Module-level documentation
    assert!(
        signal_content.contains("//!"),
        "signal.rs should have module-level documentation (//!)"
    );

    // Check that register_handlers has documentation
    assert!(
        signal_content.contains("/// Register signal handlers"),
        "signal::register_handlers() should have a doc comment"
    );

    // Check that is_shutdown_requested has documentation
    assert!(
        signal_content.contains("/// Check if a shutdown has been requested"),
        "signal::is_shutdown_requested() should have a doc comment"
    );

    // Check for returns documentation on public functions
    assert!(
        signal_content.contains("# Returns"),
        "Public functions in signal.rs should document their return values"
    );
}

/// Property 9: Public API Documentation - main module
///
/// Feature: cli-production-ready, Property 9: Public API Documentation
/// **Validates: Requirements 4.3**
#[test]
fn prop_public_api_documentation_main() {
    let main_content = include_str!("../src/main.rs");

    // Module-level documentation
    assert!(
        main_content.contains("//!"),
        "main.rs should have module-level documentation (//!)"
    );

    // Check that the module describes what the CLI does
    assert!(
        main_content.contains("DX CLI") || main_content.contains("Unified"),
        "main.rs documentation should describe the CLI purpose"
    );
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(100))]

    /// Property 9: Public API Documentation (property-based)
    /// *For any* of the new modules (constants, logging, signal), the module SHALL have
    /// module-level documentation.
    ///
    /// Feature: cli-production-ready, Property 9: Public API Documentation
    /// **Validates: Requirements 4.3**
    #[test]
    fn prop_new_modules_have_documentation(module_idx in 0usize..3) {
        let modules = [
            include_str!("../src/constants.rs"),
            include_str!("../src/logging.rs"),
            include_str!("../src/signal.rs"),
        ];
        let module_names = ["constants.rs", "logging.rs", "signal.rs"];

        let content = modules[module_idx];
        let name = module_names[module_idx];

        // Every module should have module-level documentation
        prop_assert!(
            content.contains("//!"),
            "Module {} should have module-level documentation (//!)",
            name
        );

        // Every module should have at least one doc comment for public items
        prop_assert!(
            content.contains("/// "),
            "Module {} should have doc comments for public items",
            name
        );
    }
}

/// Test that output.rs has proper documentation
/// This is part of Property 9 validation
#[test]
fn prop_public_api_documentation_output() {
    let output_content = include_str!("../src/output.rs");

    // Module-level documentation
    assert!(
        output_content.contains("//!"),
        "output.rs should have module-level documentation (//!)"
    );

    // Check that OutputFormat has documentation
    assert!(
        output_content.contains("/// Output format"),
        "OutputFormat enum should have a doc comment"
    );

    // Check that SuccessResponse has documentation
    assert!(
        output_content.contains("/// Standard success response") ||
        output_content.contains("/// Success response"),
        "SuccessResponse struct should have a doc comment"
    );

    // Check that ErrorResponse has documentation
    assert!(
        output_content.contains("/// Standard error response") ||
        output_content.contains("/// Error response"),
        "ErrorResponse struct should have a doc comment"
    );
}

/// Test that config.rs has proper documentation
/// This is part of Property 9 validation
#[test]
fn prop_public_api_documentation_config() {
    let config_content = include_str!("../src/config.rs");

    // Module-level documentation
    assert!(
        config_content.contains("//!"),
        "config.rs should have module-level documentation (//!)"
    );
}
