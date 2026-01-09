//! Integration tests for the DX CLI binary
//!
//! These tests verify CLI binary execution behavior including:
//! - --version flag
//! - --help flag
//! - Invalid command handling
//!
//! Run with: cargo test --test cli_integration_tests
//!
//! _Requirements: 6.4, 6.5_

use assert_cmd::Command;
use predicates::prelude::*;

/// Get a Command for the dx-cli binary
fn dx_cmd() -> Command {
    Command::cargo_bin("dx-cli").unwrap()
}

/// Test that --version flag outputs version information
/// _Requirements: 6.4_
#[test]
fn test_version_flag() {
    let mut cmd = dx_cmd();
    cmd.arg("--version").assert().success().stdout(predicate::str::contains("dx"));
}

/// Test that version subcommand outputs detailed version information
/// _Requirements: 6.4_
#[test]
fn test_version_subcommand() {
    let mut cmd = dx_cmd();
    cmd.arg("version")
        .assert()
        .success()
        .stdout(predicate::str::contains("DX CLI"))
        .stdout(predicate::str::contains("Components"));
}

/// Test that --help flag outputs help information
/// _Requirements: 6.4_
#[test]
fn test_help_flag() {
    let mut cmd = dx_cmd();
    cmd.arg("--help")
        .assert()
        .success()
        .stdout(predicate::str::contains("The Unified CLI for the DX ecosystem"))
        .stdout(predicate::str::contains("Usage:"))
        .stdout(predicate::str::contains("Commands:"));
}

/// Test that help subcommand works
/// _Requirements: 6.4_
#[test]
fn test_help_subcommand() {
    let mut cmd = dx_cmd();
    cmd.arg("help")
        .assert()
        .success()
        .stdout(predicate::str::contains("The Unified CLI for the DX ecosystem"));
}

/// Test that invalid command returns error
/// _Requirements: 6.5_
#[test]
fn test_invalid_command() {
    let mut cmd = dx_cmd();
    cmd.arg("nonexistent-command-xyz")
        .assert()
        .failure()
        .stderr(predicate::str::contains("error"));
}

/// Test that invalid flag returns error
/// _Requirements: 6.5_
#[test]
fn test_invalid_flag() {
    let mut cmd = dx_cmd();
    cmd.arg("--nonexistent-flag-xyz")
        .assert()
        .failure()
        .stderr(predicate::str::contains("error"));
}

/// Test that subcommand help works (forge --help)
/// _Requirements: 6.4_
#[test]
fn test_subcommand_help() {
    let mut cmd = dx_cmd();
    cmd.args(["forge", "--help"])
        .assert()
        .success()
        .stdout(predicate::str::contains("Usage:"));
}

/// Test that --verbose flag is accepted globally
/// _Requirements: 6.4_
#[test]
fn test_verbose_flag_accepted() {
    let mut cmd = dx_cmd();
    cmd.args(["--verbose", "--help"]).assert().success();
}

/// Test that --quiet flag is accepted globally
/// _Requirements: 6.4_
#[test]
fn test_quiet_flag_accepted() {
    let mut cmd = dx_cmd();
    cmd.args(["--quiet", "--help"]).assert().success();
}

/// Test that -v short flag works for verbose
/// _Requirements: 6.4_
#[test]
fn test_verbose_short_flag() {
    let mut cmd = dx_cmd();
    cmd.args(["-v", "--help"]).assert().success();
}

/// Test that -q short flag works for quiet
/// _Requirements: 6.4_
#[test]
fn test_quiet_short_flag() {
    let mut cmd = dx_cmd();
    cmd.args(["-q", "--help"]).assert().success();
}


// ============================================================================
// Shell Completion Tests
// ============================================================================

/// Test that --generate-completion bash outputs valid bash completion script
/// _Requirements: 5.1_
#[test]
fn test_generate_completion_bash() {
    let mut cmd = dx_cmd();
    cmd.arg("--generate-completion")
        .arg("bash")
        .assert()
        .success()
        .stdout(predicate::str::contains("_dx()"))
        .stdout(predicate::str::contains("complete"));
}

/// Test that --generate-completion zsh outputs valid zsh completion script
/// _Requirements: 5.2_
#[test]
fn test_generate_completion_zsh() {
    let mut cmd = dx_cmd();
    cmd.arg("--generate-completion")
        .arg("zsh")
        .assert()
        .success()
        .stdout(predicate::str::contains("#compdef dx"))
        .stdout(predicate::str::contains("_dx"));
}

/// Test that --generate-completion fish outputs valid fish completion script
/// _Requirements: 5.3_
#[test]
fn test_generate_completion_fish() {
    let mut cmd = dx_cmd();
    cmd.arg("--generate-completion")
        .arg("fish")
        .assert()
        .success()
        .stdout(predicate::str::contains("complete"))
        .stdout(predicate::str::contains("-c dx"));
}

/// Test that --generate-completion powershell outputs valid PowerShell completion script
/// _Requirements: 5.4_
#[test]
fn test_generate_completion_powershell() {
    let mut cmd = dx_cmd();
    cmd.arg("--generate-completion")
        .arg("powershell")
        .assert()
        .success()
        .stdout(predicate::str::contains("Register-ArgumentCompleter"))
        .stdout(predicate::str::contains("dx"));
}

/// Test that --generate-completion with invalid shell returns error
/// _Requirements: 5.5_
#[test]
fn test_generate_completion_invalid_shell() {
    let mut cmd = dx_cmd();
    cmd.arg("--generate-completion")
        .arg("invalid-shell")
        .assert()
        .failure()
        .stderr(predicate::str::contains("error"));
}

/// Test that bash completion includes subcommands
/// _Requirements: 5.1_
#[test]
fn test_bash_completion_includes_subcommands() {
    let mut cmd = dx_cmd();
    cmd.arg("--generate-completion")
        .arg("bash")
        .assert()
        .success()
        .stdout(predicate::str::contains("forge"))
        .stdout(predicate::str::contains("tools"))
        .stdout(predicate::str::contains("branch"));
}


// ============================================================================
// Doctor Command Tests
// ============================================================================

/// Test that doctor command runs without errors
/// _Requirements: 11.1_
#[test]
fn test_doctor_command_runs() {
    let mut cmd = dx_cmd();
    cmd.arg("doctor")
        .assert()
        .success();
}

/// Test that doctor command outputs system information
/// _Requirements: 11.2_
#[test]
fn test_doctor_shows_system_info() {
    let mut cmd = dx_cmd();
    cmd.arg("doctor")
        .assert()
        .success()
        .stdout(predicate::str::contains("System"))
        .stdout(predicate::str::contains("CLI Version"))
        .stdout(predicate::str::contains("OS"))
        .stdout(predicate::str::contains("Architecture"));
}

/// Test that doctor command outputs daemon status
/// _Requirements: 11.3_
#[test]
fn test_doctor_shows_daemon_status() {
    let mut cmd = dx_cmd();
    cmd.arg("doctor")
        .assert()
        .success()
        .stdout(predicate::str::contains("Daemon"))
        .stdout(predicate::str::contains("Status"));
}

/// Test that doctor command outputs configuration info
/// _Requirements: 11.4_
#[test]
fn test_doctor_shows_config_info() {
    let mut cmd = dx_cmd();
    cmd.arg("doctor")
        .assert()
        .success()
        .stdout(predicate::str::contains("Configuration"));
}

/// Test that doctor command outputs diagnostic checks
/// _Requirements: 11.5_
#[test]
fn test_doctor_shows_checks() {
    let mut cmd = dx_cmd();
    cmd.arg("doctor")
        .assert()
        .success()
        .stdout(predicate::str::contains("Checks"));
}

/// Test that doctor --json outputs valid JSON
/// _Requirements: 11.1_
#[test]
fn test_doctor_json_output() {
    let mut cmd = dx_cmd();
    let output = cmd.arg("doctor")
        .arg("--json")
        .assert()
        .success();
    
    // Verify it's valid JSON by checking for expected fields
    let stdout = output.get_output().stdout.clone();
    let json_str = String::from_utf8_lossy(&stdout);
    
    // Should contain expected JSON fields
    assert!(json_str.contains("cli_version"));
    assert!(json_str.contains("os"));
    assert!(json_str.contains("arch"));
    assert!(json_str.contains("daemon_running"));
    assert!(json_str.contains("checks"));
}

/// Test that doctor --help shows usage
/// _Requirements: 11.1_
#[test]
fn test_doctor_help() {
    let mut cmd = dx_cmd();
    cmd.args(["doctor", "--help"])
        .assert()
        .success()
        .stdout(predicate::str::contains("diagnostics"));
}


// ============================================================================
// Config Subcommand Tests
// ============================================================================

/// Test that config --help shows usage
/// _Requirements: 6.1_
#[test]
fn test_config_help() {
    let mut cmd = dx_cmd();
    cmd.args(["config", "--help"])
        .assert()
        .success()
        .stdout(predicate::str::contains("Configuration"))
        .stdout(predicate::str::contains("show"))
        .stdout(predicate::str::contains("init"))
        .stdout(predicate::str::contains("path"));
}

/// Test that config show works (uses defaults when no config file)
/// _Requirements: 6.1_
#[test]
fn test_config_show_defaults() {
    let mut cmd = dx_cmd();
    // Run from temp directory where no config exists
    let temp_dir = tempfile::tempdir().unwrap();
    cmd.current_dir(temp_dir.path())
        .args(["config", "show"])
        .assert()
        .success()
        .stdout(predicate::str::contains("DX Configuration"));
}

/// Test that config show --json outputs valid JSON
/// _Requirements: 6.1, 6.4_
#[test]
fn test_config_show_json() {
    let mut cmd = dx_cmd();
    let temp_dir = tempfile::tempdir().unwrap();
    let output = cmd.current_dir(temp_dir.path())
        .args(["config", "show", "--json"])
        .assert()
        .success();
    
    // Verify it's valid JSON
    let stdout = output.get_output().stdout.clone();
    let json_str = String::from_utf8_lossy(&stdout);
    
    // Should be parseable as JSON
    let parsed: Result<serde_json::Value, _> = serde_json::from_str(&json_str);
    assert!(parsed.is_ok(), "Config show --json should output valid JSON");
}

/// Test that config path works when no config exists
/// _Requirements: 6.1_
#[test]
fn test_config_path_no_config() {
    let mut cmd = dx_cmd();
    let temp_dir = tempfile::tempdir().unwrap();
    cmd.current_dir(temp_dir.path())
        .args(["config", "path"])
        .assert()
        .success()
        .stdout(predicate::str::contains("No dx config file found"));
}

/// Test that config init creates a config file
/// _Requirements: 6.1_
#[test]
fn test_config_init() {
    let mut cmd = dx_cmd();
    let temp_dir = tempfile::tempdir().unwrap();
    cmd.current_dir(temp_dir.path())
        .args(["config", "init"])
        .assert()
        .success()
        .stdout(predicate::str::contains("Created config file"));
    
    // Verify file was created
    assert!(temp_dir.path().join("dx").exists());
}

/// Test that config init --minimal creates minimal config
/// _Requirements: 6.1_
#[test]
fn test_config_init_minimal() {
    let mut cmd = dx_cmd();
    let temp_dir = tempfile::tempdir().unwrap();
    cmd.current_dir(temp_dir.path())
        .args(["config", "init", "--minimal"])
        .assert()
        .success()
        .stdout(predicate::str::contains("Created config file"));
    
    // Verify file was created
    assert!(temp_dir.path().join("dx").exists());
}

/// Test that config get works for known keys
/// _Requirements: 6.1_
#[test]
fn test_config_get_known_key() {
    let mut cmd = dx_cmd();
    let temp_dir = tempfile::tempdir().unwrap();
    cmd.current_dir(temp_dir.path())
        .args(["config", "get", "project.name"])
        .assert()
        .success();
}

/// Test that config get handles unknown keys
/// _Requirements: 6.1_
#[test]
fn test_config_get_unknown_key() {
    let mut cmd = dx_cmd();
    let temp_dir = tempfile::tempdir().unwrap();
    cmd.current_dir(temp_dir.path())
        .args(["config", "get", "unknown.key.xyz"])
        .assert()
        .success()
        .stdout(predicate::str::contains("Unknown config key"));
}


// ============================================================================
// Cache Subcommand Tests
// ============================================================================

/// Test that cache --help shows usage
/// _Requirements: 6.2_
#[test]
fn test_cache_help() {
    let mut cmd = dx_cmd();
    cmd.args(["cache", "--help"])
        .assert()
        .success()
        .stdout(predicate::str::contains("Cache"))
        .stdout(predicate::str::contains("init"))
        .stdout(predicate::str::contains("status"))
        .stdout(predicate::str::contains("clean"));
}

/// Test that cache init creates .dx directory
/// _Requirements: 6.2_
#[test]
fn test_cache_init() {
    let mut cmd = dx_cmd();
    let temp_dir = tempfile::tempdir().unwrap();
    cmd.current_dir(temp_dir.path())
        .args(["cache", "init"])
        .assert()
        .success()
        .stdout(predicate::str::contains("Initializing .dx directory"))
        .stdout(predicate::str::contains("Created .dx directory"));
    
    // Verify .dx directory was created
    assert!(temp_dir.path().join(".dx").exists());
}

/// Test that cache status works when .dx doesn't exist
/// _Requirements: 6.2_
#[test]
fn test_cache_status_no_dx() {
    let mut cmd = dx_cmd();
    let temp_dir = tempfile::tempdir().unwrap();
    cmd.current_dir(temp_dir.path())
        .args(["cache", "status"])
        .assert()
        .success()
        .stdout(predicate::str::contains(".dx directory not found"));
}

/// Test that cache status works after init
/// _Requirements: 6.2_
#[test]
fn test_cache_status_after_init() {
    let temp_dir = tempfile::tempdir().unwrap();
    
    // First init
    let mut init_cmd = dx_cmd();
    init_cmd.current_dir(temp_dir.path())
        .args(["cache", "init"])
        .assert()
        .success();
    
    // Then check status
    let mut status_cmd = dx_cmd();
    status_cmd.current_dir(temp_dir.path())
        .args(["cache", "status"])
        .assert()
        .success()
        .stdout(predicate::str::contains("DX Cache Status"))
        .stdout(predicate::str::contains("Location"));
}

/// Test that cache status --detailed shows breakdown
/// _Requirements: 6.2_
#[test]
fn test_cache_status_detailed() {
    let temp_dir = tempfile::tempdir().unwrap();
    
    // First init
    let mut init_cmd = dx_cmd();
    init_cmd.current_dir(temp_dir.path())
        .args(["cache", "init"])
        .assert()
        .success();
    
    // Then check detailed status
    let mut status_cmd = dx_cmd();
    status_cmd.current_dir(temp_dir.path())
        .args(["cache", "status", "--detailed"])
        .assert()
        .success()
        .stdout(predicate::str::contains("Directory"));
}

/// Test that cache path shows .dx path
/// _Requirements: 6.2_
#[test]
fn test_cache_path() {
    let mut cmd = dx_cmd();
    let temp_dir = tempfile::tempdir().unwrap();
    cmd.current_dir(temp_dir.path())
        .args(["cache", "path"])
        .assert()
        .success()
        .stdout(predicate::str::contains(".dx"));
}

/// Test that cache list shows subdirectories
/// _Requirements: 6.2_
#[test]
fn test_cache_list() {
    let mut cmd = dx_cmd();
    cmd.args(["cache", "list"])
        .assert()
        .success()
        .stdout(predicate::str::contains("DX Cache Subdirectories"))
        .stdout(predicate::str::contains(".dx/"));
}

/// Test that cache clean without args shows help
/// _Requirements: 6.2_
#[test]
fn test_cache_clean_no_args() {
    let mut cmd = dx_cmd();
    let temp_dir = tempfile::tempdir().unwrap();
    
    // First init
    let mut init_cmd = dx_cmd();
    init_cmd.current_dir(temp_dir.path())
        .args(["cache", "init"])
        .assert()
        .success();
    
    // Then try clean without args
    cmd.current_dir(temp_dir.path())
        .args(["cache", "clean"])
        .assert()
        .success()
        .stdout(predicate::str::contains("Specify --target"));
}


// ============================================================================
// Error Handling Tests
// ============================================================================

/// Test that missing required argument shows error
/// _Requirements: 6.3_
#[test]
fn test_missing_required_arg() {
    let mut cmd = dx_cmd();
    cmd.args(["config", "get"])
        .assert()
        .failure()
        .stderr(predicate::str::contains("error"));
}

/// Test that invalid subcommand shows error
/// _Requirements: 6.3_
#[test]
fn test_invalid_subcommand() {
    let mut cmd = dx_cmd();
    cmd.args(["config", "invalid-subcommand-xyz"])
        .assert()
        .failure()
        .stderr(predicate::str::contains("error"));
}

/// Test that conflicting flags are handled
/// _Requirements: 6.3_
#[test]
fn test_verbose_and_quiet_together() {
    // Both verbose and quiet together - should work (quiet takes precedence typically)
    let mut cmd = dx_cmd();
    cmd.args(["--verbose", "--quiet", "--help"])
        .assert()
        .success();
}


// ============================================================================
// JSON Output Tests
// ============================================================================

/// Test that doctor --json produces valid JSON with required fields
/// _Requirements: 6.4_
#[test]
fn test_doctor_json_has_required_fields() {
    let mut cmd = dx_cmd();
    let output = cmd.args(["doctor", "--json"])
        .assert()
        .success();
    
    let stdout = output.get_output().stdout.clone();
    let json_str = String::from_utf8_lossy(&stdout);
    
    // Parse as JSON
    let parsed: serde_json::Value = serde_json::from_str(&json_str)
        .expect("Doctor --json should output valid JSON");
    
    // Check required fields exist
    assert!(parsed.get("cli_version").is_some(), "Should have cli_version");
    assert!(parsed.get("os").is_some(), "Should have os");
    assert!(parsed.get("arch").is_some(), "Should have arch");
    assert!(parsed.get("daemon_running").is_some(), "Should have daemon_running");
    assert!(parsed.get("checks").is_some(), "Should have checks");
}

/// Test that version command outputs expected format
/// _Requirements: 6.4_
#[test]
fn test_version_output_format() {
    let mut cmd = dx_cmd();
    cmd.arg("version")
        .assert()
        .success()
        .stdout(predicate::str::contains("DX CLI"))
        .stdout(predicate::str::contains("Version:"));
}
